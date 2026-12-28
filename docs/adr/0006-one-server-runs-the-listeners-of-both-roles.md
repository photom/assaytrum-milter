# ADR 0006: One server runs the listeners of both roles

- Status: Accepted
- Date: 2026-12-28
- Affects: the module `milter`, CFG-003, ROL-001 and ENV-003

## Context

One process can run both roles (ROL-001), and all settings are in one file (CFG-001). A `Server` of miltertrum has a set of listeners and one handler for all of them. On `SIGHUP`, it calls the loader of the program, and then takes the new settings or keeps the old ones.

A server asks each MTA for the same list of changes that the milter may make. It closes the connection when the MTA doesn't offer all of them.

## Options considered

- (a) One server for all listeners. The local address of a connection gives the listener, and the listener gives the role.
- (b) One server for each role in the same process.

## Decision

Option (a).

With option (b), each server would react to `SIGHUP` on its own and read the file at another moment. One role could then take new settings that the other one refused.

## Consequences

Positive:

- A reload succeeds or fails for the whole process (CFG-003).

Negative:

- The MTA of the verifier milter also has to offer the change of MAIL FROM, which only the signer milter uses. Postfix and Sendmail both offer it (ENV-003).

## References

- [Architecture: One server for all listeners](../explanation/architecture.md#one-server-for-all-listeners)
- [miltertrum: Hot reload](https://github.com/photom/miltertrum/blob/main/docs/reference/hot-reload.md)
