# ADR 0008: The signer milter finds the original by an Assaytrum ID with a random part, in an `X-` header field

- Status: Accepted
- Date: 2026-12-26
- Affects: ORG-001 to ORG-007 and STO-001

## Context

A list or a filter can change a message between the verifier milter and the signer milter, which often run on different hosts. Before the signer milter adds the next DKIM2 signature, it has to know two things:

- whether the message was fully verified when it arrived (draft-12 §12)
- how to get the earlier version back (§12.1)

The verifier milter therefore writes a store entry with the results and the original into a directory or into S3-compatible storage. The signer milter needs a name to find this store entry again. A queue ID alone isn't enough: Postfix uses its short queue IDs again by default (`enable_long_queue_ids = no`), and several MTAs can share one store.

## Options considered

For the name of a store entry:

- (a) The MTA-ID and the queue ID.
- (b) The MTA-ID, the queue ID and a random part.

For the header field that carries the name:

- (c) `X-Assaytrum-ID`.
- (d) A name without `X-`, as RFC 6648 §3 recommends for new names.

For the messages to store:

- (e) Every message, with its ID in the stored copy.
- (f) Only messages that the signer milter may sign again, as they arrived, with the ID beside the message.

## Decision

Options (b), (c) and (f).

With option (a), two messages can have the same name on one host. Somebody could also guess the name of another message. A random part of 128 bits rules out both. The first two parts stay, because they help an operator to find the message in the log of the MTA.

DKIM2 leaves `X-*` fields out of its hashes (§4). A field without `X-` would be a part of them, so it would count as a change of the message. This is the reason to depart from the SHOULD NOT of RFC 6648.

Without an arrangement, a message that didn't pass must not be signed again (§12), so it needs no store entry. The original has to stay as it arrived, or its hashes no longer fit.

## Consequences

Positive:

- The signer milter finds every change by itself, so the operator doesn't have to describe what a list or a filter does.
- The two milters need no connection to each other.

Negative:

- Both milters have to reach the store, which holds whole messages (PRT-001 to PRT-003).
- The list software and the filter have to keep the field. Without it, the signer milter can't add the next signature (SIG-008).
- The verifier milter has to remove every X-Assaytrum-ID field that a message arrives with, and the signer milter has to remove the field before the message leaves (ORG-006).

## References

- [Requirements: Original messages](../reference/requirements.md#original-messages)
- [RFC 6648 §3](https://www.rfc-editor.org/rfc/rfc6648#section-3)
