# ADR 0018: The verifier milter defers a message when a temporary error hides a result that matters

- Status: Accepted
- Date: 2026-12-29
- Affects: ACT-004, ACT-007 to ACT-009, ACT-014 and OUT-003

## Context

When DNS doesn't answer, a check ends with a temporary error, which is neither a pass nor a fail. The verifier milter can defer the message with a 451 reply, and the sending server then tries again later. It can also accept the message without a clear result. RFC 7208 §8.6 allows both for SPF, and RFC 9989 §4.10.1 for DMARC. For DKIM2, draft-12 §13.3 names the reply 451 4.7.5.

## Options considered

For DKIM2 TEMPERROR:

- (a) Always defer.
- (b) Defer by default. The operator can choose to accept.
- (c) Take the action that the operator set for DKIM2 FAIL.

For SPF `temperror` and DMARC `temperror`:

- (d) Always defer.
- (e) Always accept.
- (f) Defer when a `fail` would be quarantined or rejected, and accept otherwise. For DMARC, this means a `fail` under the same effective policy.

## Decision

Options (b) and (f).

A message with DKIM2 TEMPERROR can still pass at the next try. Only then does it get a store entry, and without one the signer milter can't add the next signature. With option (c) and the default action, the verifier milter would accept the message at once and lose this chance. Option (a) goes too far the other way: when the DNS of a signing domain stays broken, the sending server gives up and returns the message, although the operator would accept a DKIM2 FAIL.

For SPF and DMARC, an operator that accepts a `fail` gains nothing from a delay, which rules out option (d). An operator that rejects a `fail` can't use option (e), because a forged message would get past the check while DNS doesn't answer. For DMARC, a sender can even cause the temporary error on purpose.

A temporary error of a DKIM signature from a listed signing domain always defers the message (OUT-003). Without this result, the signer milter couldn't recognize the users' mail ([ADR 0009](0009-the-signer-milter-recognizes-the-users-mail-by-the-dkim-result-in-authentication-results.md)).

When the outcomes of one message ask for different actions, the order is reject, defer, quarantine, accept. A retry can't help a message that is rejected anyway, but it can give a clear result to one that would be quarantined.

## Consequences

Positive:

- With the default actions, a DNS failure delays only mail with DKIM2 and mail with a DKIM signature from a listed signing domain (OUT-003).

Negative:

- When the DNS of a signing domain stays broken and the operator keeps the default, mail with DKIM2 from there is returned to its sender.
- An operator that acts on SPF `fail` also defers a message with SPF `temperror` when DMARC passes for it. When the DNS of the MAIL FROM domain stays broken, the sending server gives up and returns the message.
- A message that is accepted with DKIM2 TEMPERROR has no store entry, so it can't get the next signature.

## References

- [Requirements: Acting on the results](../reference/requirements.md#acting-on-the-results)
- [RFC 7208 §8.6](https://www.rfc-editor.org/rfc/rfc7208#section-8.6)
- [RFC 9989 §4.10.1](https://www.rfc-editor.org/rfc/rfc9989#section-4.10.1)
