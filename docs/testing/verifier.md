# Test scenarios: verifier

Scenarios for the module `verifier`, which runs the checks on a message and decides on its store entry and its header fields. [Test scenarios](README.md) explains the columns and the levels.

The scenarios of [action](action.md) cover how the results lead to an action. Those for a resolver and a store that try again, for the rules of the Public Suffix List and for `message_time` come with the modules that do this work.

## Contents

- [Several recipients](#several-recipients)
- [Forged Authentication-Results fields](#forged-authentication-results-fields)
- [A first line that begins with a space or a tab](#a-first-line-that-begins-with-a-space-or-a-tab)
- [Keys in test mode](#keys-in-test-mode)
- [Which checks run](#which-checks-run)
- [The highest DKIM2 signature](#the-highest-dkim2-signature)
- [Users' mail](#users-mail)
- [Other mail from a cloud ESP](#other-mail-from-a-cloud-esp)
- [Store entries](#store-entries)
- [The milter's own fields](#the-milters-own-fields)
- [Errors and the log](#errors-and-the-log)
- [Every message](#every-message)

Unless a scenario has other values:

- The operator's authserv-id is `mx.void.test`, its MTA-ID is `mx1`, and its signing domain is `void.test`. It trusts the null body recipes of `trusted.test`.
- All checks are on, and there is a store. The operator accepts on every outcome. It defers a message with DKIM2 TEMPERROR, which is the default.
- The operator has users at two cloud ESPs. At the first one, `users_mail.dkim_domains` is `void.esp.test` and `users_mail.from_domains` is `void.test`. At the second one, they are `void.cloud.test` and `brand.test`.
- The first ESP also has an arrangement: `forwards.signing_domains` is `esp.test`, and `forwards.nd` is `void.test`.
- The message comes from outside, from no network that the operator has listed. It has no DKIM2 fields, and passes each other check that the scenario doesn't name.

"Rejected with 5.7.23" stands for a 550 reply with this enhanced status code, and "deferred with 4.7.5" for a 451 reply.

## Several recipients

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| VERIFIER-001 | unit | A message whose only DKIM2 signature is valid and has `<alice@void.test>` in `rt=`, in a transaction with RCPT TO `<alice@void.test>` and `<hidden@void.test>` | it is checked and accepted | the new Authentication-Results field has `dkim2=fail` without a comment, and `hidden` is nowhere in the added fields | [VFY-008](../reference/requirements.md#checking-mail) |
| VERIFIER-002 | unit | The same message, in a transaction with RCPT TO `<hidden@void.test>` alone | it is checked and accepted | the field has `dkim2=fail` with the comment `(FAIL: DKIM2-Signature i=1 RCPT TO <hidden@void.test> did not match)`, apart from its folds | [VFY-008](../reference/requirements.md#checking-mail), [authres-03 §3.3](https://datatracker.ietf.org/doc/html/draft-gondwana-dkim2-authres-03#section-3.3) |
| VERIFIER-003 | unit | A message with both recipients in `rt=` of its only DKIM2 signature, whose body has changed since then, in a transaction with these two recipients | it is checked and accepted | the field has `dkim2=fail` without a comment: the number of recipients decides, and not the reason of the result | [VFY-008](../reference/requirements.md#checking-mail) |

## Forged Authentication-Results fields

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| VERIFIER-010 | unit | A message from outside with four Authentication-Results fields: `mx.void.test; dmarc=pass`, `other.test; spf=pass`, `MX.Void.TEST 1; dkim=pass`, and a comment before `mx.void.test; none` | it is checked and accepted | the first, the third and the fourth field are deleted. The one of `other.test` stays, and the field of the verifier milter is at the top | [VFY-003, VFY-009](../reference/requirements.md#checking-mail), [RFC 8601 §5](https://www.rfc-editor.org/rfc/rfc8601#section-5) |
| VERIFIER-011 | unit | The authserv-id `mx.xn--r8jz45g.test` of the operator, and a message from outside with a field that has `"mx.例え.test"` | it is checked and accepted | the field is deleted | [VFY-009](../reference/requirements.md#checking-mail), [RFC 8601 §5](https://www.rfc-editor.org/rfc/rfc8601#section-5) |
| VERIFIER-098 | unit | The authserv-id `mx.xn--bcher-kva.test` of the operator, and then `mx.xn--mxa8ab.test`. Messages from outside with fields that have `"mx.BÜCHER.test"`, and then `"mx.ΣΑΣ.test"` | each is checked and accepted | each field is deleted: the names are `mx.bücher.test` and `mx.σας.test` in capital letters | [VFY-009](../reference/requirements.md#checking-mail), [RFC 8601 §5](https://www.rfc-editor.org/rfc/rfc8601#section-5) |
| VERIFIER-012 | unit | Fields from outside with `mx.void.test` and then text that breaks the grammar, such as `mx.void.test; ===` and `mx.void.test; dkim=` | the message is checked and accepted | both are deleted | [VFY-009](../reference/requirements.md#checking-mail) |
| VERIFIER-013 | unit | Fields from outside with the authserv-ids `mx.void.test.other.test`, `amx.void.test`, `void.test`, and `other.test` on a second line after a comment | the message is checked and accepted | all four stay | [VFY-009](../reference/requirements.md#checking-mail) |
| VERIFIER-014 | unit | Users' mail with a field that has `mx.void.test`, and with an X-Assaytrum-Sign field | it is checked and accepted | the first field is deleted, and the second one stays | [VFY-009](../reference/requirements.md#checking-mail), [SIG-030](../reference/requirements.md#signing) |
| VERIFIER-015 | unit | A message from an internal network with the fields `mx.void.test; dmarc=pass`, `other.test 2; spf=pass` and `"mx.void.test; dmarc=pass` | it arrives | all of them stay, and the verifier milter adds none | [VFY-002, VFY-009](../reference/requirements.md#checking-mail) |
| VERIFIER-016 | unit | A message from outside with a field that has `mx.void.test`, and a valid DKIM signature that covers this field | it is checked and accepted | the DKIM result is `pass`, and the field is deleted | [VFY-009](../reference/requirements.md#checking-mail) |
| VERIFIER-017 | unit | Fields from outside with the values `other.test 2; spf=pass`, `other.test (a comment) 2; ===`, `other.test 01; spf=pass`, `other.test 1; spf=pass` and `other.test; spf=pass` | the message is checked and accepted | the first three are deleted, and the other two stay | [VFY-009](../reference/requirements.md#checking-mail), [RFC 8601 §5](https://www.rfc-editor.org/rfc/rfc8601#section-5) |
| VERIFIER-018 | unit | Fields from outside that can't be read up to the version: `"mx.void.test; dmarc=pass` without a closing quotation mark, `=mx.void.test; dmarc=pass`, `; dmarc=pass`, `other.test (a comment 2; spf=pass`, whose comment has no end, and `other.test \r2; spf=pass` | the message is checked and accepted | all five are deleted | [VFY-009](../reference/requirements.md#checking-mail), [RFC 8601 §2.2](https://www.rfc-editor.org/rfc/rfc8601#section-2.2) |
| VERIFIER-019 | unit | Fields from outside with the values `spf=pass smtp.mailfrom=a.test`, which has no authserv-id, and `other.test; ===` | the message is checked and accepted | both stay: the authserv-id of the first one reads as `spf`, and an error after the place of the version doesn't count | [VFY-009](../reference/requirements.md#checking-mail) |

## A first line that begins with a space or a tab

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| VERIFIER-020 | unit | Two messages that pass all checks, with every action set to accept. The first header line of one is ` ; dmarc=pass; a: b`, and that of the other begins with a tab | each is checked | each is refused with 550 5.6.0 and the outcome `first_line_folded`, without a new field or a store entry | [ACT-016](../reference/requirements.md#acting-on-the-results), [RFC 5322 §2.2.3](https://www.rfc-editor.org/rfc/rfc5322#section-2.2.3) |
| VERIFIER-021 | unit | The first of these messages, and a verifier milter with only SPF turned on | it is checked | it is refused in the same way, although assaytrum gets no header section | [ACT-016](../reference/requirements.md#acting-on-the-results) |
| VERIFIER-022 | unit | The first of these messages, which also gets DKIM2 TEMPERROR | it is checked | it is refused and not deferred | [ACT-009, ACT-016](../reference/requirements.md#acting-on-the-results) |
| VERIFIER-023 | unit | The first of these messages, from an internal network | it arrives | it is accepted without a new field | [ACT-016](../reference/requirements.md#acting-on-the-results), [VFY-002](../reference/requirements.md#checking-mail) |

## Keys in test mode

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| VERIFIER-030 | unit | A message from `alice@sender.test` with SPF `fail`, and a valid DKIM signature of `sender.test` whose key record has `t=y`. The DMARC record has `p=reject`, and the operator has set the action for this policy to reject | it is checked | it is accepted. The Authentication-Results field has `dkim=pass (key in test mode)`, and `dmarc=pass` with the comment `(pass rests on testing keys)` | [VFY-010](../reference/requirements.md#checking-mail), [RFC 9989 §4.4.1](https://www.rfc-editor.org/rfc/rfc9989#section-4.4.1) |
| VERIFIER-031 | unit | A message from a listed network of a cloud ESP, with a From domain and a DKIM signing domain that the operator has listed. The signature is valid, and its key record has `t=y`. The operator has the other mail of this ESP refused | it is checked | it counts as users' mail and is accepted | [VFY-010](../reference/requirements.md#checking-mail), [OUT-002, OUT-006](../reference/requirements.md#users-mail-from-a-cloud-esp) |

## Which checks run

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| VERIFIER-038 | unit | A message with a DKIM2 signature and four header fields. The operator has set `header_field_count` of assaytrum to 4, and then to 3 | it is checked each time | it has no outcome, and then the outcomes `dkim2_permerror` and `dmarc_threat`: each check has the limits of the operator | [Limits](../reference/requirements.md#limits), [DMC-002 of assaytrum](https://github.com/photom/assaytrum/blob/main/docs/reference/design/dmarc.md#author-domain), [Rules for limits](../reference/configuration.md#rules-for-limits) |
| VERIFIER-039 | unit | Each of the 16 ways to turn SPF, DKIM, DKIM2 and DMARC on or off | the settings are checked | they are refused when no check is on, and when DMARC is on without SPF or without DKIM. Otherwise, the verifier milter runs exactly the checks that are on, and SPF stands for both of its checks | [VFY-001, VFY-007](../reference/requirements.md#checking-mail), [Settings that need another setting](../reference/configuration.md#settings-that-need-another-setting), [Rules for each role](../reference/configuration.md#rules-for-each-role) |
| VERIFIER-040 | unit | A message that passes SPF for both identities, DKIM, DKIM2 and DMARC | it is checked | it is accepted with two new fields, which are above all others: one Authentication-Results field and one X-Assaytrum-ID field. The first one begins with `mx.void.test` and has the results of SPF for the HELO name and for MAIL FROM, and those of DKIM, DKIM2 and DMARC | [VFY-001, VFY-003, VFY-007](../reference/requirements.md#checking-mail), [ORG-005](../reference/requirements.md#original-messages) |
| VERIFIER-041 | unit | The same message. The operator has turned off DMARC, then SPF and DMARC, then DKIM and DMARC, and then DKIM2 and the store | it is checked each time | the Authentication-Results field has no result of a check that is off, and the milter asks no DNS question for it | [VFY-001](../reference/requirements.md#checking-mail) |
| VERIFIER-042 | unit | A message from an internal network that would fail each check, with an X-Assaytrum-ID and an X-Assaytrum-Sign field. The operator rejects on every outcome | it arrives | it is accepted without a change. The milter asks no DNS question and writes no store entry | [VFY-002](../reference/requirements.md#checking-mail), [ORG-006](../reference/requirements.md#original-messages), [SIG-030](../reference/requirements.md#signing) |
| VERIFIER-043 | unit | A message with DMARC `fail`, and the DMARC record `v=DMARC1; p=reject; pct=0`. The operator rejects under `reject` and quarantines under `quarantine`. `dmarc_rfc` is `9989`, and then `7489` | it is checked each time | rejected with 5.7.1, and then quarantined, because `pct=0` is the test mode only in RFC 7489 | [VFY-004](../reference/requirements.md#checking-mail), [ACT-008](../reference/requirements.md#acting-on-the-results), [RFC 7489 §6.6.4](https://www.rfc-editor.org/rfc/rfc7489#section-6.6.4) |
| VERIFIER-044 | unit | `dmarc_rfc` is `7489`. A message has the From domain `a.co.test`, a DMARC record there, and a valid DKIM signature of `b.co.test`. SPF fails. The Public Suffix List has the rules `test` and `co.test`, and then only `test` | it is checked with each list | DMARC gives `fail`, and then `pass` | [VFY-004, VFY-006](../reference/requirements.md#checking-mail), [RFC 7489 §3.2](https://www.rfc-editor.org/rfc/rfc7489#section-3.2) |
| VERIFIER-045 | unit | A resolver that notes each question and gives no answer yet | the parts of a message with a DKIM and a DKIM2 signature arrive in turn | the questions of SPF are out before the first header field. Those about the keys of DKIM and DKIM2 and about the DMARC record are out before the first part of the body | [VFY-005](../reference/requirements.md#checking-mail) |
| VERIFIER-046 | unit | SPF records with `include:first.test` for the HELO name and `include:second.test` for the domain of MAIL FROM. The records of these two names include `third.test` and `fourth.test`. The first two answers arrive together between two header fields, and the next two between two parts of the body | the next header field, and then the next part of the body, arrives | the header field sends out the questions about `first.test` and `second.test`, and the part of the body those about `third.test` and `fourth.test` | [VFY-005](../reference/requirements.md#checking-mail) |
| VERIFIER-047 | unit | An empty MAIL FROM, and a HELO name whose SPF record gives `fail`. The operator rejects on SPF `fail` | the message is checked | it is rejected with 5.7.23 and the outcome `spf_fail` | [VFY-007](../reference/requirements.md#checking-mail), [ACT-001](../reference/requirements.md#acting-on-the-results), [RFC 7208 §2.4](https://www.rfc-editor.org/rfc/rfc7208#section-2.4) |
| VERIFIER-048 | unit | The resolver of VERIFIER-045, and a message that has begun | the MTA ends the message early, and the answers arrive after that | each lookup goes on to its answer | [Architecture: The resolver](../explanation/architecture.md#the-resolver), [RSV-006](../reference/requirements.md#dns) |
| VERIFIER-049 | unit | A message from `alice@news.sender.test` with a valid DKIM signature of `mail.sender.test`. DMARC needs the organizational domain of the signature only when the signature is valid, and every other answer has arrived before the end of the message | the message ends | the question about `_dmarc.mail.sender.test` goes out, and DMARC gives `pass` | [VFY-005](../reference/requirements.md#checking-mail), [RFC 9989 §4.10.2](https://www.rfc-editor.org/rfc/rfc9989#section-4.10.2) |

## The highest DKIM2 signature

SPF gives `fail`. The operator rejects on it, and on DKIM2 FAIL.

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| VERIFIER-050 | unit | `void.test` signs a message first. `other.test` changes its Subject field, records the change in a recipe, signs the message after that and sends it. DKIM2 gives PASS, and `Dkim2Result::header_d` is `void.test` | it is checked | it is rejected with 5.7.23 and the outcome `spf_fail`: the highest signature is from `other.test` | [ACT-012](../reference/requirements.md#acting-on-the-results), [THM-007](../reference/threat-model.md#forged-messages-and-results), [ADR 0017](../adr/0017-only-the-highest-dkim2-signature-can-turn-off-the-actions-for-spf-and-dmarc.md) |
| VERIFIER-051 | unit | `other.test` signs a message first, and `void.test` signs it after that. DKIM2 gives PASS, and `Dkim2Result::header_d` is `other.test` | it is checked | it is accepted without an outcome | [ACT-012](../reference/requirements.md#acting-on-the-results) |
| VERIFIER-052 | unit | The messages of VERIFIER-050 and VERIFIER-051, while DNS gives no answer for the key of the first signature. DKIM2 gives TEMPERROR | each is checked | the first one is rejected with 5.7.23. The second one is deferred with 4.7.5, and its only outcome is `dkim2_temperror` | [ACT-018](../reference/requirements.md#acting-on-the-results) |
| VERIFIER-053 | unit | A message whose highest signature has `d=esp.test` and `nd=void.test`, above one of `sender.test`. Only the next signature is missing. In a second message, `other.test` has signed above these two | each is checked | the first one is accepted without an outcome. The second one is rejected, because its highest signature isn't under the arrangement | [ACT-011](../reference/requirements.md#acting-on-the-results) |

## Users' mail

SPF gives `fail`, and DMARC gives `fail` under `p=reject`. The operator rejects on both.

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| VERIFIER-060 | unit | Messages from `alice@void.test` and `alice@news.void.test`, each with a valid DKIM signature of `void.esp.test` | each is checked | each counts as users' mail and is accepted | [OUT-002, OUT-005](../reference/requirements.md#users-mail-from-a-cloud-esp) |
| VERIFIER-061 | unit | Messages with a valid DKIM signature of `void.esp.test` and the From domains `sender.test` and `notvoid.test`. Then messages from `alice@void.test` with a valid signature of `other.esp.test`, with one of `mail.void.esp.test`, and with one of `void.esp.test` that doesn't verify | each is checked | none counts as users' mail, and each is rejected with 5.7.26 | [OUT-002](../reference/requirements.md#users-mail-from-a-cloud-esp) |
| VERIFIER-062 | unit | A message from `alice@brand.test` with a valid DKIM signature of `void.esp.test` | it is checked | it doesn't count as users' mail: only users at the second ESP may use this From domain | [OUT-001, OUT-002](../reference/requirements.md#users-mail-from-a-cloud-esp) |
| VERIFIER-063 | unit | A message from `alice@void.test` with two DKIM signatures of `void.esp.test`. One is valid. DNS has no key for the other one, and then gives no answer for it | it is checked each time | it counts as users' mail both times | [OUT-002, OUT-003](../reference/requirements.md#users-mail-from-a-cloud-esp) |
| VERIFIER-064 | unit | A message from `alice@void.test` with a DKIM signature of `void.esp.test`, for whose key DNS gives no answer | it is checked | it is deferred with 4.7.5, and the only outcome is `users_mail_unknown`. It gets no store entry | [OUT-003](../reference/requirements.md#users-mail-from-a-cloud-esp), [ACT-018](../reference/requirements.md#acting-on-the-results) |
| VERIFIER-067 | unit | A message from `bob@sender.test` with the signature of VERIFIER-064 | it is checked | it is deferred in the same way: OUT-003 looks only at the signing domain | [OUT-003](../reference/requirements.md#users-mail-from-a-cloud-esp) |
| VERIFIER-065 | unit | Messages with the From fields `alice@void.test` and `bob@sender.test`, in this order and the other way round. Each has a valid DKIM signature of `void.esp.test` over its lower From field | each is checked | neither counts as users' mail, and both are rejected with the outcomes `spf_fail` and `dmarc_threat` | [OUT-002](../reference/requirements.md#users-mail-from-a-cloud-esp), [ACT-010](../reference/requirements.md#acting-on-the-results) |
| VERIFIER-068 | unit | A message whose From field is `alice@void.test`, then an LF without a space or a tab after it, and then `X-Other: a`. It has a valid DKIM signature of `void.esp.test` | it is checked | it is handled as in VERIFIER-065: the LF is no fold, so the field can't be read | [OUT-002](../reference/requirements.md#users-mail-from-a-cloud-esp), [HDR-012 of assaytrum](https://github.com/photom/assaytrum/blob/main/docs/reference/design/header-section.md#fields-from-a-milter) |
| VERIFIER-069 | unit | A message with one From field that is as long as `header_section_size` of assaytrum allows, and one with 20 such fields. Then the first message of VERIFIER-060 with 20 nested comments in its From field, for an operator who has set `comment_depth` of assaytrum to 20 | each arrives | the From domain of the first one is `void.test`, and the second one has none. The milter keeps no more of the From fields than `header_section_size` and one byte. The third one counts as users' mail | [OUT-002](../reference/requirements.md#users-mail-from-a-cloud-esp), [Limits of assaytrum](https://github.com/photom/assaytrum/blob/main/docs/reference/design/limits.md#limits-of-a-check-or-a-signing) |
| VERIFIER-066 | unit | The first message of VERIFIER-060, with an X-Assaytrum-Sign field. The operator has turned off DMARC | it is checked | it counts as users' mail. It is accepted and keeps the field | [OUT-002](../reference/requirements.md#users-mail-from-a-cloud-esp), [SIG-030](../reference/requirements.md#signing) |

## Other mail from a cloud ESP

The first ESP has `192.0.2.0/24` in `networks`, and `refuse_other_mail` is on.

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| VERIFIER-070 | unit | A message from `bob@sender.test` that passes each check and has DKIM2 PASS. It comes from `192.0.2.1`, and then from `198.51.100.1` | it is checked each time | refused with 5.7.1 and the outcome `esp_refused`, without a new field or a store entry. Then accepted | [OUT-006](../reference/requirements.md#users-mail-from-a-cloud-esp), [ACT-017](../reference/requirements.md#acting-on-the-results) |
| VERIFIER-071 | unit | The first message of VERIFIER-060 and the first one of VERIFIER-053, both from `192.0.2.1` | each is checked | each is accepted. The second one gets a store entry | [OUT-006](../reference/requirements.md#users-mail-from-a-cloud-esp), [ACT-011](../reference/requirements.md#acting-on-the-results), [ORG-001](../reference/requirements.md#original-messages) |
| VERIFIER-072 | unit | The operator also lists `192.0.2.7` in `internal_networks`. The message of VERIFIER-070 comes from there | it arrives | it is accepted without a check | [VFY-002](../reference/requirements.md#checking-mail) |
| VERIFIER-073 | unit | The texts `192.0.2.0/24`, `192.0.2.7`, `192.0.2.7/32`, `0.0.0.0/0`, `2001:db8::/32`, `::1/128` and `::/0`. Then `192.0.2`, `192.0.2.0/`, `192.0.2.0/33`, `192.0.2.0/+24`, `192.0.2.0/024`, `2001:db8::/129`, `::ffff:192.0.2.0/120`, `192.0.2.1/24` and `2001:db8::1/32` | each is read as a network | the first seven are taken, and the others are not. The last two have bits after the prefix that aren't zero | [Values](../reference/configuration.md#values) |
| VERIFIER-074 | unit | The networks `192.0.2.0/25`, `198.51.100.7` and `2001:db8::/33`. Then `0.0.0.0/0` alone, and `::/0` alone | the milter looks for an address in them | the first list has `192.0.2.0`, `192.0.2.127`, `198.51.100.7`, `2001:db8::` and `2001:db8:7fff::1`. It doesn't have `192.0.2.128`, `198.51.100.6` or `2001:db8:8000::`. The second list has every IPv4 address and no IPv6 address, and the third one is the other way round | [VFY-002](../reference/requirements.md#checking-mail), [OUT-006](../reference/requirements.md#users-mail-from-a-cloud-esp) |
| VERIFIER-075 | unit | The networks `192.0.2.0/24` and `::/0` | the milter looks for `::ffff:192.0.2.1` in each | only the first one has it, because this is the IPv4 address `192.0.2.1` in the form of IPv6 | [VFY-002](../reference/requirements.md#checking-mail), [RFC 4291 §2.5.5.2](https://www.rfc-editor.org/rfc/rfc4291#section-2.5.5.2) |

## Store entries

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| VERIFIER-080 | unit | The message of VERIFIER-040 with an Authentication-Results field of `mx.void.test`, whose body arrives in three parts. The MTA gives the queue ID `4dVq2x1Tz9` | it is checked | the store has one store entry with the reason `pass`. It holds the header fields and the body as they arrived, with the Authentication-Results field that the milter deletes. Its name begins with `mx1.4dVq2x1Tz9.` and is the value of the new X-Assaytrum-ID field | [ORG-001, ORG-002, ORG-003, ORG-005](../reference/requirements.md#original-messages) |
| VERIFIER-081 | unit | A LOCALPASS with a null body recipe from `void.test`, a message under the arrangement, and one under it with a null body recipe from `void.test` | each is checked | each is accepted and gets a store entry. The reasons are `null_body_recipe`, `arrangement`, and `arrangement, null_body_recipe` | [ORG-001](../reference/requirements.md#original-messages), [Store entry: The block](../reference/store-entry.md#the-block) |
| VERIFIER-082 | unit | Messages without DKIM2 fields, with FAIL, with PERMERROR, with TEMPERROR while `dkim2_temperror` is `"accept"`, with a LOCALPASS whose null body recipe is from `trusted.test`, and with one whose null body recipes are from `void.test` and `trusted.test` | each is checked | each is accepted without a store entry and without an X-Assaytrum-ID field | [ORG-001](../reference/requirements.md#original-messages), [ACT-004, ACT-005](../reference/requirements.md#acting-on-the-results) |
| VERIFIER-083 | unit | A message with DKIM2 PASS, and one without DKIM2 fields. Each one arrives with two X-Assaytrum-ID fields | each is checked | these fields are deleted from both messages, and the store entry of the first one has none of them | [ORG-006](../reference/requirements.md#original-messages) |
| VERIFIER-084 | unit | Messages with DKIM2 PASS and SPF `fail`, and with DKIM2 PASS and SPF `temperror`. The operator rejects on SPF `fail` | each is checked | rejected, and then deferred, without a store entry | [ORG-001](../reference/requirements.md#original-messages) |
| VERIFIER-085 | unit | The first message of VERIFIER-084, and an operator that quarantines on SPF `fail` | it is checked | it is quarantined. It gets an Authentication-Results field, an X-Assaytrum-ID field and a store entry | [ORG-001](../reference/requirements.md#original-messages) |
| VERIFIER-086 | unit | A store that can't be written. A message with DKIM2 PASS, and one without DKIM2 fields. `accept_without_store_entry` is off, and then on | each is checked each time | the first message is deferred with 451 4.3.0, and then accepted without an X-Assaytrum-ID field. Its outcome is `store_failed` both times. The second message is accepted without an outcome | [STO-007](../reference/requirements.md#stores) |
| VERIFIER-087 | unit | Two messages with DKIM2 PASS. One has as many bytes as `store_entry_size`, and the other one has one more | each is checked | each is accepted. The first store entry holds the whole message, and the second one only the header fields | [ORG-002](../reference/requirements.md#original-messages), [LIM-001](../reference/requirements.md#limits) |
| VERIFIER-088 | unit | A message with DKIM2 PASS and without a body | it is checked | its store entry is complete, and ends with the empty line after the header fields | [ORG-002](../reference/requirements.md#original-messages), [Store entry: The message](../reference/store-entry.md#the-message) |
| VERIFIER-089 | unit | The operator has no store. The first message of VERIFIER-083 | it is checked | it is accepted without an X-Assaytrum-ID field | [STO-001](../reference/requirements.md#stores), [ORG-006](../reference/requirements.md#original-messages) |

## The milter's own fields

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| VERIFIER-090 | unit | A message from outside with two X-Assaytrum-Sign fields. It isn't users' mail, or a temporary error hides whether it is | the milter picks the fields to delete | both are among them. In the second case, the message is deferred (OUT-003), and nothing happens to its fields | [SIG-030](../reference/requirements.md#signing) |
| VERIFIER-091 | unit | The names `X-Void-ID` and `X-Void-Sign` in `[field_names]`. A message with DKIM2 PASS that has a field with each of these names and with each default name | it is checked and accepted | the two fields with the names of the operator are deleted, and the other two stay. The Assaytrum ID is in a new `X-Void-ID` field | [CFG-007](../reference/requirements.md#configuration) |
| VERIFIER-092 | unit | A message from outside with five Authentication-Results fields. The first, the second and the fourth one have `mx.void.test` | it is checked and accepted | the verifier milter deletes number 4, then number 2, and then number 1 | [Constraints: Order of the header changes](../reference/constraints.md#order-of-the-header-changes) |
| VERIFIER-093 | unit | A message from outside with the fields `authentication-results: mx.void.test; none`, `X-ASSAYTRUM-ID`, `x-assaytrum-sign` and `X-Assaytrum-ID-2` | it is checked and accepted | the first three are deleted, and the last one stays | [VFY-009](../reference/requirements.md#checking-mail), [ORG-006](../reference/requirements.md#original-messages), [SIG-030](../reference/requirements.md#signing), [RFC 5322 §1.2.2](https://www.rfc-editor.org/rfc/rfc5322#section-1.2.2) |
| VERIFIER-094 | unit | Two Authentication-Results fields from outside that are longer than `header_field_size` of assaytrum allows. They begin with `mx.void.test;` and `other.test;` | the message is checked and accepted | the first one is deleted, and the second one stays: what follows the place of the version makes no difference | [VFY-009](../reference/requirements.md#checking-mail) |
| VERIFIER-095 | unit | The names `X-a`, `X-Void-ID` and one of 64 characters. Then `X-`, one of 65 characters, `Void-ID`, `x-Void-ID`, `X-Void ID`, `X-Void:ID` and `X-Vöid` | each is read as a name for `[field_names]` | the first three are taken, and the others are not | [CFG-007](../reference/requirements.md#configuration), [Field names](../reference/configuration.md#field-names), [RFC 5322 §2.2](https://www.rfc-editor.org/rfc/rfc5322#section-2.2) |
| VERIFIER-096 | unit | Two Authentication-Results fields from outside with `other.test`. Before it, one has comments that are nested 256 levels deep, and the other one comments of 257 levels | the message is checked and accepted | the first one stays, and the second one is deleted: assaytrum reads no comments that are nested deeper (`comment_depth`), so the milter can't read the field up to the version | [VFY-009](../reference/requirements.md#checking-mail) |
| VERIFIER-097 | unit | The name `X-Void` for the Assaytrum ID. For the mark, the names `X-Void`, `X-VOID` and `X-Void-2` | each pair is read as `[field_names]` | only the third pair is taken: names that differ only in case name the same field | [CFG-007](../reference/requirements.md#configuration), [Values](../reference/configuration.md#values), [Rules between settings](../reference/configuration.md#rules-between-settings), [RFC 5322 §1.2.2](https://www.rfc-editor.org/rfc/rfc5322#section-1.2.2) |

## Errors and the log

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| VERIFIER-100 | unit | Messages with DKIM2 PASS for which the MTA gives no queue ID, and for which the operating system gives no random bytes. Then a message for which the MTA gives no client IP address, while SPF is on | each is checked | each is deferred with 451 4.3.0 and the outcome `internal_error`, and the store has no store entry for it | [FAI-001](../reference/requirements.md#failures-and-time) |
| VERIFIER-101 | unit | Two messages in one SMTP session. The MTA ends the first one in the middle of its body | the second one is checked | it has its own results, and the store holds nothing of the first one | [FAI-003](../reference/requirements.md#failures-and-time) |
| VERIFIER-102 | unit | DMARC `fail` under a DMARC record with `p=reject; t=y` | the message is checked | it is accepted. What the verifier milter gives to the log has the result of each check with its reason, the outcome `dmarc_fail`, the policy `reject`, the test mode, and the action `accept` | [ACT-006](../reference/requirements.md#acting-on-the-results), [LOG-001](../reference/requirements.md#logs-and-metrics) |
| VERIFIER-103 | unit | A lookup that ends with a panic | the message is checked | the check ends with an error, and has no results that could let the message through | [FAI-001](../reference/requirements.md#failures-and-time) |
| VERIFIER-104 | unit | The first message of VERIFIER-060, and the first one of VERIFIER-065. The operator has turned off DMARC | each is checked | what the verifier milter gives to the log says that the first one is users' mail from `void.test`. The second one isn't users' mail, and has no From domain | [LOG-001](../reference/requirements.md#logs-and-metrics), [OUT-002](../reference/requirements.md#users-mail-from-a-cloud-esp) |

## Every message

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| VERIFIER-110 | property | Any header fields, body and DNS answers, for a message from outside. Its envelope has a client IP address, a HELO name, MAIL FROM and at least one RCPT TO, with any values | it is checked | the verifier milter gives a decision. When it accepts or quarantines the message, exactly one Authentication-Results field has the operator's authserv-id afterwards, and it is above all fields that came with the message | [FAI-001](../reference/requirements.md#failures-and-time), [VFY-003, VFY-009](../reference/requirements.md#checking-mail) |
