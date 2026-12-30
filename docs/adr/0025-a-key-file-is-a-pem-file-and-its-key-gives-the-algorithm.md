# ADR 0025: A key file is a PEM file, and its key gives the algorithm

- Status: Accepted
- Date: 2026-12-30
- Affects: CFG-004, SIG-001, SIG-005 and the configuration file

## Context

Each private key is in a file of its own (CFG-004). The signer milter signs with four algorithms (ENV-008), and assaytrum takes each kind of key in another form:

| Key | What assaytrum takes |
|---|---|
| RSA | The PKCS #1 form in DER |
| Ed25519 | 32 bytes |
| P-384 | 48 bytes |
| ML-DSA-44 | A seed of 32 bytes |

OpenSSL writes keys as PEM files. Most of them have the form PKCS #8, which names the algorithm of the key. Older versions write RSA keys in the form PKCS #1, and some commands write P-384 keys in the form of RFC 5915. The first line of such a file names the kind of key.

## Options considered

- (a) A PEM file. The key in it gives the algorithm.
- (b) A PEM file, and a setting for the algorithm next to it.
- (c) The bytes that assaytrum takes, and a setting for the algorithm.

## Decision

Option (a), with PKCS #8 for every kind of key. The milter also takes PKCS #1 for RSA and the form of RFC 5915 for P-384.

Operators already have such files for DKIM, or can make them with OpenSSL. With option (b), the setting could only repeat the file or contradict it. Option (c) needs an extra step for each key, and an Ed25519 key and an ML-DSA-44 seed look the same there, since both have 32 bytes.

An ML-DSA-44 key in PKCS #8 can hold the seed, the expanded key or both (RFC 9881 §6). assaytrum makes the key pair from the seed, so the file has to hold it.

A key file with a password is an error. The milter starts without a person who could type the password, and a password in another file on the same host would protect little. The access rights of the file protect the key (CFG-004).

## Consequences

Positive:

- The configuration can't name the wrong algorithm for a key.

Negative:

- The milter needs code that reads PEM and PKCS #8.
- An operator with an expanded ML-DSA-44 key and no seed has to make a new key.

## References

- [Configuration file: Key files](../reference/configuration.md#key-files)
- [RFC 5958: Asymmetric Key Packages](https://www.rfc-editor.org/rfc/rfc5958)
- [RFC 9881 §6: Private Key Format](https://www.rfc-editor.org/rfc/rfc9881#section-6)
