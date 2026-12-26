# Requirements

The requirements for assaytrum-milter, with an ID for each one. [Constraints](constraints.md) lists the rules that come from assaytrum, the milter protocol and the mail servers. Those rules hold too, and this document doesn't repeat them. The [glossary](glossary.md) explains the milter's own words, such as verifier milter, signer milter and record.

assaytrum-milter is a program that Postfix and Sendmail call for each message. It checks mail that enters the operator's systems with SPF, DKIM, DKIM2 and DMARC, and it signs mail that leaves them with DKIM and DKIM2. When a system between the two changes a message, the milter still has the original and describes the change in the DKIM2 signature.

A section number without a document, and "draft-12", mean [draft-ietf-dkim-dkim2-spec-12](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-spec-12). "The practices draft" is [draft-ietf-dkim-dkim2-bcp-01](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-bcp-01).

## Contents

- [Context](#context)
- [Scope](#scope)
- [Supported environments](#supported-environments)
- [Functional requirements](#functional-requirements)
  - [Roles](#roles)
  - [Configuration](#configuration)
  - [Checking mail](#checking-mail)
  - [Acting on the results](#acting-on-the-results)
  - [Outgoing mail](#outgoing-mail)
  - [Original messages](#original-messages)
  - [Stores](#stores)
  - [Signing](#signing)
  - [DNS](#dns)
- [Non-functional requirements](#non-functional-requirements)
  - [Failures and time](#failures-and-time)
  - [Protection of data](#protection-of-data)
  - [Logs and metrics](#logs-and-metrics)
  - [Packages](#packages)
  - [Quality](#quality)
- [Limits](#limits)
- [Known limitations](#known-limitations)

## Context

```mermaid
flowchart LR
    from["Internet"] --> first["First MTA"]
    source["Outgoing sources:<br/>cloud ESPs, on-premises MTAs"] --> first
    first --> inside["Mailing lists, aliases,<br/>content filters"]
    inside --> last["Last MTA"]
    last --> to["Internet"]
    first <-->|"milter protocol"| verifier["Verifier milter"]
    last <-->|"milter protocol"| signer["Signer milter"]
    verifier -->|"results and<br/>original message"| store[("Directory or<br/>S3-compatible storage")]
    store --> signer
```

The verifier milter runs at the first MTA and sees a message as it arrived. It checks mail from the Internet, and also the outgoing mail of the systems that the operator relays for. A cloud email service provider (ESP) such as Gmail or Microsoft 365 has already signed this mail, while an on-premises MTA may leave all signing to the milter. The signer milter runs at the last MTA and sees the message as it leaves, with the MAIL FROM and RCPT TO that go into the DKIM2 signature. The store connects the two, since they often run on different hosts.

## Scope

In scope:

- SPF, DKIM, DKIM2 and DMARC checks, and an Authentication-Results field with the results
- DKIM and DKIM2 signatures on outgoing mail, for each domain whose key the operator has
- DKIM2 signatures on forwarded mail, changed or not
- Original messages in a directory or in S3-compatible storage

Out of scope:

- Changing a message for the operator, such as a footer, a subject tag or a new From field. The list software or the filter does that.
- Rewriting MAIL FROM for forwarded mail. The list or the MTA does that, and it also takes the mail that comes back.
- DMARC aggregate and failure reports
- Reading or rebuilding delivery status notifications (draft-12 §16.3 and §16.4). assaytrum reads no MIME structure.
- ARC, BIMI, Sender ID and ADSP
- Spam and virus filtering

## Supported environments

| ID | What | Supported |
|---|---|---|
| ENV-001 | Operating systems | Debian 12 and later, Rocky Linux 8 and later. CI runs the program on the oldest and the newest version of each: Debian 12 and 13, Rocky Linux 8 and 10 |
| ENV-002 | Processor | x86-64 |
| ENV-003 | MTAs | The newest stable release of Postfix and of Sendmail. Both have to offer version 6 of the milter protocol with `SMFIP_HDR_LEADSPC`. The MTA can run on another host and another operating system |
| ENV-004 | Connection to the MTA | TCP over IPv4 and IPv6. miltertrum has no Unix domain sockets and no TLS |
| ENV-005 | Stores | A directory on a local or shared file system, and storage with an S3-compatible API |
| ENV-006 | Specifications | RFC 7208, RFC 6376 with RFC 8301, RFC 8463 and RFC 8616, RFC 8601, RFC 9989 and RFC 7489. For DKIM2, draft-ietf-dkim-dkim2-spec-12, draft-ietf-dkim-dkim2-dns-04 and draft-gondwana-dkim2-authres-03 |
| ENV-007 | Domains and addresses | ASCII domains, internationalized domains, and the UTF-8 addresses of SMTPUTF8 (RFC 6531) |
| ENV-008 | Keys for signing | DKIM: `rsa-sha256` and `ed25519-sha256`. DKIM2: these two, `nistp384-sha384` and `mldsa44`. RSA keys have 1,024 to 4,096 bits, and the milter warns about a key under 2,048 bits (RFC 8301 §3.2) |

## Functional requirements

### Roles

| ID | Requirement |
|---|---|
| ROL-001 | The program has two roles: verifier milter and signer milter. The verifier milter checks mail that enters the operator's systems, and the signer milter signs mail that leaves them. Each listener has one role, and one process can run both. |
| ROL-002 | The verifier milter runs at the first MTA, the one that takes mail in from the Internet and from the outgoing sources (OUT-001). It is the first milter of that MTA. A milter in front of it could change the message before the check. |
| ROL-003 | The signer milter runs at the last MTA before the message leaves (practices draft §3.4). Nothing changes the message or its envelope after it: no alias, no address rewriting, no header change, no conversion of 8-bit text. Postfix gives a milter the recipients as the client sent them, before it expands aliases, so aliases have to be expanded before this MTA. |
| ROL-004 | One host can run both roles when mail passes through the MTA twice, for example with a second Postfix instance. A how-to guide shows the setup for Postfix and for Sendmail. |

### Configuration

| ID | Requirement |
|---|---|
| CFG-001 | The settings are in one TOML file. An unknown key, a missing setting that has no default, or a value outside its range stops the start with an error that names the key. |
| CFG-002 | A command checks the file, the keys and the access to the store, and doesn't start the milter. |
| CFG-003 | On `SIGHUP`, the milter reads the file and the keys again and closes no connection. When the new settings have an error, it keeps the old ones and logs the error. |
| CFG-004 | Private keys and the S3 credentials are in files of their own, never in the TOML file or on the command line. The milter refuses such a file when users other than its owner and its group can read it. |

### Checking mail

| ID | Requirement |
|---|---|
| VFY-001 | The verifier milter runs SPF, DKIM, DKIM2 and DMARC on each message. The operator can turn off each of them, and DMARC needs SPF and DKIM. |
| VFY-002 | It checks mail from the Internet and from the outgoing sources (OUT-001). It doesn't check mail from other networks that the operator lists as internal. |
| VFY-003 | It adds one Authentication-Results field with all results at the top of the message. The operator sets the authserv-id. |
| VFY-004 | DMARC follows RFC 9989. The operator can choose RFC 7489 instead. |
| VFY-005 | DNS questions go out as soon as the envelope or the header fields allow it, while the body still arrives. |

### Acting on the results

| ID | Requirement |
|---|---|
| ACT-001 | The operator sets an action for each of these outcomes: SPF `fail`, DKIM2 FAIL, DKIM2 PERMERROR, and DMARC `fail` under the effective policy `quarantine` and under the effective policy `reject` (ACT-008). |
| ACT-002 | The actions are to accept the message, to quarantine it in the MTA, and to reject it with 550 and an enhanced status code 5.7.x (draft-12 §13.3, RFC 7372). |
| ACT-003 | The default action is to accept the message and to add the results. RFC 9989 §5.4 says that receivers SHOULD NOT reject a message solely because of `p=reject`. |
| ACT-004 | On DKIM2 TEMPERROR, the verifier milter defers the message with 451 4.7.5 (draft-12 §13.2 and §13.3), because it can still pass and get a record when the sending server tries again. The operator can choose to accept the message instead: when the DNS of a signing domain stays broken, the sending server gives up and returns the message, even if the operator accepts a DKIM2 FAIL. The original of a message accepted this way isn't stored, and Authentication-Results says `temperror`. |
| ACT-005 | LOCALPASS never counts as a pass. The verifier milter refuses the message unless the operator trusts the signing domain of every null body recipe that the result names. |
| ACT-006 | The log names the outcome, the published policy, the test mode and the action, also when the action is to accept the message. |
| ACT-007 | On DMARC `temperror`, the verifier milter defers the message with 451 4.4.3 when it would quarantine or reject a `fail` under the same effective policy (ACT-008). When the policy isn't known, because the policy tag is undetermined or the record couldn't be read, it defers the message if the operator has set an action other than to accept for either policy. Otherwise it accepts the message and records `temperror` in Authentication-Results. It never reports `temperror` as a pass. RFC 9989 §4.10.1 allows both. |
| ACT-008 | The effective policy decides the action for DMARC `fail` and `temperror`. It is the published value of the policy tag that applied (`p`, `sp` or `np`). In test mode it is one level below: `quarantine` for `reject`, and `none` for `quarantine`. The test mode is `t=y` (RFC 9989 §4.7) or, in RFC 7489 mode, `pct=0` (RFC 7489 §6.6.4). Under `none`, DMARC is no reason to quarantine, reject or defer a message, also when `none` comes from an invalid policy tag (RFC 9989 §4.10.1). |
| ACT-009 | When the outcomes of one message ask for different actions, the first of these decides: reject, defer, quarantine, accept. A retry can't help a message that is rejected anyway, but it can give a clear result to one that would be quarantined. |
| ACT-010 | On DMARC `threat`, the verifier milter takes the action for the effective policy `reject`, unless the operator sets one for `threat`. The From fields of such a message give no single domain that DMARC can check, so a sender could use them to get around `p=reject`. RFC 9989 §11.5 allows refusing the message. |

### Outgoing mail

An outgoing source is a system that may send mail in the name of some domains. The signer milter sees only the MTA in front of it, and can't tell the mail of a source from forwarded mail with a forged From field. The verifier milter can, so it writes its finding into the record.

| ID | Requirement |
|---|---|
| OUT-001 | The operator lists the outgoing sources, such as cloud ESPs, on-premises MTAs, mailing list software and mail users. For each one, the operator sets how the milter recognizes it, by its networks or its SMTP AUTH login, and the domains that it may send for. |
| OUT-002 | A message is authorized for a domain when it comes from an outgoing source that may send for this domain, and when its From domain or its MAIL FROM domain is that domain or a subdomain of it. |
| OUT-003 | The operator marks a source that signs its own mail, such as a cloud ESP. Its messages are authorized only with a DKIM or DKIM2 signature that passes, from a signing domain that the operator names for the source. The IP address alone proves nothing there, because the customers of a cloud ESP share its addresses. When a temporary error keeps such a signature from being checked, the verifier milter defers the message with 451 4.7.5. |
| OUT-004 | The verifier milter checks mail from an outgoing source as it checks other mail (VFY-001, VFY-003). For an authorized message, it writes a record with the results and the domains (ORG-001). |
| OUT-005 | The actions for SPF and DMARC (ACT-001, ACT-007, ACT-010) don't apply to an authorized message. Mail that an on-premises MTA hasn't signed often fails both before the signer milter signs it. |
| OUT-006 | A message from an outgoing source that isn't authorized counts as mail from the Internet: the actions for SPF and DMARC apply, and the log says why it isn't authorized. With a cloud ESP this is normal, because its other customers write to the operator's users from the same addresses. The operator can choose, for each source, to refuse such a message with a 550 reply. This suits a first MTA that takes only outgoing mail. |
| OUT-007 | The MTA decides who may relay mail, not the milter. An MTA that relays for all addresses of a cloud ESP is an open relay for every customer of this ESP, unless the milter refuses their messages (OUT-006). The how-to guide explains how to prevent this. |

### Original messages

A forwarded message gives the signer milter two problems. The signer milter MUST NOT sign the message unless it was fully verified when it arrived (draft-12 §12). When something changed the message, the signer milter also has to describe how to get the earlier version back (§12.1). The record of the verifier milter solves both.

```mermaid
sequenceDiagram
    participant M as First MTA
    participant V as Verifier milter
    participant S as Store
    participant L as List or filter
    participant X as Last MTA
    participant N as Signer milter
    M->>V: Message
    V->>V: Check with DKIM2, result PASS
    V->>V: Remove X-Assaytrum-ID fields that came with it
    V->>S: Write the record
    V->>M: Add X-Assaytrum-ID, accept
    M->>L: Message
    L->>X: Changed message
    X->>N: Changed message
    N->>S: Read the record of the topmost X-Assaytrum-ID
    N->>N: Compare the two messages
    N->>X: Add Message-Instance and DKIM2-Signature, delete X-Assaytrum-ID
```

| ID | Requirement |
|---|---|
| ORG-001 | The verifier milter writes a record for each message whose DKIM2 result is PASS and for each authorized message (OUT-002), before it accepts the message. It writes none for other messages. One that didn't pass can't be signed again (§12), and one without DKIM2 fields needs no recipe. |
| ORG-002 | A record holds the record ID, the time, the results, the domains for which the message is authorized, and the version of the record format. When the DKIM2 result is PASS, it also holds the message, byte for byte as the verifier milter received it, but without X-Assaytrum-ID fields. A record is one file or one S3 object, so no reader finds half of it. |
| ORG-003 | The record ID is `<MTA-ID>.<queue ID>.<random part>`. The random part has 128 bits from the operating system. The first two parts help an operator to find the message in the log of the MTA. They can name two messages, because Postfix uses its short queue IDs again by default (`enable_long_queue_ids = no`). The random part makes the record ID unique, and nobody can guess the record ID of another message. |
| ORG-004 | The MTA-ID is the host name that the MTA sends in the macro `j`, unless the operator sets one. Several MTAs can share one milter process, and each then has its own MTA-ID. |
| ORG-005 | The verifier milter puts the record ID in an X-Assaytrum-ID field at the top of the message that it hands on. DKIM2 leaves `X-*` fields out of its hashes (§4), so the field needs no recipe. For this reason the name starts with `X-`, although RFC 6648 §3 advises against that in new names. |
| ORG-006 | The verifier milter removes every X-Assaytrum-ID field that a message has when it arrives, before it stores the message and adds its own field. The signer milter reads the topmost one and deletes them all, so that no record ID leaves the operator's systems. |
| ORG-007 | The signer milter checks the form of the record ID before it makes a file name or an S3 key from it. A record ID with another character, such as `/`, counts as none. |
| ORG-008 | When the message still has the hashes of its highest Message-Instance, the signer milter adds only a DKIM2-Signature, or nothing (SIG-014). Otherwise it compares the message with the original, as assaytrum's guide [Forward a changed message with DKIM2](https://github.com/photom/assaytrum/blob/main/docs/how-to/forward-a-changed-message.md#compare-two-versions-of-the-message) describes. |
| ORG-009 | When the original doesn't have the hashes of the highest Message-Instance, assaytrum stops the signing. The signer milter then goes on as for a message without a record (SIG-008). |
| ORG-010 | The milter keeps a record after its first use, because a list can send one message in many copies. |

### Stores

| ID | Requirement |
|---|---|
| STO-001 | The operator chooses a directory or S3-compatible storage. The verifier milter and the signer milter use the same one. |
| STO-002 | In a directory, the verifier milter writes a record under a temporary name, syncs it to the disk and renames it. The directory can be on a file system that several hosts share. |
| STO-003 | For S3, the operator sets the endpoint, the region, the bucket, a key prefix, and whether the bucket goes in the path or in the host name. Requests are signed with AWS Signature Version 4. |
| STO-004 | The milter checks the certificate of the S3 endpoint. It accepts an `http://` endpoint only when the operator allows it. |
| STO-005 | The verifier milter only writes to S3, and the signer milter only reads, so the operator can give each of them credentials for that alone. |
| STO-006 | Records expire (`record_lifetime`). The verifier milter deletes expired records from a directory. In S3, the operator sets a lifecycle rule, and a how-to guide shows one. |
| STO-007 | When the verifier milter can't write a record, it defers the message with 451 4.3.0. The operator can choose to accept the message without a record. |
| STO-008 | When the signer milter can't reach the store, it defers the message with 451 4.3.0. |

### Signing

| ID | Requirement |
|---|---|
| SIG-001 | For each signing domain, the operator sets the keys and whether they sign with DKIM, DKIM2 or both. |
| SIG-002 | The signer milter adds a DKIM signature or a first DKIM2 signature only in the name of a domain for which the message is authorized (OUT-002). It reads this from the record. For a message without a record ID, it recognizes the client at the last MTA as an outgoing source itself. Otherwise a stranger could get the signature of a domain by naming it in the From field of a message that is forwarded. |
| SIG-003 | For DKIM2, the signing domain is the MAIL FROM domain or a parent of it (§10.8). For a first signature or after a new From field, it also has to fit the From domain (§12.4). |
| SIG-004 | For DKIM, the signing domain is the From domain or a parent of it. When the signer milter can't sign for them, because it has no key or the message isn't authorized for them, it uses the MAIL FROM domain or a parent of it. |
| SIG-005 | A domain can have several keys at once, with different algorithms and selectors. With DKIM2, all keys of a domain sign in one field (practices draft §3.2). |
| SIG-006 | The signature of a message that already has a DKIM2 signature gets the flag `exploded` when the transaction has more than one recipient, or when the operator lists the MAIL FROM domain as the domain of a mailing list (§12.5). A first signature never gets it. The signer milter can't see the other transactions of a list. |
| SIG-007 | `rt=` holds every RCPT TO of the transaction, and each recipient can read it. A blind copy MUST NOT appear there (§10.6). When a transaction has several recipients and one of them isn't in To or Cc, the signer milter adds no DKIM2 signature and logs why. |
| SIG-008 | When the signer milter can't sign a message with DKIM2, it adds only the DKIM signature that SIG-002 or SIG-016 allows, sends the message on and logs why. This covers a forwarded message without a record ID or a stored original, and a DKIM2 signing that stops with an error. A receiver that checks DKIM2 gets FAIL for such a forwarded message and may refuse it. The operator can choose to refuse these messages with a 550 reply, so that the sender hears of it. |
| SIG-009 | The recipes put removed lines back into the message, and each recipient can read them. For systems that remove viruses or private text, the operator can set a null body recipe for a signing domain. |
| SIG-010 | Mail with an empty MAIL FROM, such as the notifications that the MTA writes itself, gets the signature of its From domain. |
| SIG-011 | For DKIM, the operator can set the header fields to sign, the lifetime of the signature and the canonicalization. The defaults are `relaxed/relaxed`, no expiration, and a list that names From once more than the message has it. |
| SIG-012 | assaytrum verifies each signature with the public key before the signer milter adds it, so a wrong key file doesn't damage mail. The operator can turn this off. |
| SIG-013 | A mailing list needs one recipient per transaction at the signer milter. The recipients of a list normally aren't in To or Cc, so a list that sends to several of them in one transaction would never get a DKIM2 signature (SIG-007). The how-to guide states this as a requirement for lists and shows the setting of the MTA in front of the signer milter. |
| SIG-014 | When a message already has a DKIM2 signature, and its hashes, MAIL FROM and RCPT TO still fit the highest one, the signer milter adds no DKIM2 signature (§12.2). This is the usual case for mail that a cloud ESP has signed with DKIM2. A new signature would break the chain of custody, because the MAIL FROM domain would have to match a recipient of the signature before it (§7.1). |
| SIG-015 | An authorized message that has no DKIM2 signature gets the first one from the signer milter, also when it already has a DKIM signature. |
| SIG-016 | A forwarded message whose record says DKIM2 PASS needs no outgoing source. The signer milter adds the next DKIM2 signature (SIG-003) and a DKIM signature in the name of the MAIL FROM domain. PASS includes the check that the From field is authentic (§11), so a forged From field gets no signature this way. |
| SIG-017 | A client at the last MTA can also pass on mail from outside, as list software or an MTA with aliases does. Without a record ID, the signer milter can't tell this mail from the client's own mail. So the operator lists such a client only for domains whose forged mail the first MTA refuses, for example because of `p=reject` (ACT-001), or when the client writes a new From field into each message. |

### DNS

| ID | Requirement |
|---|---|
| RSV-001 | The milter asks the recursive servers of `/etc/resolv.conf` or the ones that the operator sets. It asks over UDP, and again over TCP when an answer was cut. |
| RSV-002 | It keeps answers for as long as their TTL allows, up to `dns_cache_count` entries. |
| RSV-003 | A timeout or SERVFAIL is a temporary failure, and never an empty answer. |

## Non-functional requirements

### Failures and time

| ID | Requirement |
|---|---|
| FAI-001 | An error inside the milter defers the message with a 4xx reply. No error lets a message through as if it had passed a check. |
| FAI-002 | The end-of-message stage ends within `message_time`, before the MTA gives up. Postfix waits 300 seconds (`milter_content_timeout`), and Sendmail 5 minutes. |
| FAI-003 | When the MTA ends a message early, the milter frees its memory and deletes temporary files. |
| FAI-004 | On `SIGTERM`, the milter takes no new connection and finishes the messages that it has, up to a time limit. |
| FAI-005 | A how-to guide sets the action of the MTA for a milter that is down. Postfix 3.11 and later ends the SMTP session by default (`milter_default_action`). |

### Protection of data

| ID | Requirement |
|---|---|
| PRT-001 | The milter runs as a user of its own without privileges. |
| PRT-002 | Only that user can read the records in a directory, because they hold whole messages. |
| PRT-003 | Whoever can write to the store can make the signer milter sign a message that nobody checked. The documents say so and show how to give write access to the verifier milter alone. |
| PRT-004 | The log holds domains, queue IDs and results. It holds no addresses, no client IP address, no message text, and no random part of a record ID. An operator can turn on traces, which hold header fields. |
| PRT-005 | The connection to the MTA has no encryption or login. The default listener address is `127.0.0.1`, and the documents say to use a firewall for other addresses. |

### Logs and metrics

| ID | Requirement |
|---|---|
| LOG-001 | For each message, the milter writes one log entry with the role, the MTA-ID, the queue ID, the outgoing source if there is one, each result with its reason, the action and the time it took. |
| LOG-002 | The log goes to the standard output, as text or as JSON. |
| LOG-003 | The milter offers the metrics of miltertrum over OpenTelemetry. It adds counts of results, actions and signatures, and the time and failures of DNS and the store. |

### Packages

| ID | Requirement |
|---|---|
| PKG-001 | Each release has one program. It is built for the C library of Rocky Linux 8 (glibc 2.28), the oldest of the supported systems, and runs on all of them. |
| PKG-002 | The program uses no OpenSSL of the system, since the supported systems have different versions of it. |
| PKG-003 | A release has a `.deb` and an `.rpm` package with a systemd unit. The unit works with systemd 239 (Rocky Linux 8). |
| PKG-004 | The milter depends on one exact version of assaytrum from crates.io, because the DKIM2 part of assaytrum's API can change in any release. |
| PKG-005 | Until its first release, the milter depends on a fixed commit of miltertrum. Each release of the milter depends on miltertrum 0.1.0 or later from crates.io. |

### Quality

| ID | Requirement |
|---|---|
| QLT-001 | Scenarios come before tests, and each scenario names a requirement or a section of a specification. |
| QLT-002 | CI sends mail through the newest Postfix and Sendmail, built from source, with both roles, and checks the result with assaytrum. |
| QLT-003 | CI starts the program on the four versions that ENV-001 names for CI. |
| QLT-004 | Tests of the S3 store run against an S3-compatible server in a container. Test names are under `.test`, and no test needs the internet. |
| QLT-005 | Parsers of outside input, such as the record ID, record files and S3 answers, have fuzz targets. |
| QLT-006 | The code follows the style and the size limits of assaytrum. |

## Limits

These are settings with a default and a range. A value outside the range is an error (CFG-001).

| ID | Setting | Default | Range | When it is reached |
|---|---|---|---|---|
| LIM-001 | `record_size`, bytes of one stored message | 50 MiB | 1 MiB to 1 GiB | The verifier milter checks the message as usual and writes a record without the original. By default, Postfix accepts messages up to 10,240,000 bytes, and Sendmail has no limit |
| LIM-002 | `record_lifetime` | 14 days | 1 hour to 14 days | The record is deleted. A DKIM2 signature fails 14 days after its time (§14.3), so an older record has no use |
| LIM-003 | `compare_memory`, bytes of all messages held to compare | 512 MiB | 64 MiB to 64 GiB | The next message waits, and gets a 451 reply when `message_time` ends |
| LIM-004 | `message_time`, for the end-of-message stage | 120 s | 30 s to 240 s | 451 reply |
| LIM-005 | `dns_query_time`, for one try | 5 s | 1 s to 30 s | The next server or the next try |
| LIM-006 | `dns_time`, for all questions of one message | 30 s | 20 s to 120 s | Temporary failure. RFC 7208 §4.6.4 asks for at least 20 s |
| LIM-007 | `dns_cache_count` | 10,000 | 0 to 1,000,000 | The oldest entry goes |
| LIM-008 | `store_time`, for one try | 10 s | 1 s to 60 s | The next try |
| LIM-009 | `store_retry_count` | 2 | 0 to 5 | As for a store that can't be reached (STO-007, STO-008) |
| LIM-010 | `recipient_count`, in one transaction | 1,000 | 1 to 100,000 | 452 4.5.3 for each further RCPT TO |
| LIM-011 | `added_field_size`, bytes of one added field | 60,000 | 4,096 to 1,048,576 | The signer milter leaves the field out and goes on as in SIG-008. The [constraints](constraints.md#added-header-fields-and-the-next-hop) say why |
| LIM-012 | Signing domains | The operator sets them | 1 to 100,000 | An error at the start |
| LIM-013 | Keys of one signing domain | The operator sets them | 1 to 16 | An error at the start |
| LIM-014 | `max_connections` | 10,000 | 1 to 1,000,000 | miltertrum closes the new connection |
| LIM-015 | Outgoing sources | The operator sets them | 0 to 100,000 | An error at the start |

These sizes are fixed:

| ID | What | Range |
|---|---|---|
| LIM-020 | MTA-ID | 1 to 63 letters, digits and hyphens. In a host name from the macro `j`, each dot becomes a hyphen, and only the first 63 characters count |
| LIM-021 | Queue ID | 1 to 64 letters and digits, with their case kept |
| LIM-022 | Random part | 26 characters of base32 |

A whole record ID has at most 155 characters. It fits in a file name (255 bytes on the usual Linux file systems) and in an S3 key (1,024 bytes).

The operator can also set each of [assaytrum's limits](https://github.com/photom/assaytrum/blob/main/docs/reference/design/limits.md#limits-of-a-check-or-a-signing), with the defaults and ranges of that table.

## Known limitations

| Limitation | Effect |
|---|---|
| List software can drop the X-Assaytrum-ID field, or write a new message, such as a digest | The signer milter finds no record (SIG-008), or signs the message as a new one |
| A filter changes a message that a cloud ESP has signed with DKIM2, for example by adding a footer | DKIM2 signing stops (SIG-008), because the chain of custody would break (§7.1). Only the tag `nd=` in the signature of the cloud ESP could avoid this, and it needs an arrangement with the ESP (§12.3) |
| A forwarded message has no DKIM2 signature, and no outgoing source sent it | It goes on without a signature of the operator (SIG-002). The DKIM signature of its sender still passes if nothing changed the message |
| A forwarder keeps the MAIL FROM of the sender, as a plain alias does | The chain of custody breaks (§12.2), so DKIM2 signing stops (SIG-008) |
| A list keeps the From field and changes the body of another domain's message | DKIM2 signing stops, because §11.2 asks for a new From field (SIG-008) |
| A list sends to several recipients in one transaction | The message gets no DKIM2 signature (SIG-007), so SIG-013 asks for one recipient per transaction |
| The signer milter sees one SMTP transaction at a time | It can't know that a list sends the same message to others, and needs the setting of SIG-006 |
| Postfix cuts a header field of more than 60,000 bytes when it has a milter | A very large DKIM2 field breaks at the next hop. LIM-011 keeps such fields out |
| DKIM2 is a draft | Its fields and the settings of this milter can change in any release |
