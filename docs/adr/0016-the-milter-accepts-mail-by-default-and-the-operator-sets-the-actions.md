# ADR 0016: The milter accepts mail by default, and the operator sets the actions

- Status: Accepted
- Date: 2026-12-28
- Affects: ACT-001 to ACT-003, ACT-005, ACT-013, SIG-008 and SIG-026

## Context

The specifications define the results of a check and leave most decisions about a message to the receiver. draft-12 §13.1 calls it a matter of local policy whether a DKIM2 result has an effect. RFC 9989 §7.4 goes further for DMARC: a receiver MUST NOT reject a message solely because of `p=reject`. Without other knowledge, it MUST treat the message as under `p=quarantine`.

A similar question comes up when a message should get a DKIM2 signature and the signer milter can't add it. [ADR 0018](0018-the-verifier-milter-defers-a-message-when-a-temporary-error-hides-a-result-that-matters.md) covers temporary errors.

## Options considered

For DMARC `fail` under `p=reject`:

- (a) Reject by default.
- (b) Accept by default and write the result into the message. The operator can set another action.

For a LOCALPASS that the operator doesn't trust:

- (c) Always reject.
- (d) The operator sets the action, and the default is to accept.

For a message that can't be signed:

- (e) Send it on without the signature, and log why.
- (f) Refuse it with a 550 reply, so that the sender hears of the failure.

## Decision

Options (b), (d) and (e). The operator can choose option (f) for messages that have a store entry.

Option (a) would break §7.4 for every operator. With option (b), the filter or the mail server behind the milter can use the result, for example to put the message into the spam folder. The milter itself has no quarantine. The operator can also have the MTA quarantine the message.

The operator often does have the other knowledge that §7.4 asks for about its own domains, because it knows which systems send for them. The two DMARC actions can therefore be set separately for these domains (ACT-013).

Option (c) would take from the operator a decision that §13.1 leaves to local policy.

With option (f), a bounce goes to MAIL FROM. Without a store entry, this address can be forged, and the bounce would go to somebody who never sent the message. For this reason, the option covers only messages with a store entry, and none with an empty MAIL FROM.

## Consequences

Positive:

- An operator can first run the milter and read the results, and set actions later.
- An operator can reject forged mail with its own domains and still accept other mail with `p=reject`.

Negative:

- The default alone stops no forged mail.
- An operator that rejects all mail that fails under `p=reject` departs from §7.4. The description of the setting says so.

## References

- [Requirements: Acting on the results](../reference/requirements.md#acting-on-the-results)
- [RFC 9989 §7.4](https://www.rfc-editor.org/rfc/rfc9989#section-7.4)
