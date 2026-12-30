# ADR 0022: Each release contains a copy of the Public Suffix List

- Status: Accepted
- Date: 2026-12-29
- Affects: VFY-006 and PKG-006

## Context

When DMARC follows RFC 7489 (VFY-004), it needs the Public Suffix List. The milter downloads it at most once a day and reads it with its own code ([ADR 0019](0019-the-milter-reads-the-public-suffix-list-with-its-own-code.md)). After the installation, it has no downloaded list yet, and a server without access to the internet can never download one.

The list is a text file of about 350 KB under the Mozilla Public License 2.0. Its first lines ask to get it from publicsuffix.org only.

## Options considered

- (a) Each release contains a copy. The milter uses it until it has downloaded a newer one.
- (b) The milter has no list until its first download. Until then, it defers each message whose DMARC check needs the list.

## Decision

Option (a). The milter then checks mail right after the installation, and it also works on a server that can't reach publicsuffix.org.

The license texts of a release hold the text of the license and say where to get the list, as §3.2 of the license asks (PKG-006).

## Consequences

Positive:

- No message has to wait for the first download.

Negative:

- The copy is as old as the release. Until the first download, DMARC can treat a new public suffix as an ordinary domain.
- The program grows by the size of the list.

## References

- [Requirements: Checking mail](../reference/requirements.md#checking-mail)
- [Public Suffix List](https://publicsuffix.org/list/)
- [Mozilla Public License 2.0](https://www.mozilla.org/en-US/MPL/2.0/)
