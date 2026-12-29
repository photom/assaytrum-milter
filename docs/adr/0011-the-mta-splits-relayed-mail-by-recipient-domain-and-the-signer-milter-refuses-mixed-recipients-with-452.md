# ADR 0011: The MTA splits relayed mail by recipient domain, and the signer milter refuses mixed recipients with 452

- Status: Accepted
- Date: 2026-12-28
- Affects: SIG-013 and SIG-018 to SIG-020

## Context

The recipients of one message can need different MAIL FROM addresses. For a cloud mailbox, the signer milter may write a new one (SIG-018). For a mailbox at another mail system, the old one may have to stay (SIG-025). A transaction has only one MAIL FROM, and a milter can't split a transaction. Only an MTA can.

## Options considered

- (a) The MTA sends relayed mail with one recipient in each transaction.
- (b) The MTA doesn't split. The first recipient decides, and the signer milter refuses each recipient that needs something else with a 452 reply.
- (c) The MTA has a route for each kind of recipient domain, and so a transaction for each. The 452 reply of option (b) only catches mixed recipients that still arrive.

## Decision

Option (c).

Option (a) turns a message with ten recipients into ten messages, also at the next hop. The operator would have more traffic and could run into the rate limits of other systems. With option (c), ten recipients in one domain still get one message.

Option (b) alone needs no setting in the MTA, but it delays mail. Postfix waits at least five minutes by default before it tries again.

The 452 reply is only for relayed mail. Own mail never needs a new MAIL FROM, and a mail program would show its user the 452 as an error.

A mailing list is different. Its subscribers are normally in neither To nor Cc, and `rt=` would show their addresses to each other (SIG-007). It therefore needs one recipient in each transaction (SIG-013).

## Consequences

Positive:

- The milter causes only as many transactions as there are kinds of recipient domains.
- A mistake in the routes of the MTA delays mail, but gives no message a wrong MAIL FROM.

Negative:

- The operator keeps the recipient domains in two places, the routes of the MTA and the settings of the milter. A how-to guide shows both.
- The signer milter decides before it sees the header fields, so mixed recipients get a 452 reply also for a message without DKIM2.

## References

- [Requirements: Recipients](../reference/requirements.md#recipients)
- [Deployment scenarios with DKIM2: Rewrite MAIL FROM](../explanation/deployment-scenarios-with-dkim2.md#rewrite-mail-from)
