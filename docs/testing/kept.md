# Test scenarios: kept

Scenarios for the module `kept`: a message that the milter keeps until its end, in memory or in a temporary file. [Test scenarios](README.md) explains the columns and the levels. [Architecture](../explanation/architecture.md#kept-messages) says which messages a role keeps.

## Contents

- [In memory or in a file](#in-memory-or-in-a-file)
- [Files outside the store](#files-outside-the-store)
- [Files in the store](#files-in-the-store)
- [Room for the block](#room-for-the-block)
- [Messages over the size of a store entry](#messages-over-the-size-of-a-store-entry)
- [Errors](#errors)

Unless a scenario has other values, `message_memory` is 1,000 bytes, and each directory is a new one that only the test uses. The limits are lower than an operator can set them, so that the messages stay short. The files of these tests are on the disk of the host. A kept message "comes back" when reading it gives the same bytes in the same order.

## In memory or in a file

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| KEPT-001 | unit | A message of 1,000 bytes in three parts. `temp_directory` doesn't exist | it is kept | it stays in memory, so there is no error, and it comes back | [STO-009](../reference/requirements.md#stores), [LIM-023](../reference/requirements.md#limits) |
| KEPT-002 | unit | Messages of 1,001 bytes: in two parts of 600 and 401 bytes, in two parts of 1,000 bytes and 1 byte, and in one part | each is kept | each is in a temporary file, and comes back | [STO-009](../reference/requirements.md#stores), [LIM-023](../reference/requirements.md#limits) |
| KEPT-003 | unit | `message_memory` is 0. A message of one byte, and one without any byte | each is kept | the first one is in a temporary file, and the second one is in memory. Both come back | [LIM-023](../reference/requirements.md#limits) |
| KEPT-004 | property | Any `message_memory` up to 2,000 bytes, and any parts of up to 700 bytes, empty ones included | the message is kept | it comes back. It is in a temporary file exactly when it has more than `message_memory` bytes | [STO-009](../reference/requirements.md#stores), [LIM-023](../reference/requirements.md#limits) |

## Files outside the store

The signer milter keeps its messages in these files, and so does the verifier milter with an S3 store.

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| KEPT-010 | unit | A message of 3,000 bytes in three parts | the directory is listed after each part | it is empty each time, and the message still comes back at its end | [STO-009](../reference/requirements.md#stores) |
| KEPT-011 | unit | The message of KEPT-010 | the milter makes the temporary file | the file has the mode `0600` | [PRT-002](../reference/requirements.md#protection-of-data) |
| KEPT-012 | unit | A directory that has a file, and then a symbolic link to a file, with the name that the milter picks for its temporary file | the message of KEPT-010 is kept | an error each time. The file in the directory and the one behind the link keep their bytes: the milter writes only into a file that it has made itself | [PRT-002](../reference/requirements.md#protection-of-data), [STO-009](../reference/requirements.md#stores) |

## Files in the store

With a directory store, the verifier milter writes these files into the store.

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| KEPT-020 | unit | Two messages of 3,000 bytes that arrive at the same time | both are kept | the subdirectory `tmp` of the store has two files with different names and the mode `0600`, and nothing else | [STO-002, STO-009](../reference/requirements.md#stores), [PRT-002](../reference/requirements.md#protection-of-data), [Store entry: Place in the store](../reference/store-entry.md#place-in-the-store) |
| KEPT-021 | unit | A store without the subdirectory `tmp` | a message of 3,000 bytes is kept | the milter makes `tmp` with the mode `0700` | [PRT-002](../reference/requirements.md#protection-of-data), [Store entry: Place in the store](../reference/store-entry.md#place-in-the-store) |
| KEPT-022 | unit | A message of 3,000 bytes, of which 2,000 bytes have arrived | the MTA ends the message early | `tmp` is empty | [FAI-003](../reference/requirements.md#failures-and-time) |
| KEPT-023 | unit | A message of 3,000 bytes, and its block | the message ends, and the store takes over the file | the file has the block and the message. It stays where it is, because the store renames it | [STO-002](../reference/requirements.md#stores), [ORG-002](../reference/requirements.md#original-messages) |

## Room for the block

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| KEPT-030 | unit | Messages of 1,000 and of 3,000 bytes that can need a store entry | each is kept, and gets its block at its end | the first one is in memory, because the block doesn't count toward `message_memory`, and the second one is in a file. Each has the 512 bytes of the block and then the message | [LIM-023](../reference/requirements.md#limits), [Store entry: Parts](../reference/store-entry.md#parts) |
| KEPT-031 | unit | The messages of KEPT-030, which the signer milter keeps to compare | each comes back | each begins with the first byte of the message, without room for a block | [STO-009](../reference/requirements.md#stores) |

## Messages over the size of a store entry

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| KEPT-040 | unit | Header fields of 300 bytes with their empty line, and a body in parts of 500 bytes. `store_entry_size` is 900 bytes, and then 2,000 bytes | the part arrives that makes the message larger than this, and two more parts after it | only the header fields are left behind the room for the block. The first message was in memory, and the second one in a file, which is 812 bytes long now. No later part is written | [LIM-001](../reference/requirements.md#limits), [ORG-002](../reference/requirements.md#original-messages) |
| KEPT-041 | unit | Header fields of 1,500 bytes with their empty line, which are over `message_memory` and over a `store_entry_size` of 1,200 bytes | the message is kept | the header fields are in a file and come back. No part of the body is written | [LIM-001](../reference/requirements.md#limits), [ORG-002](../reference/requirements.md#original-messages) |

## Errors

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| KEPT-050 | unit | A `temp_directory` that doesn't exist, and one that is a file | a message of 3,000 bytes is kept | an error that names the directory. The message isn't kept in memory instead | [STO-009](../reference/requirements.md#stores), [FAI-001](../reference/requirements.md#failures-and-time) |
| KEPT-051 | unit | A disk that is full, for which `/dev/full` stands | the next part of the message arrives | an error, and no later part is written | [Architecture: Errors](../explanation/architecture.md#errors), [FAI-001](../reference/requirements.md#failures-and-time) |
| KEPT-052 | unit | A kept message with an address in its header fields, in memory and in a file | it is written for debugging | the text has the number of bytes, and nothing of the message | [PRT-004](../reference/requirements.md#protection-of-data) |
