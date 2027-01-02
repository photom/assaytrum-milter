# ADR 0039: The milter warns about DNS after one minute without a successful lookup

- Status: Accepted
- Date: 2027-01-02
- Affects: [Telemetry](../reference/telemetry.md#rules), rule 4

## Context

A DNS lookup fails for one of two reasons. The recursive server doesn't work, which the operator has to repair, or the DNS of one sender's domain is broken, which the operator can't change. Both can show as SERVFAIL or as a timeout.

Mail from a domain with broken DNS can come in turn with other mail. Outside senders decide how much of it comes.

## Options considered

- (a) Write a warning for the first failure after a success, and an `info` entry for the next success.
- (b) Write one warning when the milter has asked questions for one minute and no lookup has succeeded.
- (c) As (b), but first look up the NS records of the root zone, and write the warning only when this lookup fails too.

## Decision

Option (b). The warning has the number of failed lookups and the name of the last one.

With option (a), each failure that follows a success writes two entries, so outside senders could fill the log.

Option (c) can hide a real failure. A recursive server can answer the NS records of the root zone from its cache while it reaches no other server.

## Consequences

Positive:

- A sender's domain with broken DNS writes nothing, as long as another lookup succeeds within a minute.
- At most one warning and one `info` entry come in a minute.

Negative:

- On a server with little mail, two messages from a domain with broken DNS can come more than a minute apart, without another lookup between them. The warning is then false. The number and the name in it help the operator to see this.
- A failure of the recursive server that ends within a minute shows only in the metrics and in the entries of the messages.

## References

- [Telemetry: Rules](../reference/telemetry.md#rules)
- [Requirements: DNS](../reference/requirements.md#dns)
