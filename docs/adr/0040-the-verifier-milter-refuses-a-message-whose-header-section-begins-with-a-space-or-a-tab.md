# ADR 0040: The verifier milter refuses a message whose header section begins with a space or a tab

- Status: Accepted
- Date: 2027-01-02
- Affects: ACT-016, [Constraints](../reference/constraints.md#acting-on-the-results)

## Context

The verifier milter puts its Authentication-Results field at the top of the message. When the line below begins with a space or a tab, it continues this field (RFC 5322 §2.2.3). A sender could then add a result of its own, such as ` ; dmarc=pass`. assaytrum reports such a line in `CheckResults::first_line_folded` and leaves the rest to its caller.

Neither MTA hands such a line to a milter as a part of the header section:

| MTA | What it does with a first line that begins with a space or a tab |
|---|---|
| Postfix 3.12-20261223 | `smtpd` writes an empty line in front of it (`src/smtpd/smtpd.c`), so the header section is empty and the line is in the body |
| Sendmail 8.19.0.13 | `isheader` takes no line that begins this way for a header field, so `collect` begins the body with it (`sendmail/headers.c`, `sendmail/collect.c`) |

## Options considered

- (a) Refuse the message with a 550 reply.
- (b) Put another field between the Authentication-Results field and the line.
- (c) Add no Authentication-Results field.

## Decision

Option (a), with the enhanced status code 5.6.0 (RFC 3463 §3.7).

No correct message begins with a space or a tab (RFC 5322 §2.2).

With option (b), the line continues the other field. The message stays broken, and the next system that adds a field at the top has the same problem. With option (c), the signer milter and the filters have no results for the message.

The rule stays although the two MTAs already handle such a line, because another version can act differently.

## Consequences

Positive:

- No sender can write into the Authentication-Results field of the verifier milter.

Negative:

- With Postfix and Sendmail, the rule has no effect, and only a test that calls the milter directly can check it.

## References

- [Requirements: Acting on the results](../reference/requirements.md#acting-on-the-results)
- [RFC 5322 §2.2: Header Fields](https://www.rfc-editor.org/rfc/rfc5322#section-2.2) and [§2.2.3: Long Header Fields](https://www.rfc-editor.org/rfc/rfc5322#section-2.2.3)
- [RFC 3463 §3.7: Message Content or Media Status](https://www.rfc-editor.org/rfc/rfc3463#section-3.7)
- [assaytrum ADR 0129](https://github.com/photom/assaytrum/blob/main/docs/adr/0129-signing-stops-and-a-check-says-so-when-the-first-line-of-the-header-section-starts-with-a-space-or-a-tab.md)
