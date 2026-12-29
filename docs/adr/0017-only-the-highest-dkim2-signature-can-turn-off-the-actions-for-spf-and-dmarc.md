# ADR 0017: Only the highest DKIM2 signature can turn off the actions for SPF and DMARC

- Status: Accepted
- Date: 2026-12-28
- Affects: ACT-012

## Context

The cloud ESP of the operator's users can forward mail of outside senders through the first MTA, and sign it with a key for the operator's domain (scenario 2.4). SPF can fail for such a message when the operator's SPF record doesn't name the ESP. DMARC can fail when the operator's filter changed the message on its way in, because this breaks the DKIM signature of the outside sender. An operator that rejects on these results would refuse its own users' forwards.

When DKIM2 gives PASS or a trusted LOCALPASS and the operator signed the message, the actions for SPF and DMARC therefore shouldn't apply.

## Options considered

- (a) Any DKIM2 signature of the message is from a signing domain of the operator.
- (b) The highest DKIM2 signature is from a signing domain of the operator.

## Decision

Option (b).

With option (a), a stranger could use an old signature of the operator. Anyone who gets a signed message from the operator can change its Subject or Reply-To field, record the change in a recipe, sign the message and send it back. DKIM2 gives PASS for it, and the DMARC action wouldn't stop it.

In scenario 2.4, the ESP adds the highest signature with the operator's domain, so option (b) covers this mail.

## Consequences

Positive:

- A stranger can't get around the SPF and DMARC actions with a message that the operator once signed.

Negative:

- When another system signs the message after the ESP, the actions apply again.

## References

- [Requirements: Acting on the results](../reference/requirements.md#acting-on-the-results)
- [Deployment scenarios with DKIM2, scenario 2.4](../explanation/deployment-scenarios-with-dkim2.md#24-send-mail-that-the-esp-forwards-and-signs)
