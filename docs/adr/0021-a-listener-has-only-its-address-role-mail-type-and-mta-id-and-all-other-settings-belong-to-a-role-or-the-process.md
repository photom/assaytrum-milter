# ADR 0021: A listener has only its address, role, mail type and MTA-ID, and all other settings belong to a role or the process

- Status: Accepted
- Date: 2026-12-29
- Affects: CFG-005, ORG-004 and the configuration file

## Context

One process can have several listeners for each role (ROL-001). A verifier milter can have one listener for mail from the Internet and another one for mail from a cloud ESP. The file could therefore hold settings for a role, or for a single listener.

Several MTAs can also share one process, and each of them has its own MTA-ID (ORG-004).

## Options considered

- (a) Each role has one set of settings.
- (b) Each listener can also replace the settings of its role.
- (c) As option (a), and the operator can set the MTA-ID for each listener.

## Decision

Option (c).

The rules for users' mail from a cloud ESP look at the signatures of a message and not at the listener that it came through (OUT-002), so the common cases need only one set of settings for each role. An operator that needs more can run a second process with its own file. With option (b), an operator would have to compare two places of the file to know which action applies to a message.

The MTA-ID is the exception, because it names one MTA. The host name in the macro `j` normally does this. An operator that sets another name needs one for each MTA, and gives each MTA its own listener.

The mail type also belongs to the listener ([ADR 0010](0010-the-listener-gives-the-mail-type.md)).

## Consequences

Positive:

- Each setting is in one place of the file.
- Option (b) stays possible later, because it only adds settings.

Negative:

- Two sets of actions need two processes, two files and two sets of metrics.

## References

- [Requirements: Configuration](../reference/requirements.md#configuration)
- [Requirements: Original messages](../reference/requirements.md#original-messages)
