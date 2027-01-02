# Test scenarios: telemetry

Scenarios for the module `telemetry`: the log and the metrics. [Test scenarios](README.md) explains the columns and the levels. The rules, names and values come from [Telemetry](../reference/telemetry.md).

## Contents

- [Data that never appears](#data-that-never-appears)
- [Form and level of an entry](#form-and-level-of-an-entry)
- [Metrics](#metrics)

## Data that never appears

These tests start the program, send it messages over the milter protocol, and read its standard output. A server in the test collects the metrics. Each message has "the known values", which occur nowhere else in the test:

| Known value | Where it is |
|---|---|
| The addresses `known-from@void.test`, `known-to@void.test` and `known-copy@void.test` | MAIL FROM, two RCPT TO, and the From, To and Cc fields. Each local part is a known value, and the domain isn't |
| The client IP addresses `192.0.2.77` and `2001:db8::77` | The information about the connection. One message has the first address and another one has the second |
| `known-subject`, and the field `X-Known-Field` with the value `known-field-value` | The header fields |
| `known-body` | The body |

The test searches the log and the metrics for each known value as it is written, without regard to capital letters. It also searches for the base64 text that an address has in `mf=` and `rt=` of a DKIM2 signature.

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| TELEMETRY-001 | integration | A verifier milter with a directory store, and a message with the known values that passes SPF, DKIM, DKIM2 and DMARC | the message is sent, once with each `log.format` | the log has one entry "Message finished" with the queue ID of the message, and the metrics count its results. Neither holds a known value, or the random part of the Assaytrum ID that the message got | [LOG-001, LOG-003](../reference/requirements.md#logs-and-metrics), [PRT-004](../reference/requirements.md#protection-of-data), [rule 5](../reference/telemetry.md#rules) |
| TELEMETRY-002 | integration | A verifier milter that rejects on each outcome of ACT-001, and a message with the known values that fails every check. The SPF record has an explanation with the macros `%{s}` and `%{c}`, which stand for the sender and the client IP address. The DKIM signature has an `i=` with the local part `known-from`, and the highest DKIM2 signature has other recipients in `rt=` than the envelope | the message is sent | as in TELEMETRY-001, and the entry has the action `reject` | [LOG-001](../reference/requirements.md#logs-and-metrics), [PRT-004](../reference/requirements.md#protection-of-data), [RFC 7208 §6.2, §7.2](https://www.rfc-editor.org/rfc/rfc7208#section-6.2), [draft-12 §14.4](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-spec-12#section-14.4) |
| TELEMETRY-003 | integration | A signer milter with keys in files and the bounce address `known-bounce@void.test`, and a changed message with the known values that has a store entry | the message is sent to a recipient domain that gets a new MAIL FROM | the log has one entry "Message finished" with the signing domain of each signature and `new_mail_from`. Neither the log nor the metrics hold a known value, `known-bounce`, the random part of the Assaytrum ID, or a line of a private key | [LOG-001](../reference/requirements.md#logs-and-metrics), [PRT-004, PRT-006](../reference/requirements.md#protection-of-data), [SIG-018](../reference/requirements.md#the-next-dkim2-signature) |
| TELEMETRY-004 | integration | Both roles. At first, the DNS server answers each question with SERVFAIL. Later, DNS works, and the milter can't read or write the store directory | messages with the known values are sent at both times, and one connection ends in the middle of such a message | no entry holds a known value, or the random part of an Assaytrum ID | [PRT-004](../reference/requirements.md#protection-of-data), [rule 5](../reference/telemetry.md#rules) |
| TELEMETRY-005 | integration | `log.trace` is `"full"`, and both roles | the messages of TELEMETRY-001 and TELEMETRY-003 are sent | the search finds known values in the log, so it can find them in the other tests too. It finds no line of a private key, and the metrics hold no known value | [PRT-004, PRT-006](../reference/requirements.md#protection-of-data), [Log and metrics](../reference/configuration.md#log-and-metrics) |
| TELEMETRY-006 | integration | A signer milter with the key API | a key is added and selected. Then come a request with a wrong token, one with a private key that has an error in its second line, and one with the first line of a key's base64 text in the place of the selector | the log has one entry for each request. None of them holds a token or a line of a private key | [LOG-004](../reference/requirements.md#logs-and-metrics), [PRT-006](../reference/requirements.md#protection-of-data) |
| TELEMETRY-007 | integration | A running milter, and a new configuration file, in which the bounce address `known-bounce@void.test` is under a signing domain that doesn't fit it | the milter gets `SIGHUP` | the entry "Reload failed" of miltertrum names the setting. It doesn't hold `known-bounce` | [CFG-003](../reference/requirements.md#configuration), [PRT-004](../reference/requirements.md#protection-of-data) |

## Form and level of an entry

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| TELEMETRY-020 | unit | A value with a CR, an LF, a NUL, an ESC, a quotation mark, a backslash, the letter `é` and the line separator U+2028 | an entry with this value is written, with each `log.format` | the entry is one line of printable ASCII characters. As JSON, it is one object | [LOG-002](../reference/requirements.md#logs-and-metrics), [rule 6](../reference/telemetry.md#rules) |
| TELEMETRY-021 | unit | Values with 255 and with 256 characters, and one with 255 times the letter `é` | entries with these values are written | the first and the third value are whole. The second one has its first 255 characters | [rule 6](../reference/telemetry.md#rules) |
| TELEMETRY-022 | property | Any bytes as the value of a field | the entry is written | it is one line, and holds no control character before the LF at its end | [rule 6](../reference/telemetry.md#rules) |
| TELEMETRY-023 | unit | Entries of the milter at `debug`, `info`, `warn` and `error`, and entries of the targets `miltertrum` and `hyper` at the same levels | they are written | the log has those of the milter and of miltertrum at `info` and above, and none of `hyper` | [rules 1 and 5](../reference/telemetry.md#rules) |
| TELEMETRY-024 | integration | A verifier milter and a signer milter, and messages that are accepted, quarantined, rejected, deferred because the DNS of one domain is broken, and sent on without the next DKIM2 signature | the messages are sent | each has one entry "Message finished" at `info`, and the log has no entry at `warn` or `error` | [LOG-001](../reference/requirements.md#logs-and-metrics), [rules 3 and 9](../reference/telemetry.md#rules) |
| TELEMETRY-025 | unit | A clock that the test moves. Each lookup for one domain fails, with SERVFAIL or with a timeout, and each lookup for other domains succeeds | the lookups end in turn, one in each second, for three minutes | the log has no entry about DNS. The metrics count each failure | [LOG-003](../reference/requirements.md#logs-and-metrics), [rules 3 and 4](../reference/telemetry.md#rules) |
| TELEMETRY-026 | unit | A clock that the test moves. Lookups fail at 0, 30, 59, 60, 61 and 90 seconds | a lookup gets the answer NXDOMAIN at 100 seconds. Another one fails at 101 seconds, and the next one succeeds at 102 | the log has two entries about DNS: one at `warn` after 60 seconds, and one at `info` after 100 seconds | [RSV-003](../reference/requirements.md#dns), [rule 4](../reference/telemetry.md#rules) |
| TELEMETRY-027 | unit | A clock that the test moves, and one lookup that fails | no lookup follows for five minutes, and the next one succeeds | the log has no entry about DNS | [rule 4](../reference/telemetry.md#rules) |
| TELEMETRY-028 | unit | A store that fails three times, works twice, and fails once more | the milter reads a store entry each time | the log has one `warn` entry for the first failure, one `info` entry for the first success after it, and one `warn` entry for the last failure. The metrics count four failures | [LOG-003](../reference/requirements.md#logs-and-metrics), [rule 4](../reference/telemetry.md#rules) |

## Metrics

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| TELEMETRY-040 | integration | Both roles, and messages that give each metric of [Metrics](../reference/telemetry.md#metrics) a value | the metrics are sent | each metric has the name, the instrument, the unit and the attributes of its row. Each value of an attribute is in [Attributes of the metrics](../reference/telemetry.md#attributes-of-the-metrics) | [LOG-003](../reference/requirements.md#logs-and-metrics), [rules 7 and 8](../reference/telemetry.md#rules) |
| TELEMETRY-041 | integration | A verifier milter that has checked one message | 100 more messages with the same results come, each with other domains, another selector and another queue ID | the metrics have the same sets of attributes as before | [rule 7](../reference/telemetry.md#rules) |
