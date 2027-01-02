# ADR 0042: A DKIM signature counts the same when its key is in test mode

- Status: Accepted
- Date: 2027-01-02
- Affects: VFY-010, OUT-002

## Context

A DKIM key record with `t=y` says that its domain is testing DKIM. Two RFCs answer differently what a signature from such a key is worth:

- RFC 6376 §3.6.1: "Verifiers MUST NOT treat messages from Signers in testing mode differently from unsigned email, even should the signature fail to verify."
- RFC 9989 §4.4.1 makes the signing domain of each signature that validates a DKIM-Authenticated Identifier, and says nothing about the flag.

No document says how the two fit together. [ADR 0020 of assaytrum](https://github.com/photom/assaytrum/blob/main/docs/adr/0020-test-modes-are-reported-and-the-caller-decides-what-they-mean.md) describes this gap. assaytrum counts such a signature for DMARC, reports the flag, and leaves to its caller what the flag means.

The milter uses a DKIM signature that passes in two places: for DMARC, and to recognize users' mail (OUT-002).

## Options considered

- (a) The signature counts like any other in both places.
- (b) It counts in neither.
- (c) It counts for DMARC, and not for users' mail.

## Decision

Option (a).

RFC 9989 defines DMARC and is the newer document. With option (b), the milter could refuse a message that passes DMARC under this RFC.

For users' mail, the signature proves the same with the flag and without it: the cloud ESP signed the message with the key of a domain that the operator has listed. Only the owner of the key record can set the flag, so it says nothing about the sender of a message. With option (b) or (c), one `t=y` in this record would stop the operator's own signature on all users' mail (SIG-023). With the setting of OUT-006, the verifier milter would refuse this mail.

The sentence of RFC 6376 also names a signature that fails. The milter has no action for a DKIM signature that fails (ACT-001), so such a message is treated like an unsigned one.

## Consequences

Positive:

- One rule holds for all DKIM signatures.
- Filters can still see the test mode. The DKIM result in Authentication-Results has the comment `(key in test mode)`, and the DMARC result says in a comment when a pass rests only on such keys.

Negative:

- For a signature that passes, the milter departs from the MUST NOT of RFC 6376 §3.6.1.
- A domain that tests its DKIM setup with `t=y` gets the same DMARC result as without the flag.

## References

- [Requirements: Checking mail](../reference/requirements.md#checking-mail)
- [Requirements: Users' mail from a cloud ESP](../reference/requirements.md#users-mail-from-a-cloud-esp)
- [RFC 6376 §3.6.1: Textual Representation](https://www.rfc-editor.org/rfc/rfc6376#section-3.6.1)
- [RFC 9989 §4.4.1: DKIM-Authenticated Identifiers](https://www.rfc-editor.org/rfc/rfc9989#section-4.4.1)
