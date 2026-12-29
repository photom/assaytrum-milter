# ADR 0005: The signer milter prepares the signatures that a message may need, and picks one at the end

- Status: Accepted
- Date: 2026-12-28
- Affects: the module `signer`, ORG-009, ORG-011, SIG-009 and SIG-014

## Context

assaytrum hashes the body for a signature as it passes, and needs the description of all changes before that. The signer milter therefore begins a signature at the end of the header fields, and doesn't know then whether a filter changed the body.

For relayed mail, a changed body gets a null body recipe by default (SIG-009). Such a recipe says only that the body changed, so the description needs the header fields of the original and no body.

Most mail to cloud mailboxes reaches the signer milter unchanged and needs no signature (1.2). If the signer milter read the store for such a message, a store that can't be reached would delay it with a 451 reply (STO-008).

## Options considered

For the signatures:

- (a) Prepare two signatures side by side, one for an unchanged body and one with a null body recipe, and pick one at the end of the message.
- (b) Keep the whole message, compare it with the original at the end, and then sign it.

For the store entry:

- (c) Read it at the end of the header fields for each message that may need the next signature.
- (d) Find out first whether the header fields changed. Read it at once when they did, and otherwise at the end of the message, only when the message needs a signature.

## Decision

Option (a) for mail types that use null body recipes, and option (d) for all mail types.

To find out whether the header fields changed, the signer milter runs a signing over the header fields alone, with an empty body and a null body recipe. assaytrum stops this signing with `RevisionMismatch` when the header fields no longer have the hash of the highest Message-Instance. When they still have it, the two signatures need no description of header changes, so the signer milter can prepare them without the original.

assaytrum stops the signature for an unchanged body in the same way when the body no longer has the hash of the highest Message-Instance. The signer milter then uses the other one.

For mail that a cloud ESP forwards and signs (2.4), the operator can't add a signature. MAIL FROM doesn't match a recipient in the highest signature there, and assaytrum stops each signing with `CustodyBroken`, whether the message changed or not. In such a case, the signer milter looks for changes with a signing whose MAIL FROM and signing domain fit the highest signature. It never adds that signature to the message.

Mail types with full recipes need option (b), because a recipe that restores the old body needs both bodies. The signer milter looks for changes in the same way there. It compares both versions only when the header fields or the body changed.

These cases were tested with assaytrum at commit `31791c1`:

| Change | Signing over the header fields alone | Signature for an unchanged body | Signature with a null body recipe |
|---|---|---|---|
| None | Goes through | PASS | LOCALPASS |
| Body | Goes through | Stopped | LOCALPASS |
| Subject changed, List-Id added, or To removed | Stopped | PASS, with recipes from the original | LOCALPASS, with recipes from the original |
| New fold, or a Received, `X-` or Authentication-Results field added | Goes through | PASS | LOCALPASS |

For mail as in 2.4, the signing that fits the highest signature went through for an unchanged message. It stopped with `RevisionMismatch` when the Subject field or the body changed.

## Consequences

Positive:

- The signer milter keeps no copy of relayed mail, whatever its size.
- A store that can't be reached doesn't delay a message that needs no signature.
- The private key is used only for a signature that the signer milter picks.

Negative:

- The body is hashed once for each prepared signature, and the header fields once more.
- A message with the Assaytrum ID of another message also goes through the signing over its header fields. The signer milter therefore has to compare them with those of the original itself (ORG-009).

## References

- [Architecture: A message in the signer milter](../explanation/architecture.md#a-message-in-the-signer-milter)
- [Deployment scenarios with DKIM2](../explanation/deployment-scenarios-with-dkim2.md), scenarios 1.2 and 2.4
