# ADR 0005: The signer milter prepares the signatures that a message may need, and picks one at the end

- Status: Accepted
- Date: 2026-12-28
- Affects: the module `signer`, ORG-011, SIG-009 and SIG-014

## Context

assaytrum hashes the body for a signature as it passes, and needs the description of all changes before that. The signer milter therefore begins a signature at the end of the header fields, and doesn't know then whether a filter changed the body.

For relayed mail, a changed body gets a null body recipe by default (SIG-009). Such a recipe says only that the body changed, so the description needs the header fields of the original and no body.

## Options considered

- (a) Prepare two signatures side by side, one for an unchanged body and one with a null body recipe, and pick one at the end of the message.
- (b) Keep the whole message, compare it with the original at the end, and then sign it.

## Decision

Option (a) for mail types that use null body recipes. assaytrum stops the signature for an unchanged body when the body no longer has the hashes of the highest Message-Instance, and the signer milter then uses the other one.

Mail types with full recipes need option (b), because a recipe that restores the old body needs both bodies.

A test with assaytrum at commit `31791c1` signed messages this way. With an unchanged body, the first signature gave PASS. With a changed body, assaytrum stopped the first signature, and the second one gave LOCALPASS.

## Consequences

Positive:

- The signer milter keeps no copy of relayed mail, whatever its size.
- The private key is used only for a signature that the signer milter picks.

Negative:

- The body is hashed once for each prepared signature.
- The signer milter reads the store at the end of the header fields, so it also does this for messages that turn out to be unchanged (ORG-011). Most mail to cloud mailboxes is unchanged (1.2).

## References

- [Architecture: A message in the signer milter](../explanation/architecture.md#a-message-in-the-signer-milter)
- [Deployment scenarios with DKIM2](../explanation/deployment-scenarios-with-dkim2.md), scenario 1.2
