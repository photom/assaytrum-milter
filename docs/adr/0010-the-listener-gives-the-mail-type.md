# ADR 0010: The listener gives the mail type

- Status: Accepted
- Date: 2026-12-28
- Affects: ROL-005 and ROL-006

## Context

The signer milter signs all mail of the operator's own users and systems (case 3), and the bounces of the last MTA. It must not sign forwarded mail of a stranger in the same way, or the stranger gets the signature of the operator. Mailing list mail has rules of its own. The signer milter therefore needs the mail type of each message.

## Options considered

- (a) The operator sets a mail type for each listener, and the MTA sends each type to its own listener.
- (b) The signer milter takes the mail type from the address of the client.

## Decision

Option (a).

Postfix reports its own bounces as coming from `127.0.0.1`. List software on the same host has this address too, so with option (b) the signer milter couldn't tell the two apart.

## Consequences

Positive:

- The signer milter doesn't guess the mail type from the message, where a sender could influence it.
- One last MTA can handle several mail types.

Negative:

- The operator has to set up the MTA so that each mail type goes to its own listener. When relayed mail goes to the listener for own mail, a stranger gets the signature of the operator (ROL-006). A how-to guide shows the settings.

## References

- [Requirements: Roles](../reference/requirements.md#roles)
