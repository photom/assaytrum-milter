# ADR 0046: The refusal of other mail from a cloud ESP has the code 5.7.1 and comes before the results of the checks

- Status: Accepted
- Date: 2027-01-02
- Affects: OUT-006, ACT-009, ACT-017

## Context

An operator can have the verifier milter refuse all mail from the networks of a cloud ESP that is neither users' mail nor under an arrangement (OUT-006). The reply is a 550. Two things are open:

- The enhanced status code. ADR 0044 gives one to each check that rejects a message, and this refusal isn't a check.
- The place of the refusal in the order of ACT-009. A message can be refused for this reason and rejected by the actions for SPF, DKIM2 and DMARC at the same time. The sending server sees only one reply, and the first outcome in the log is the one that decided.

Two kinds of senders see this reply. One is another customer of the same ESP. The other is an outside sender whose message a user has forwarded from the mailbox at the ESP. SPF often fails for such a forward, because its MAIL FROM still names the outside sender.

The operator sees the same outcome when its own settings are wrong. If a signing domain is missing in `users_mail.dkim_domains`, the milter refuses the mail of its own users.

## Options considered

For the code:

- (a) 5.7.1, "Delivery not authorized, message refused" (RFC 3463 §3.8). The description names filtering by host as a possible reason.
- (b) 5.7.21, "No acceptable DKIM signature found" (RFC 7372 §3.1).
- (c) 5.7.26, "Multiple authentication checks failed" (RFC 7372 §3.4), when a check rejects the message too.

For the order:

- (d) After SPF, DKIM2 and DMARC, next to the other rule about users' mail (OUT-003).
- (e) Before SPF, DKIM2 and DMARC.

## Decision

Options (a) and (e).

The operator refuses the message because of the network that it comes from, and this is what 5.7.1 describes. Option (b) is for a message with passing signatures of which none is acceptable. It doesn't fit a message without a signature, or a forward with a signature of the right domain and the From field of an outside sender. Option (c) counts checks, and would tell the sender that SPF or DMARC is the reason.

With option (d), a refused forward gets the code and the text of SPF. The outside sender then looks for an error in an SPF record that is correct, and after a change there the next message is refused all the same. No result of a check can help a message that OUT-006 refuses, so the reply names this reason first. An operator with a wrong setting also finds the real reason at the start of the field `outcome` in the log.

The text of the reply says that the server takes only mail of its own users from this service. It is fixed, as ADR 0044 decides for all replies.

## Consequences

Positive:

- The sender and the operator see the reason that they can act on.
- The reply is the same for every message that OUT-006 refuses.

Negative:

- The reply doesn't show that a check failed too. The log lists these outcomes after the first one.
- The reply tells any customer of the ESP that the operator has users there.

## References

- [Requirements: Users' mail from a cloud ESP](../reference/requirements.md#users-mail-from-a-cloud-esp)
- [Requirements: Acting on the results](../reference/requirements.md#acting-on-the-results)
- [RFC 3463 §3.8](https://www.rfc-editor.org/rfc/rfc3463#section-3.8)
- [RFC 7372 §3.1, §3.4](https://www.rfc-editor.org/rfc/rfc7372#section-3.1)
- [ADR 0044](0044-a-rejected-message-gets-the-enhanced-status-code-of-the-check-that-failed-and-a-fixed-text.md) and [ADR 0045](0045-the-verifier-milter-defers-a-message-while-a-temporary-error-hides-that-the-actions-for-spf-and-dmarc-dont-apply.md)
