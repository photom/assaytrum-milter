---
name: external-integration
description: Rules for code that talks to systems outside the process, such as the DNS resolver, the directory store, the S3 store, the HTTP client, and the key API. Use when writing or reviewing such code, its retries and time limits, or how it checks and reports answers.
---

# External system integration

assaytrum-milter reaches DNS servers, a store, and web servers, and a rotation system reaches its key API. The requirements decide how it behaves. This skill says how to apply them in code, and which cases to test.

## 1. The boundary

- Keep each outside system behind its own module: `dns`, `store`, `http`, and `key_api`. The roles see DNS through assaytrum's `Resolver` trait and the store through a trait of their own. No socket, HTTP status, or file name reaches a role.
- Map every DNS answer to one of the outcomes that assaytrum names: records found, name does not exist, no records of that type, and temporary failure. SPF void lookups and temporary errors depend on the difference. A failure is never an empty answer (RSV-003).
- Map every answer of a store to one of these: a store entry, no store entry, and a store that cannot be reached. The signer milter defers the message only for the last one (STO-008, SIG-008).

## 2. Trust and validation

- Never trust an answer. A DNS server, a store, or a web server can return malformed or hostile data at any time.
- Accept a DNS answer only as RSV-004 and RSV-008 say. Accept a store entry only as `docs/reference/store-entry.md` says.
- Check the form of an Assaytrum ID before it becomes a file name or an S3 key (ORG-007).
- Bound every read: the size of an answer, the number of header fields in an HTTP answer, and the time it may take.
- Names in DNS questions come from addresses in the message. PRT-004 says what the log may hold.

## 3. Retries and time limits

- The limits are settings: `dns_query_time` and `dns_time` (LIM-005, LIM-006), `store_time` and `store_retry_count` (LIM-008, LIM-009). Do not add a second limit beside them.
- Retry on connection errors, timeouts, and HTTP `5xx` status codes. Treat `429 Too Many Requests` (RFC 6585 §4) and `503` as retryable. If the response carries a `Retry-After` header (RFC 9110 §10.2.3), wait that long, but only within the time limit.
- Use exponential backoff with jitter between two tries of an HTTP request. Jitter keeps many processes from retrying in lockstep. DNS tries follow RSV-001.
- Retry only a request that does no harm when it arrives twice. Writing a store entry is one, because both requests carry the same bytes under the same name.
- Stop before `message_time` ends (FAI-002), and report the failure.

## 4. Failure tests

Write tests for the unlikely cases:

- DNS: forged, cut, late, malformed, and empty answers, SERVFAIL, NXDOMAIN, and a connection over TCP that closes early (QLT-007)
- Store: a full disk, a missing directory, a file that another process is still writing, and a damaged store entry
- HTTP: `403`, `404`, `429` with and without `Retry-After`, `503`, an answer that is larger than allowed, and one that stops in the middle
- Key API: each error of `docs/reference/key-api.md` (QLT-008)

The servers of these tests run in the test itself or in a container (QLT-004).

## Checklist

- [ ] Map every answer to one of the outcomes that the caller knows.
- [ ] Keep cached DNS answers no longer than their TTL (RSV-002).
- [ ] Bound the size and the time of every read.
- [ ] Stop retrying within the time limits of the settings.
- [ ] Keep addresses, message content, private keys, and tokens out of logs (PRT-004, PRT-006).
- [ ] Test malformed and unexpected answers.

## Sources

- RFC 1035 §7.3, RFC 2308 §5, RFC 5452 §9: matching and caching DNS answers.
- RFC 7208 §4.6.4: the time limit on an SPF check.
- RFC 9110 §10.2.3 and RFC 6585 §4: `Retry-After` and `429`.
- AWS Architecture Blog, "Exponential Backoff and Jitter": retry strategy.
- Microsoft Azure design patterns, Anti-Corruption Layer: keeping an outside format out of the internal domain.

## Related skills

- design-master: architectural boundaries such as Anti-Corruption Layers.
- canon-tdd: testing these modules.
- rust-master: async rules for code on Tokio.
- docs-first: diagram the external connections before you build them.
