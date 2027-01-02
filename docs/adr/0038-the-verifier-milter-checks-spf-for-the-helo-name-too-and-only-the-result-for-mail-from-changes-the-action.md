# ADR 0038: The verifier milter checks SPF for the HELO name too, and only the result for MAIL FROM changes the action

- Status: Accepted
- Date: 2027-01-02
- Affects: VFY-001, VFY-007, LOG-001

## Context

SPF can check two identities, the domain of MAIL FROM and the HELO name. RFC 7208 §2.4 requires the check of MAIL FROM unless the HELO check has already decided about the message. §2.3 recommends the HELO check as well. VFY-001 didn't say which of them the verifier milter makes.

DMARC uses only the result for MAIL FROM (RFC 9989 §4.4.2).

## Options considered

- (a) Check MAIL FROM alone.
- (b) Check both, and write the result for the HELO name only into Authentication-Results and the log.
- (c) Check both, with an action of its own for each.

## Decision

Option (b).

It follows §2.3, and the operator and the filters behind the milter can see both results.

With option (c), a broken DNS of the HELO name could defer a message whose MAIL FROM passes. A setting for such an action can come later without a change for the operators who don't use it.

## Consequences

Positive:

- The verifier milter departs from no recommendation of RFC 7208 about the identities.
- A wrong SPF record of a host name does no harm to the mail of this host.

Negative:

- The HELO check can ask up to 112 more DNS questions for a message. The smallest `dns_question_count` that the configuration file allows already counts them.
- A message can take longer when the DNS of the HELO name answers slowly, at most `dns_time` (LIM-006).
- The operator can't turn off one of the two checks alone.

## References

- [Requirements: Checking mail](../reference/requirements.md#checking-mail)
- [RFC 7208 §2.3: The "HELO" Identity](https://www.rfc-editor.org/rfc/rfc7208#section-2.3) and [§2.4: The "MAIL FROM" Identity](https://www.rfc-editor.org/rfc/rfc7208#section-2.4)
- [RFC 9989 §4.4.2: SPF-Authenticated Identifiers](https://www.rfc-editor.org/rfc/rfc9989#section-4.4.2)
- [assaytrum: DNS questions within the default limits](https://github.com/photom/assaytrum/blob/main/docs/reference/design/limits.md#dns-questions-within-the-default-limits)
