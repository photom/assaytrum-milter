# ADR 0003: The milter sends S3 requests with `hyper` and `rustls` and signs them itself

- Status: Accepted
- Date: 2026-12-28
- Affects: the modules `store` and `http`, and the crates that the program uses

## Context

The verifier milter writes a store entry as one S3 object, and the signer milter reads it (STO-003, STO-005). The milter needs no other function of S3, because a lifecycle rule of the operator deletes old objects (STO-006). The credentials are in a file (CFG-004).

The program also downloads the Public Suffix List and sends metrics, so it needs an HTTP client without S3 too. It uses no OpenSSL of the system (PKG-002).

## Options considered

Each option adds crates to about 99 that the program needs in any case:

- (a) `hyper` and `rustls`, with the program's own code for AWS Signature Version 4: 18 crates.
- (b) `object_store` 0.14.3: 86 crates.
- (c) The SDK of AWS, `aws-sdk-s3` 1.167.0: 117 crates.

`rustls` leaves the cryptography to another crate. It has built-in support for two, and option (a) adds 18 crates with either of them:

- `aws-lc-rs`, the default of `rustls`. Its last release was 1.20.0 on 2026-12-12.
- `ring`. Its last release was 0.17.14 on 2025-03-11.

## Decision

Option (a) with `aws-lc-rs`, because it is the default and gets regular releases. One client in the module `http` sends all HTTP requests of the program.

Option (b) supports the stores of several cloud providers, and the milter supports only those with the API of S3. Option (c) can also get credentials from AWS itself, but the milter reads them from a file.

## Consequences

Positive:

- S3, the Public Suffix List and the metrics share one client, so the certificates are checked in one place.
- The signing of the requests adds no crate.

Negative:

- The signing code and the reading of S3 answers are the milter's own. They need tests against an S3-compatible server (QLT-004), and the answers need a fuzz target (QLT-005).
- The program contains the C code of `aws-lc-rs`, so its build needs a C compiler, and its licenses belong to the license texts of a release (PKG-006).
- On a host at AWS, the milter can't get the credentials of an IAM role. The operator puts credentials into a file.

## References

- [Architecture: The HTTP client](../explanation/architecture.md#the-http-client)
- [Requirements: Stores](../reference/requirements.md#stores)
