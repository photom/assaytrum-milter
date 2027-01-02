# ADR 0035: Each signer milter has a REST API for its signing keys, and a web server in front of it handles TLS

- Status: Accepted
- Date: 2027-01-01
- Affects: ROT-001 to ROT-006, ROT-010, CFG-003, CFG-004, PRT-006, PRT-007 and the configuration file

## Context

Operators should change their DKIM keys regularly (practices draft §3.5), and a program can do this without a person. The keys are in files that the configuration file names. To change one, somebody edits this file and sends `SIGHUP`.

An operator can also run several signer hosts for the same domains, and these hosts share the same private keys.

## Options considered

How a program changes the keys:

- (a) It writes key files, edits the configuration file and sends `SIGHUP`.
- (b) It runs commands of the milter, such as one that adds a key.
- (c) It sends requests to a REST API of the milter.

How several hosts get the same keys:

- (d) All hosts read them from a shared directory or from S3-compatible storage.
- (e) The program sends each key to every host.

How the program reaches the API:

- (f) Through a Unix domain socket.
- (g) Over HTTPS, which the milter handles itself.
- (h) Over HTTP on a loopback address. A web server such as Apache or NGINX in front of it handles TLS.

Where the keys of a signing domain come from when there is an API:

- (i) From both places. The API changes what the configuration file says.
- (j) The operator chooses files or the API for each signing domain.

What happens to mail when a signing domain has no selected key yet:

- (k) It goes on without a signature.
- (l) The signer milter defers it.

## Decision

Options (c), (e), (h), (j) and (l).

With option (a), a program has to edit a file that people edit too. It gets no answer, so it can't know whether the milter took the key. The option stays for changes by hand. Option (b) works only on the host where the command runs, so a program on another host would need a login there.

With option (d), signing would depend on a shared file system or on S3, and the milter would need a second way to read keys. With option (e), each host has its keys on its own disk. The program that makes the keys already knows the hosts.

Option (f) reaches only programs on the same host. With a web server in front, it would do the same as option (h). The milter listens on TCP for the MTA too, so it needs only one kind of socket. With option (g), the milter would have to load and renew certificates and check those of its clients. Web servers already do this.

Two rules protect the private keys in option (h). The API accepts only a loopback address, so no key crosses the network without TLS. Each request needs a token, because every program on the host can reach the address, also past the web server and its check of client certificates.

With option (i), nobody could tell from the configuration file which key signs. Option (j) is a setting for each signing domain.

With keys in files, the signer milter doesn't start when a signing domain has no key. Keys of the API can come only after the start, so this rule can't hold for them. With option (k), mail would go out without a signature on a new host, and could fail DMARC. Deferred mail waits until the keys arrive.

## Consequences

Positive:

- A rotation changes no configuration file and needs no restart.
- The milter needs no outside tool to share its keys.
- The server part of `hyper` adds one crate, `httpdate`. The program needs the other crates in any case.

Negative:

- The rotation system has to reach every signer host, and has to compare the hosts itself.
- Each signer host needs a web server when the rotation system is on another host. In containers, this web server has to share the network of the milter.
- The web server sees the private keys without encryption.
- The program now reads HTTP requests, which need tests and a fuzz target (QLT-005, QLT-008).

## References

- [Requirements: Key rotation](../reference/requirements.md#key-rotation)
- [Key API](../reference/key-api.md)
- [Architecture: Signing keys](../explanation/architecture.md#signing-keys)
