# ADR 0041: The verifier milter deletes Authentication-Results fields with the operator's authserv-id or an unknown version, except in mail from internal networks

- Status: Superseded by ADR 0043
- Date: 2027-01-02
- Affects: VFY-009, OUT-008, the setting `internal_networks`

## Context

Filters, mail programs and the signer milter trust an Authentication-Results field that has the operator's authserv-id. An outside sender can write such a field into a message. RFC 8601 §5 says that an MTA MUST delete it, unless the field came directly from another trusted MTA. The RFC leaves it to the operator which MTAs are trusted.

§5 has a second rule, which holds for every authserv-id. An MTA MUST remove a field with a version that it doesn't support when the message doesn't come from a trusted internal MTA, and SHOULD remove it in any other case. What follows an unknown version can have another format (§2.6), so a program that reads it like version 1 can misunderstand the results.

The configuration file already has `internal_networks`. Mail from these networks isn't checked (VFY-002), and keeps its X-Assaytrum-Sign fields (SIG-030).

## Options considered

- (a) Delete these fields from every message.
- (b) Delete them, except from mail of internal networks.
- (c) Delete them, except from mail of hosts in a list of its own.
- (d) Delete every Authentication-Results field, whatever its authserv-id.

## Decision

Option (b).

The verifier milter adds no results of its own to mail from an internal network. With option (a), this mail would lose the results that another MTA of the operator has added, and get none in their place.

Option (c) needs a second list. An operator who trusts a host enough to leave its mail unchecked can also trust its results.

Option (d) is the simplest one, and §5 names it too. It also deletes the results of other systems, such as those of a cloud ESP, which a filter of the operator may use.

The same exception holds for an unknown version. For mail from internal networks, this departs from the SHOULD of §5. The verifier milter changes nothing else in this mail, and the operator knows which versions its own hosts write.

Users' mail is no exception, although it keeps its X-Assaytrum-Sign fields. Users have a reason to mark a message, and none to write results in the name of the operator.

## Consequences

Positive:

- The topmost field with the operator's authserv-id is the one of the verifier milter or of an internal host.
- No new setting.

Negative:

- A host in an internal network that passes on mail from outside also passes on forged fields. The operator may list only networks where no host does this.
- A field with another version is lost, also when a filter of the operator could read it.
- A DKIM signature that covers a deleted field no longer verifies at a later system. §5 accepts this.

## References

- [Requirements: Checking mail](../reference/requirements.md#checking-mail)
- [Configuration file: Verifier milter](../reference/configuration.md#verifier-milter)
- [RFC 8601 §5: Removing Existing Header Fields](https://www.rfc-editor.org/rfc/rfc8601#section-5)
