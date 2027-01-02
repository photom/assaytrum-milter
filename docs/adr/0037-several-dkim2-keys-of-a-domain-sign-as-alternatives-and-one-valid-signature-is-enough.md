# ADR 0037: Several DKIM2 keys of a domain sign as alternatives, and one valid signature is enough

- Status: Accepted
- Date: 2027-01-02
- Affects: SIG-005

## Context

A domain can sign with several DKIM2 keys at once, for example with RSA and with ML-DSA-44. All their signatures are in the tag `s=` of one DKIM2-Signature field. draft-12 §10.9 has two ways to combine them:

- Signatures separated by `,` form a group, which passes when all of them pass.
- `|` separates groups, and the result is a pass when one of them passes.

A receiver that hasn't implemented an algorithm gives its signature PERMERROR (§14.6), which isn't a pass. The practices draft §3.2 says that signers SHOULD sign with several algorithms "to ensure maximum interoperability".

## Options considered

- (a) Alternatives: each key is a group of its own, separated by `|`.
- (b) One group: all keys are separated by `,`.
- (c) A setting for each signing domain.

## Decision

Option (a).

With option (b), a receiver without ML-DSA-44 can't pass the signature, although its RSA part is valid. An operator who adds a key with a new algorithm would lose the receivers that don't know it. That is the opposite of what the practices draft wants with several algorithms. §10.9 names `|` for this case, and `,` for signers who want "hybrid" algorithms.

Option (c) has no use yet. Nobody has asked for a hybrid signature, and the setting can come later without a change for the operators who don't use it.

## Consequences

Positive:

- An operator can add a key with a new algorithm before all receivers know it.
- A wrong key record of one key does no harm while another key verifies.

Negative:

- The signature is only as strong as its weakest key. Somebody who can forge the signature of one key can forge the whole signature.
- A wrong key record of one key doesn't show at the receivers that verify another key. With the key API, the milter checks each key alone before it signs with it (ROT-007). For keys in files, it makes no such check.

## References

- [Requirements: Signing](../reference/requirements.md#signing)
- [draft-12 §10.9: the signature values](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-spec-12#section-10.9) and [§14.6: Perform the signature verification calculation](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-spec-12#section-14.6)
- [Practices draft §3.2: Sign With Multiple Keys](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-bcp-01#section-3.2)
