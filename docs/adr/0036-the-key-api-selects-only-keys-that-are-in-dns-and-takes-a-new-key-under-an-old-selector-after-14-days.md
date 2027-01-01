# ADR 0036: The key API selects only keys that are in DNS, and takes a new key under an old selector after 14 days

- Status: Accepted
- Date: 2027-01-01
- Affects: ROT-007 to ROT-009, and `dns_servers` in the configuration file

## Context

A receiver checks a signature with the public key that it finds in DNS at that moment. A rotation can go wrong in two ways:

- The signer milter signs with a key that isn't in DNS, or under a selector that has another key there. SIG-012 doesn't find this, because it verifies a signature with the public key that belongs to the private key.
- The public key of a selector changes while mail with a signature of the old key is still on its way.

RFC 6376 §3.1 therefore keeps both public keys in DNS during a change. It advises against a new key under an old selector, and the practices draft §3.5 says that selector names SHOULD NOT be reused. Some operators do reuse them: their rotation uses a few selectors in turn, such as `key1`, `key2` and `key3`.

A DKIM2 signature that is more than 14 days old fails (draft-12 §14.3). A DKIM signature has such a limit only when it has `x=`.

## Options considered

For a new key under an old selector:

- (a) The milter refuses it.
- (b) The milter takes it when the old key isn't selected.
- (c) The milter takes it 14 days after the old key was last selected. A request can ask for an earlier change.

For a selection:

- (d) The milter trusts the rotation system.
- (e) The milter signs one test message with all selected keys, and verifies it with the key records in DNS.
- (f) As option (e), with a test message for each key.

## Decision

Options (c) and (f).

Option (a) follows the practices draft, but it would shut out the operators who reuse selectors. With option (b), a mistake in the order of two requests could make the signatures of mail on its way fail. After 14 days, no DKIM2 signature of the old key can pass anyway. An earlier change has to stay possible. When somebody has stolen a key, its public key has to leave DNS at once, and the operator may need its selector for a new key.

With option (d), a key that isn't in DNS shows only at the receivers. Option (e) can miss such a key. A DKIM2 signature can offer several keys as alternatives (draft-12 §10.9), and passes when one of them verifies. A test with assaytrum showed this: a message signed with two alternative keys got PASS while one key had no record. With option (f), each key has to verify alone.

The signer milter now asks DNS questions too. `dns_servers` is therefore a setting of the process and not of the verifier milter.

## Consequences

Positive:

- A rotation system that selects a key too early gets an error, and the old key goes on signing.
- A host that has missed a new key under an old selector refuses to select its old one, because DNS has another public key.

Negative:

- An operator that reuses selectors departs from the practices draft. A receiver can't tell a forged message from one that the old key has signed.
- The milter asks its own recursive servers. It can't see that other DNS servers still have the old record of a selector.
- A new or rebuilt host doesn't know when a key was last selected on the others, so it doesn't refuse an early change.
- While DNS gives no answer, no selection can change.

## References

- [Requirements: Key rotation](../reference/requirements.md#key-rotation)
- [RFC 6376 §3.1: Selectors](https://www.rfc-editor.org/rfc/rfc6376#section-3.1)
- [Practices draft §3.5: Regularly Rotate DKIM Signing Keys](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-bcp-01#section-3.5)
- [draft-12 §10.9: the signature values](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-spec-12#section-10.9) and [§14.3: Check the timestamps](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-spec-12#section-14.3)
