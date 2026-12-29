# ADR 0014: A forward gets a signature only with DKIM2, and the MTAs write its MAIL FROM

- Status: Accepted
- Date: 2026-12-28
- Affects: SIG-016, SIG-021 to SIG-023 and SIG-025

## Context

The operator forwards received mail to other mail systems, for example when an alias leads there. Such a next hop checks the message again. With DKIM2, the new recipient doesn't match the signature of the outside sender, so the next hop gives FAIL unless the operator adds another signature. That signature needs a MAIL FROM in a domain of the operator (draft-12 §10.8).

Hardly any domain checks DKIM2 yet, and the drafts give an MTA no way to learn which ones do.

## Options considered

For forwards without DKIM2:

- (a) Each forward gets a DKIM signature of the operator.
- (b) Forwards get none.

For the MAIL FROM of forwards with DKIM2:

- (c) The signer milter rewrites it.
- (d) The MTAs rewrite it for domains on a list of the operator. The list names the domains that support DKIM2, and a domain that isn't on it counts as one that doesn't.
- (e) As option (d), but a domain that isn't on the list counts as one that supports DKIM2.
- (f) An SRS program rewrites it for every forward.

## Decision

Options (b) and (d). An operator that wants no list can use option (f). The milter has no setting for this: it signs a forward when MAIL FROM is empty or in a domain of the operator, and otherwise adds nothing.

A signature as in option (a) has little effect. DMARC compares the signing domain with the From domain, and the From field of a forward names the outside sender. The signature also has a risk: a message with a forged From field of the operator's domain would then pass DMARC.

A forward with DKIM2 needs the new MAIL FROM whether a filter changed the message or not, so a system in front of the signer milter can write it. Mail to cloud mailboxes is different ([ADR 0013](0013-the-signer-milter-rewrites-mail-from-for-changed-mail-to-cloud-mailboxes-and-uses-nd-only-by-arrangement.md)). Option (c) would also not save the MTAs the list. They have to split the recipients by it in any case, because a transaction has only one MAIL FROM ([ADR 0011](0011-the-mta-splits-relayed-mail-by-recipient-domain-and-the-signer-milter-refuses-mixed-recipients-with-452.md)).

With option (e), nearly every forward with DKIM2 would get a new MAIL FROM today. The operator would get the bounces and gain almost nothing. With option (d), the operator starts with a few domains and tests each one. When most domains support DKIM2, the operator can turn the list around.

A forward that gets the next DKIM2 signature also gets a DKIM signature, for next hops that don't check DKIM2 (SIG-021).

Mailing list mail is no forward in this sense. The list software writes MAIL FROM and is responsible for what it changes. RFC 6377 §5.8 says that a list should sign what it sends, so this mail always gets a DKIM signature (SIG-022).

## Consequences

Positive:

- The operator can move to DKIM2 in small steps, one recipient domain at a time.
- A stranger gets no signature of the operator for a forward without DKIM2.

Negative:

- A domain can start to check DKIM2 before the operator lists it. It then gives FAIL for a forward with DKIM2, and may refuse the message.
- When MAIL FROM stays, a forward with DKIM2 departs from §12.3: MAIL FROM MUST be set so that the chain of custody isn't broken.
- The operator keeps the list by hand.
- With the new MAIL FROM, SPF passes at the next hop for the operator's domain. The first MTA therefore has to refuse messages with a forged From field of this domain (SIG-017).

## References

- [Requirements: The next DKIM2 signature](../reference/requirements.md#the-next-dkim2-signature)
- [Deployment scenarios with DKIM2: Forwards during the migration](../explanation/deployment-scenarios-with-dkim2.md#forwards-during-the-migration)
- [RFC 6377 §5.8](https://www.rfc-editor.org/rfc/rfc6377#section-5.8)
