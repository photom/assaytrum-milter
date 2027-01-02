# Configuration file

Every setting of assaytrum-milter: its key, its values, its default and the requirement behind it. IDs such as CFG-001 are [requirements](requirements.md), which say what the milter does with a setting. The [glossary](glossary.md) explains words such as listener and mail type.

## Contents

- [The file](#the-file)
- [Values](#values)
- [Tables](#tables)
- [Settings of the process](#settings-of-the-process)
- [Listeners](#listeners)
- [Signing domains and keys](#signing-domains-and-keys)
- [Cloud ESPs](#cloud-esps)
- [Field names](#field-names)
- [Verifier milter](#verifier-milter)
- [Signer milter](#signer-milter)
- [Key API](#key-api)
- [Store](#store)
- [Log and metrics](#log-and-metrics)
- [Limits](#limits)
- [Rules between settings](#rules-between-settings)
- [Changes while the milter runs](#changes-while-the-milter-runs)

## The file

The milter reads one file in the format [TOML 1.0](https://toml.io/en/v1.0.0) (CFG-001).

| Option of the program | Meaning |
|---|---|
| `--config <file>` | The file to read. The default is `/etc/assaytrum-milter/assaytrum-milter.toml` |
| `--check` | Runs the check of CFG-002, prints each error and each [warning](#warnings) with its key, and ends. The exit status is 1 with an error, and otherwise 0 |

In the tables below, "None" as the default of a setting means that it is off when it is missing. "Required" means that the milter doesn't start without it.

## Values

| Kind | How it is written |
|---|---|
| Switch | `true` or `false` |
| Number | A TOML integer |
| String | At least one character, without a space at the start or the end and without control characters |
| Time | A string of a whole number and one of the units `s`, `m`, `h` and `d`, such as `"30s"` ([ADR 0024](../adr/0024-times-and-sizes-in-the-configuration-file-have-a-unit.md)) |
| Size | A string of a whole number and one of the units `B`, `KiB`, `MiB` and `GiB`, such as `"50MiB"` (ADR 0024) |
| Domain | A domain name with two or more labels and without a dot at the end, such as `company.test`. Internationalized labels are in Unicode or are A-labels |
| Address | A mail address with such a domain, without a display name and without angle brackets, such as `bounces@company.test` |
| Field name | The name of a header field without the colon, such as `Reply-To`. It has only visible ASCII characters and no colon (RFC 5322 §3.6.8) |
| IP address | An IPv4 or IPv6 address. An IPv4 address in the form of IPv6, such as `::ffff:192.0.2.1`, is an error |
| Network | An IP address, or an address and a prefix length, such as `192.0.2.0/24`. All bits after the prefix are zero |
| Path | An absolute path |
| URL | `https://` or `http://`, a host name or an IP address, and a port if needed. It has no user name, password, query or fragment |

The check of these values is strict (CFG-006, [ADR 0026](../adr/0026-the-check-of-the-configuration-file-is-strict.md)). The milter takes a value only in this form: `"30 s"`, `"30S"` and the number `30` are errors for a time, and so is `"true"` for a switch.

A list holds values of one of these kinds, at least one of them and none twice. Two domains are the same when they differ only in case, or when one has an A-label where the other has Unicode. Two addresses are the same when their domains are the same and the parts before the `@` are equal. Two field names are the same when they differ only in case.

## Tables

A table for one role holds the settings that only this role uses. Settings that both roles need are in shared tables ([ADR 0023](../adr/0023-settings-that-both-roles-need-are-in-shared-tables.md)). An operator can therefore use the same file on the hosts of both roles, except for the listeners.

| Table | What it holds | Used by |
|---|---|---|
| Top of the file | [Settings of the process](#settings-of-the-process) | Both |
| `[[listener]]` | [Listeners](#listeners), one table for each | Both |
| `[[signing_domain]]`, `[[signing_domain.key]]` | [Signing domains and keys](#signing-domains-and-keys) | Both. Only the signer milter uses the keys |
| `[[cloud_esp]]` with `users_mail`, `forwards` and `mailboxes` | [Cloud ESPs](#cloud-esps) | Both |
| `[field_names]` | [Field names](#field-names) | Both |
| `[verifier]`, `[verifier.actions]` | [Checks and actions](#verifier-milter) | Verifier milter |
| `[signer]`, `[signer.require_mark]`, `[signer.null_body_recipes]`, `[signer.dkim]` | [Signatures](#signer-milter) | Signer milter |
| `[key_api]` | [Key API](#key-api) | Signer milter |
| `[store]`, `[store.s3]` | [Store](#store) | Both |
| `[log]`, `[metrics]` | [Log and metrics](#log-and-metrics) | Both |
| `[limits]`, `[assaytrum_limits]` | [Limits](#limits) | Both |

## Settings of the process

| Key | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `authserv_id` | An authserv-id of RFC 8601 §2.2 | Required for the verifier milter | The authserv-id of the operator, normally its domain name (RFC 8601 §2.5). The verifier milter writes it, and deletes fields of others that have it. The signer milter looks for it | VFY-003, VFY-009, OUT-008 |
| `temp_directory` | Path | `/var/tmp` | Where temporary files go | STO-009 |
| `dns_servers` | List of IP addresses, each with an optional port, such as `"127.0.0.1"` or `"[::1]:5353"` | The servers of `/etc/resolv.conf` | The recursive servers for the checks and for the key API. The default port is 53 | RSV-001, ROT-007 |

## Listeners

Each `[[listener]]` table is one listener. The file needs at least one.

| Key | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `address` | IP address | `127.0.0.1` | The address where the milter waits for the MTA. `0.0.0.0` stands for all IPv4 addresses, and `::` for all IPv4 and IPv6 addresses | PRT-005 |
| `port` | 1 to 65,535 | Required | The TCP port | ENV-004 |
| `role` | `"verifier"` or `"signer"` | Required | The role | ROL-001 |
| `mail_type` | `"own"`, `"mailing_list"` or `"relayed"` | Required for the signer milter | The mail type. On a listener of the verifier milter, this key is an error | ROL-005 |
| `mta_id` | 1 to 63 letters, digits and hyphens | The host name that the MTA sends | The MTA-ID of the MTA that uses this listener | ORG-004, LIM-020 |

## Signing domains and keys

Each `[[signing_domain]]` table is one signing domain of the operator. The verifier milter also needs these names, because some of its actions differ for the operator's own domains (ORG-001, ACT-005, ACT-012, ACT-013).

| Key | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `name` | Domain | Required | The signing domain, `d=` in a signature | SIG-001, LIM-012 |
| `keys_from` | `"file"` or `"api"` | `"file"` | Whether its keys are in the tables below or come through the [key API](#key-api) | ROT-001 |
| `bounce_addresses` | List of addresses | None | The addresses that the signer milter can write into MAIL FROM for changed mail to a cloud mailbox. They have to [fit the recipients](#bounce-addresses) | SIG-018 |

Each `[[signing_domain.key]]` table is one key of the signing domain above it. With `"api"` in `keys_from`, the domain has no such table. Only a process with a listener of the signer milter needs the keys. Any other process doesn't open their files.

| Key | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `selector` | A selector of RFC 6376 §3.1 | Required | The selector. The public key is in DNS at `<selector>._domainkey.<name>` | SIG-005 |
| `file` | Path | Required | The [key file](#key-files). Several signing domains can use the same one | CFG-004 |
| `sign_with` | List of `"dkim"` and `"dkim2"` | Required | The signatures that this key makes | SIG-001 |

### Bounce addresses

The domain of a bounce address is `name` or a subdomain of it, because the signing domain has to match MAIL FROM ([draft-12 §10.8](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-spec-12#section-10.8)).

The new MAIL FROM also has to match the highest signature of the message ([draft-12 §7.1](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-spec-12#section-7.1)). An address fits when its domain is the domain of a recipient in this signature, or a subdomain of that domain. An address in a parent domain doesn't fit. An operator with users in `company.test` and in `eu.company.test` therefore needs a bounce address for each of the two, and both can belong to the signing domain `company.test`:

| The message arrived for | `bounces@company.test` | `bounces@eu.company.test` |
|---|---|---|
| `bob@company.test` | Fits | Fits |
| `bob@eu.company.test` | Doesn't fit | Fits |

SIG-018 says which address the signer milter takes when several fit, and what happens when none does.

### Key files

A key file is a PEM file with exactly one private key ([ADR 0025](../adr/0025-a-key-file-is-a-pem-file-and-its-key-gives-the-algorithm.md)). The key gives the algorithm, so the configuration file has no setting for it. The milter ignores other blocks in a key file, such as a public key.

| Key | Form | Signs with | Can sign |
|---|---|---|---|
| RSA | PKCS #8 (RFC 5958), or PKCS #1 (RFC 8017, Appendix A.1.2) | `rsa-sha256` | DKIM and DKIM2 |
| Ed25519 | PKCS #8 (RFC 8410 §7) | `ed25519-sha256` | DKIM and DKIM2 |
| P-384 | PKCS #8 with the form of RFC 5915, or that form alone | `nistp384-sha384` | DKIM2 |
| ML-DSA-44 | PKCS #8 with the seed (RFC 9881 §6) | `mldsa44` | DKIM2 |

A key file with a password is an error, and so is an ML-DSA-44 key without its seed. ENV-008 gives the sizes of RSA keys.

## Cloud ESPs

Each `[[cloud_esp]]` table is one ESP where the operator's users have mailboxes. It has one to three tables of its own, one for each way that mail takes:

```mermaid
flowchart LR
    esp["Cloud ESP"] -->|"users_mail: mail that the<br/>operator's users write"| first["First MTA"]
    esp -->|"forwards: mail that the<br/>ESP forwards with nd="| first
    last["Last MTA"] -->|"mailboxes: mail for the<br/>operator's users"| esp
```

| Key | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `name` | String | Required | A name for the log and for errors | |
| `networks` | List of networks | None | The addresses from which the ESP sends mail | OUT-006 |
| `refuse_other_mail` | Switch | `false` | Refuses mail from `networks` that is neither users' mail nor under an arrangement | OUT-006 |
| `users_mail.dkim_domains` | List of domains | Required in this table | The signing domains of the DKIM signatures that the ESP adds to users' mail | OUT-001, LIM-015 |
| `users_mail.from_domains` | List of domains | Required in this table | The From domains that the users may use | OUT-001 |
| `forwards.signing_domains` | List of domains | Required in this table | The signing domains that the ESP uses for a DKIM2 signature with `nd=` | ACT-011 |
| `forwards.nd` | Domain | Required in this table | The operator's own domain that `nd=` of these signatures names | ACT-011, SIG-024 |
| `mailboxes.recipient_domains` | List of domains | Required in this table | The recipient domains of the mailboxes at this ESP | SIG-018, LIM-016 |
| `mailboxes.nd` | Domain | None | The signing domain of the ESP that `nd=` of the next signature names. Without it, the signer milter writes a new MAIL FROM | SIG-018, SIG-019 |

## Field names

The table `[field_names]` gives the names of the milter's own header fields. Both milters need the same names (CFG-007).

| Key in `[field_names]` | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `assaytrum_id` | Field name of 3 to 64 characters that begins with `X-` | `"X-Assaytrum-ID"` | The field that carries the Assaytrum ID | CFG-007, ORG-005 |
| `assaytrum_sign` | The same | `"X-Assaytrum-Sign"` | The field that marks a message for signing | CFG-007, SIG-028 |

## Verifier milter

| Key in `[verifier]` | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `spf`, `dkim`, `dkim2`, `dmarc` | Switch | `true` | Runs this check. `spf` stands for the checks of MAIL FROM and of the HELO name | VFY-001, VFY-007 |
| `dmarc_rfc` | `9989` or `7489` | `9989` | The RFC that DMARC follows | VFY-004 |
| `public_suffix_list_file` | Path | `/var/lib/assaytrum-milter/public_suffix_list.dat` | Where the milter saves the Public Suffix List, when DMARC follows RFC 7489 | VFY-006 |
| `internal_networks` | List of networks | None | Mail from these addresses isn't checked, and the milter trusts its Authentication-Results, X-Assaytrum-ID and X-Assaytrum-Sign fields | VFY-002, VFY-009, ORG-006, SIG-030 |
| `trusted_signing_domains` | List of domains | None | Signing domains of others whose null body recipes the operator trusts | ACT-005, LIM-018 |
| `accept_without_store_entry` | Switch | `false` | Accepts a message whose store entry can't be written | STO-007 |

The keys in `[verifier.actions]` take `"accept"`, `"quarantine"` or `"reject"` (ACT-002):

| Key in `[verifier.actions]` | Default | The action for | Requirement |
|---|---|---|---|
| `spf_fail` | `"accept"` | SPF `fail`, and a `permerror` that comes from a limit of assaytrum | ACT-001, ACT-015 |
| `dkim2_fail` | `"accept"` | DKIM2 FAIL | ACT-001 |
| `dkim2_permerror` | `"accept"` | DKIM2 PERMERROR | ACT-001 |
| `dkim2_untrusted_localpass` | `"accept"` | An untrusted LOCALPASS | ACT-005 |
| `dmarc_quarantine` | `"accept"` | DMARC `fail` under the effective policy `quarantine`, and a `permerror` under it | ACT-001, ACT-008, ACT-010 |
| `dmarc_reject` | `"accept"` | DMARC `fail` under the effective policy `reject`, and a `permerror` under it. The value `"reject"` departs from RFC 9989 §7.4 | ACT-001, ACT-003, ACT-008, ACT-010 |
| `dmarc_threat` | The value of `dmarc_reject` | DMARC `threat`, and a `permerror` without a known policy | ACT-010 |
| `own_dmarc_quarantine` | The value of `dmarc_quarantine` | As `dmarc_quarantine`, for the operator's own domains | ACT-013 |
| `own_dmarc_reject` | The value of `dmarc_reject` | As `dmarc_reject`, for the operator's own domains. When it is set, it also decides on a `permerror` without a known policy for them, in place of `dmarc_threat` | ACT-010, ACT-013 |

One more key in this table has other values:

| Key in `[verifier.actions]` | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `dkim2_temperror` | `"defer"` or `"accept"` | `"defer"` | What happens on DKIM2 TEMPERROR | ACT-004 |

SPF `temperror` and DMARC `temperror` have no key, because they follow from the actions above (ACT-007, ACT-014).

## Signer milter

| Key in `[signer]` | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `refuse_unsigned` | Switch | `false` | Refuses a message with a store entry when the signer milter can't add the DKIM2 signature that it needs | SIG-026 |
| `verify_signatures` | Switch | `true` | Verifies each new signature with the public key before it goes into the message | SIG-012 |
| `aliases` | List of addresses | None | Aliases with several recipients whose copies leave in separate transactions | SIG-006, LIM-017 |

| Key in `[signer.require_mark]` | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `own`, `mailing_list`, `relayed` | Switch | `false` | A message of this mail type needs the mark in X-Assaytrum-Sign to get a DKIM signature or the first DKIM2 signature | SIG-028 |

| Key in `[signer.null_body_recipes]` | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `own`, `relayed` | Switch | `true` | Each changed body of this mail type gets a null body recipe | SIG-009 |
| `mailing_list` | Switch | `false` | The same for mailing list mail | SIG-009 |

| Key in `[signer.dkim]` | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `header_fields` | List of field names | The [list of assaytrum](https://photom.github.io/assaytrum/api/assaytrum/struct.DkimSigning.html#structfield.headers) | The header fields that DKIM signs. From has to be one of them | SIG-011 |
| `oversign` | List of field names | Those of From, Reply-To, Subject, To and Cc that `header_fields` has | The names of `header_fields` that `h=` names once more than the message has them. From has to be one of them | SIG-011 |
| `canonicalization` | `"relaxed/relaxed"`, `"relaxed/simple"`, `"simple/relaxed"` or `"simple/simple"` | `"relaxed/relaxed"` | The canonicalization of the header section and of the body | SIG-011 |
| `lifetime` | Time, `1h` to `365d` | None | How long the signature is valid, written as `x=` | SIG-011 |

## Key API

The table `[key_api]` turns on the [key API](key-api.md) of the signer milter. A process without a listener of the signer milter ignores it and doesn't open its files.

| Key in `[key_api]` | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `address` | A loopback address: an IPv4 address that begins with `127.`, or `::1` | `127.0.0.1` | The address where the milter waits for requests | ROT-003 |
| `port` | 1 to 65,535 | Required | The TCP port | ROT-003 |
| `token_file` | Path | Required | A file with the token. It has one line of 32 to 512 letters, digits and the characters `-`, `.`, `_`, `~`, `+` and `/`, and `=` only at the end (RFC 6750 §2.1) | ROT-003, CFG-004 |
| `directory` | Path | `/var/lib/assaytrum-milter/keys` | The key directory. The milter creates it when it is missing, and no other program writes to it | ROT-005 |

## Store

| Key in `[store]` | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `type` | `"directory"`, `"s3"` or `"none"` | Required when the verifier milter checks DKIM2, when a key of the signer milter signs with DKIM2, or when a signing domain has `"api"` in `keys_from` | Where the store entries are | STO-001 |
| `directory` | Path | Required for `"directory"` | The directory | STO-002 |

The table `[store.s3]` belongs to the type `"s3"`:

| Key in `[store.s3]` | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `endpoint` | URL without a path | Required | The address of the S3 service, such as `https://s3.company.test` | STO-003 |
| `region` | Letters, digits and hyphens | Required | The region that the signature of each request names | STO-003 |
| `bucket` | 3 to 63 small letters, digits, dots and hyphens | Required | The bucket | STO-003 |
| `bucket_in` | `"path"` or `"host"` | Required | Whether the bucket goes in the path or in the host name of a request | STO-003 |
| `key_prefix` | 1 to 512 letters, digits and the characters `/`, `.`, `_` and `-` | None | What each S3 key begins with | STO-003 |
| `credentials_file` | Path | Required | A TOML file with the keys `access_key_id` and `secret_access_key`, and no others | CFG-004, STO-005 |
| `allow_http` | Switch | `false` | Allows an `endpoint` that begins with `http://` | STO-004 |

## Log and metrics

[Telemetry](telemetry.md) lists the log entries and the metrics.

| Key | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `log.format` | `"text"` or `"json"` | `"text"` | The form of the log | LOG-002 |
| `log.trace` | `"off"`, `"summary"` or `"full"` | `"off"` | Writes the trace of assaytrum for each message to the log. A trace can hold addresses and header fields | PRT-004 |
| `metrics.endpoint` | URL | None | The address of an OpenTelemetry collector that takes OTLP over HTTP | LOG-003 |
| `metrics.interval` | Time, `1s` to `1h` | `60s` | The time between two transmissions of the metrics | LOG-003 |

## Limits

The table `[limits]` takes the limits of the milter. The [requirements](requirements.md#limits) give the default, the range and the effect of each one.

| Kind | Keys in `[limits]` |
|---|---|
| Time | `store_entry_lifetime` (LIM-002), `message_time` (LIM-004), `dns_query_time` (LIM-005), `dns_time` (LIM-006), `store_time` (LIM-008), `shutdown_time` (LIM-024) |
| Size | `store_entry_size` (LIM-001), `compare_memory` (LIM-003), `added_field_size` (LIM-011), `message_memory` (LIM-023) |
| Number | `dns_cache_count` (LIM-007), `store_retry_count` (LIM-009), `recipient_count` (LIM-010), `max_connections` (LIM-014), `dns_lookup_count` (LIM-019) |

The table `[assaytrum_limits]` takes the [limits of assaytrum](https://github.com/photom/assaytrum/blob/main/docs/reference/design/limits.md#limits-of-a-check-or-a-signing) under the names of that page. They are numbers, also those in octets. An operator that raises the number of signatures or of Message-Instance fields may also have to raise `dns_question_count` ([Rules for limits](#rules-for-limits)).

miltertrum has more settings, such as the timeouts of a connection. The milter uses their defaults, and the file has no keys for them.

## Rules between settings

The check also looks at the settings together. A file that breaks one of these rules stops the start (CFG-006).

### Settings that need another setting

In this table, "a store" means that `store.type` is `"directory"` or `"s3"`. A switch needs the other setting only when it is on.

| Setting | Needs | Reason |
|---|---|---|
| `dmarc` | `spf` and `dkim` | DMARC uses their results (VFY-001) |
| `dmarc_rfc` | `dmarc` | It has no effect otherwise |
| `public_suffix_list_file` | `dmarc`, and `7489` in `dmarc_rfc` | RFC 9989 doesn't use the list |
| `trusted_signing_domains` | `dkim2` | Only DKIM2 has null body recipes |
| Each key in `[verifier.actions]` | The check that its name contains: `spf`, `dkim2` or `dmarc` | The verifier milter would never take the action |
| `own_dmarc_quarantine`, `own_dmarc_reject` | A signing domain | The signing domains are the operator's own domains (ACT-013) |
| A store | `dkim2` | The verifier milter stores a message only because of its DKIM2 result (ORG-001) |
| `accept_without_store_entry`, `refuse_unsigned`, `aliases`, `[signer.null_body_recipes]` | A store | They have no effect on a message that needs no store entry |
| `relayed` in `[signer.require_mark]` | A table `users_mail`, or a store | Without both, relayed mail gets no signature that needs the mark (SIG-021, SIG-023) |
| `[[cloud_esp]]` | `users_mail`, `forwards` or `mailboxes` | It has no effect otherwise |
| `users_mail` | `dkim` | The verifier milter recognizes users' mail by its DKIM signature (OUT-002), and `refuse_other_mail` would refuse all of it |
| `forwards`, `mailboxes` | A store | The signer milter would never add the next signature (SIG-027), but it would still delay recipients (SIG-020) |
| `forwards.nd` | A signing domain with this `name` | The next signature is from this domain (SIG-024) |
| `mailboxes` without `nd` | `bounce_addresses` in at least one signing domain | The signer milter couldn't write a new MAIL FROM (SIG-018) |
| `bounce_addresses` | A table `mailboxes` without `nd` | Nothing else uses them |
| `refuse_other_mail` | `networks`, and `users_mail` or `forwards` | The verifier milter recognizes the mail of the ESP by its addresses. Without one of the two tables, it would refuse all of it |
| `networks` | `refuse_other_mail` | Nothing else uses them |
| `[signer.dkim]` | A key with `"dkim"` in `sign_with`, or a signing domain with `"api"` in `keys_from` | It has no effect otherwise |
| `"api"` in `keys_from` | `[key_api]` | The keys couldn't get to the milter |
| `[key_api]` | A signing domain with `"api"` in `keys_from` | It has no effect otherwise |
| `store.directory`, `[store.s3]` | The `store.type` of the same name | The file would name a place that the milter doesn't use |
| An `endpoint` with `http://` | `allow_http` | STO-004 |
| `allow_http` | An `endpoint` with `http://` | It has no effect otherwise |
| `"host"` in `bucket_in` | An `endpoint` with a host name | A bucket can't go in front of an IP address |
| `metrics.interval` | `metrics.endpoint` | It has no effect otherwise |

A limit that no message can reach isn't an error. A setting of a role without a listener isn't one either, because two hosts can have the same file.

### Rules for each role

These rules hold only when the file has a listener with the role:

| Role | Rule | Reason |
|---|---|---|
| `"verifier"` | At least one of `spf`, `dkim`, `dkim2` and `dmarc` is on | The verifier milter would have no result to write |
| `"signer"` | There is at least one signing domain, and each one with `"file"` in `keys_from` has at least one key | The signer milter has nothing to sign with otherwise |
| `"signer"` | A signing domain with `bounce_addresses` has a key with `"dkim2"` in `sign_with`, and so has the one in `forwards.nd` | The next signature needs this key (SIG-018, SIG-024) |
| `"signer"` | With `mailboxes.nd` or `refuse_unsigned`, at least one signing domain has such a key, or has `"api"` in `keys_from` | Without it, no message gets the signature with `nd=` (SIG-019), and `refuse_unsigned` refuses each message that needs the next signature (SIG-026) |
| `"signer"` | `authserv_id` is set when there is a listener for relayed mail and a table `users_mail` | OUT-008 |
| `"signer"` | The signer milter can sign a test message for each signing domain that has keys, with all its keys and within the limits | This finds a broken key file, a selector that makes no valid DNS name, and a limit that is too low for the signatures (CFG-006) |

For a signing domain with `"api"` in `keys_from`, these rules look at the selected keys, at the start, on a reload and for each new selection (ROT-007). A domain without a selected key breaks none of them.

### Names, addresses and fields

| Rule | Reason |
|---|---|
| When two listeners have the same port, neither address covers the other. `0.0.0.0` covers each IPv4 address, and `::` each IPv4 and IPv6 address | Linux gives the port to only one of them |
| The key API doesn't have the address and port of a listener, and no listener with its port covers its address | The same |
| No two signing domains have the same `name`, and no two keys of one signing domain the same `selector` | Two keys would have the same name in DNS |
| A signing domain with `"api"` in `keys_from` has no table `[[signing_domain.key]]` | It would have keys of both kinds (ROT-001) |
| A bounce address belongs to only one signing domain | The address decides which domain signs |
| No two cloud ESPs have the same `name` | The log couldn't tell them apart |
| A recipient domain is in only one `mailboxes` table | The signer milter couldn't choose between two ways (SIG-020) |
| No network in `networks` of a cloud ESP lies completely inside `internal_networks` | Mail from there isn't checked (VFY-002), so the verifier milter would neither recognize nor refuse it |
| `sign_with` holds `"dkim"` only for an RSA or an Ed25519 key | DKIM has no other algorithm (ENV-008) |
| Each name in `oversign` is also in `header_fields` | assaytrum refuses other names |
| The key directory and the directory store are different, and neither is inside the other | The verifier milter deletes old files in the store (STO-006, STO-009) |
| The two names in `[field_names]` differ | The milter couldn't tell the two fields apart |
| `header_fields` holds neither of the names in `[field_names]` | The signer milter deletes these fields (ORG-006, SIG-030) |

### Rules for limits

| Rule | Reason |
|---|---|
| `recipient_count` is at most `rcpt_to_count` and at most `rt_entry_count` of assaytrum | assaytrum refuses more recipients than these limits |
| `header_field_size` is at most `header_section_size` | [Rule of assaytrum](https://github.com/photom/assaytrum/blob/main/docs/reference/design/limits.md#rules-between-limits) |
| `dns_question_count` is at least 252 + 9 × `dkim_signature_count` + `dkim2_sig_set_count` + `message_instance_count` | So many [questions](https://github.com/photom/assaytrum/blob/main/docs/reference/design/limits.md#dns-questions-within-the-default-limits) can one message need. With fewer, a sender can use them up before SPF and DMARC get theirs (ACT-010, ACT-015) |
| `spf_void_lookup_count` is at least 2 | A void lookup is a DNS question with an empty answer, or for a name that doesn't exist. RFC 7208 §4.6.4 says that SPF implementations SHOULD limit them to two. With a lower limit, SPF gives `permerror` for some correct SPF records. This result counts as a broken record (ACT-015), so the milter would accept a forged message from such a domain, also when the operator rejects on SPF `fail` |
| `dns_query_time` is less than `dns_time` | The first try would otherwise take the whole time, and no other server would be asked |
| `message_time` is more than `dns_time` + `store_time` × (1 + `store_retry_count`) | The milter would otherwise defer a message when DNS or the store fails, also when the operator has chosen to accept it (ACT-004, STO-007) |

### Warnings

The milter starts in these cases, but writes a warning to the log:

| Case | Effect | Why it isn't an error |
|---|---|---|
| No bounce address [fits](#bounce-addresses) a domain in `mailboxes.recipient_domains`. With `mailboxes.nd`, no signing domain with a key for DKIM2 is this domain or a parent of it | Changed mail that arrived for this domain gets no next signature | An alias can lead to a domain in which no mail arrives |
| A domain in `users_mail.from_domains` is neither a signing domain nor a subdomain of one | The DKIM signature of this mail names another domain (SIG-004) | The operator may have no key for the domain |
| A signing domain with `"api"` in `keys_from` has no selected key | The signer milter defers its mail (ROT-010) | The keys come through the key API after the start |
| An RSA key has fewer than 2,048 bits | The signature is weaker than RFC 8301 §3.2 recommends | ENV-008 allows it |

## Changes while the milter runs

A reload applies a changed file (CFG-003). `log.format` and the tables `[metrics]` and `[key_api]` need a restart, because the milter sets up its log, its metrics and the key API only once. A reload reads the token file again, so the token can change without a restart.

The key API never changes the configuration file, and a reload never changes the keys that came through the API. They stay in the key directory when the file no longer names their signing domain, or when its `keys_from` changes to `"file"`. When the domain takes its keys from the API again, the old selection holds. To delete these keys, stop the milter and delete the key directory. The rotation system then has to add and select the keys of the other domains again.

When a name in `[field_names]` changes, some messages can still be between the two milters with a field of the old name. The signer milter doesn't recognize this field. Without its Assaytrum ID, the message gets no next DKIM2 signature (SIG-008), and a mark under the old name doesn't count (SIG-028). The message also leaves with the old field.
