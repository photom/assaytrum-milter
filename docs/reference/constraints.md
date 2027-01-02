# Constraints

What assaytrum-milter has to do because of assaytrum, the milter protocol and the mail servers around it. IDs such as TIM-001 are [requirements of assaytrum](https://github.com/photom/assaytrum/blob/main/docs/reference/design/README.md#requirements), and each one links to the section that states it.

## Contents

- [What the milter does](#what-the-milter-does)
- [What the milter supplies to assaytrum](#what-the-milter-supplies-to-assaytrum)
- [Settings](#settings)
- [From the callbacks to assaytrum](#from-the-callbacks-to-assaytrum)
- [Acting on the results](#acting-on-the-results)
- [Order of the header changes](#order-of-the-header-changes)
- [Added header fields and the next hop](#added-header-fields-and-the-next-hop)

## What the milter does

- It signs with DKIM and DKIM2.
- It verifies SPF, DKIM, DKIM2 and DMARC.
- It deletes Authentication-Results fields that claim to be its own, have an unknown version or can't be read up to there ([VFY-009](requirements.md#checking-mail), [AR-005, AR-008](https://github.com/photom/assaytrum/blob/main/docs/reference/design/authentication-results.md#reading-a-field)).

It depends on the published `assaytrum` crate, never on its internals.

## What the milter supplies to assaytrum

| What | How | From |
|---|---|---|
| Answers to DNS questions | The resolver of the milter ([RSV-001](requirements.md#dns)) | [STR-003](https://github.com/photom/assaytrum/blob/main/docs/reference/design/input-and-output.md#all-io-goes-through-the-caller) |
| The verification time | The time at which the message was received | [TIM-001](https://github.com/photom/assaytrum/blob/main/docs/reference/design/input-and-output.md#the-verification-time) |
| A signer | It signs with the keys of the milter | [SGN-001](https://github.com/photom/assaytrum/blob/main/docs/reference/design/signers.md#the-signer) |
| Answers to public suffix questions, in RFC 7489 mode | From the Public Suffix List ([VFY-006](requirements.md#checking-mail)). The milter parses it with its own code ([ADR 0019](../adr/0019-the-milter-reads-the-public-suffix-list-with-its-own-code.md)), and takes a new list without a restart | [DMC-010](https://github.com/photom/assaytrum/blob/main/docs/reference/design/dmarc.md#public-suffixes) |
| The ID of the message | The queue ID of the MTA, so that the log of the MTA, the log of the milter and the events of assaytrum join on one ID | [TRC-014](https://github.com/photom/assaytrum/blob/main/docs/reference/trace-format.md#events) |

## Settings

| Rule | Reason | From |
|---|---|---|
| The milter doesn't offer the switch that turns off time checks | On live mail, an expired signature that still passes makes a replay easier | [TIM-002](https://github.com/photom/assaytrum/blob/main/docs/reference/design/dkim.md#time-checks) |
| Full traces are off by default, and an operator can turn them on | A trace can hold addresses and the contents of header fields | [TRC-006](https://github.com/photom/assaytrum/blob/main/docs/reference/trace-format.md#what-a-trace-holds) |
| Each Authentication-Results result has its `reason` with traces off too | The `reason` comes from the typed result, not from the trace | [AR-002](https://github.com/photom/assaytrum/blob/main/docs/reference/design/authentication-results.md#the-field) |

## From the callbacks to assaytrum

| miltertrum | assaytrum | From |
|---|---|---|
| A header field, with LF between folded lines and its leading space | A header field in the LF form, with nothing removed | [STR-008](https://github.com/photom/assaytrum/blob/main/docs/reference/design/header-section.md#fields-from-a-milter) |
| `SMFIC_BODY`, at most 65,535 bytes with CRLF line endings | One body chunk. The milter frees its memory when the command ends, unless it keeps the message ([STO-009](requirements.md#stores)) | [STR-001, STR-007](https://github.com/photom/assaytrum/blob/main/docs/reference/design/input-and-output.md#input) |
| `SMFIC_BODYEOB` | The end of the message, also when no `SMFIC_BODY` came before it | [CHK-001](https://github.com/photom/assaytrum/blob/main/docs/reference/design/lifecycle.md#a-check-from-start-to-end) |

The milter always requests `ProtocolOptions::HEADER_LEADING_SPACE` from miltertrum, which negotiates `SMFIP_HDR_LEADSPC` ([miltertrum ADR 0020](https://github.com/photom/miltertrum/blob/main/docs/adr/0020-protocol-options-are-a-fixed-handler-method-and-close-when-missing.md)).

- Without the option, the MTA removes one leading space from each value. The milter then can't tell `From: x` from `From:x`, and can't always rebuild the field for `simple` header canonicalization.
- With the option, the MTA stores the value of an added field as the milter gives it. The milter therefore asks assaytrum for fields whose value starts with the space ([STR-009](https://github.com/photom/assaytrum/blob/main/docs/reference/design/input-and-output.md#output)).
- The option needs version 6 of the milter protocol. When the MTA doesn't offer it, miltertrum closes the connection.

## Acting on the results

assaytrum reports results and acts on nothing ([GEN-006](https://github.com/photom/assaytrum/blob/main/docs/reference/design/input-and-output.md#output)), so the milter decides what happens to a message.

| Rule | Reason | From |
|---|---|---|
| When DMARC gives `temperror`, the milter defers the message if it would quarantine or reject a DMARC `fail` under the same policy. It accepts the message when the policy is `none`. When the policy isn't known, it defers the message if the operator acts on `fail` at all ([ACT-007, ACT-008](requirements.md#acting-on-the-results)). It never reports `temperror` as a pass | The sending server tries again, and the check can finish once DNS answers. A sender can also cause `temperror` on purpose, and would get past a milter that rejects on `fail` and accepts on `temperror`. A milter that accepts a `fail` gains nothing from a delay | [DMC-013](https://github.com/photom/assaytrum/blob/main/docs/reference/design/dmarc.md#unfinished-results), [ADR 0134](https://github.com/photom/assaytrum/blob/main/docs/adr/0134-dmarc-gives-temperror-when-spf-or-dkim-had-a-temporary-error-at-a-domain-that-could-align.md), [Handle DMARC temporary errors](https://github.com/photom/assaytrum/blob/main/docs/how-to/handle-dmarc-temporary-errors.md) |
| When SPF or DMARC gives `permerror` because it reached a limit of assaytrum, the milter doesn't treat the message as one with a broken DNS record. It takes an action that the operator has set for a failed check ([ACT-010, ACT-015](requirements.md#acting-on-the-results)) | A sender can use up the DNS questions of a check on purpose. The limits of assaytrum prevent this with their default values, and the milter refuses settings that would allow it ([CFG-006](requirements.md#configuration)). The action is a second barrier | [SAF-002](https://github.com/photom/assaytrum/blob/main/docs/reference/design/limits.md#dns-questions-within-the-default-limits), [THR-033](https://github.com/photom/assaytrum/blob/main/docs/reference/design/threat-model.md#threats) |
| When a domain tests its DMARC policy, the milter picks the action by the policy one level below the published one ([ACT-008](requirements.md#acting-on-the-results)) | assaytrum reports the published policy and the test mode, and computes no lower policy | [DMC-007](https://github.com/photom/assaytrum/blob/main/docs/reference/design/dmarc.md#policy-tag-and-test-mode), [ADR 0020](https://github.com/photom/assaytrum/blob/main/docs/adr/0020-test-modes-are-reported-and-the-caller-decides-what-they-mean.md), [Handle DMARC test modes](https://github.com/photom/assaytrum/blob/main/docs/how-to/handle-dmarc-test-modes.md#find-the-policy-the-domain-owner-asks-for) |
| When a DKIM key is in test mode, its signature counts like any other ([VFY-010](requirements.md#checking-mail)) | assaytrum verifies such a signature, reports the flag, and leaves to its caller what RFC 6376 §3.6.1 means for the message | [DKV-009](https://github.com/photom/assaytrum/blob/main/docs/reference/design/dkim.md#results), [ADR 0020](https://github.com/photom/assaytrum/blob/main/docs/adr/0020-test-modes-are-reported-and-the-caller-decides-what-they-mean.md) |
| Where a rule asks for the highest DKIM2 signature ([ACT-011, ACT-012, ACT-018](requirements.md#acting-on-the-results)), the milter never uses `Dkim2Result::header_d` | This is the `d=` of the signature with `i=1` (authres-03 §3.2.1). When `void.test` signs a message first and `other.test` signs it after that, DKIM2 gives PASS and `header_d` is `void.test`. With this value, anyone could change a signed message of the operator, send it back, and get around the actions for SPF and DMARC ([THM-007](threat-model.md#forged-messages-and-results)) | [AR-004](https://github.com/photom/assaytrum/blob/main/docs/reference/design/authentication-results.md#dkim2) |
| Before the milter adds an Authentication-Results field, it reads `CheckResults::first_line_folded`. When the value is `Some(true)`, the milter refuses the message ([ACT-016](requirements.md#acting-on-the-results)). The value is `None` when only SPF is turned on, and the milter then looks at the first line itself | That line starts with a space or a tab, so it would become part of the field above it (RFC 5322 §2.2.3). A sender can add a result with it, such as ` ; dmarc=pass` | [AR-007](https://github.com/photom/assaytrum/blob/main/docs/reference/design/header-section.md#a-first-line-that-starts-with-white-space), [ADR 0129](https://github.com/photom/assaytrum/blob/main/docs/adr/0129-signing-stops-and-a-check-says-so-when-the-first-line-of-the-header-section-starts-with-a-space-or-a-tab.md) |
| Before the milter writes the DKIM2 result of a message with several recipients, it sets `Dkim2Result::text` to `None` ([VFY-008](requirements.md#checking-mail)) | The text can hold the address of a recipient that the others don't know about | [AR-004](https://github.com/photom/assaytrum/blob/main/docs/reference/design/authentication-results.md#comments), [ADR 0117](https://github.com/photom/assaytrum/blob/main/docs/adr/0117-a-dkim2-result-other-than-pass-carries-a-text-and-its-authentication-results-comment-shows-it-in-ascii-up-to-400-characters.md) |

## Order of the header changes

To delete a field, the milter gives its name and its number among the fields of this name, counted from 1 at the top. Postfix and Sendmail compare names without regard to case, and their numbers differ after a change:

| Rule | Reason |
|---|---|
| The milter deletes fields of the same name from the highest number down | After a deletion, Postfix counts only the fields that are left (`cleanup_milter.c`), and Sendmail still counts the deleted one (`milter.c`). The numbers below the deleted field are the same in both |
| It deletes fields before it adds new ones | A new field at the top counts as number 1 of its name in both. The milter would otherwise delete its own field and keep a forged one |

Both give the milter the name of a field without spaces or tabs before the colon, which the obsolete syntax allows (RFC 5322 §4.5).

## Added header fields and the next hop

An added header field goes to the MTA in one packet. Neither Sendmail nor Postfix limits the size of that packet, and Postfix stores the field without cutting it. The limits apply at the server that receives the mail next ([miltertrum: Headers and body](https://github.com/photom/miltertrum/blob/main/docs/reference/milter-protocol.md#headers-and-body)):

| Next hop | Limit | What happens to a larger field |
|---|---|---|
| Postfix with a milter | 60,000 bytes for each header field | Postfix cuts it, and a signature in it or over it fails |
| Sendmail | `MaxHeadersLength`, 32,768 bytes by default for all header fields together | Sendmail rejects the message |

These limits belong to the next hop. The milter can only check the length of each field before it adds it, and decide what to do with a field that the next hop is likely to cut or reject. DKIM2 fields can grow to such sizes, because their recipes can hold earlier header fields and body lines.
