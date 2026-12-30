# ADR 0024: Times and sizes in the configuration file have a unit

- Status: Accepted
- Date: 2026-12-30
- Affects: CFG-001 and the configuration file

## Context

TOML has types for dates and clock times, but none for a length of time or a number of bytes. The limits of the milter run from one second to 14 days, and from zero bytes to 64 GiB.

miltertrum already has a form for times in a file: a string of a whole number and one of the units `ms`, `s`, `m` and `h`, such as `"30s"`. It writes sizes as numbers of bytes.

## Options considered

- (a) A number in a fixed unit, which only the documentation names.
- (b) A number, with the unit in the name of the key, such as `store_time_seconds`.
- (c) A string of a number and a unit, such as `"30s"` or `"50MiB"`.

## Decision

Option (c), with the units `s`, `m`, `h` and `d` for times, and `B`, `KiB`, `MiB` and `GiB` for sizes. A number without a unit is an error.

With option (a), an operator can write milliseconds where the milter reads seconds, and the value can still be in its range. Option (b) prevents this, but `store_entry_lifetime` would be 1,209,600 seconds, and `store_entry_size` 52,428,800 bytes.

The times have the form of miltertrum with days added, because `store_entry_lifetime` is 14 days. No time of the milter is shorter than a second, so the unit `ms` is missing.

Each value has one spelling. A space before the unit is an error, and so is another spelling of the unit, such as `S` or `KB` ([ADR 0026](0026-the-check-of-the-configuration-file-is-strict.md)).

The limits of assaytrum stay plain numbers. The operator finds them on assaytrum's page and can copy the values from there.

## Consequences

Positive:

- An operator can read a value without the documentation.

Negative:

- The file has two forms for sizes, one for the limits of the milter and one for those of assaytrum.

## References

- [Configuration file: Values](../reference/configuration.md#values)
- [miltertrum: File format](https://github.com/photom/miltertrum/blob/main/docs/reference/configuration.md#file-format-serde-feature)
