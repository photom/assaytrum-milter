# ADR 0004: A kept message is in memory up to a limit and in a temporary file above it

- Status: Accepted
- Date: 2026-12-28
- Affects: the module `kept`, STO-009, LIM-003 and LIM-023

## Context

The MTA sends the body of a message once, in parts. In two cases, the milter needs the whole message at its end:

| Role | Messages | Why |
|---|---|---|
| Verifier milter | Those with DKIM2 fields | A store entry holds the whole message, and the milter knows only at the end whether the message gets one |
| Signer milter | Those that may need the next signature, when the mail type uses full recipes | The recipe has to restore the old body, so the milter compares both versions |

All other messages pass through without a copy. For relayed mail with a null body recipe, [ADR 0005](0005-the-signer-milter-prepares-the-signatures-that-a-message-may-need-and-picks-one-at-the-end.md) makes the copy unnecessary.

A message can have 50 MiB by default (LIM-001), and many messages arrive at the same time.

## Options considered

- (a) In both roles, in memory up to a limit and in a temporary file above it.
- (b) In both roles, only in memory. When the memory is full, the message gets a 451 reply.
- (c) In the verifier milter always in a file, and in the signer milter only in memory.

## Decision

Option (a). The limit is `message_memory`, 256 KiB by default (LIM-023).

- With a directory store, the file of the verifier milter is already in the store under a temporary name. With S3, the verifier milter uploads the store entry at the end of the message.
- The signer milter loads the original and the changed message only at the end of the message. It knows their size then and waits until `compare_memory` has room for both (LIM-003).

With option (b), ten messages of 50 MiB fill the default of 512 MiB. Messages that have arrived in part can also block each other, because each one holds memory and waits for more. Option (c) has the same problem in the signer milter, and it needs two rules where option (a) needs one.

## Consequences

Positive:

- A large message takes little memory while it arrives.
- A message that waits for `compare_memory` holds none of it, so two messages can't block each other.

Negative:

- Whole messages are on the disk for a short time, also on the host of the signer milter. Only the user of the milter can read the files (PRT-002).
- The limit holds for one message. With the default values, 10,000 connections that all keep a message need about 2.4 GiB.

## References

- [Architecture: Kept messages](../explanation/architecture.md#kept-messages)
- [Requirements: Stores](../reference/requirements.md#stores)
