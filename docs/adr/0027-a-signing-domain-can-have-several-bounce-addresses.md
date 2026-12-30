# ADR 0027: A signing domain can have several bounce addresses

- Status: Accepted
- Date: 2026-12-30
- Affects: SIG-018 and the configuration file

## Context

For changed mail to a cloud mailbox, the signer milter writes an address of the operator into MAIL FROM ([ADR 0013](0013-the-signer-milter-rewrites-mail-from-for-changed-mail-to-cloud-mailboxes-and-uses-nd-only-by-arrangement.md)). Two rules of the draft limit the domain of this address:

- It is the domain of a recipient in the highest signature, or a subdomain of that domain (draft-12 §7.1).
- It is the signing domain, or a subdomain of it (§10.8).

For mail to `bob@eu.company.test`, the address `bounces@company.test` breaks the first rule, because `company.test` is the parent. assaytrum stops the signature with `CustodyBroken`. The address `bounces@eu.company.test` follows both rules, also when the signing domain is `company.test`.

## Options considered

- (a) Each signing domain has one bounce address. An operator with users in `company.test` and in `eu.company.test` sets up two signing domains.
- (b) Each signing domain has a list of bounce addresses.
- (c) The milter makes the address itself, from a fixed name and the domain of the recipient.

## Decision

Option (b).

Option (a) asks for a second signing domain with a key in DNS, only to hold the second address. With option (c), the milter could write an address without a mailbox, and the bounces would be lost.

Several addresses can fit one message. The signer milter takes one in the domain of the recipient before one in a subdomain, and otherwise the first in the file (SIG-018). The order of the signing domains in the file then makes no difference in the usual case, in which each domain has an address of its own.

## Consequences

Positive:

- One signing domain is enough for a domain and its subdomains.

Negative:

- The operator has to list an address for each domain in which its users get mail. When one is missing, changed mail for this domain gets no next signature. The milter can only warn of this ([ADR 0026](0026-the-check-of-the-configuration-file-is-strict.md)).

## References

- [Requirements: The next DKIM2 signature](../reference/requirements.md#the-next-dkim2-signature)
- [Configuration file: Bounce addresses](../reference/configuration.md#bounce-addresses)
