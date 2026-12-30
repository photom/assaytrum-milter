# ADR 0023: Settings that both roles need are in shared tables

- Status: Accepted
- Date: 2026-12-30
- Affects: CFG-001 and the configuration file

## Context

Each setting belongs to a role or to the process, not to a listener (CFG-005, [ADR 0021](0021-a-listener-has-only-its-address-role-mail-type-and-mta-id-and-all-other-settings-belong-to-a-role-or-the-process.md)). Three groups of settings matter to both roles:

- The signer milter signs with the keys of the signing domains. The verifier milter trusts the null body recipes of these domains and can have separate actions for them (ACT-005, ACT-013).
- The verifier milter recognizes the mail that comes from a cloud ESP (OUT-001, ACT-011). The signer milter writes a new MAIL FROM or `nd=` for the mailboxes there (SIG-018, SIG-019).
- The verifier milter writes to the store, and the signer milter reads from it (STO-001).

The roles often run on different hosts, each with a file of its own.

## Options considered

- (a) Each role has a table with everything that it needs. Both tables then hold the names of the signing domains, the cloud ESPs and the store.
- (b) Shared tables hold what both roles need. The table of a role holds only its own settings.
- (c) Each role has a file of its own.

## Decision

Option (b).

An operator writes each signing domain and each cloud ESP once. With options (a) and (c), a domain can be missing in one of two places. The verifier milter would then treat the operator's own domain as a stranger's, and nothing would report it.

A process doesn't use the settings of a role for which it has no listener. It also doesn't open the key files without a listener of the signer milter, so a host with only the verifier milter needs no private keys.

## Consequences

Positive:

- Two hosts can have the same file, except for the listeners.

Negative:

- On two hosts, the operator still has to keep two files alike.
- On a host with only the verifier milter, the file can name key files that don't exist there. Only the host that signs reports a missing one.

## References

- [Configuration file: Tables](../reference/configuration.md#tables)
- [Requirements: Configuration](../reference/requirements.md#configuration)
