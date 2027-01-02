# ADR 0043: The verifier milter deletes Authentication-Results fields with the operator's authserv-id, an unknown version or an unreadable beginning, except in mail from internal networks

- Status: Accepted
- Date: 2027-01-02
- Supersedes: [ADR 0041](0041-the-verifier-milter-deletes-authentication-results-fields-with-the-operators-authserv-id-or-an-unknown-version-except-in-mail-from-internal-networks.md)
- Affects: VFY-009, OUT-008, the setting `internal_networks`

## Context

Filters, mail programs and the signer milter trust an Authentication-Results field that has the operator's authserv-id. An outside sender can write such a field into a message. RFC 8601 §5 says that an MTA MUST delete it, unless the field came directly from another trusted MTA. The RFC leaves it to the operator which MTAs are trusted.

§5 has a second rule, which holds for every authserv-id. An MTA MUST remove a field with a version that it doesn't support when the message doesn't come from a trusted internal MTA, and SHOULD remove it in any other case. What follows an unknown version can have another format (§2.6), so a program that reads it like version 1 can misunderstand the results.

Neither rule says what to do with a field whose authserv-id or version can't be read. The field `"mx.void.test; dmarc=pass` has no closing quotation mark, so it doesn't match the grammar of §2.2 and has no authserv-id. A more tolerant program can still take it for a field of `mx.void.test`.

The configuration file already has `internal_networks`. Mail from these networks isn't checked (VFY-002), and keeps its X-Assaytrum-Sign fields (SIG-030).

## Options considered

For the messages:

- (a) Delete the fields from every message.
- (b) Delete them, except from mail of internal networks.
- (c) Delete them, except from mail of hosts in a list of its own.

For the fields:

- (d) Delete those with the operator's authserv-id and those with an unknown version.
- (e) The same, and those that can't be read up to the place of the version.
- (f) Delete every Authentication-Results field, whatever its authserv-id.

## Decision

Options (b) and (e).

The verifier milter adds no results of its own to mail from an internal network. With option (a), this mail would lose the results that another MTA of the operator has added, and get none in their place. Option (c) needs a second list. An operator who trusts a host enough to leave its mail unchecked can also trust its results.

With option (d), a sender only has to leave out a quotation mark, and the field stays. The milter can't know how a mail program reads such a field. Option (f) is the simplest one, and §5 names it too. It also deletes the results of other systems, such as those of a cloud ESP, which a filter of the operator may use.

A field can't be read when its authserv-id breaks the grammar, a comment before the version has no end, or an octet stands there that fits nowhere, such as a CR without LF. The milter then can't tell whose field it is or which version it has. What comes after the version doesn't count: a field of another system with an error in its results stays. A field that begins with a result, such as `spf=pass smtp.mailfrom=a.test`, can be read and has the authserv-id `spf`, so it stays too.

The milter supports version `1`, and a field without a version has this one. The RFC writes its version with one digit (§2.2) and doesn't say what `01` means, so a field with `01` is deleted.

For an unknown version in mail from internal networks, this departs from the SHOULD of §5. The verifier milter changes nothing else in this mail, and the operator knows which versions its own hosts write.

Users' mail is no exception, although it keeps its X-Assaytrum-Sign fields. Users have a reason to mark a message, and none to write results in the name of the operator.

## Consequences

Positive:

- The topmost field with the operator's authserv-id is the one of the verifier milter or of an internal host.
- A sender can't keep a forged field in the message by breaking its beginning.
- No new setting.

Negative:

- A host in an internal network that passes on mail from outside also passes on forged fields. The operator may list only networks where no host does this.
- A field with another version is lost, also when a filter of the operator could read it.
- A field of another system is lost when that system writes its authserv-id or a comment wrongly.
- A DKIM signature that covers a deleted field no longer verifies at a later system. §5 accepts this.

## References

- [Requirements: Checking mail](../reference/requirements.md#checking-mail)
- [Configuration file: Verifier milter](../reference/configuration.md#verifier-milter)
- [RFC 8601 §2.2: Formal Definition](https://www.rfc-editor.org/rfc/rfc8601#section-2.2), [§2.6: Version Tokens](https://www.rfc-editor.org/rfc/rfc8601#section-2.6) and [§5: Removing Existing Header Fields](https://www.rfc-editor.org/rfc/rfc8601#section-5)
- [Reading a field](https://github.com/photom/assaytrum/blob/main/docs/reference/design/authentication-results.md#reading-a-field) in the documents of assaytrum: AR-005 and AR-008
