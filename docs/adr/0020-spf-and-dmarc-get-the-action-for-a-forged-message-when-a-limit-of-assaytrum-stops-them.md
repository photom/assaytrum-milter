# ADR 0020: SPF and DMARC get the action for a forged message when a limit of assaytrum stops them

- Status: Superseded by ADR 0047
- Date: 2026-12-29
- Affects: ACT-001, ACT-010, ACT-015 and OUT-005

## Context

The operator sets actions for SPF `fail` and DMARC `fail` (ACT-001). Three other results needed a rule: SPF `softfail`, SPF `permerror` and DMARC `permerror`.

- For SPF `softfail`, RFC 7208 §8.5 says that a receiver SHOULD NOT reject the message for this result alone.
- SPF `permerror` normally means that the SPF record of the domain is broken. RFC 7208 §8.7 allows rejecting the message with 550 5.5.2. assaytrum also gives this result when it reached one of its own limits.
- assaytrum gives DMARC `permerror` only when it reached a limit.

All checks of a message share the limit `dns_question_count`, so one check can take the questions of another. In assaytrum 0.1.2, a message with a forged From field and 520 selectors in one DKIM2-Signature field used up all 512 questions. DMARC then gave `permerror` in place of `fail`, although the domain had `p=reject`, and so did SPF when its DNS answers came late. The next release of assaytrum limits the number of these selectors, so that its default limits leave each check its questions ([assaytrum ADR 0147](https://github.com/photom/assaytrum/blob/main/docs/adr/0147-a-limit-on-the-signatures-of-all-dkim2-signature-fields-leaves-spf-and-dmarc-their-dns-questions.md)). An operator can still change each limit.

## Options considered

- (a) Accept the message for each of the three results.
- (b) Let the operator also set an action for SPF `permerror`.
- (c) Accept the message for `softfail` and for a `permerror` that comes from a broken SPF record. When SPF or DMARC reached a limit of assaytrum, take the action for a forged message: the one for SPF `fail`, and for DMARC the one for `threat`.

## Decision

Option (c).

With option (a), a sender that makes a check reach a limit gets a forged message past an operator that rejects on `fail`. Option (b) can't tell the two causes of a `permerror` apart. An operator that rejects on it to stop such senders would also refuse good mail from each domain with a mistake in its SPF record.

A broken SPF record doesn't show that a message is forged. The results of assaytrum name the reason of a `permerror`, so the milter knows which of the two it is.

DMARC `permerror` gets the same action as `threat` (ACT-010), because the policy of the domain isn't known in either case. When the From domain is one of the operator's own, its policy doesn't matter: the action that ACT-013 sets for `reject` applies.

## Consequences

Positive:

- A sender gains nothing from a message that reaches a limit.
- A domain with a broken SPF record can still send mail to the operator's users.

Negative:

- When an operator sets the limits too low, good mail can reach them, and it then gets the action for a forged message.
- The operator has no setting to refuse mail because of a broken SPF record.

## References

- [Requirements: Acting on the results](../reference/requirements.md#acting-on-the-results)
- [RFC 7208 §8.5](https://www.rfc-editor.org/rfc/rfc7208#section-8.5) and [§8.7](https://www.rfc-editor.org/rfc/rfc7208#section-8.7)
- [assaytrum: DNS questions within the default limits](https://github.com/photom/assaytrum/blob/main/docs/reference/design/limits.md#dns-questions-within-the-default-limits)
