# Test scenarios: verifier

Scenarios for the module `verifier`, which runs the checks on a message and decides on its store entry and its header fields. [Test scenarios](README.md) explains the columns and the levels.

These scenarios cover VFY-008 to VFY-010 and ACT-016. Those for the other requirements of the module come before its first code.

## Contents

- [Several recipients](#several-recipients)
- [Forged Authentication-Results fields](#forged-authentication-results-fields)
- [A first line that begins with a space or a tab](#a-first-line-that-begins-with-a-space-or-a-tab)
- [Keys in test mode](#keys-in-test-mode)

In these scenarios, the operator's authserv-id is `mx.void.test`.

## Several recipients

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| VERIFIER-001 | unit | A message whose only DKIM2 signature is valid and has `<alice@void.test>` in `rt=`, in a transaction with RCPT TO `<alice@void.test>` and `<hidden@void.test>` | it is checked and accepted | the new Authentication-Results field has `dkim2=fail` without a comment, and `hidden` is nowhere in the added fields | [VFY-008](../reference/requirements.md#checking-mail) |
| VERIFIER-002 | unit | The same message, in a transaction with RCPT TO `<hidden@void.test>` alone | it is checked and accepted | the field has `dkim2=fail` with the comment `(FAIL: DKIM2-Signature i=1 RCPT TO <hidden@void.test> did not match)`, apart from its folds | [VFY-008](../reference/requirements.md#checking-mail), [authres-03 §3.3](https://datatracker.ietf.org/doc/html/draft-gondwana-dkim2-authres-03#section-3.3) |
| VERIFIER-003 | unit | A message with an expired DKIM2 signature that has both recipients in `rt=`, in a transaction with these two recipients | it is checked and accepted | the field has `dkim2=fail` without a comment: the number of recipients decides, and not the reason of the result | [VFY-008](../reference/requirements.md#checking-mail) |

## Forged Authentication-Results fields

| ID | Level | Given | When | Then | Checks |
|---|---|---|---|---|---|
| VERIFIER-010 | unit | A message from outside with four Authentication-Results fields: `mx.void.test; dmarc=pass`, `other.test; spf=pass`, `MX.Void.TEST 1; dkim=pass`, and a comment before `mx.void.test; none` | it is checked and accepted | the first, the third and the fourth field are deleted. The one of `other.test` stays, and the field of the verifier milter is at the top | [VFY-003, VFY-009](../reference/requirements.md#checking-mail), [RFC 8601 §5](https://www.rfc-editor.org/rfc/rfc8601#section-5) |
| VERIFIER-011 | unit | The authserv-id `mx.xn--r8jz45g.test` of the operator, and a message from outside with a field that has `"mx.例え.test"` | it is checked and accepted | the field is deleted | [VFY-009](../reference/requirements.md#checking-mail), [RFC 8601 §5](https://www.rfc-editor.org/rfc/rfc8601#section-5) |
| VERIFIER-012 | unit | Fields from outside with `mx.void.test` and then text that breaks the grammar, such as `mx.void.test; ===` and `mx.void.test; dkim=` | the message is checked and accepted | both are deleted | [VFY-009](../reference/requirements.md#checking-mail) |
| VERIFIER-013 | unit | Fields from outside with the authserv-ids `mx.void.test.other.test`, `amx.void.test` and `void.test` | the message is checked and accepted | all three stay | [VFY-009](../reference/requirements.md#checking-mail) |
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
