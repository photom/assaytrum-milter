# ADR 0031: The store entry of a large message holds its header fields

- Status: Accepted
- Date: 2026-12-30
- Affects: ORG-002, SIG-008 and LIM-001

## Context

`store_entry_size` limits the size of a stored message (LIM-001). The verifier milter still checks a larger message, and the signer milter may have to add the next DKIM2 signature to it.

A store entry counts only when the original fits the highest Message-Instance (ORG-009). The signer milter finds this out from the header fields of the original. Without them, it can't tell whether the store entry belongs to the message.

## Options considered

- (a) The message gets no store entry.
- (b) The store entry has only its block, without any part of the message.
- (c) The store entry holds the header fields and leaves out the body.

## Decision

Option (c).

We tested what the signer milter can sign with such a store entry, with assaytrum at commit `e65ced9`:

| Change to the message | Recipe | Result |
|---|---|---|
| Subject | For the header fields | Signed |
| Subject, From and body | For the header fields, and a null body recipe | Signed |
| Subject, From and body | Full recipes | assaytrum stops with `RevisionMismatch`, because the old body is missing |

Only a changed body with full recipes needs the body of the original. By default, this is mailing list mail (SIG-009).

With option (b), the signer milter would treat the message as one without a store entry, because ORG-009 fails. Options (a) and (b) therefore have the same result: no large message gets the next signature, and SIG-026 can't refuse it.

## Consequences

Positive:

- A large message gets the next signature when its body didn't change or when its mail type uses null body recipes.
- The operator can have the other large messages refused (SIG-026).

Negative:

- The signer milter needs a second path for an original without a body.

## References

- [Store entry: The message](../reference/store-entry.md#the-message)
- [Requirements: Limits](../reference/requirements.md#limits)
