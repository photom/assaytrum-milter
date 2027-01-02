# Telemetry

What the milter writes to its log, and which metrics it sends. [Configuration file](configuration.md#log-and-metrics) lists the settings, and IDs such as LOG-001 are [requirements](requirements.md).

## Contents

- [Rules](#rules)
- [Log entries](#log-entries)
- [Fields of a message](#fields-of-a-message)
- [Fields of a key request](#fields-of-a-key-request)
- [Metrics](#metrics)
- [Attributes of the metrics](#attributes-of-the-metrics)
- [Entries and metrics of miltertrum](#entries-and-metrics-of-miltertrum)

## Rules

1. This page covers every log entry at `info` and above, and every metric. Entries below `info` aren't listed and can change at any time. The program writes `info` and above, and there is no setting for the level.
2. The levels have these meanings:

   | Level | Meaning |
   |---|---|
   | `error` | Something doesn't work until the operator acts |
   | `warn` | The milter still works, but the operator should look |
   | `info` | The result of a message, a change of keys, start and stop |

3. The result of a message is always `info`, also when the milter refuses the message or sends it on without a signature. Otherwise, outside senders could fill the log with warnings.
4. Failures of DNS and the store have these entries:
   - A failed DNS lookup has no entry of its own. It often means that the DNS of one sender's domain is broken, and outside senders could fill the log with such failures. It shows in the entry of the message and in the metrics. When the milter has asked questions for one minute and no lookup has succeeded, it writes one `warn` entry with the number of failed lookups and the name of the last one. The minute begins with the first lookup that fails after a successful one. One `info` entry says that DNS works again ([ADR 0039](../adr/0039-the-milter-warns-about-dns-after-one-minute-without-a-successful-lookup.md)).
   - This warning never has a name that holds the client IP address or a part of the sender's address (PRT-004). A macro in an SPF record can make such a name, a PTR lookup always has one, and a HELO name can be an IP address. The milter skips these names and gives the last one before them.
   - When the store keeps failing, only the first failure is a `warn` entry. The metrics count the others, and one `info` entry says that the store works again.
5. PRT-004 and PRT-006 hold at every level, and for the text of errors. PRT-004 has one exception, the trace that `log.trace` turns on. PRT-006 holds for the trace too. The program doesn't write the entries of outside crates, except those of miltertrum and assaytrum.
6. Values from a message, the MTA, DNS or a request are escaped and have a maximum length, so one entry is always one line. Only printable ASCII characters other than quotation marks and backslashes stay as they are. A value has at most 255 characters before the escaping, and the milter cuts off the rest. In a field with several values, this length counts for each of them.
7. The attributes of a metric take their values from the fixed sets on this page, or from the configuration where the number is small, such as the MTA-ID of a listener. Domains, queue IDs and selectors appear only in the log.
8. The names of the milter's own metrics and attributes begin with `assaytrum_milter.`, because miltertrum uses `milter.`. The milter doesn't use the metric `dns.lookup.duration` of OpenTelemetry, which [requires the name of the question](https://github.com/open-telemetry/semantic-conventions/blob/main/docs/dns/dns-metrics.md) as an attribute.
9. Each event is logged once. miltertrum already logs some events, such as a failed reload, and the milter adds no entry of its own for them.
10. Operators build alerts on these names. A release that renames or removes an entry, a field, a metric or an attribute says so in its notes.

## Log entries

The event is the text of the entry. A field that doesn't apply to an entry is left out.

| Event | Level | Fields | Requirement |
|---|---|---|---|
| Message finished, in the verifier milter | `info` | `role`, `mta_id`, `queue_id`, `action`, `outcome`, `duration_ms`, `spf`, `spf_reason`, `spf_domain`, `spf_helo`, `spf_helo_reason`, `spf_helo_domain`, `dkim`, `dkim_reason`, `dkim_domain`, `dkim2`, `dkim2_reason`, `dmarc`, `dmarc_reason`, `from_domain`, `dmarc_policy`, `dmarc_test_mode`, `users_mail` | LOG-001, ACT-006, VFY-007 |
| Message finished, in the signer milter | `info` | `role`, `mta_id`, `queue_id`, `action`, `outcome`, `duration_ms`, `mail_type`, `dkim_domain`, `dkim_missing`, `dkim2_domain`, `dkim2_missing`, `new_mail_from` | LOG-001, SIG-007, SIG-008, SIG-028 |
| Keys changed | `info` | `request`, `signing_domain`, `selector`, `fingerprint`, `result` | LOG-004 |
| Key request refused | `warn`. It is `error` when `result` is `not_saved` | `request`, `signing_domain`, `selector`, `fingerprint`, `result` | LOG-004 |

A message that the MTA ends early has no entry, because the milter gave it no action.

With `log.trace`, the log also has the trace of each message. Each event of a trace is one `info` entry. Its content, and the length of its values, follow the [trace format](https://github.com/photom/assaytrum/blob/main/docs/reference/trace-format.md) of assaytrum and not rule 6.

## Fields of a message

### Both roles

| Field | Value |
|---|---|
| `role` | `verifier` or `signer` |
| `mta_id` | The MTA-ID (ORG-004) |
| `queue_id` | The queue ID that the MTA gave to the message |
| `action` | `accept`, `quarantine`, `reject` or `defer`. The signer milter never has `quarantine` |
| `outcome` | Each [outcome](#outcomes) that an action applied to, also when this action was to accept the message. They are in the order of ACT-009, and the first one decided the action |
| `duration_ms` | The milliseconds from MAIL FROM to the reply at the end of the message |

When a field has several values, commas separate them.

### Verifier milter

Each field of a result is left out when the operator has turned the check off, and for a message from an internal network (VFY-002).

| Field | Value |
|---|---|
| `spf`, `spf_helo` | The results of SPF for MAIL FROM and for the HELO name: `none`, `neutral`, `pass`, `fail`, `softfail`, `temperror` or `permerror` |
| `dkim` | The result of each DKIM signature, in the order of the fields: `success`, `permfail` or `tempfail`. It is `none` for a message without a signature |
| `dkim2` | The result of DKIM2: `none`, `pass`, `localpass`, `fail`, `permerror` or `temperror` |
| `dmarc` | The result of DMARC: `pass`, `fail`, `none`, `temperror`, `permerror`, `threat` or `not_applied` |
| `spf_reason`, `spf_helo_reason`, `dkim_reason`, `dkim2_reason`, `dmarc_reason` | The reason of the result. `dkim_reason` has one for each signature |
| `spf_domain` | The domain of MAIL FROM. It is the HELO name when MAIL FROM is empty |
| `spf_helo_domain` | The HELO name |
| `dkim_domain` | The signing domain of each DKIM signature, in the order of the fields. A signature without a domain name in `d=` has an empty value |
| `from_domain` | The From domain. It is left out when the From fields give no single domain |
| `dmarc_policy` | The published value of the policy tag that applied (ACT-008) |
| `dmarc_test_mode` | `true` when the published policy is in test mode, and otherwise `false` |
| `users_mail` | `true` for users' mail (OUT-002), and otherwise `false` |

A reason is the name that assaytrum gives it in [`SpfReason`](https://docs.rs/assaytrum/latest/assaytrum/enum.SpfReason.html), [`DkimReason`](https://docs.rs/assaytrum/latest/assaytrum/enum.DkimReason.html), [`Dkim2Reason`](https://docs.rs/assaytrum/latest/assaytrum/enum.Dkim2Reason.html) or [`DmarcReason`](https://docs.rs/assaytrum/latest/assaytrum/enum.DmarcReason.html), in small letters with underscores, such as `no_record`. When the reason holds a check, a limit or a case, its name follows after a dot, such as `key.revoked` or `limit.dns_question_count`. Several cases have a `+` between them. All other data of a reason is left out, because it can come from the message or from DNS.

The fields with domains hold only domain names, in small letters and with A-labels. A field is left out when its value has another form. When assaytrum can't read the domain of MAIL FROM, for example, its result holds the whole value with the local part. A HELO name can also be an IP address, with or without brackets, and is then usually the client IP address (PRT-004).

### Signer milter

| Field | Value |
|---|---|
| `mail_type` | `own`, `mailing_list` or `relayed` |
| `dkim_domain`, `dkim2_domain` | The signing domain of the signatures that the signer milter added |
| `dkim_missing`, `dkim2_missing` | Why the signer milter couldn't add a signature that the message should get, from the table below. `dkim_missing` has only `not_marked`, `no_signing_domain` and `signing_error` |
| `new_mail_from` | `true` when the signer milter wrote a new MAIL FROM (SIG-018), and otherwise `false` |

| Value | When | Requirement |
|---|---|---|
| `not_marked` | The operator has only marked messages signed, and this one has no mark | SIG-028 |
| `no_signing_domain` | The signer milter has no key for a domain that could sign the message | SIG-003, SIG-004 |
| `hidden_recipient` | The transaction has several recipients, and one of them isn't in To or Cc | SIG-007 |
| `no_store_entry` | The message has no store entry, or no Assaytrum ID in the right form | ORG-007, SIG-027 |
| `store_entry_block`, `store_entry_id`, `store_entry_size` | The store entry breaks this rule of [Store entry](store-entry.md#what-the-signer-milter-accepts) | SIG-008 |
| `other_message` | The original doesn't fit the highest Message-Instance, so the store entry can belong to another message | ORG-009 |
| `original_without_body` | The body changed and needs a full recipe, but the store entry has only the header fields | LIM-001 |
| `from_unchanged` | The body changed, the mail type has no null body recipes, and the From field names an outside sender | SIG-008 |
| `no_bounce_address` | No bounce address fits a recipient in the highest signature | SIG-018 |
| `compare_memory` | The comparison needs more memory than this limit | LIM-003 |
| `added_field_size` | A field would be larger than this limit | LIM-011 |
| `signing_error` | The signing stopped with another error | SIG-008, SIG-012 |

### Outcomes

| Value | What happened | Role | Requirement |
|---|---|---|---|
| `spf_fail` | SPF `fail`. This and the next two stand for the result for MAIL FROM (VFY-007) | Verifier milter | ACT-001 |
| `spf_limit` | SPF `permerror`, because the check reached a limit of assaytrum | Verifier milter | ACT-015 |
| `spf_temperror` | SPF `temperror` | Verifier milter | ACT-014 |
| `dkim2_fail`, `dkim2_permerror` | DKIM2 FAIL or PERMERROR | Verifier milter | ACT-001 |
| `dkim2_untrusted` | A null body recipe from a signing domain that the operator doesn't trust | Verifier milter | ACT-005 |
| `dkim2_temperror` | DKIM2 TEMPERROR | Verifier milter | ACT-004 |
| `dmarc_fail` | DMARC `fail` under the effective policy `quarantine` or `reject` | Verifier milter | ACT-001, ACT-013 |
| `dmarc_temperror` | DMARC `temperror` | Verifier milter | ACT-007 |
| `dmarc_threat`, `dmarc_permerror` | DMARC `threat` or `permerror` | Verifier milter | ACT-010 |
| `users_mail_unknown` | A temporary error hides whether the message is users' mail | Verifier milter | OUT-003 |
| `first_line_folded` | The header section begins with a space or a tab | Verifier milter | ACT-016 |
| `esp_refused` | A message from a network of a cloud ESP that is neither users' mail nor under an arrangement | Verifier milter | OUT-006 |
| `store_failed` | The store couldn't be written or read | Both | STO-007, STO-008 |
| `no_selected_key` | The signing domain has no selected key | Signer milter | ROT-010 |
| `signature_missing` | A DKIM2 signature is missing, and the operator has such messages refused | Signer milter | SIG-026 |
| `message_time` | The end-of-message stage reached this limit | Both | LIM-003, LIM-004 |
| `internal_error` | Another error inside the milter | Both | FAI-001 |

## Fields of a key request

| Field | Value |
|---|---|
| `request` | `add`, `list`, `select` or `remove`. It is left out for a request that [Key API](key-api.md#requests) doesn't name |
| `signing_domain` | The signing domain. In a refused request, it is left out when the text isn't a domain name |
| `selector` | The selector, or all selectors of a selection in the order of the request. In a refused request, it is left out when the text isn't a selector |
| `fingerprint` | The fingerprint of the key under each selector, in the same order. For `add`, it is the key in the request. It is left out when the milter refused the request before it read the key |
| `result` | `added`, `replaced`, `selected` or `removed`. For a refused request, it is the [code of the error](key-api.md#errors) |

A request that changes nothing, such as one that lists the keys or adds the same key again, has no entry.

## Metrics

The metrics go out under the instrumentation scope `assaytrum-milter`, with the version of the program.

| Name | Instrument | Unit | Attributes | What it measures | Requirement |
|---|---|---|---|---|---|
| `assaytrum_milter.message` | Counter | `{message}` | `assaytrum_milter.role`, `assaytrum_milter.action` | Messages with an entry "Message finished", by action | LOG-003 |
| `assaytrum_milter.verifier.result` | Counter | `{result}` | `assaytrum_milter.check`, `assaytrum_milter.result` | Results of the checks. DKIM has one for each signature, or one `none` for the message | LOG-003 |
| `assaytrum_milter.signer.signature` | Counter | `{signature}` | `assaytrum_milter.signature` | Signatures that the signer milter added. Each DKIM-Signature field and each DKIM2-Signature field counts once, also when several keys signed in one field | LOG-003 |
| `assaytrum_milter.signer.refused_recipient` | Counter | `{recipient}` | None | Recipients that the signer milter refused because they need another MAIL FROM | LOG-003, SIG-020 |
| `assaytrum_milter.dns.lookup.duration` | Histogram | `s` | `error.type` | Time of one DNS lookup, with all its tries. An answer from the cache isn't a lookup | LOG-003 |
| `assaytrum_milter.store.operation.duration` | Histogram | `s` | `assaytrum_milter.store.operation`, `error.type` | Time to write or read one store entry, with all its tries | LOG-003 |

The two histograms have the bucket boundaries of [miltertrum](https://github.com/photom/miltertrum/blob/main/docs/reference/telemetry.md#metrics).

## Attributes of the metrics

| Attribute | Values |
|---|---|
| `assaytrum_milter.role` | As `role` in the log |
| `assaytrum_milter.action` | As `action` in the log |
| `assaytrum_milter.check` | `spf` for MAIL FROM, `spf_helo` for the HELO name, `dkim`, `dkim2` or `dmarc` |
| `assaytrum_milter.result` | As the field of the check in the log |
| `assaytrum_milter.signature` | `dkim` or `dkim2` |
| `assaytrum_milter.store.operation` | `write` or `read` |
| `error.type` | The failure of the last try, from the table below. A lookup or an operation without a failure doesn't have this attribute |

| Value of `error.type` | DNS | Store |
|---|---|---|
| `timeout` | No answer came in time (LIM-005) | The try took longer than LIM-008 |
| `network` | The operating system reported an error, such as a refused connection | The same, with S3 |
| `response_code` | An error code such as SERVFAIL (RSV-003) | S3 answered with an error |
| `unreadable` | The milter couldn't read the answer (RSV-003) | |
| `file_system` | | The directory couldn't be written or read |

An answer that a name doesn't exist is a success, and so is the answer that there is no such store entry.

## Entries and metrics of miltertrum

The log and the metrics also have those of miltertrum, which its own documents list:

| What | Document |
|---|---|
| Log entries for connections, listeners, start and stop | [Logging specification](https://github.com/photom/miltertrum/blob/main/docs/reference/tcp-server.md#logging-specification) |
| Log entries for a reload | [Logging and metrics](https://github.com/photom/miltertrum/blob/main/docs/reference/hot-reload.md#logging-and-metrics) |
| Metrics for connections, commands, replies, message times and reloads | [Metrics](https://github.com/photom/miltertrum/blob/main/docs/reference/telemetry.md#metrics) |

The entry "Reload failed" holds the error that the milter found in the new settings. By rule 5, this error names the key and not its value, because a value can be an address.
