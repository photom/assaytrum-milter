# ADR 0034: The operator can set the names of the milter's own header fields, and each name begins with `X-`

- Status: Accepted
- Date: 2026-12-31
- Affects: CFG-007 and the configuration file

## Context

The milter uses two header fields of its own. One carries the Assaytrum ID from the verifier milter to the signer milter ([ADR 0008](0008-the-signer-milter-finds-the-original-by-an-assaytrum-id-with-a-random-part-in-an-x-header-field.md)), and the other marks a message for signing ([ADR 0033](0033-the-operator-can-have-the-signer-milter-sign-only-marked-messages.md)). Operators should be able to choose both names.

DKIM2 leaves some fields out of its hashes: a few named ones such as Received, and all fields whose name begins with `X-` (draft-12 §4).

## Options considered

- (a) Fixed names.
- (b) Any name that RFC 5322 allows.
- (c) A name that begins with `X-`.

## Decision

Option (c), with X-Assaytrum-ID and X-Assaytrum-Sign as the defaults. A name has 3 to 64 characters. With the longest Assaytrum ID, which has 155 characters, the line then stays well below the 998 characters that RFC 5322 §2.1.1 allows.

With option (b), DKIM2 would hash a field with another name. The verifier milter adds the field with the Assaytrum ID to a message that is already signed, so the field would count as a change.

The names are in a shared table, because both milters need them ([ADR 0023](0023-settings-that-both-roles-need-are-in-shared-tables.md)).

## Consequences

Positive:

- The names can follow the rules of the operator.

Negative:

- On two hosts, nothing checks that both files have the same names. When they differ, changed mail goes on without the next DKIM2 signature, and the Assaytrum ID leaves the operator's systems.
- A name can't change without an effect on the messages that are between the two milters at that moment.

## References

- [Requirements: Configuration](../reference/requirements.md#configuration)
- [Configuration file: Field names](../reference/configuration.md#field-names)
- [draft-12 §4](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-spec-12#section-4)
