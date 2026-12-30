# ADR 0028: After `SIGTERM`, the milter serves its connections for 5 seconds and then finishes only running commands

- Status: Accepted
- Date: 2026-12-30
- Affects: FAI-004, LIM-024, PKG-003 and the configuration file

## Context

The milter gets `SIGTERM` at each update and at each restart. miltertrum then takes no new connection and stops in two steps:

1. It serves the open connections as usual for a grace period. The default is 5 seconds, and the highest value is one minute. The period ends early when no connection is open.
2. It closes each connection on which it waits for the next command of the MTA. When a command is still running, miltertrum lets it finish within a time limit. The default is 30 seconds, and the highest value is 5 minutes.

An MTA passes a message in many commands. A message that is still arriving after the grace period is therefore cut off.

## Options considered

- (a) The grace period stays at 5 seconds.
- (b) The grace period is up to one minute.

## Decision

Option (a).

Most messages take less than 5 seconds to transfer. One that is cut off isn't lost when the MTA defers mail while the milter is down: the sending server tries again. A how-to guide sets the MTA in this way (FAI-005).

With option (b), fewer messages are cut off, but each restart can take up to a minute longer.

The operator can set the time for running commands with `shutdown_time` (LIM-024). At the end of a message, such a command can wait for DNS or for the store.

## Consequences

Positive:

- A restart waits at most for 5 seconds and `shutdown_time`.

Negative:

- When the MTA isn't set to defer mail while the milter is down, it can refuse a message that is cut off, or pass it on without a check or a signature.
- systemd stops a service by force after 90 seconds by default. The unit of the packages has to allow more, since `shutdown_time` can be 300 seconds (PKG-003).

## References

- [Requirements: Failures and time](../reference/requirements.md#failures-and-time)
- [miltertrum: Shutdown sequence](https://github.com/photom/miltertrum/blob/main/docs/reference/tcp-server.md#shutdown-sequence)
