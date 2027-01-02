# Test scenarios: action

Scenarios for the module `action`, which picks the action for a message from the results of its checks. [Test scenarios](README.md) explains the columns and the levels.

## Contents

- [Without an action of the operator](#without-an-action-of-the-operator)
- [SPF and DKIM2](#spf-and-dkim2)
- [Null body recipes](#null-body-recipes)
- [DMARC](#dmarc)
- [The operator's own domains](#the-operators-own-domains)
- [Messages under an arrangement](#messages-under-an-arrangement)
- [The operator's signature at the top](#the-operators-signature-at-the-top)
- [Users' mail](#users-mail)
- [Other mail from a cloud ESP](#other-mail-from-a-cloud-esp)
- [Temporary errors](#temporary-errors)
- [Temporary errors that hide who signed](#temporary-errors-that-hide-who-signed)
- [Several outcomes](#several-outcomes)
- [Replies](#replies)
- [Every combination](#every-combination)

The module gets these values, and needs neither a message nor DNS:

- the results of assaytrum for SPF, DKIM2 and DMARC
- the signing domain and the `nd=` of the highest DKIM2 signature
- whether the message is users' mail (OUT-002), or whether a temporary error hides this (OUT-003)
- whether it comes from a network of a cloud ESP whose other mail the operator has refused (OUT-006)
- whether the first line of its header section begins with a space or a tab (ACT-016)
- the settings

Unless a scenario has other values:

- The operator has the signing domain `void.test`, trusts the null body recipes of `trusted.test`, and accepts on every outcome. It defers a message with DKIM2 TEMPERROR, which is the default.
- It has an arrangement with a cloud ESP, in which `forwards.signing_domains` is `esp.test` and `forwards.nd` is `void.test`.
- The message isn't users' mail, and doesn't come from a network whose other mail the operator has refused. The highest DKIM2 signature has `d=other.test` and no `nd=`. The results that the scenario doesn't name are no outcomes.

"SPF" means the result for MAIL FROM (VFY-007). "Rejects on SPF `fail`" means that the operator has set this action for it. "Rejected with 5.7.23" stands for a 550 reply with this enhanced status code, and "deferred with 4.7.5" for a 451 reply.

## Without an action of the operator

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| ACTION-001 | unit | No action is set. Nine messages have SPF `fail`, an SPF `permerror` because the check reached `dns_question_count`, DKIM2 FAIL, DKIM2 PERMERROR, a LOCALPASS with a null body recipe from `other.test`, DMARC `fail` under `p=quarantine`, DMARC `fail` under `p=reject`, DMARC `threat`, and DMARC `permerror` without a known policy | the action for each is picked | each message is accepted. The outcomes are `spf_fail`, `spf_limit`, `dkim2_fail`, `dkim2_permerror`, `dkim2_untrusted`, `dmarc_fail`, `dmarc_fail`, `dmarc_threat` and `dmarc_permerror` | [ACT-001, ACT-003, ACT-006](../reference/requirements.md#acting-on-the-results) |
| ACTION-002 | unit | Every action is to reject. The messages have SPF `none`, `neutral`, `pass` and `softfail`, DKIM2 NONE and PASS, and DMARC `pass`, `none` and not applied | the action for each is picked | each message is accepted without an outcome | [ACT-001](../reference/requirements.md#acting-on-the-results), [RFC 7208 §8.5](https://www.rfc-editor.org/rfc/rfc7208#section-8.5) |
| ACTION-003 | unit | Every action is to reject. SPF gives `permerror` because of a syntax error, two SPF records, an eleventh term with a DNS lookup, too many lookups without an answer, and too many MX records, each in the record of the domain and in a record that it includes | the action for each is picked | each message is accepted without an outcome: these SPF records are broken | [ACT-001, ACT-015](../reference/requirements.md#acting-on-the-results), [RFC 7208 §4.6.4](https://www.rfc-editor.org/rfc/rfc7208#section-4.6.4) |
| ACTION-004 | unit | Every action is to reject, and the operator has turned off the checks of SPF, DKIM2 and DMARC | the action is picked | the message is accepted without an outcome | [VFY-001](../reference/requirements.md#checking-mail) |
| ACTION-005 | unit | The operator rejects on SPF `fail`. The HELO name gives `fail`, `temperror` and a `permerror` from a limit of assaytrum, and MAIL FROM gives `pass` | the action for each is picked | each message is accepted without an outcome | [VFY-007](../reference/requirements.md#checking-mail) |

## SPF and DKIM2

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| ACTION-010 | unit | SPF `fail`, and an operator that quarantines on it, and then one that rejects | the action is picked | quarantined, and then rejected with 5.7.23. The outcome is `spf_fail` both times | [ACT-001, ACT-002, ACT-017](../reference/requirements.md#acting-on-the-results), [RFC 7372 §3.2](https://www.rfc-editor.org/rfc/rfc7372#section-3.2) |
| ACTION-011 | unit | The same two operators. The check of SPF reached `dns_question_count`, at the first record and then in a record that it includes | the action is picked | quarantined, and then rejected with 5.7.24. The outcome is `spf_limit` each time | [ACT-015, ACT-017](../reference/requirements.md#acting-on-the-results), [RFC 7372 §3.2](https://www.rfc-editor.org/rfc/rfc7372#section-3.2) |
| ACTION-012 | unit | An operator that rejects on DKIM2 FAIL and quarantines on PERMERROR, and then one that does the opposite. Messages with FAIL, with PERMERROR because of a syntax error, and with PERMERROR because of a limit of assaytrum | the action for each is picked | each result gets its own action, also when a limit is the reason. A rejection has 5.7.20, and the outcomes are `dkim2_fail` and `dkim2_permerror` | [ACT-001, ACT-017](../reference/requirements.md#acting-on-the-results), [draft-12 §13.3](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-spec-12#section-13.3) |

## Null body recipes

The operator rejects on an untrusted LOCALPASS.

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| ACTION-020 | unit | LOCALPASS with null body recipes from `trusted.test`, from `void.test`, and from both | the action for each is picked | each message is accepted without an outcome | [ACT-005](../reference/requirements.md#acting-on-the-results) |
| ACTION-021 | unit | LOCALPASS with null body recipes from `other.test`, from `trusted.test` and `other.test`, and from `news.trusted.test` | the action for each is picked | each is rejected with 5.7.1 and the outcome `dkim2_untrusted`. One recipe from another domain is enough, and a subdomain is another domain | [ACT-005, ACT-017](../reference/requirements.md#acting-on-the-results) |
| ACTION-022 | unit | The operator also trusts `bücher.test` and `ΒΌΛΟΣ.test`. LOCALPASS with null body recipes from `Trusted.TEST`, from `xn--bcher-kva.test`, and from the A-label of `βόλος.test` | the action is picked | accepted without an outcome. A capital sigma at the end of a label stands for `ς`, also when another label follows | [ACT-005](../reference/requirements.md#acting-on-the-results), [Configuration file: Values](../reference/configuration.md#values) |
| ACTION-023 | unit | LOCALPASS with a null body recipe from a signing domain for which assaytrum gives no lookup form | the action is picked | rejected with 5.7.1 and the outcome `dkim2_untrusted`: no domain that the operator trusts can have this name | [ACT-005](../reference/requirements.md#acting-on-the-results) |

## DMARC

The From domain is `sender.test`. The operator quarantines on DMARC `fail` under `quarantine` and rejects under `reject`, unless the row has other actions.

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| ACTION-030 | unit | DMARC `fail` under `p=reject`, `sp=reject`, `np=reject` and `p=Reject`, and then under `p=quarantine`, `sp=quarantine` and `np=quarantine` | the action for each is picked | the first four are rejected with 5.7.1, and the other three are quarantined. The outcome is `dmarc_fail` | [ACT-001, ACT-008, ACT-017](../reference/requirements.md#acting-on-the-results), [RFC 9989 §7.2](https://www.rfc-editor.org/rfc/rfc9989#section-7.2) |
| ACTION-031 | unit | DMARC `fail` in test mode, which comes from `t=y`, or from `pct=0` in RFC 7489 mode. The policy is `p=reject`, and then `p=quarantine` | the action for each is picked | quarantined, and then accepted without an outcome, for both ways to set the test mode | [ACT-008](../reference/requirements.md#acting-on-the-results), [RFC 9989 §4.7](https://www.rfc-editor.org/rfc/rfc9989#section-4.7), [RFC 7489 §6.6.4](https://www.rfc-editor.org/rfc/rfc7489#section-6.6.4) |
| ACTION-032 | unit | The operator rejects under `quarantine` and accepts under `reject`. DMARC `fail` under `p=reject` with `t=y` | the action is picked | rejected with 5.7.1: the effective policy picks the setting | [ACT-008](../reference/requirements.md#acting-on-the-results) |
| ACTION-033 | unit | DMARC `fail` under `p=none`, and under a policy tag that is invalid | the action for each is picked | each message is accepted without an outcome | [ACT-008](../reference/requirements.md#acting-on-the-results), [RFC 9989 §4.10.1](https://www.rfc-editor.org/rfc/rfc9989#section-4.10.1) |
| ACTION-034 | unit | No action for `threat` is set. DMARC `threat`, and DMARC `permerror` without a known policy | the action for each is picked | each is rejected with 5.7.1. The outcomes are `dmarc_threat` and `dmarc_permerror` | [ACT-010](../reference/requirements.md#acting-on-the-results) |
| ACTION-035 | unit | The operator quarantines on `threat`. DMARC `threat`, and DMARC `permerror` without a known policy | the action for each is picked | both are quarantined | [ACT-010](../reference/requirements.md#acting-on-the-results) |
| ACTION-036 | unit | No action for `threat` is set. DMARC `permerror` under `p=reject`, `p=reject` with `t=y`, `p=quarantine`, `p=quarantine` with `t=y`, `p=none`, and a policy tag that is invalid | the action for each is picked | the first is rejected with 5.7.1, the next two are quarantined, and the other three are accepted. The outcome is `dmarc_permerror` each time | [ACT-008, ACT-010](../reference/requirements.md#acting-on-the-results), [ADR 0047](../adr/0047-spf-and-dmarc-count-as-failed-when-a-limit-of-assaytrum-stops-them.md) |
| ACTION-037 | unit | Messages with the From domains `news.sender.test` and `no.sender.test`. The DMARC record of the first one has `p=reject; t=y`. The second one doesn't exist, and the record of `sender.test` has `p=none; sp=quarantine; np=reject`. SPF passes for `sender.test`. `dns_question_count` goes from 1 up to what the check needs | the result of each check is read | each DMARC `permerror` has no known policy, or the published one of the record that applies: `reject` in test mode for the first message, and `reject` for the second. Both cases occur for the first message | [ACT-010](../reference/requirements.md#acting-on-the-results) |

## The operator's own domains

Only the actions in the row are set.

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| ACTION-040 | unit | For its own domains, the operator rejects under `reject` and quarantines under `quarantine`. DMARC `fail` under both policies, with the From domains `void.test`, `news.void.test`, `notvoid.test` and `sender.test` | the action for each is picked | the first two domains get the actions for own domains. Mail from the other two is accepted with the outcome `dmarc_fail` | [ACT-013](../reference/requirements.md#acting-on-the-results) |
| ACTION-041 | unit | The operator also has the signing domain `bücher.test`, and rejects under `reject` for its own domains. DMARC `fail` under `p=reject`, with the From domains `VOID.test` and `news.xn--bcher-kva.test` | the action for each is picked | both are rejected with 5.7.1 | [ACT-013](../reference/requirements.md#acting-on-the-results), [Configuration file: Values](../reference/configuration.md#values) |
| ACTION-042 | unit | The operator rejects under `reject`, and accepts this for its own domains. DMARC `fail` under `p=reject`, with the From domains `void.test` and `sender.test`. Then the same without a setting for its own domains | the action for each is picked | at first, the message from `void.test` is accepted and the other one rejected. Without the setting, both are rejected | [ACT-013](../reference/requirements.md#acting-on-the-results) |
| ACTION-043 | unit | The operator rejects under `reject` for its own domains, and quarantines on `threat`. DMARC `permerror` without a known policy, with the From domains `void.test` and `sender.test`, and with one that isn't known, and DMARC `threat` | the action for each is picked | the first is rejected with 5.7.1, and the other three are quarantined | [ACT-010, ACT-013](../reference/requirements.md#acting-on-the-results) |
| ACTION-044 | unit | The operator rejects on `threat` and quarantines under `reject`, without a setting for its own domains. DMARC `permerror` without a known policy, with the From domain `void.test` | the action is picked | rejected with 5.7.1, as for any other From domain | [ACT-010, ACT-013](../reference/requirements.md#acting-on-the-results) |
| ACTION-045 | unit | The operator quarantines under `quarantine` for its own domains, and rejects on `threat`. DMARC `permerror` under `p=quarantine`, with the From domains `void.test` and `sender.test` | the action for each is picked | the first is quarantined, and the second is accepted. The outcome is `dmarc_permerror` each time | [ACT-010, ACT-013](../reference/requirements.md#acting-on-the-results) |

## Messages under an arrangement

The operator rejects on every outcome. SPF gives `fail`, and DMARC gives `fail` under `p=reject`.

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| ACTION-050 | unit | DKIM2 FAIL, because only the next signature is missing. A second cloud ESP has the arrangement of `cloud.test` with `nd=news.void.test`. The highest signature has `d=esp.test` and `nd=void.test`, and then `d=Cloud.test` and `nd=News.void.test` | the action for each is picked | each message is accepted without an outcome | [ACT-011](../reference/requirements.md#acting-on-the-results), [draft-12 §12.3](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-spec-12#section-12.3), [scenario 2.8](../explanation/deployment-scenarios-with-dkim2.md#28-send-mail-that-the-esp-forwards-with-nd) |
| ACTION-051 | unit | The same, with a null body recipe from `void.test`, and then with one from `other.test` | the action for each is picked | the first is accepted without an outcome. The second is rejected with 5.7.1, and its only outcome is `dkim2_untrusted` | [ACT-005, ACT-011](../reference/requirements.md#acting-on-the-results), [scenario 2.9](../explanation/deployment-scenarios-with-dkim2.md#29-forward-a-message-that-the-gateway-changed-before) |
| ACTION-052 | unit | The same arrangements and the same result. The highest signature has `d=esp.test` and `nd=news.void.test`, and then `d=mail.esp.test` and `nd=void.test` | the action for each is picked | each is rejected, and `dkim2_fail` is one of the outcomes: the two domains have to be in the same arrangement, and a subdomain of a signing domain isn't in it | [ACT-011](../reference/requirements.md#acting-on-the-results) |
| ACTION-053 | unit | DKIM2 FAIL, because a hash doesn't match. The highest signature has `d=esp.test` and `nd=void.test` | the action is picked | rejected, and `dkim2_fail` is one of the outcomes: the arrangement excuses only the missing signature | [ACT-011](../reference/requirements.md#acting-on-the-results) |

## The operator's signature at the top

The operator rejects on SPF `fail`, on DMARC `fail` under `reject` and on an untrusted LOCALPASS. SPF gives `fail`, and DMARC gives `fail` under `p=reject`.

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| ACTION-060 | unit | DKIM2 PASS, and then LOCALPASS with a null body recipe from `trusted.test`. The highest signature has `d=void.test`, and then `d=VOID.test` | the action for each is picked | each message is accepted without an outcome | [ACT-012](../reference/requirements.md#acting-on-the-results), [scenario 2.4](../explanation/deployment-scenarios-with-dkim2.md#24-send-mail-that-the-esp-forwards-and-signs) |
| ACTION-061 | unit | DKIM2 PASS, and then LOCALPASS with a null body recipe from `trusted.test`. The highest signature has `d=other.test`, above one of `void.test`, and then `d=news.void.test`, which is no signing domain of the operator | the action for each is picked | each is rejected with 5.7.26 | [ACT-012](../reference/requirements.md#acting-on-the-results), [ADR 0017](../adr/0017-only-the-highest-dkim2-signature-can-turn-off-the-actions-for-spf-and-dmarc.md) |
| ACTION-062 | unit | LOCALPASS with a null body recipe from `other.test`. The highest signature has `d=void.test` | the action is picked | rejected with 5.7.26 and the outcomes `spf_fail`, `dkim2_untrusted` and `dmarc_fail` | [ACT-005, ACT-012](../reference/requirements.md#acting-on-the-results) |
| ACTION-063 | unit | DKIM2 FAIL and PERMERROR, which the operator accepts. The highest signature has `d=void.test` | the action for each is picked | each is rejected with 5.7.26: a signature that isn't proven turns nothing off | [ACT-012](../reference/requirements.md#acting-on-the-results) |
| ACTION-064 | unit | `other.test` signs a message first, and `sender.test` signs it after that. DNS gives the key of the first signature, and then no answer for it. In a second message, the signature of `sender.test` has `nd=void.test` | the results are read | the highest signature has `d=sender.test` each time, and only the one of the second message has an `nd=` | [ACT-011, ACT-012](../reference/requirements.md#acting-on-the-results), [Constraints: Acting on the results](../reference/constraints.md#acting-on-the-results) |
| ACTION-065 | unit | A message without DKIM2 fields, one with a broken DKIM2-Signature field, and one that DKIM2 doesn't check. Then a signature whose `d=`, and one whose `nd=`, is no domain name that can be compared | the results are read | the first four messages have no highest signature, and the one of the last message has no `nd=`. Neither name is then one that the operator has set | [ACT-011, ACT-012](../reference/requirements.md#acting-on-the-results) |

## Users' mail

The operator rejects on every outcome.

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| ACTION-070 | unit | Users' mail with SPF `fail`, `temperror` and a `permerror` from a limit of assaytrum, and with DMARC `fail` under `p=reject`, `temperror` and `permerror` | the action for each is picked | each message is accepted without an outcome | [OUT-005](../reference/requirements.md#users-mail-from-a-cloud-esp) |
| ACTION-071 | unit | Users' mail with SPF `fail` and DKIM2 FAIL | the action is picked | rejected with 5.7.20, and the only outcome is `dkim2_fail` | [OUT-005](../reference/requirements.md#users-mail-from-a-cloud-esp), [ACT-001](../reference/requirements.md#acting-on-the-results) |
| ACTION-072 | unit | A temporary error hides whether the message is users' mail. SPF gives `fail`, and DMARC gives `fail` under `p=reject` | the action is picked | deferred with 4.7.5, and the only outcome is `users_mail_unknown` | [OUT-003](../reference/requirements.md#users-mail-from-a-cloud-esp), [ACT-018](../reference/requirements.md#acting-on-the-results) |
| ACTION-073 | unit | The same, with DKIM2 FAIL | the action is picked | rejected with 5.7.20 and the outcomes `dkim2_fail` and `users_mail_unknown`: this action also applies to users' mail, so a retry can't help | [OUT-003, OUT-005](../reference/requirements.md#users-mail-from-a-cloud-esp), [ACT-009, ACT-018](../reference/requirements.md#acting-on-the-results) |

## Other mail from a cloud ESP

The message comes from a network of a cloud ESP whose other mail the operator has refused. It isn't users' mail, and isn't under an arrangement.

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| ACTION-074 | unit | No action is set, and no check has an outcome. In a second message, DKIM2 gives PASS, and the highest signature has `d=void.test` | the action for each is picked | each is rejected with 5.7.1, and the only outcome is `esp_refused` | [OUT-006](../reference/requirements.md#users-mail-from-a-cloud-esp), [ACT-017](../reference/requirements.md#acting-on-the-results), [RFC 3463 §3.8](https://www.rfc-editor.org/rfc/rfc3463#section-3.8) |
| ACTION-075 | unit | The same settings. One message is users' mail. Another one is under an arrangement, and has DKIM2 FAIL only because the next signature is missing | the action for each is picked | each message is accepted without an outcome | [OUT-006](../reference/requirements.md#users-mail-from-a-cloud-esp), [ACT-011](../reference/requirements.md#acting-on-the-results) |
| ACTION-076 | unit | The operator rejects on SPF `fail` and on DMARC `fail` under `reject`. Both results | the action is picked | rejected with 5.7.1 and the outcomes `esp_refused`, `spf_fail` and `dmarc_fail`. The text names neither SPF nor DMARC | [ACT-009, ACT-017](../reference/requirements.md#acting-on-the-results), [ADR 0046](../adr/0046-the-refusal-of-other-mail-from-a-cloud-esp-has-the-code-5-7-1-and-comes-before-the-results-of-the-checks.md) |
| ACTION-077 | unit | DKIM2 TEMPERROR, and the highest signature has `d=esp.test` and `nd=void.test`, and then `d=void.test`. In a third message, a temporary error hides whether it is users' mail | the action for each is picked | each is deferred with 4.7.5. The only outcome is `dkim2_temperror` for the first two, and `users_mail_unknown` for the third | [ACT-018](../reference/requirements.md#acting-on-the-results), [OUT-003](../reference/requirements.md#users-mail-from-a-cloud-esp) |
| ACTION-078 | unit | DKIM2 TEMPERROR, and the highest signature has `d=other.test`. In a second message, it has `d=esp.test` and `nd=void.test`, and `dkim2_temperror` is set to `"accept"` | the action for each is picked | each is rejected with 5.7.1 and the outcomes `esp_refused` and `dkim2_temperror` | [ACT-004, ACT-009, ACT-018](../reference/requirements.md#acting-on-the-results) |

## Temporary errors

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| ACTION-080 | unit | DKIM2 TEMPERROR, without a setting, and then with `dkim2_temperror` set to `"accept"` | the action is picked | deferred with 4.7.5, and then accepted. The outcome is `dkim2_temperror` both times | [ACT-004](../reference/requirements.md#acting-on-the-results), [draft-12 §13.3](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-spec-12#section-13.3) |
| ACTION-081 | unit | SPF `temperror`. The operator accepts, quarantines and rejects on SPF `fail` | the action for each is picked | accepted, and then deferred twice with 4.7.24. The outcome is `spf_temperror` each time | [ACT-014](../reference/requirements.md#acting-on-the-results), [RFC 7372 §3.2](https://www.rfc-editor.org/rfc/rfc7372#section-3.2) |
| ACTION-082 | unit | DMARC `temperror` under `p=reject`. The operator quarantines under `reject` only, rejects under `reject` only, and rejects under `quarantine` only | the action for each is picked | deferred twice with 4.4.3, and then accepted. The outcome is `dmarc_temperror` each time | [ACT-007, ACT-008](../reference/requirements.md#acting-on-the-results) |
| ACTION-083 | unit | DMARC `temperror` under `p=reject` with `t=y`. The operator rejects under `quarantine` only, and then under `reject` only | the action for each is picked | deferred with 4.4.3, and then accepted | [ACT-007, ACT-008](../reference/requirements.md#acting-on-the-results) |
| ACTION-084 | unit | DMARC `temperror` with an undetermined policy tag, and because the DMARC record couldn't be read. The operator rejects under `quarantine` only, under `reject` only, and under neither | the action for each is picked | deferred twice with 4.4.3, and then accepted | [ACT-007](../reference/requirements.md#acting-on-the-results) |
| ACTION-085 | unit | One operator rejects under `reject` for its own domains only, and another one quarantines under `quarantine` for them only. DMARC `temperror` under the policy that has this action, and then with an undetermined policy tag, each with the From domains `void.test` and `sender.test` | the action for each is picked | the messages from `void.test` are deferred with 4.4.3, and the others are accepted | [ACT-007, ACT-013](../reference/requirements.md#acting-on-the-results) |
| ACTION-086 | unit | DMARC `temperror` under `p=none`. The operator rejects under both policies | the action is picked | accepted with the outcome `dmarc_temperror` | [ACT-007, ACT-008](../reference/requirements.md#acting-on-the-results) |

## Temporary errors that hide who signed

DKIM2 gives TEMPERROR. The operator rejects on SPF `fail` and on DMARC `fail` under `reject`. SPF gives `fail`, and DMARC gives `fail` under `p=reject`.

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| ACTION-090 | unit | The highest signature has `d=void.test`. In a second message, it has `d=esp.test` and `nd=void.test` | the action for each is picked | each is deferred with 4.7.5, and the only outcome is `dkim2_temperror` | [ACT-018](../reference/requirements.md#acting-on-the-results) |
| ACTION-091 | unit | The highest signature has `d=other.test`. In a second message, it has `d=other.test` and `nd=void.test`, and in a third one, assaytrum gives no domains for it | the action for each is picked | each is rejected with 5.7.26 and the outcomes `spf_fail`, `dmarc_fail` and `dkim2_temperror`: no retry turns these actions off | [ACT-009, ACT-018](../reference/requirements.md#acting-on-the-results) |
| ACTION-092 | unit | The two messages of ACTION-090, and `dkim2_temperror` set to `"accept"` | the action for each is picked | each is rejected with 5.7.26 and the outcomes `spf_fail`, `dmarc_fail` and `dkim2_temperror` | [ACT-004, ACT-018](../reference/requirements.md#acting-on-the-results) |

## Several outcomes

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| ACTION-100 | unit | The operator rejects on SPF `fail`. SPF `fail` and DKIM2 TEMPERROR | the action is picked | rejected with 5.7.23 and the outcomes `spf_fail` and `dkim2_temperror` | [ACT-009](../reference/requirements.md#acting-on-the-results) |
| ACTION-101 | unit | The operator quarantines on SPF `fail`. SPF `fail` and DKIM2 TEMPERROR | the action is picked | deferred with 4.7.5 and the outcomes `dkim2_temperror` and `spf_fail` | [ACT-009](../reference/requirements.md#acting-on-the-results) |
| ACTION-102 | unit | The operator quarantines on DKIM2 FAIL. SPF `fail`, DKIM2 FAIL, and DMARC `fail` under `p=reject` | the action is picked | quarantined with the outcomes `dkim2_fail`, `spf_fail` and `dmarc_fail` | [ACT-006, ACT-009](../reference/requirements.md#acting-on-the-results) |
| ACTION-103 | unit | The operator rejects on SPF `fail`, on DKIM2 FAIL, and on DMARC `fail` under `reject`. Each pair of these results, and all three | the action for each is picked | each is rejected with 5.7.26 | [ACT-017](../reference/requirements.md#acting-on-the-results), [RFC 7372 §3.4](https://www.rfc-editor.org/rfc/rfc7372#section-3.4), [RFC 7372 §4](https://www.rfc-editor.org/rfc/rfc7372#section-4) |
| ACTION-104 | unit | The operator rejects on DMARC `fail` under `reject` and accepts SPF `fail`. Both results | the action is picked | rejected with 5.7.1: only DMARC asks to reject the message | [ACT-017](../reference/requirements.md#acting-on-the-results) |
| ACTION-105 | unit | The operator rejects on SPF `fail` and under both DMARC policies. SPF, DKIM2 and DMARC give a temporary error | the action is picked | deferred with 4.7.24 and the outcomes `spf_temperror`, `dkim2_temperror` and `dmarc_temperror` | [ACT-009, ACT-014](../reference/requirements.md#acting-on-the-results) |
| ACTION-106 | unit | The first header line begins with a space. No action is set, and no check has an outcome. In a second message, SPF gives `fail`, on which the operator rejects, DKIM2 gives TEMPERROR, and OUT-006 covers the network | the action for each is picked | each is rejected with 5.6.0. The only outcome of the first one is `first_line_folded`. The second one has the outcomes `first_line_folded`, `esp_refused`, `spf_fail` and `dkim2_temperror`, and its text names neither SPF nor the origin | [ACT-016](../reference/requirements.md#acting-on-the-results), [RFC 3463 §3.7](https://www.rfc-editor.org/rfc/rfc3463#section-3.7) |

## Replies

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| ACTION-110 | unit | Each outcome that rejects or defers a message, and each group of outcomes that gives 5.7.26. The results hold an SPF explanation, the text of the DKIM2 result, and the domains `sender.test` and `void.test` | the reply is made | the text names each check that the code stands for, as `SPF`, `DKIM`, `DKIM2` or `DMARC`. The one for `esp_refused` names none, and says that the server takes only mail of its own users from this service. The one for `first_line_folded` names the first header line. The text is the same for other domains, and holds neither the explanation nor the text of the result | [ACT-017](../reference/requirements.md#acting-on-the-results), [RFC 9989 §7.2](https://www.rfc-editor.org/rfc/rfc9989#section-7.2) |
| ACTION-111 | property | Each outcome and each action | the reply is made | a rejected message has 550 and a code 5.7.x, or 5.6.0 when the first header line begins with a space or a tab. A deferred one has 451 and a code 4.x.x. An accepted or quarantined message has no reply. The text is printable ASCII in one line | [ACT-002, ACT-017](../reference/requirements.md#acting-on-the-results), [RFC 5321 §4.2](https://www.rfc-editor.org/rfc/rfc5321#section-4.2) |

## Every combination

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| ACTION-120 | property | Any results, any domains of the highest signature, any answer whether the message is users' mail, whether OUT-006 covers its network and whether its first header line begins with a space or a tab, and any actions | the action is picked | the first outcome has the action that is picked, and no later one has an action that comes before it in the order of ACT-009. Without an outcome, the message is accepted | [ACT-006, ACT-009](../reference/requirements.md#acting-on-the-results) |
| ACTION-121 | property | The same, where the operator accepts on every outcome and refuses no other mail of an ESP, `dkim2_temperror` is `"accept"`, the first header line is correct, and no temporary error hides whether the message is users' mail | the action is picked | the message is accepted | [ACT-003, ACT-004](../reference/requirements.md#acting-on-the-results) |
| ACTION-122 | property | Results in which SPF gives `fail`, and an operator that rejects on it | the action is picked | the message is accepted or quarantined only when it is users' mail, when it is under an arrangement, or when the highest signature is a proven one of the operator | [ACT-011, ACT-012](../reference/requirements.md#acting-on-the-results), [OUT-005](../reference/requirements.md#users-mail-from-a-cloud-esp) |
