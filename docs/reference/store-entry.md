# Store entry

The format of a [store entry](glossary.md#the-store), version 1: its place in the store, its bytes, and what the signer milter accepts. The verifier milter writes a store entry (ORG-001), and the signer milter reads it (ORG-011). IDs such as ORG-001 are [requirements](requirements.md).

## Contents

- [Place in the store](#place-in-the-store)
- [Parts](#parts)
- [The block](#the-block)
- [The message](#the-message)
- [What the signer milter accepts](#what-the-signer-milter-accepts)
- [Versions](#versions)

## Place in the store

The Assaytrum ID (ORG-003) is the name of the store entry.

| Store | Place of a store entry | Requirement |
|---|---|---|
| Directory | `<directory>/<subdirectory>/<Assaytrum ID>`. The subdirectory has the first two characters of the random part as its name, so there are at most 1,024 of them ([ADR 0032](../adr/0032-a-directory-store-spreads-its-store-entries-over-1024-subdirectories.md)) | STO-002 |
| S3 | One object with the key `<key prefix><Assaytrum ID>` and the content type `application/octet-stream`. It has no metadata of its own | STO-003 |

For example, the store entry `mx1-company-test.4dVq2x1Tz9.k7q2m5xw3rbd6taj4yhn7zcv2e` is in the subdirectory `k7`. The verifier milter makes a subdirectory when it needs it.

In a directory store, a file that isn't complete yet is in the subdirectory `tmp`.

## Parts

A store entry has two parts, with nothing between or after them ([ADR 0030](../adr/0030-a-store-entry-begins-with-a-text-block-of-512-bytes-and-the-message-follows.md)):

| Bytes | Part |
|---|---|
| The first 512 | [The block](#the-block), which describes the message |
| All others | [The message](#the-message) |

A directory store and an S3 store hold the same bytes.

## The block

The block is ASCII text. It has these six lines in this order, and each line ends with LF:

| Line | Value | Example |
|---|---|---|
| `assaytrum-milter store entry <version>` | The version of the format, a whole number | `assaytrum-milter store entry 1` |
| `id: <Assaytrum ID>` | The name of the store entry again | `id: mx1-company-test.4dVq2x1Tz9.k7q2m5xw3rbd6taj4yhn7zcv2e` |
| `time: <time>` | When the verifier milter wrote the store entry, in UTC and in whole seconds | `time: 2026-12-30T14:20:05Z` |
| `reason: <reason>` | Why the message may get the next DKIM2 signature | `reason: pass` |
| `message: <part>` | `complete`, or `header_fields` for a message over `store_entry_size` (LIM-001) | `message: complete` |
| `size: <number>` | The bytes after the block, as a whole number without leading zeros | `size: 48213` |

Spaces fill the rest of the block, and its last byte is an LF. The six lines take at most 296 bytes.

The reason is one of those in ORG-001:

| Reason | DKIM2 result of the message |
|---|---|
| `pass` | PASS |
| `null_body_recipe` | LOCALPASS, and all null body recipes come from the operator's own signing domains |
| `arrangement` | FAIL, only because an arrangement leaves the next signature to the operator (ACT-011) |
| `arrangement, null_body_recipe` | FAIL as for `arrangement`, and the message also has null body recipes from the operator's own signing domains ([scenario 2.9](../explanation/deployment-scenarios-with-dkim2.md#29-forward-a-message-that-the-gateway-changed-before)) |

The reason is for a person who looks into the store. The signer milter treats all four in the same way. The results of SPF, DKIM and DMARC are in the Authentication-Results field (VFY-003) and in the log (LOG-001).

## The message

The message is as it was when it reached the verifier milter, in the form that a mail program reads:

1. The header fields, in the order in which the MTA gave them. Each one is its name, a colon, its value and a CRLF. The value has its leading space, because the milter asks the MTA for it ([constraints](constraints.md#from-the-callbacks-to-assaytrum)). X-Assaytrum-ID fields are left out (ORG-006).
2. A CRLF, the empty line after the header fields.
3. The body, with no change. When the block says `message: header_fields`, the body is left out ([ADR 0031](../adr/0031-the-store-entry-of-a-large-message-holds-its-header-fields.md)).

The MTA gives a milter the lines of a folded value with an LF between them. The verifier milter writes a CRLF for each LF that has a space or a tab after it. All other CR and LF characters stay as they are. The header fields then have the bytes that assaytrum hashes for a field from a milter ([STR-008](https://github.com/photom/assaytrum/blob/main/docs/reference/design/header-section.md#fields-from-a-milter)).

## What the signer milter accepts

The signer milter accepts a store entry only when all of this is true:

- The block has the form above, byte for byte, with a version that the signer milter knows.
- `id` is the Assaytrum ID that the signer milter looked for.
- `size` is the number of bytes after the block.

Any other store entry counts as none. The message goes on as in SIG-008, and the log names the first rule that the store entry breaks.

A store entry has no checksum. A changed byte in the original can't lead to a wrong signature, because assaytrum rebuilds the original from the new recipes and stops the signing when it doesn't have the hashes of the highest Message-Instance (ORG-009). Somebody who can write to the store can replace a checksum too (PRT-003).

## Versions

Each change of the format gets a new version, also when it only adds a line. A signer milter knows the versions of all earlier releases. When a new release has a new version, the operator updates the signer milters before the verifier milters. The release notes say so.
