# Architecture

How assaytrum-milter is put together. The rules are in the [requirements](../reference/requirements.md), and IDs such as RSV-004 point there. The [architecture decision records](../adr/README.md) hold the options that were weighed for each decision. The [glossary](../reference/glossary.md) explains the milter's own words.

## Contents

- [Overview](#overview)
- [One server for all listeners](#one-server-for-all-listeners)
- [Modules](#modules)
- [A message in the verifier milter](#a-message-in-the-verifier-milter)
- [A message in the signer milter](#a-message-in-the-signer-milter)
- [Kept messages](#kept-messages)
- [The resolver](#the-resolver)
- [The HTTP client](#the-http-client)
- [Threads and memory](#threads-and-memory)
- [Errors](#errors)
- [Reload and shutdown](#reload-and-shutdown)
- [Outside crates](#outside-crates)

## Overview

```mermaid
flowchart LR
    mta["First or last MTA"] <-->|"milter protocol"| server
    subgraph process["assaytrum-milter"]
        server["miltertrum"] --> verifier["Verifier milter"]
        server --> signer["Signer milter"]
        verifier --> lib["assaytrum"]
        signer --> lib
        verifier --> resolver["Resolver"]
        verifier --> stores["Store access"]
        signer --> stores
    end
    resolver <-->|"UDP, TCP"| dns["Recursive DNS<br/>server"]
    stores <-->|"files or HTTPS"| store[("Store")]
```

Each library has one job, and the program connects them:

| Part | Job |
|---|---|
| miltertrum | Speaks the milter protocol, and calls the program for each step of a message |
| assaytrum | Checks and signs messages. It opens no file and no connection, and leaves each decision to its caller |
| assaytrum-milter | Decides what happens to a message, answers DNS questions, and writes and reads the store entries |

## One server for all listeners

One process runs one miltertrum `Server` with all its listeners, for both roles (ROL-001, [ADR 0006](../adr/0006-one-server-runs-the-listeners-of-both-roles.md)). A reload therefore succeeds or fails for the whole process (CFG-003). The program looks up the listener by the local address of the connection: first the exact address, then a wildcard address such as `0.0.0.0` with the same port. The listener gives the role, the MTA-ID when the operator has set one (ORG-004) and, for the signer milter, the mail type (ROL-005). All other settings belong to a role or to the process (CFG-005).

A miltertrum server asks each MTA for the same list of changes that the milter may make. The first MTA therefore also has to offer a change of MAIL FROM, which only the signer milter uses. Postfix and Sendmail both offer it (ENV-003).

## Modules

The program is one Rust package with a library part, which the tests use, and a small `main`. The modules have three layers, and a module never uses a layer above its own:

```mermaid
flowchart TB
    subgraph outer["Connections to the outside"]
        direction TB
        milter["milter"]
        config["config"]
        dns["dns"]
        store["store"]
        http["http"]
        telemetry["telemetry"]
    end
    subgraph roles["Roles"]
        direction TB
        verifier["verifier"]
        signer["signer"]
    end
    subgraph core["Shared types and rules"]
        direction TB
        settings["settings"]
        action["action"]
        entry["entry"]
        kept["kept"]
    end
    outer --> roles
    roles --> core
```

| Module | What it does | Requirements |
|---|---|---|
| `milter` | Turns the callbacks of miltertrum into calls of a role, and the decision of the role into replies and changes | ROL-001, ENV-003 |
| `config` | Reads the TOML file and the key files, checks them, and gives `settings` | CFG-001 to CFG-007 |
| `dns` | The resolver | RSV-001 to RSV-010 |
| `store` | Reads and writes store entries in a directory or in S3 | STO-001 to STO-008 |
| `http` | The HTTP client for S3, the Public Suffix List and the metrics | STO-004, LOG-003 |
| `telemetry` | The log and the metrics | LOG-001 to LOG-003 |
| `verifier` | Runs the checks on a message, and decides on its store entry and its header fields | VFY-001 to VFY-006, OUT-001 to OUT-008, SIG-030 |
| `signer` | Decides which signatures a message gets, and makes them | SIG-001 to SIG-030 |
| `settings` | The checked settings, as types that hold only valid values | LIM-001 to LIM-024 |
| `action` | Picks the action from the results, without any input or output | ACT-001 to ACT-015 |
| `entry` | The Assaytrum ID and the [format of a store entry](../reference/store-entry.md) | ORG-002 to ORG-007 |
| `kept` | A kept message, in memory or in a temporary file | STO-009 |

`verifier` and `signer` know neither miltertrum nor the network. They reach DNS through assaytrum's `Resolver` trait and store entries through a trait of their own, which `dns` and `store` implement. Tests can then run a whole message through a role with prepared DNS answers and a store in memory. An exchange of the resolver or the store changes one module.

## A message in the verifier milter

```mermaid
sequenceDiagram
    participant M as First MTA
    participant V as Verifier milter
    participant D as DNS server
    participant S as Store
    M->>V: Client address, HELO, MAIL FROM, RCPT TO, DATA
    V->>D: Questions of SPF
    M->>V: Header fields and their end
    V->>D: Questions of DKIM, DKIM2 and DMARC
    loop Each part of the body
        M->>V: Part of the body
        V->>V: Hash it, take the DNS answers that arrived
        V->>D: Questions that follow from them
    end
    M->>V: End of the message
    V->>V: Wait for the last answers, pick the action
    opt The message needs a store entry
        V->>S: Store entry
    end
    V->>M: Added and deleted header fields, reply
```

miltertrum calls the program once for each step, and one connection never runs two calls at the same time. In each call, the verifier milter does three things: it gives the new input to the check, it hands in the DNS answers that have arrived, and it starts a lookup for each new question. The lookups run in tasks of their own, so they go on while the MTA sends the body (VFY-005, [ADR 0002](../adr/0002-the-verifier-milter-drives-each-check-itself-and-runs-the-lookups-in-tasks-of-their-own.md)).

The check needs no copy of the message, because assaytrum hashes each part of the body as it passes. Only a store entry needs the whole message (ORG-001), and only a message with DKIM2 fields can get one. The verifier milter knows this at the end of the header fields and [keeps](#kept-messages) the message from there on. It learns at the end of the message whether DKIM2 gives PASS, and then writes the store entry or drops the kept message.

## A message in the signer milter

assaytrum hashes the body for a signature as it passes, and needs the description of all changes before that. The signer milter has to begin a signature at the end of the header fields. It knows the mail type, the envelope and the header fields then, but not whether the body changed.

It therefore prepares each signature that the message may need, and picks one at the end ([ADR 0005](../adr/0005-the-signer-milter-prepares-the-signatures-that-a-message-may-need-and-picks-one-at-the-end.md)). A second prepared signature costs a second hash of the body. The signer milter uses the private key only for a signature that it picks.

When a message may need the next DKIM2 signature, the signer milter first finds out whether the header fields changed. It runs a signing over the header fields alone, with an empty body and a null body recipe. assaytrum stops this signing with `RevisionMismatch` when the header fields no longer have the hash of the highest Message-Instance.

| Known at the end of the header fields | What the signer milter does | At the end of the message |
|---|---|---|
| The message gets no signature (SIG-023, SIG-025, SIG-028) | Tells the MTA to skip the body | Deletes the milter's own fields (ORG-006, SIG-030) |
| The message gets a first signature or only DKIM (SIG-002, SIG-022, SIG-023) | Prepares these signatures | Adds them |
| It may need the next signature, and its header fields didn't change | Prepares two signatures: one for an unchanged body, and one with a null body recipe (SIG-009) | Picks one, or none. Reads the store entry only when it picks one (ORG-011) |
| It needs the next signature, because its header fields changed | Reads the header fields of the original, and prepares the same two signatures with recipes for the header fields | Picks one |

When the mail type uses full recipes, the signer milter [keeps](#kept-messages) the message instead of preparing a signature with a null body recipe. If the header fields or the body changed, it compares the message with the original at the end, and then signs it.

At the end of the message, the signature for an unchanged body shows whether the body changed, because assaytrum stops it when the body no longer has the hash of the highest Message-Instance:

```mermaid
flowchart TD
    start(["End of the message"]) --> body(["Did assaytrum stop<br/>the signature for an<br/>unchanged body?"])
    body -->|"Yes"| null["Use the one with<br/>the null body recipe"]
    body -->|"No"| rest(["Do the header fields<br/>and the envelope still fit<br/>the highest signature?"])
    rest -->|"Yes"| none["Add nothing<br/>(SIG-014)"]
    rest -->|"No"| plain["Use the one for an<br/>unchanged body"]
    null --> entry(["Is there a store entry<br/>for the message?<br/>(ORG-009)"])
    plain --> entry
    entry -->|"Yes"| add["Add the signature"]
    entry -->|"No"| without["The message goes on<br/>without it (SIG-008)"]
```

When the highest signature has `nd=`, the signer milter adds the next one also to an unchanged message (SIG-024). It prepares the DKIM signature that goes with the next signature (SIG-021) in the same way.

Mail to a cloud mailbox normally has no change (1.2). The signer milter then doesn't read the store, so this mail also passes when the store can't be reached.

The operator can't add a signature to mail that a cloud ESP forwards and signs (2.4). Its MAIL FROM doesn't match a recipient in the highest signature, and assaytrum stops each signing with `CustodyBroken`, whether the message changed or not. The signer milter then looks for changes with a signing whose MAIL FROM and signing domain fit the highest signature. It never adds that signature to the message.

## Kept messages

A role keeps a whole message only in these cases:

| Role | Which messages | Why |
|---|---|---|
| Verifier milter | Those with DKIM2 fields | They can need a store entry |
| Signer milter | Those that may need the next signature, when the mail type uses full recipes. By default, this is mailing list mail | A recipe has to restore the old body, so changed messages are compared line by line with the original |

The MTA sends each part of the body once, so the milter has to keep it as it arrives. A message up to `message_memory` stays in memory, and a larger one goes into a temporary file (STO-009, [ADR 0029](../adr/0029-a-kept-message-is-in-memory-up-to-a-limit-and-the-signer-milter-counts-the-lines-of-the-original.md)). Most messages then never touch the disk, and a few large ones don't fill the memory.

To compare two messages, assaytrum needs both in memory and makes an index of their lines. The signer milter knows the size and the number of lines of the changed message at its end. It then counts the lines of the original:

| Store | How the signer milter reads the original |
|---|---|
| Directory | It reads the file once to count the lines, and again to load it |
| S3 | It keeps the original like the message itself, in memory or in a temporary file, and counts the lines as they arrive. One request is enough, and no connection stays open while the message waits |

The signer milter waits until `compare_memory` has room for the two messages and their index (LIM-003), and only then loads them. Because no waiting message holds a part of this memory, two messages can't block each other.

With a directory store, the temporary file of the verifier milter is already in the store under a temporary name, so the store entry needs no second copy. All other temporary files are in `temp_directory`, which is on the disk by default.

A store entry begins with a block of 512 bytes that describes the message, and the message follows ([ADR 0030](../adr/0030-a-store-entry-begins-with-a-text-block-of-512-bytes-and-the-message-follows.md)). The verifier milter knows only at the end whether the message may get the next signature. In a temporary file, it leaves the first 512 bytes free and writes the block there at the end. The signer milter gets the block and the header fields of the original first, and can stop reading after them when it needs no body (ORG-011).

A message over `store_entry_size` leaves only its header fields in the store entry (LIM-001, [ADR 0031](../adr/0031-the-store-entry-of-a-large-message-holds-its-header-fields.md)). The verifier milter then drops the body as soon as the message is too large.

## The resolver

The milter has a resolver of its own ([ADR 0001](../adr/0001-the-milter-answers-dns-questions-with-a-resolver-of-its-own.md)). It asks the recursive servers of the operator, and doesn't look for the authoritative servers of a domain. It asks for A, AAAA, MX, PTR and TXT records, and leaves DNSSEC to the recursive server. RSV-004 to RSV-009 say how it keeps out forged answers, and tests cover these rules (QLT-007).

```mermaid
flowchart TD
    q(["Question of a check"]) --> cache(["In the cache?"])
    cache -->|"Yes"| done["Answer"]
    cache -->|"No"| running(["Does a lookup for it<br/>run already?"])
    running -->|"Yes"| wait["Wait for that lookup"]
    running -->|"No"| udp["Ask over UDP, from<br/>a new socket with<br/>a random port"]
    wait --> done
    udp --> match(["Does an answer<br/>match the question?"])
    match -->|"Yes"| cut(["Was it cut?"])
    match -->|"No, less than<br/>three wrong ones"| udpwait["Go on waiting"]
    udpwait --> match
    match -->|"Three wrong ones"| tcp["Ask over TCP"]
    match -->|"Error code, or<br/>none in time"| next["Next try, or a<br/>temporary failure"]
    cut -->|"Yes"| tcp
    cut -->|"No"| keep["Keep it for its TTL"]
    tcp -->|"Answer"| keep
    tcp -->|"Error code, or<br/>no answer"| next
    keep --> done
```

An error code is each response code other than NOERROR and NXDOMAIN (RSV-003).

A lookup belongs to no message. When a message ends early, its lookups go on for the other messages that wait for them, and their answers go into the cache.

DKIM2 makes TCP more common than before. The key record of an `mldsa44` key has 1,752 characters of base64, so its answer never fits into the 1,232 bytes that the milter takes over UDP.

None of these rules help against somebody who can change the traffic between the milter and the recursive server. For this reason, the how-to guide recommends a recursive server on the same host (RSV-010).

## The HTTP client

Three parts of the program send HTTP requests, and they share one client:

| Request | When |
|---|---|
| Write and read a store entry in S3 | With an S3 store (STO-003) |
| Download the Public Suffix List | When DMARC follows RFC 7489, at most once a day (VFY-006) |
| Send the metrics | When the operator turns them on (LOG-003) |

The client is `hyper`, with `rustls` for HTTPS and `aws-lc-rs` for its cryptography, so the program needs no OpenSSL (PKG-002). It trusts the certificates that the operating system trusts. It uses plain HTTP only for S3 where the operator allows it (STO-004), and for a metrics collector whose address begins with `http://`.

The milter signs the S3 requests with its own code ([ADR 0003](../adr/0003-the-milter-sends-s3-requests-with-hyper-and-rustls-and-signs-them-itself.md)). It writes a store entry with one request and reads it with one request, and uses no other function of S3.

## Threads and memory

The program runs on Tokio with one worker thread for each processor core. Each connection is one task, and so is each DNS lookup.

| Work | Where |
|---|---|
| Hashing a part of the body, and verifying signatures | In the task of the connection. The MTA sends at most 65,535 bytes at once, so each step is short |
| Comparing two messages, signing, and reading and writing files | On Tokio's threads for blocking work, so that they don't hold up other connections |

assaytrum needs up to 576 KiB of free stack for an `mldsa44` key ([Stack of the calling thread](https://github.com/photom/assaytrum/blob/main/docs/reference/design/concurrency.md#stack-of-the-calling-thread)). The program leaves the stack of its threads at the 2 MiB that Rust gives them.

These limits bound the memory:

| What | Limit |
|---|---|
| The header fields of one message | `header_section_size` of assaytrum |
| One kept message | `message_memory` |
| The messages that are being compared, and the index of their lines | `compare_memory`, for the whole process |
| The answers of DNS | `dns_cache_count` |
| The number of messages at the same time | `max_connections` |

With the default values, 10,000 connections that all keep a message at the same time need about 2.4 GiB for `message_memory`.

## Errors

A role returns a decision or an error, and `milter` turns each error into a 4xx reply (FAI-001). It doesn't hand the error to miltertrum, because miltertrum would close the connection, and the settings of the MTA would then decide about the message.

| Error | Verifier milter | Signer milter |
|---|---|---|
| DNS gives no answer | Temporary error of the check (ACT-004, ACT-007, ACT-014) | Asks no DNS question |
| A limit of assaytrum is reached | The action for SPF `fail`, DMARC `threat` or DKIM2 PERMERROR (ACT-001, ACT-010, ACT-015) | The message goes on without the signature (SIG-008) |
| The store can't be reached | 451, or no store entry (STO-007) | 451, only for a message that needs the next signature (ORG-011, STO-008) |
| The disk for temporary files is full | 451, or no store entry (STO-007) | 451 (FAI-001) |
| A signature can't be made | Makes no signature | The message goes on without it, or is refused (SIG-008, SIG-026) |
| `message_time` ends | 451 (LIM-004) | 451 (LIM-004) |

While the milter waits at the end of a message, it tells the MTA that it still works (`SMFIR_PROGRESS`). Otherwise a shorter timeout of Sendmail (`R`) would end the wait.

## Reload and shutdown

On `SIGHUP`, miltertrum calls the loader of the program. The loader reads the file and the keys and checks them. miltertrum then publishes the new settings, or keeps the old ones after an error. An SMTP session takes the settings at its start and keeps them until its end, so a message never sees two versions. When a reload removes a listener, a new session on a connection that is still open gets a 451 reply.

The cache of the resolver survives a reload, unless the DNS servers change.

On `SIGTERM`, miltertrum takes no new connection and serves the open ones for 5 seconds more. After that, it finishes only the commands that are still running (FAI-004, [ADR 0028](../adr/0028-after-sigterm-the-milter-serves-its-connections-for-5-seconds-and-then-finishes-only-running-commands.md)). Lookups and kept messages end with the process.

## Outside crates

Each crate that the program uses is code that somebody else can change, so the program uses few of them:

| Crates | For |
|---|---|
| `miltertrum`, `assaytrum` | The milter protocol, and checks and signatures |
| `tokio` | The runtime, on which miltertrum runs too |
| `toml`, `serde` | The configuration file |
| `hyper`, `rustls`, `aws-lc-rs` and their helpers | HTTPS |
| `getrandom` | Random numbers of the operating system, for Assaytrum IDs, DNS questions and RSA and ML-DSA signatures |
| `tracing`, `tracing-subscriber` | The log |
| `opentelemetry` with its `sdk` and `otlp` crates | The metrics ([ADR 0007](../adr/0007-the-metrics-go-out-through-the-crates-of-opentelemetry.md)) |

The program has its own code for DNS ([ADR 0001](../adr/0001-the-milter-answers-dns-questions-with-a-resolver-of-its-own.md)), for the requests to S3 ([ADR 0003](../adr/0003-the-milter-sends-s3-requests-with-hyper-and-rustls-and-signs-them-itself.md)) and for the Public Suffix List.
