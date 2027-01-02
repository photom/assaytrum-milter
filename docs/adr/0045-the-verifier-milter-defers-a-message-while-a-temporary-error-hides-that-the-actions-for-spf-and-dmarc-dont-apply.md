# ADR 0045: The verifier milter defers a message while a temporary error hides that the actions for SPF and DMARC don't apply

- Status: Accepted
- Date: 2027-01-02
- Affects: ACT-018, OUT-006

## Context

The actions for SPF and DMARC don't apply to three kinds of messages:

- users' mail from a cloud ESP (OUT-005)
- a message under an arrangement (ACT-011)
- a message with DKIM2 PASS or a trusted LOCALPASS whose highest signature is from the operator (ACT-012)

SPF and DMARC often fail for these messages, although nothing is wrong with them. The verifier milter recognizes them by a DKIM or a DKIM2 signature, and it needs a key from DNS for that. When DNS doesn't answer, it can't tell.

Each check can then ask for something different. The temporary error asks to defer the message, and an operator that rejects on SPF `fail` or DMARC `fail` asks to reject it. ACT-009 puts reject first, because a retry can't help a message that is rejected anyway. This reason is wrong here: at the next try, the key is there, and the actions for SPF and DMARC no longer apply.

An example: the operator rejects on SPF `fail`, and its SPF record doesn't name the cloud ESP. A user sends a message through the ESP, and the lookup of the ESP's DKIM key fails for a moment. With the order of ACT-009 alone, the user gets a bounce for a good message.

## Options considered

- (a) Reject the message, as ACT-009 says.
- (b) Defer each message for which a key couldn't be looked up, whatever SPF and DMARC say.
- (c) Defer the message when the domains of the signature say that it may be one of the three kinds. Otherwise, follow ACT-009.

## Decision

Option (c).

Option (a) loses good mail whenever the DNS has a short failure. With option (b), a forged message comes back several times, although no retry can change its result.

For option (c), the verifier milter reads the domains of a signature that it couldn't check. For users' mail, this is the signing domain of a DKIM signature (OUT-003). For the other two kinds, it is the signing domain and the `nd=` of the highest DKIM2 signature. These values aren't proven. They only decide whether the message is deferred, and never that it is accepted.

An operator can choose to accept messages with DKIM2 TEMPERROR (ACT-004). The actions for SPF and DMARC then apply to them. Without them, a sender could write the operator's signing domain into the highest signature and a domain with broken DNS into another one, and the milter would accept the message.

The refusal of OUT-006 follows the same rule. It also depends on whether a message is users' mail or under an arrangement.

## Consequences

Positive:

- A short DNS failure doesn't make the operator's own mail bounce.

Negative:

- A sender of forged mail can name such domains and get a 451 in place of a 550 reply. The message still doesn't get through.
- When the DNS of the signing domain stays broken, the sending server gives up later than it would after a 550 reply.

## References

- [Requirements: Acting on the results](../reference/requirements.md#acting-on-the-results)
- [Requirements: Users' mail from a cloud ESP](../reference/requirements.md#users-mail-from-a-cloud-esp)
- [ADR 0017](0017-only-the-highest-dkim2-signature-can-turn-off-the-actions-for-spf-and-dmarc.md) and [ADR 0018](0018-the-verifier-milter-defers-a-message-when-a-temporary-error-hides-a-result-that-matters.md)
