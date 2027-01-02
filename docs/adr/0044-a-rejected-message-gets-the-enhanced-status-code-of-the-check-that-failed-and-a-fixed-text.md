# ADR 0044: A rejected message gets the enhanced status code of the check that failed, and a fixed text

- Status: Accepted
- Date: 2027-01-02
- Affects: ACT-002, ACT-014, ACT-017

## Context

When the verifier milter rejects or defers a message, it gives the MTA a reply code, an enhanced status code and a text. The sending server sees all three. After a 550 reply, it usually writes them into a bounce for the sender.

The documents behind the checks name these codes:

| Result | Code | Source |
|---|---|---|
| SPF `fail` | 5.7.1 | RFC 7208 §8.4 |
| SPF `fail` | 5.7.23, in place of 5.7.1 | RFC 7372 §3.2 |
| SPF `temperror` | 4.4.3 | RFC 7208 §8.6 |
| SPF `temperror` and `permerror` | 4.7.24 and 5.7.24, in place of 4.4.3 and 5.5.2 | RFC 7372 §3.2 |
| DKIM2 signatures that are missing or don't verify | 5.7.x. The text names 5.7.20 as an example | draft-12 §13.3 |
| DMARC `fail` | 5.7.1, in an example with the word `DMARC` in the text | RFC 9989 §7.2 |
| More than one check failed | 5.7.26 | RFC 7372 §3.4, §4 |

RFC 7372 is newer than RFC 7208 and updates it.

## Options considered

For the code:

- (a) 5.7.1 for every rejected message.
- (b) The code for the check that failed, and 5.7.26 when several failed.

For the text:

- (c) The reason from assaytrum, and for SPF `fail` also the explanation that the domain publishes.
- (d) A fixed text that names the check.

## Decision

Options (b) and (d).

Software for mailing lists removes addresses that no longer exist. RFC 7372 §4 explains that it needs the codes to tell such an address from a message that failed a check. Option (a) hides this difference.

Two results have no code of their own in these documents:

- DKIM2 PERMERROR gets 5.7.20, as FAIL does. In both cases, no DKIM2 signature makes the message acceptable.
- An untrusted LOCALPASS gets 5.7.1. Its signatures are valid, and the operator has decided to refuse the message.

5.7.26 counts only the checks whose action rejects the message. An operator that accepts SPF `fail` and rejects DMARC `fail` refuses a message for DMARC alone, and the reply says so.

With option (c), the text could hold data that a stranger controls, or that not everyone may see. The reason of a DKIM2 result can name a recipient that the message hides ([ADR 0117 of assaytrum](https://github.com/photom/assaytrum/blob/main/docs/adr/0117-a-dkim2-result-other-than-pass-carries-a-text-and-its-authentication-results-comment-shows-it-in-ascii-up-to-400-characters.md)). The explanation of an SPF record comes from the owner of the domain in MAIL FROM. RFC 7208 §6.2 lets the receiver decide whether to use it.

## Consequences

Positive:

- The administrator of the sending server sees which check to look at, and programs can read it from the code.
- No text from a message or from DNS gets into a reply.

Negative:

- The sender doesn't learn the exact reason. The operator finds it in the log by the queue ID.
- A sender of forged mail also learns which check refused it. RFC 9989 §7.2 names this risk.
- The registered text of 5.7.20 speaks of DKIM signatures. Only the text of the reply says that DKIM2 failed.

## References

- [Requirements: Acting on the results](../reference/requirements.md#acting-on-the-results)
- [RFC 7372 §3](https://www.rfc-editor.org/rfc/rfc7372#section-3) and [§4](https://www.rfc-editor.org/rfc/rfc7372#section-4)
- [RFC 7208 §6.2](https://www.rfc-editor.org/rfc/rfc7208#section-6.2), [§8.4](https://www.rfc-editor.org/rfc/rfc7208#section-8.4) and [§8.6](https://www.rfc-editor.org/rfc/rfc7208#section-8.6)
- [RFC 9989 §7.2](https://www.rfc-editor.org/rfc/rfc9989#section-7.2)
- [draft-12 §13.3](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-spec-12#section-13.3)
