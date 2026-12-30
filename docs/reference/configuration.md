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
- [Verifier milter](#verifier-milter)
- [Signer milter](#signer-milter)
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
| `--check` | Runs the check of CFG-002, prints each error with its key, and ends. The exit status is 0 without an error, and 1 with one |

In the tables below, "None" as the default of a setting means that it is off when it is missing. "Required" means that the milter doesn't start without it.

## Values

| Kind | How it is written |
|---|---|
| Switch | `true` or `false` |
| Number | A TOML integer |
| Time | A string of a whole number and one of the units `s`, `m`, `h` and `d`, such as `"30s"` ([ADR 0024](../adr/0024-times-and-sizes-in-the-configuration-file-have-a-unit.md)) |
| Size | A string of a whole number and one of the units `B`, `KiB`, `MiB` and `GiB`, such as `"50MiB"` (ADR 0024) |
| Domain | A domain name, with internationalized labels in Unicode or as A-labels. The milter compares domains without regard to case |
| Address | A mail address without angle brackets, such as `bounces@company.test` |
| Network | An IP address, or an address and a prefix length, such as `192.0.2.0/24` |
| Path | An absolute path |

A space between the number and the unit is allowed, as in `"30 s"`. A list holds values of one of these kinds.

## Tables

A table for one role holds the settings that only this role uses. Settings that both roles need are in shared tables ([ADR 0023](../adr/0023-settings-that-both-roles-need-are-in-shared-tables.md)). An operator can therefore use the same file on the hosts of both roles, except for the listeners.

| Table | What it holds | Used by |
|---|---|---|
| Top of the file | [Settings of the process](#settings-of-the-process) | Both |
| `[[listener]]` | [Listeners](#listeners), one table for each | Both |
| `[[signing_domain]]`, `[[signing_domain.key]]` | [Signing domains and keys](#signing-domains-and-keys) | Both. Only the signer milter uses the keys |
| `[[cloud_esp]]` with `users_mail`, `forwards` and `mailboxes` | [Cloud ESPs](#cloud-esps) | Both |
| `[verifier]`, `[verifier.actions]` | [Checks and actions](#verifier-milter) | Verifier milter |
| `[signer]`, `[signer.dkim]`, `[signer.null_body_recipes]` | [Signatures](#signer-milter) | Signer milter |
| `[store]`, `[store.s3]` | [Store](#store) | Both |
| `[log]`, `[metrics]` | [Log and metrics](#log-and-metrics) | Both |
| `[limits]`, `[assaytrum_limits]` | [Limits](#limits) | Both |

## Settings of the process

| Key | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `authserv_id` | String | Required for the verifier milter | The authserv-id of the operator, normally its domain name (RFC 8601 §2.5). The verifier milter writes it, and the signer milter looks for it | VFY-003, OUT-008 |
| `temp_directory` | Path | `/var/tmp` | Where temporary files go | STO-009 |

## Listeners

Each `[[listener]]` table is one listener. The file needs at least one.

| Key | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `address` | IPv4 or IPv6 address | `127.0.0.1` | The address where the milter waits for the MTA. `0.0.0.0` stands for all IPv4 addresses, and `::` for all IPv4 and IPv6 addresses | PRT-005 |
| `port` | 1 to 65,535 | Required | The TCP port | ENV-004 |
| `role` | `"verifier"` or `"signer"` | Required | The role | ROL-001 |
| `mail_type` | `"own"`, `"mailing_list"` or `"relayed"` | Required for the signer milter | The mail type. A listener of the verifier milter has none | ROL-005 |
| `mta_id` | String | The host name that the MTA sends | The MTA-ID of the MTA that uses this listener | ORG-004, LIM-020 |

## Signing domains and keys

Each `[[signing_domain]]` table is one signing domain of the operator. The verifier milter also needs these names, because some of its actions differ for the operator's own domains (ORG-001, ACT-005, ACT-012, ACT-013).

| Key | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `name` | Domain | Required | The signing domain, `d=` in a signature | SIG-001, LIM-012 |
| `bounce_address` | Address | None | The new MAIL FROM for changed mail to a cloud mailbox. Its domain is `name` or a subdomain of it | SIG-018 |

Each `[[signing_domain.key]]` table is one key of the signing domain above it. Only a process with a listener of the signer milter needs the keys. Any other process doesn't open their files.

| Key | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `selector` | String | Required | The selector. The public key is in DNS at `<selector>._domainkey.<name>` | SIG-005 |
| `file` | Path | Required | The [key file](#key-files). Several signing domains can use the same one | CFG-004 |
| `sign_with` | List of `"dkim"` and `"dkim2"` | Required | The signatures that this key makes | SIG-001 |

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

Each `[[cloud_esp]]` table is one ESP where the operator's users have mailboxes. It has up to three tables of its own, one for each way that mail takes:

```mermaid
flowchart LR
    esp["Cloud ESP"] -->|"users_mail: mail that the<br/>operator's users write"| first["First MTA"]
    esp -->|"forwards: mail that the<br/>ESP forwards with nd="| first
    last["Last MTA"] -->|"mailboxes: mail for the<br/>operator's users"| esp
```

| Key | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `name` | String | Required | A name for the log and for errors | |
| `networks` | List of networks | Empty | The addresses from which the ESP sends mail | OUT-006 |
| `refuse_other_mail` | Switch | `false` | Refuses mail from `networks` that is neither users' mail nor under an arrangement | OUT-006 |
| `users_mail.dkim_domains` | List of domains | Required in this table | The signing domains of the DKIM signatures that the ESP adds to users' mail | OUT-001, LIM-015 |
| `users_mail.from_domains` | List of domains | Required in this table | The From domains that the users may use | OUT-001 |
| `forwards.signing_domains` | List of domains | Required in this table | The signing domains that the ESP uses for a DKIM2 signature with `nd=` | ACT-011 |
| `forwards.nd` | Domain | Required in this table | The operator's own domain that `nd=` of these signatures names | ACT-011, SIG-024 |
| `mailboxes.recipient_domains` | List of domains | Required in this table | The recipient domains of the mailboxes at this ESP | SIG-018, LIM-016 |
| `mailboxes.nd` | Domain | None | The signing domain of the ESP that `nd=` of the next signature names. Without it, the signer milter writes a new MAIL FROM | SIG-018, SIG-019 |

## Verifier milter

| Key in `[verifier]` | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `spf`, `dkim`, `dkim2`, `dmarc` | Switch | `true` | Runs this check | VFY-001 |
| `dmarc_rfc` | `9989` or `7489` | `9989` | The RFC that DMARC follows | VFY-004 |
| `public_suffix_list_file` | Path | `/var/lib/assaytrum-milter/public_suffix_list.dat` | Where the milter saves the Public Suffix List. It has no use with RFC 9989 | VFY-006 |
| `dns_servers` | List of IP addresses, each with an optional port, such as `"127.0.0.1"` or `"[::1]:5353"` | The servers of `/etc/resolv.conf` | The recursive servers for the checks. The default port is 53 | RSV-001 |
| `internal_networks` | List of networks | Empty | Mail from these addresses isn't checked | VFY-002 |
| `trusted_signing_domains` | List of domains | Empty | Signing domains of others whose null body recipes the operator trusts | ACT-005, LIM-018 |
| `accept_without_store_entry` | Switch | `false` | Accepts a message whose store entry can't be written | STO-007 |

The keys in `[verifier.actions]` take `"accept"`, `"quarantine"` or `"reject"` (ACT-002):

| Key in `[verifier.actions]` | Default | The action for | Requirement |
|---|---|---|---|
| `spf_fail` | `"accept"` | SPF `fail`, and a `permerror` that comes from a limit of assaytrum | ACT-001, ACT-015 |
| `dkim2_fail` | `"accept"` | DKIM2 FAIL | ACT-001 |
| `dkim2_permerror` | `"accept"` | DKIM2 PERMERROR | ACT-001 |
| `dkim2_untrusted_localpass` | `"accept"` | An untrusted LOCALPASS | ACT-005 |
| `dmarc_quarantine` | `"accept"` | DMARC `fail` under the effective policy `quarantine` | ACT-001, ACT-008 |
| `dmarc_reject` | `"accept"` | DMARC `fail` under the effective policy `reject`. The value `"reject"` departs from RFC 9989 §7.4 | ACT-001, ACT-003, ACT-008 |
| `dmarc_threat` | The value of `dmarc_reject` | DMARC `threat` and `permerror` | ACT-010 |
| `own_dmarc_quarantine` | The value of `dmarc_quarantine` | As `dmarc_quarantine`, for the operator's own domains | ACT-013 |
| `own_dmarc_reject` | The value of `dmarc_reject` | As `dmarc_reject`, for the operator's own domains. It also decides on `permerror` for them | ACT-010, ACT-013 |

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
| `aliases` | List of addresses | Empty | Aliases with several recipients whose copies leave in separate transactions | SIG-006, LIM-017 |

| Key in `[signer.null_body_recipes]` | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `own`, `relayed` | Switch | `true` | Each changed body of this mail type gets a null body recipe | SIG-009 |
| `mailing_list` | Switch | `false` | The same for mailing list mail | SIG-009 |

| Key in `[signer.dkim]` | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `header_fields` | List of field names | The [list of assaytrum](https://photom.github.io/assaytrum/api/assaytrum/struct.DkimSigning.html#structfield.headers) | The header fields that DKIM signs | SIG-011 |
| `oversign` | List of field names | From, Reply-To, Subject, To and Cc | The names of `header_fields` that `h=` names once more than the message has them. From has to be one of them | SIG-011 |
| `canonicalization` | `"relaxed/relaxed"`, `"relaxed/simple"`, `"simple/relaxed"` or `"simple/simple"` | `"relaxed/relaxed"` | The canonicalization of the header section and of the body | SIG-011 |
| `lifetime` | Time, `1s` or more | None | How long the signature is valid, written as `x=` | SIG-011 |

## Store

| Key in `[store]` | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `type` | `"directory"`, `"s3"` or `"none"` | Required when the verifier milter checks DKIM2, or when a key of the signer milter signs with DKIM2 | Where the store entries are | STO-001 |
| `directory` | Path | Required for `"directory"` | The directory | STO-002 |

The table `[store.s3]` belongs to the type `"s3"`:

| Key in `[store.s3]` | Value | Default | Meaning | Requirement |
|---|---|---|---|---|
| `endpoint` | URL | Required | The address of the S3 service, such as `https://s3.company.test` | STO-003 |
| `region` | String | Required | The region that the signature of each request names | STO-003 |
| `bucket` | String | Required | The bucket | STO-003 |
| `bucket_in` | `"path"` or `"host"` | Required | Whether the bucket goes in the path or in the host name of a request | STO-003 |
| `key_prefix` | String | Empty | What each S3 key begins with | STO-003 |
| `credentials_file` | Path | Required | A TOML file with the keys `access_key_id` and `secret_access_key` | CFG-004, STO-005 |
| `allow_http` | Switch | `false` | Allows an `endpoint` that begins with `http://` | STO-004 |

## Log and metrics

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

The table `[assaytrum_limits]` takes the [limits of assaytrum](https://github.com/photom/assaytrum/blob/main/docs/reference/design/limits.md#limits-of-a-check-or-a-signing) under the names of that page. They are numbers, also those in octets. An operator that raises one of them may also have to raise `dns_question_count`, as [the page explains](https://github.com/photom/assaytrum/blob/main/docs/reference/design/limits.md#dns-questions-within-the-default-limits). Otherwise a message can use up its DNS questions, and good mail then gets the action for a forged message (ACT-010, ACT-015).

miltertrum has more settings, such as the timeouts of a connection. The milter uses their defaults, and the file has no keys for them.

## Rules between settings

A file that breaks one of these rules stops the start (CFG-001):

| Rule | Reason |
|---|---|
| No two listeners have the same address and port. A listener on `::` allows no listener on an IPv4 address with the same port | One TCP port can't have two listeners, and `::` also takes connections over IPv4 |
| `dmarc` is on only when `spf` and `dkim` are on | VFY-001 |
| When a listener has the role `"signer"`, there is at least one signing domain, and each one has at least one key | The signer milter has nothing to sign with otherwise |
| No two signing domains have the same `name`, and no two keys of one signing domain the same `selector` | Two keys would have the same name in DNS |
| No two cloud ESPs have the same `name` | The log couldn't tell them apart |
| `sign_with` holds `"dkim"` only for an RSA or an Ed25519 key | DKIM has no other algorithm (ENV-008) |
| When a table `mailboxes` has no `nd`, at least one signing domain has a `bounce_address` | The signer milter couldn't write a new MAIL FROM (SIG-018) |
| A recipient domain appears in only one `mailboxes` table | The signer milter couldn't choose between two ways (SIG-020) |
| `forwards.nd` is the `name` of a signing domain. When a listener has the role `"signer"`, one of its keys signs with DKIM2 | The next signature needs this key (SIG-024) |
| `refuse_other_mail` is on only when `networks` isn't empty | The verifier milter recognizes the mail of the ESP by these addresses |
| `authserv_id` is set when there is a listener for relayed mail and a table `users_mail` | OUT-008 |
| `recipient_count` is at most `rcpt_to_count` and at most `rt_entry_count` of assaytrum | assaytrum refuses more recipients than these limits |
| `header_field_size` is at most `header_section_size` | [Rule of assaytrum](https://github.com/photom/assaytrum/blob/main/docs/reference/design/limits.md#rules-between-limits) |

## Changes while the milter runs

A reload applies a changed file (CFG-003). `log.format` and the table `[metrics]` need a restart, because the milter sets up its log and its metrics only once.
