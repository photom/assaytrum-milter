# ADR 0019: The milter reads the Public Suffix List with its own code

- Status: Accepted
- Date: 2026-12-26
- Affects: the constraint "What the milter supplies to assaytrum"

## Context

In RFC 7489 mode, DMARC needs to know which part of a domain is a public suffix, such as `co.uk`. assaytrum asks its caller for this and holds no list. The usual source is the Public Suffix List, a text file with one rule in each line. The list changes, and the milter runs for a long time without a restart.

## Options considered

- (a) The crate `psl`. It has the list built in, as 2.6 MB of generated code.
- (b) The crate `publicsuffix`. It reads a list that its caller supplies.
- (c) The milter's own code.

## Decision

Option (c).

With option (a), a new list needs a new version of the program. Option (b) can read a new list while the milter runs, but it is one more crate that somebody else can change. The rules of the list are simple enough for code of our own.

The milter downloads the list at most once a day, as [publicsuffix.org](https://publicsuffix.org/list/) asks.

## Consequences

Positive:

- The milter takes a new list without a restart.
- The program has one crate fewer.

Negative:

- The code that reads the list is the milter's own and needs its own tests, including a fuzz target (QLT-005).

## References

- [Constraints: What the milter supplies to assaytrum](../reference/constraints.md#what-the-milter-supplies-to-assaytrum)
- [assaytrum ADR 0077](https://github.com/photom/assaytrum/blob/main/docs/adr/0077-the-caller-answers-public-suffix-questions-in-rfc-7489-mode-and-relaxed-alignment-asks-only-about-identifiers-that-can-align.md)
