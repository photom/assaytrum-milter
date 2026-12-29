# ADR 0001: The milter answers DNS questions with a resolver of its own

- Status: Accepted
- Date: 2026-12-28
- Affects: the module `dns`, the rules RSV-001 to RSV-010, and the tests of QLT-007

## Context

assaytrum opens no connection. It hands out DNS questions, and the program answers them through assaytrum's `Resolver` trait. The questions ask for five types of records: A, AAAA, MX, PTR and TXT. The operator's recursive servers find the answers in the DNS, and they can also validate DNSSEC.

An answer decides whether a signature passes. Somebody who gets a forged answer into the milter can give it a false key for a signing domain. RFC 5452 describes how a resolver keeps such answers out.

## Options considered

- (a) A resolver of its own, which asks the recursive servers over UDP and TCP and keeps the answers in a cache.
- (b) The crate `hickory-resolver` 0.26.4.
- (c) DNS over HTTPS, as in the demo of assaytrum.

## Decision

Option (a), under two conditions:

- The rules against forged answers are requirements (RSV-004 to RSV-009). Tests check them against a DNS server that sends forged, cut, late and malformed answers (QLT-007).
- The roles use the resolver only through the `Resolver` trait. Another resolver would then replace the module `dns` and nothing else.

About 350 lines of the assaytrum demo write and read DNS messages. The crate of the demo isn't published, so the milter gets a copy of them. In this copy, each question has a random ID instead of 0, and the TTL is read too.

Option (b) adds 57 crates to about 99 that the program needs in any case. It already has the random IDs and ports and matches each answer with its question. The milter would use little of the rest, because it needs five types of records and leaves DNSSEC to the recursive server. Option (c) needs a DNS server that answers over HTTPS, and the servers in `/etc/resolv.conf` answer over UDP and TCP.

## Consequences

Positive:

- Strangers control the DNS answers, and no outside crate reads them.
- The milter decides about time limits, tries and the cache, and it can tell a failure from an empty answer (RSV-003).

Negative:

- The sending over UDP and TCP, the time limits, the cache and the reading of `/etc/resolv.conf` are new code. The parser of the answers needs a fuzz target (QLT-005).
- Each point of RFC 5452 is the milter's own responsibility. Many programs use `hickory-resolver`, but nobody else tests this code.
- The milter validates no DNSSEC. Somebody who can change the traffic between the milter and the recursive server can forge answers, so the how-to guide recommends a recursive server on the same host (RSV-010).

## References

- RFC 5452, RFC 6891, RFC 9715 and RFC 2308 §5
- [Architecture: The resolver](../explanation/architecture.md#the-resolver)
- [Requirements: DNS](../reference/requirements.md#dns)
