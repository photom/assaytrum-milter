# ADR 0009: The signer milter recognizes the users' mail by the DKIM result in Authentication-Results

- Status: Accepted
- Date: 2026-12-27
- Affects: OUT-001, OUT-002, OUT-008 and VFY-003

## Context

The operator's users at a cloud ESP send their mail through the first MTA (case 2). The ESP also forwards mail of outside senders on the same way. The signer milter signs only the users' mail in the name of the operator, so it has to tell the two apart. It can't check the signature of the ESP itself, because a filter may have broken it before.

## Options considered

For the sign of users' mail:

- (a) The IP address that the mail comes from.
- (b) A DKIM signature of the ESP, with a signing domain that the ESP uses for this operator alone, together with the From domain.

For the way from the verifier milter to the signer milter:

- (c) A store entry with the results.
- (d) The Authentication-Results field that the verifier milter adds in any case.

For DKIM2 on the users' mail:

- (e) The ESP signs it, and the signer milter removes this signature and signs anew when a filter changed the message.
- (f) The ESP adds no DKIM2 signature, and the signer milter adds the first one.

## Decision

Options (b), (d) and (f).

All customers of an ESP share its IP addresses, so with option (a) another customer could get the signature of the operator.

RFC 8601 defines the field for results that go from one program of an operator to another. With option (d), an operator that doesn't use DKIM2 needs no store, and no mail waits for one.

With option (f), the filter can change the message as it likes before the first DKIM2 signature. The [motivation draft](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-motivation-02#section-2.4.1) expects outgoing gateways to be the "first hop" in this way.

## Consequences

Positive:

- Without DKIM2, the milter needs no store at all.

Negative:

- Anyone can write such a field. The verifier milter has to remove the fields that arrive with the operator's authserv-id (RFC 8601 §5), and mail may reach a listener for relayed mail only through the first MTA (OUT-008).
- When the filter removes the field, the signer milter adds no signature.
- The ESP has to let the operator turn off DKIM2 for the users' mail and keep DKIM.

## References

- [Requirements: Users' mail from a cloud ESP](../reference/requirements.md#users-mail-from-a-cloud-esp)
- [Deployment scenarios with DKIM2, case 2](../explanation/deployment-scenarios-with-dkim2.md#case-2-send-through-a-cloud-esp)
- [RFC 8601](https://www.rfc-editor.org/rfc/rfc8601)
