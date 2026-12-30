# ADR 0029: A kept message is in memory up to a limit, and the signer milter counts the lines of the original

- Status: Accepted
- Date: 2026-12-30
- Supersedes: [ADR 0004](0004-a-kept-message-is-in-memory-up-to-a-limit-and-in-a-temporary-file-above-it.md)
- Affects: the module `kept`, ORG-002, STO-009, LIM-003 and LIM-023

## Context

The MTA sends the body of a message once, in parts. In two cases, the milter needs the whole message at its end:

| Role | Messages | Why |
|---|---|---|
| Verifier milter | Those with DKIM2 fields | A store entry holds the whole message, and the milter knows only at the end whether the message gets one |
| Signer milter | Those that may need the next signature, when the mail type uses full recipes | The recipe has to restore the old body, so the milter compares both versions |

All other messages pass through without a copy. For relayed mail with a null body recipe, [ADR 0005](0005-the-signer-milter-prepares-the-signatures-that-a-message-may-need-and-picks-one-at-the-end.md) makes the copy unnecessary.

A message can have 50 MiB by default (LIM-001), and many messages arrive at the same time.

To compare two messages, assaytrum also keeps an index of their lines. A test with assaytrum at commit `31791c1` compared two messages of 10.2 MB:

| Lines | Memory in addition to the messages | Time |
|---|---|---|
| 76 characters, as in base64 | 30 MB | 0.1 s |
| 5 characters | 352 MB | 1.7 s |

With messages of 7.4 to 52.4 MB, the comparison used up to 121 bytes for each line of both messages, and allocated up to 153. The signer milter therefore has to know the number of lines of both messages before it loads them.

## Options considered

Where a whole message stays until its end:

- (a) In both roles, in memory up to a limit and in a temporary file above it.
- (b) In both roles, only in memory. When the memory is full, the message gets a 451 reply.
- (c) In the verifier milter always in a file, and in the signer milter only in memory.

How the signer milter learns the number of lines of the original:

- (d) The verifier milter counts them and writes the number into the store entry.
- (e) The signer milter counts them itself.

## Decision

Options (a) and (e). The limit is `message_memory`, 256 KiB by default (LIM-023).

- With a directory store, the file of the verifier milter is already in the store under a temporary name. With S3, the verifier milter uploads the store entry at the end of the message.
- The signer milter loads the original and the changed message only at the end of the message. It knows their size and their number of lines then, and waits until `compare_memory` has room for both (LIM-003). It counts 160 bytes for each line in addition to the bytes of the messages.
- With S3, the signer milter keeps the original like the message itself, in memory or in a temporary file, and counts the lines as they arrive. With a directory store, it reads the file once to count the lines, and again to load it.
- `temp_directory` is `/var/tmp` by default. On Debian 13, `/tmp` is in memory by default, so a file there would save no memory.

With option (b), ten messages of 50 MiB fill the default of 512 MiB. Messages that have arrived in part can also block each other, because each one holds memory and waits for more. Option (c) has the same problem in the signer milter, and it needs two rules where option (a) needs one.

Option (d) saves little. A message can wait for memory until `message_time` ends (LIM-004), and an S3 server may close an idle connection before that. The signer milter therefore reads the whole original before it waits, and can count the lines at the same time. It would also have to check the number from the store entry, because the memory limit wouldn't hold with a wrong one.

## Consequences

Positive:

- A large message takes little memory while it arrives.
- A message that waits for `compare_memory` holds none of it, so two messages can't block each other.
- `compare_memory` doesn't depend on a number that another host wrote.

Negative:

- Whole messages are on the disk for a short time, also on the host of the signer milter. Only the user of the milter can read the files (PRT-002).
- With a directory store, the signer milter reads each original twice. In a test, a program counted the lines of 50 MiB in 26 ms when the data was already in memory. A disk or a network file system adds its own time.
- `compare_memory` limits the memory, but not the time. When somebody sends 10.2 MB of short lines to a list with 1,000 subscribers, the signer milter compares each copy. This takes about 28 minutes of one processor core. Other messages that need a comparison wait in the meantime, and can get a 451 reply.
- `message_memory` holds for one message. With the default values, 10,000 connections that all keep a message need about 2.4 GiB.

## References

- [Architecture: Kept messages](../explanation/architecture.md#kept-messages)
- [Requirements: Stores](../reference/requirements.md#stores)
