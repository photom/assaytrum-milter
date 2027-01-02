# Architecture

How assaytrum-milter is put together. The rules are in the [requirements](../reference/requirements.md), and IDs such as RSV-004 point there. The [architecture decision records](../adr/README.md) hold the options that were weighed for each decision. The [glossary](../reference/glossary.md) explains the milter's own words.

## Contents

- [Overview](#overview)
- [One server for all listeners](#one-server-for-all-listeners)
- [Modules](#modules)
- [Folders](#folders)
- [A message in the verifier milter](#a-message-in-the-verifier-milter)
- [A message in the signer milter](#a-message-in-the-signer-milter)
- [Signing keys](#signing-keys)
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
        keyapi["Key API"] -->|"selected keys"| signer
        keyapi --> resolver
    end
    rotation["Rotation system"] -->|"HTTPS"| web["Apache or NGINX"]
    web -->|"HTTP"| keyapi
    resolver <-->|"UDP, TCP"| dns["Recursive DNS<br/>server"]
    stores <-->|"files or HTTPS"| store[("Store")]
```

Each library has one job, and the program connects them:

| Part | Job |
|---|---|
| miltertrum | Speaks the milter protocol, and calls the program for each step of a message |
| assaytrum | Checks and signs messages. It opens no file and no connection, and leaves each decision to its caller |
| assaytrum-milter | Decides what happens to a message, answers DNS questions, writes and reads the store entries, and takes new signing keys |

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
        keyapi["key_api"]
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
| `key_api` | The key API and the key directory | ROT-002 to ROT-009, LIM-025, LIM-026 |
| `telemetry` | The log and the metrics ([Telemetry](../reference/telemetry.md)) | LOG-001 to LOG-004 |
| `verifier` | Runs the checks on a message, and decides on its store entry and its header fields | VFY-001 to VFY-010, ACT-016, OUT-001 to OUT-008, SIG-030 |
| `signer` | Decides which signatures a message gets, and makes them | SIG-001 to SIG-030, ROT-010 |
| `settings` | The checked settings, as types that hold only valid values | LIM-001 to LIM-024 |
| `action` | Picks the action from the results, without any input or output | ACT-001 to ACT-015, ACT-017, ACT-018, OUT-005, OUT-006 |
| `entry` | The Assaytrum ID and the [format of a store entry](../reference/store-entry.md) | ORG-002 to ORG-007 |
| `kept` | A kept message, in memory or in a temporary file | STO-009 |

`verifier` and `signer` know neither miltertrum nor the network. They reach DNS through assaytrum's `Resolver` trait and store entries through a trait of their own, which `dns` and `store` implement. Tests can then run a whole message through a role with prepared DNS answers and a store in memory. An exchange of the resolver or the store changes one module.

CI checks that each module keeps to its layer, and that no two modules depend on each other. In the two layers below the top, it allows no outside crate except `assaytrum` and `tokio`, and nothing of `tokio` or the standard library that reaches the network.

## Folders

| Path | What is there |
|---|---|
| `src/main.rs` | The small `main`. It reads the command line and calls the library part |
| `src/lib.rs` | The start of the library part, which names the modules |
| `src/<module>.rs` | One file for each module of the table above. A module with several parts has a file for each one in `src/<module>/`, such as the directory store and the S3 store in `src/store/` |
| `tests/` | The integration tests, which use the library part like a program of its own. The DNS server and the other servers that the tests start are in `tests/support/` |
| `tests/environment/` | What builds and starts Postfix, Sendmail and an S3-compatible server in containers (QLT-002, QLT-004) |
| `fuzz/` | The fuzz targets, with one file for each parser of outside input in `fuzz/fuzz_targets/` (QLT-005). This is a package of its own, so that the program itself needs neither the nightly compiler nor the crates of cargo-fuzz |
| `data/` | The copy of the Public Suffix List that the program contains (VFY-006) |
| `packaging/` | The systemd unit, and what the `.deb` and the `.rpm` package need in addition to the program (PKG-003, PKG-006) |
| `docs/` | The documents, with the scenarios of the tests in `docs/testing/` |
| `.github/` | The workflows for CI and for releases, and the scripts that they run |

A unit test is in the same file as the code that it tests, in a module with the name `tests`. It can then reach the private parts of its module. The settings of Cargo, the compiler and the tools that check the code are at the top, as in assaytrum.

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

## Signing keys

The keys of a signing domain are in files, or they come through the key API (ROT-001, [ADR 0035](../adr/0035-each-signer-milter-has-a-rest-api-for-its-signing-keys-and-a-web-server-in-front-of-it-handles-tls.md)). The rest of this section is about the key API.

Each signer milter has its own key API and its own key directory. It knows nothing about other hosts, and needs no shared file system for its keys. The rotation system does each step on every host:

```mermaid
sequenceDiagram
    participant R as Rotation system
    participant A as Signer milter on host A
    participant B as Signer milter on host B
    participant D as DNS
    Note over A,B: key1 signs
    R->>A: Add key2
    R->>B: Add key2
    R->>D: Publish the public key of key2
    R->>A: Select key2
    A->>D: Look up the key record of key2
    A->>R: key2 is selected
    Note over A,B: A signs with key2, B still with key1
    R->>B: Select key2
    B->>D: Look up the key record of key2
    B->>R: key2 is selected
    R->>A: List the keys
    R->>B: List the keys
    Note over R: Both hosts have switched
    Note over R,D: After 14 days, key1 can get a new key
```

The two hosts switch at different times. This does no harm, because both public keys are in DNS. A host that is down during a step goes on signing with `key1` when it comes back. Its signatures still verify as long as the public key of `key1` stays in DNS. The rotation system therefore lists the keys of each host before it removes or changes that public key (ROT-004).

Before a selection takes effect, the signer milter makes a test signature with each key and verifies it with the key record in DNS (ROT-007, [ADR 0036](../adr/0036-the-key-api-selects-only-keys-that-are-in-dns-and-takes-a-new-key-under-an-old-selector-after-14-days.md)). This finds a key that isn't in DNS yet, and a host that has missed a new key under an old selector.

The program saves the selection in the key directory and then replaces the selected keys that it holds in memory. These keys aren't a part of the settings that miltertrum publishes. A new selection therefore reads no configuration file that the operator is still editing, and it can't undo a reload that runs at the same moment. An SMTP session takes the settings and the selected keys at its start (ROT-006).

The key API is a small HTTP server of `hyper`, which the program already uses as a client. It runs on the same threads as the milter, and its few connections have a limit of their own (LIM-026).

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
    cut -->|"No"| read(["Can the milter<br/>read it?"])
    tcp -->|"Answer"| read
    read -->|"Yes"| keep["Keep it for its TTL"]
    read -->|"No"| next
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

A role returns a decision or an error, and `milter` turns each error into a 451 reply (FAI-001). It doesn't hand the error to miltertrum, because miltertrum would close the connection, and the settings of the MTA would then decide about the message.

| Error | Verifier milter | Signer milter |
|---|---|---|
| DNS gives no answer | Temporary error of the check (ACT-004, ACT-007, ACT-014) | Asks no DNS question for a message |
| A limit of assaytrum is reached | The action for SPF `fail`, DMARC `fail` or `threat`, or DKIM2 PERMERROR (ACT-001, ACT-010, ACT-015) | The message goes on without the signature (SIG-008) |
| The store can't be reached | 451, or no store entry (STO-007) | 451, only for a message that needs the next signature (ORG-011, STO-008) |
| The disk for temporary files is full | 451, or no store entry (STO-007) | 451 (FAI-001) |
| The signing domain has no selected key | Makes no signature | 451 (ROT-010) |
| A signature can't be made | Makes no signature | The message goes on without it, or is refused (SIG-008, SIG-026) |
| `message_time` ends | 451 (LIM-004) | 451 (LIM-004) |

While the milter waits at the end of a message, it tells the MTA that it still works (`SMFIR_PROGRESS`). Otherwise a shorter timeout of Sendmail (`R`) would end the wait.

## Reload and shutdown

On `SIGHUP`, miltertrum calls the loader of the program. The loader reads the file and the keys and checks them. miltertrum then publishes the new settings, or keeps the old ones after an error. An SMTP session takes the settings at its start and keeps them until its end, so a message never sees two versions. When a reload removes a listener, a new session on a connection that is still open gets a 451 reply.

The cache of the resolver survives a reload, unless the DNS servers change.

On `SIGTERM`, miltertrum takes no new connection and serves the open ones for 5 seconds more. After that, it finishes only the commands that are still running (FAI-004, [ADR 0028](../adr/0028-after-sigterm-the-milter-serves-its-connections-for-5-seconds-and-then-finishes-only-running-commands.md)). Lookups and kept messages end with the process. The key API takes no new request after `SIGTERM`, and finishes the one that it works on.

## Outside crates

Each crate that the program uses is code that somebody else can change, so the program uses few of them:

| Crates | For |
|---|---|
| `miltertrum`, `assaytrum` | The milter protocol, and checks and signatures |
| `tokio` | The runtime, on which miltertrum runs too |
| `toml`, `serde`, `serde_json` | The configuration file, and the bodies of the key API |
| `hyper`, `rustls`, `aws-lc-rs` and their helpers | HTTPS, and the HTTP server of the key API |
| `getrandom` | Random numbers of the operating system, for Assaytrum IDs, DNS questions and RSA and ML-DSA signatures |
| `tracing`, `tracing-subscriber` | The log |
| `opentelemetry` with its `sdk` and `otlp` crates | The metrics ([ADR 0007](../adr/0007-the-metrics-go-out-through-the-crates-of-opentelemetry.md)) |

The program has its own code for DNS ([ADR 0001](../adr/0001-the-milter-answers-dns-questions-with-a-resolver-of-its-own.md)), for the requests to S3 ([ADR 0003](../adr/0003-the-milter-sends-s3-requests-with-hyper-and-rustls-and-signs-them-itself.md)) and for the Public Suffix List.
