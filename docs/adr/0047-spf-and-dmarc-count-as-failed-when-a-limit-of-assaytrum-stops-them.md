# ADR 0047: SPF and DMARC count as failed when a limit of assaytrum stops them

- Status: Accepted
- Date: 2027-01-02
- Supersedes: [ADR 0020](0020-spf-and-dmarc-get-the-action-for-a-forged-message-when-a-limit-of-assaytrum-stops-them.md)
- Affects: ACT-001, ACT-008, ACT-010, ACT-013, ACT-015 and OUT-005

## Context

The operator sets actions for SPF `fail` and DMARC `fail` (ACT-001). Three other results need a rule: SPF `softfail`, SPF `permerror` and DMARC `permerror`.

- For SPF `softfail`, RFC 7208 §8.5 says that a receiver SHOULD NOT reject the message for this result alone.
- SPF `permerror` normally means that the SPF record of the domain is broken. RFC 7208 §8.7 allows rejecting the message with 550 5.5.2. assaytrum also gives this result when it reached one of its own limits.
- assaytrum gives DMARC `permerror` only when it reached the limit `dns_question_count`.

All checks of a message share this limit, so one check can take the questions of another, and a sender can write a message that needs many. The default limits of assaytrum leave each check its questions ([assaytrum ADR 0147](https://github.com/photom/assaytrum/blob/main/docs/adr/0147-a-limit-on-the-signatures-of-all-dkim2-signature-fields-leaves-spf-and-dmarc-their-dns-questions.md)), and the milter refuses settings that don't (CFG-006). The rules here are a second barrier.

DMARC can reach the limit at two points:

- While assaytrum looks for the DMARC record, or asks whether the From domain exists. The policy isn't known then.
- After that, while it looks for the organizational domains that it needs to compare the From domain with the domain of SPF or of a DKIM signature. The result then has the policy tag that applied, and the test mode.

## Options considered

For all three results:

- (a) Accept the message.
- (b) Let the operator also set an action for SPF `permerror`.
- (c) Accept the message for `softfail` and for a `permerror` that comes from a broken SPF record. When SPF or DMARC reached a limit of assaytrum, take an action that the operator has set for a failed check.

For a DMARC `permerror` with a known policy, under option (c):

- (d) The action for `threat`, as without a known policy.
- (e) The action for `fail` under this policy.

## Decision

Options (c) and (e).

With option (a), a sender that makes a check reach a limit gets a forged message past an operator that rejects on `fail`. Option (b) can't tell the two causes of a `permerror` apart. An operator that rejects on it to stop such senders would also refuse good mail from each domain with a mistake in its SPF record.

A broken SPF record doesn't show that a message is forged. The results of assaytrum name the reason of a `permerror`, so the milter knows which of the two it is. When the reason is a limit of assaytrum, the message gets the action for SPF `fail`.

For DMARC, option (d) is stricter than the domain asks for. A message from a domain with `p=none` would get the action for `reject`, although the same message with DMARC `fail` is accepted. With option (e), a sender that reaches the limit gets the same action as with `fail`. This includes the test mode (ACT-008) and the actions for the operator's own domains (ACT-013).

Without a known policy, the domain could have `p=reject`. The message then gets the same action as with `threat`, where the policy isn't known either (ACT-010). When the From domain is one of the operator's own, its policy doesn't matter: the action that ACT-013 sets for `reject` applies.

## Consequences

Positive:

- For SPF, and for DMARC once the policy is known, a sender gains nothing from a message that reaches a limit.
- A domain with a broken SPF record can still send mail to the operator's users.
- A domain that asks for no action under DMARC gets none because of a limit that its mail reaches after the policy is known.

Negative:

- Good mail that reaches a limit gets the action for a failed check too.
- Without a known policy, the message gets the action for `threat`. The operator can make this action milder than the one for `fail`, for example with `accept` for `threat` and `reject` for the policy `reject`. A sender then gains something by reaching the limit early.
- The operator has no setting to refuse mail because of a broken SPF record.

## References

- [Requirements: Acting on the results](../reference/requirements.md#acting-on-the-results)
- [RFC 7208 §8.5](https://www.rfc-editor.org/rfc/rfc7208#section-8.5) and [§8.7](https://www.rfc-editor.org/rfc/rfc7208#section-8.7)
- [RFC 9989 §11.5](https://www.rfc-editor.org/rfc/rfc9989#section-11.5)
- [assaytrum: DNS questions within the default limits](https://github.com/photom/assaytrum/blob/main/docs/reference/design/limits.md#dns-questions-within-the-default-limits)
