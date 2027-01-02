# Test scenarios: entry

Scenarios for the module `entry`: the Assaytrum ID and the format of a store entry. [Test scenarios](README.md) explains the columns and the levels. The values come from [Store entry](../reference/store-entry.md).

## Contents

- [Make an Assaytrum ID](#make-an-assaytrum-id)
- [Read an Assaytrum ID](#read-an-assaytrum-id)
- [Write the block](#write-the-block)
- [Write the message](#write-the-message)
- [Read a store entry](#read-a-store-entry)

In these scenarios, "the example ID" is `mx1-company-test.4dVq2x1Tz9.k7q2m5xw3rbd6taj4yhn7zcv2e`.

## Make an Assaytrum ID

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| ENTRY-001 | unit | The MTA-ID `mx1-company-test`, the queue ID `4dVq2x1Tz9`, and a random source that gives the bytes `57e1a676f6dc423f4c09e60edfe455d1` | an Assaytrum ID is made | it is the example ID. The case of the letters in the queue ID stays | [ORG-003](../reference/requirements.md#original-messages), [LIM-021](../reference/requirements.md#limits) |
| ENTRY-002 | unit | Random sources that give 16 bytes with all bits zero, 16 bytes with all bits one, and the bytes `000102030405060708090a0b0c0d0e0f` | the random part is made from each | `aaaaaaaaaaaaaaaaaaaaaaaaaa`, `77777777777777777777777774` and `aaaqeayeaudaocajbifqydiob4`. Each has 26 characters in small letters and no `=` | [LIM-022](../reference/requirements.md#limits), [RFC 4648 §6](https://www.rfc-editor.org/rfc/rfc4648#section-6) |
| ENTRY-003 | unit | A random source that gives an error | an Assaytrum ID is made | an error, and no Assaytrum ID | [ORG-003](../reference/requirements.md#original-messages), [FAI-001](../reference/requirements.md#failures-and-time) |
| ENTRY-004 | unit | The host names `mx1.company.test`, `mx1` and `MX-1.company.test` from the macro `j` | each becomes an MTA-ID | `mx1-company-test`, `mx1` and `MX-1-company-test` | [ORG-004](../reference/requirements.md#original-messages), [LIM-020](../reference/requirements.md#limits) |
| ENTRY-005 | unit | Host names from the macro `j`: one with 63 characters, one with 70, and one whose 64th character isn't allowed | each becomes an MTA-ID | the first one is used whole. Of the other two, the first 63 characters are used | [LIM-020](../reference/requirements.md#limits) |
| ENTRY-006 | unit | From the macro `j`: an empty value, `mx_1.company.test`, `mx1/company`, `mx1 company` and a name with the letter `é` | each becomes an MTA-ID | an error that says which character isn't allowed, or that the value is empty | [LIM-020](../reference/requirements.md#limits) |
| ENTRY-007 | unit | MTA-IDs that the operator sets: `mx1`, one with 63 characters, one with 64 characters, `mx1.company.test` and an empty one | each is checked | the first two are right. The others give an error: only a host name from the macro `j` is shortened and gets hyphens for its dots | [ORG-004](../reference/requirements.md#original-messages), [LIM-020](../reference/requirements.md#limits) |
| ENTRY-008 | unit | The queue IDs `4`, one with 64 characters, one with 65 characters, an empty one, `4dVq-2x1`, `4dVq.2x1` and `../etc` | each is checked | the first two are right. The others give an error | [LIM-021](../reference/requirements.md#limits) |
| ENTRY-009 | unit | The example ID | it is written for debugging | the text has the MTA-ID and the queue ID, and not the random part | [PRT-004](../reference/requirements.md#protection-of-data) |

## Read an Assaytrum ID

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| ENTRY-020 | unit | The example ID | it is read | the MTA-ID `mx1-company-test`, the queue ID `4dVq2x1Tz9` and the random part `k7q2m5xw3rbd6taj4yhn7zcv2e` | [ORG-003](../reference/requirements.md#original-messages), [ORG-007](../reference/requirements.md#original-messages) |
| ENTRY-021 | unit | An Assaytrum ID with an MTA-ID of 63 characters and a queue ID of 64 characters | it is read | it is right, and has 155 characters | [LIM-020, LIM-021, LIM-022](../reference/requirements.md#limits) |
| ENTRY-022 | unit | Texts that differ from the example ID in one place: no MTA-ID, no queue ID, no random part, only two parts, a fourth part, a `/` in each of the three parts, an MTA-ID with 64 characters, and a queue ID with 65 characters | each is read | none is an Assaytrum ID | [ORG-007](../reference/requirements.md#original-messages), [LIM-020, LIM-021](../reference/requirements.md#limits) |
| ENTRY-023 | unit | The example ID with another random part: 25 characters, 27 characters, a capital letter, and the characters `0`, `1`, `8`, `9` and `=`, which base32 doesn't use or which are padding | each is read | none is an Assaytrum ID | [ORG-007](../reference/requirements.md#original-messages), [LIM-022](../reference/requirements.md#limits) |
| ENTRY-024 | unit | The texts `../../etc/passwd`, `..`, an empty text, the example ID with a NUL or the byte `ff` at its end, and the example ID with `/` and with `%2f` in place of a dot | each is read | none is an Assaytrum ID | [ORG-007](../reference/requirements.md#original-messages) |
| ENTRY-025 | property | Each MTA-ID, queue ID and 16 random bytes that the limits allow | an Assaytrum ID is made and read again | the three parts are the same as before. The Assaytrum ID has at most 155 characters, and only ASCII letters, digits, hyphens and two dots | [ORG-003](../reference/requirements.md#original-messages), [ORG-007](../reference/requirements.md#original-messages) |
| ENTRY-026 | unit | Values of an X-Assaytrum-ID field: the example ID with a space before it, as the MTA gives a normal field, with a tab before it, with an LF and a space before it, with a CRLF and a tab before it, and with spaces, a tab and an LF after it | the Assaytrum ID is read from each value | the example ID | [ORG-007](../reference/requirements.md#original-messages) |
| ENTRY-027 | fuzz | The reader of an Assaytrum ID, with any bytes | it is fuzzed | it never panics. When it accepts a text, the three parts joined with dots give the same text again, without the spaces, tabs and line breaks around it | [ORG-007](../reference/requirements.md#original-messages), [QLT-005](../reference/requirements.md#quality) |
| ENTRY-028 | unit | Values of an X-Assaytrum-ID field: an empty one, one with only a space and an LF, the example ID with a space or an LF after its first dot, two Assaytrum IDs with a space between them, and the example ID with a form feed or the no-break space U+00A0 before it | the Assaytrum ID is read from each value | none is an Assaytrum ID | [ORG-007](../reference/requirements.md#original-messages) |

## Write the block

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| ENTRY-040 | unit | The example ID, the time 1,798,640,405 in seconds since 1970, the reason `pass`, a complete message, and 48,213 bytes after the block | the block is written | the six lines of the example column in [The block](../reference/store-entry.md#the-block), then 351 spaces and an LF. Together, they have 512 bytes | [ORG-002](../reference/requirements.md#original-messages), [The block](../reference/store-entry.md#the-block) |
| ENTRY-041 | unit | An Assaytrum ID with 155 characters, the reason for an arrangement with null body recipes, a message over `store_entry_size`, and a size of 1,073,741,824 | the block is written | the six lines have 296 bytes, and the block has 512 | [The block](../reference/store-entry.md#the-block), [LIM-001](../reference/requirements.md#limits) |
| ENTRY-042 | unit | Each of the four reasons | the block is written | the line `reason:` has `pass`, `null_body_recipe`, `arrangement`, and `arrangement, null_body_recipe` | [ORG-001](../reference/requirements.md#original-messages), [The block](../reference/store-entry.md#the-block) |
| ENTRY-043 | unit | The times 1,798,761,600 and 1,835,481,599 in seconds since 1970 | the block is written | the line `time:` has `2027-01-01T00:00:00Z` and `2028-02-29T23:59:59Z` | [The block](../reference/store-entry.md#the-block) |
| ENTRY-044 | unit | The seconds 0, 253,402,300,799 and 253,402,300,800 since 1970 | each becomes a time of a store entry | `1970-01-01T00:00:00Z` and `9999-12-31T23:59:59Z`. The third one gives none, because its year has five digits | [The block](../reference/store-entry.md#the-block) |

## Write the message

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| ENTRY-060 | unit | The header fields `Subject` with the value ` Hello` and `To` with the value `list@void.test`, and the body `Hi\r\n` | the message is written | `Subject: Hello\r\nTo:list@void.test\r\n\r\nHi\r\n`. Nothing adds or removes a space | [ORG-002](../reference/requirements.md#original-messages), [The message](../reference/store-entry.md#the-message) |
| ENTRY-061 | unit | The value ` a long\n\tfolded\n subject` of a header field | the message is written | each LF with a tab or a space after it becomes a CRLF: ` a long\r\n\tfolded\r\n subject\r\n` | [The message](../reference/store-entry.md#the-message), [STR-008](https://github.com/photom/assaytrum/blob/main/docs/reference/design/header-section.md#fields-from-a-milter) |
| ENTRY-062 | unit | The values ` a\nb`, ` a\rb` and ` a\n` | the message is written | the CR and LF characters inside each value stay as they are, and a CRLF follows the value | [The message](../reference/store-entry.md#the-message), [STR-008](https://github.com/photom/assaytrum/blob/main/docs/reference/design/header-section.md#fields-from-a-milter) |
| ENTRY-063 | unit | A message with three fields of the name that the operator set for X-Assaytrum-ID, one of them in small letters and one in capital letters, between other fields | the message is written | the three fields are left out. The others keep their order | [ORG-006](../reference/requirements.md#original-messages), [CFG-007](../reference/requirements.md#configuration) |
| ENTRY-064 | unit | Two header fields, and no body | the message is written | the two fields and an empty line | [The message](../reference/store-entry.md#the-message) |
| ENTRY-065 | unit | A body in three parts, with a NUL, a CR and an LF alone, bytes over 127, and no line break at its end | the message is written | the body follows the empty line, byte for byte | [ORG-002](../reference/requirements.md#original-messages), [The message](../reference/store-entry.md#the-message) |
| ENTRY-066 | unit | A message with as many bytes as `store_entry_size`, messages that the first, a middle or the last part of the body brings over it, and one whose header fields alone are over it | the message is written | the first one is complete. Of the others, the header fields and the empty line are written, and no body | [LIM-001](../reference/requirements.md#limits), [The message](../reference/store-entry.md#the-message) |

## Read a store entry

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| ENTRY-080 | unit | The block of ENTRY-040, and the same with each other reason and with `header_fields`. 48,213 bytes follow each of them | the store entry is read for the example ID | the time, the reason, the stored part of the message and the size, as they were written | [What the signer milter accepts](../reference/store-entry.md#what-the-signer-milter-accepts) |
| ENTRY-081 | unit | A file with 0 bytes, with 511 bytes, with only the block, and with 48,212 and 48,214 bytes after it. `size` is 48,213 | each is read | none is a store entry. The error names the block for the first two, and `size` for the others | [What the signer milter accepts](../reference/store-entry.md#what-the-signer-milter-accepts) |
| ENTRY-082 | unit | Blocks with the version `2`, `0`, `01` and no version | each is read | none is a store entry. The error says that the version isn't known | [Versions](../reference/store-entry.md#versions) |
| ENTRY-083 | unit | A right store entry with the example ID | it is read for another Assaytrum ID | it isn't accepted. The error names `id` | [ORG-009](../reference/requirements.md#original-messages), [What the signer milter accepts](../reference/store-entry.md#what-the-signer-milter-accepts) |
| ENTRY-084 | unit | Blocks that differ from the one of ENTRY-040 in one place: two lines in another order, a missing line, a seventh line, a CRLF at the end of a line, two spaces after a colon, a name in capital letters, a tab among the spaces, a space too few or too many, and a last byte that isn't an LF | each is read | none is a store entry. The error names the block | [The block](../reference/store-entry.md#the-block) |
| ENTRY-085 | unit | The times `2026-12-30 14:20:05Z`, `2026-12-30T14:20:05+00:00`, `2026-12-30T14:20:05.5Z`, `2026-13-01T00:00:00Z`, `2027-02-29T00:00:00Z`, `2026-12-30T24:00:00Z`, ones with the month 00, the day 00 and the year 1969, and one whose year has 19 digits | each is read | none is a store entry. The error names `time` | [The block](../reference/store-entry.md#the-block) |
| ENTRY-086 | unit | The sizes `048213`, `+48213`, `48,213`, an empty one, and one with 30 digits | each is read | none is a store entry. The error names `size` | [The block](../reference/store-entry.md#the-block) |
| ENTRY-087 | unit | A reason and a value of `message:` that the format doesn't have, such as `Pass` and `body` | each is read | none is a store entry. The error names `reason` or `message` | [The block](../reference/store-entry.md#the-block) |
| ENTRY-088 | unit | A store entry with the wrong `id` and one byte too many after the block | it is read | the error names `id`, because this rule comes first | [What the signer milter accepts](../reference/store-entry.md#what-the-signer-milter-accepts) |
| ENTRY-089 | property | Each store entry that the limits allow | it is written and read again | all values and the message are the same as before | [ORG-002](../reference/requirements.md#original-messages) |
| ENTRY-090 | fuzz | The reader of a block, with any 512 bytes and any number of bytes after them | it is fuzzed | it never panics. When it accepts a block, writing the same values gives the same 512 bytes | [What the signer milter accepts](../reference/store-entry.md#what-the-signer-milter-accepts), [QLT-005](../reference/requirements.md#quality) |
