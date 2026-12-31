# ADR 0030: A store entry begins with a text block of 512 bytes, and the message follows

- Status: Accepted
- Date: 2026-12-30
- Affects: ORG-002, the module `entry` and the format of a store entry

## Context

A store entry holds a message and a few facts about it, such as the Assaytrum ID and the reason why the message may get the next DKIM2 signature (ORG-002). The two roles use it in different ways:

- The verifier milter writes the message while it arrives, and knows the reason only at the end.
- The signer milter often needs only the header fields of the original (ORG-011), and a message can have 50 MiB.

## Options considered

Where the facts are:

- (a) In a block of a fixed size before the message.
- (b) After the message.
- (c) In a second file or object, or in the metadata of an S3 object.

How the block is written:

- (d) As lines of text.
- (e) In a binary format.

## Decision

Options (a) and (d). The block has 512 bytes, and spaces fill what the text leaves free.

The size is fixed, so the verifier milter can leave the block free in a temporary file and write it at the end. The signer milter reads the version of the format first, then the header fields, and stops there when it needs no body. With option (b), it would have to read all 50 MiB or send a second request to learn the version. With option (c), the two parts can get separated, and a directory store and an S3 store would need two formats.

The six lines of version 1 take at most 296 bytes. An operator can read them with any program that shows the start of a file. A binary format would save less than 300 bytes for each message.

The block has no results of SPF, DKIM and DMARC, because the signer milter doesn't use them, and the Authentication-Results field and the log already have them. It has no checksum either. In a test with assaytrum at commit `e65ced9`, we changed one bit in each byte of a stored body of 1,890 bytes, one at a time. Each change stopped the comparison or the signing.

A store entry that breaks a rule of the format counts as none, so the message goes on without the next signature (SIG-008). The other choice was to defer the message, but a damaged store entry stays damaged. The sending server would try again for days and then give up.

## Consequences

Positive:

- One request to S3 is enough, also when the signer milter needs only the header fields.
- Both kinds of store hold the same bytes.

Negative:

- A mail program can't open a store entry before somebody removes the first 512 bytes.
- The signature of an S3 request covers a hash of the whole store entry, and the block comes first. The verifier milter therefore reads the message once more at the end to compute the hash.
- When an operator updates a verifier milter before the signer milter, and the format has a new version, the messages in between get no next signature.

## References

- [Store entry](../reference/store-entry.md)
- [Architecture: Kept messages](../explanation/architecture.md#kept-messages)
