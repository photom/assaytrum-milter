# ADR 0007: The metrics go out through the crates of OpenTelemetry

- Status: Accepted
- Date: 2026-12-28
- Affects: the module `telemetry`, LOG-003, and the crates that the program uses

## Context

The milter offers the metrics of miltertrum and its own counts over OpenTelemetry (LOG-003). miltertrum records its metrics through the crate `opentelemetry`. The program supplies the part that collects them, and the part that sends them to a collector with the protocol OTLP.

## Options considered

- (a) `opentelemetry_sdk` for collecting and `opentelemetry-otlp` for sending. Together they add 21 crates.
- (b) `opentelemetry_sdk` for collecting, which adds 3 crates, and the program's own code for sending.

## Decision

Option (a). `opentelemetry-otlp` takes the HTTP client from the program, so the metrics go through the module `http` like all other requests.

With option (b), the program would have to write the OTLP messages for each kind of metric itself and follow the changes of the protocol.

## Consequences

Positive:

- The messages to the collector come from the project that defines the protocol.

Negative:

- These are 18 crates more than with option (b), also for an operator who doesn't turn the metrics on.
- The versions of these crates have to fit the version of `opentelemetry` that miltertrum uses.

## References

- [Architecture: The HTTP client](../explanation/architecture.md#the-http-client)
- [miltertrum: Telemetry](https://github.com/photom/miltertrum/blob/main/docs/reference/telemetry.md)
