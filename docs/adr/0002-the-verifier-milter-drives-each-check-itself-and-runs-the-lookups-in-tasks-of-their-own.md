# ADR 0002: The verifier milter drives each check itself and runs the lookups in tasks of their own

- Status: Accepted
- Date: 2026-12-28
- Affects: the modules `verifier` and `dns`

## Context

miltertrum calls the program once for each step of a message, and one connection never runs two calls at the same time. A check of assaytrum takes the envelope, the header fields and the body one after the other, and hands out its DNS questions after each of them. An answer can lead to further questions, for example with `include` in SPF.

The questions of SPF are known before the header fields arrive, and those of DKIM, DKIM2 and DMARC before the body. DNS questions go out as soon as they are known, while the body still arrives (VFY-005).

## Options considered

- (a) The verifier milter drives the check. In each call, it gives the check the new input and the DNS answers that have arrived, and starts a lookup for each new question.
- (b) The function `drive_check` of assaytrum, which asks a resolver and gives the check the answers.

## Decision

Option (a). Each lookup is a task of its own and goes on between the calls. At the end of the message, the verifier milter waits for the answers that are still missing.

`drive_check` borrows the check until no question is open. With option (b), either the MTA would have to wait with the body, or the lookups would start only at the end of the message.

## Consequences

Positive:

- The time for DNS and the time in which the body arrives overlap.
- A lookup belongs to no message, so several messages can wait for the same one (RSV-006).

Negative:

- The verifier milter needs code that matches answers with questions across the calls of a connection.
- When a message ends early, its lookups go on. Their answers only help later messages through the cache.

## References

- [Architecture: A message in the verifier milter](../explanation/architecture.md#a-message-in-the-verifier-milter)
- [assaytrum: The life of a check](https://github.com/photom/assaytrum/blob/main/docs/reference/design/lifecycle.md)
