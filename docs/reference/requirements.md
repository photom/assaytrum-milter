# Requirements

The requirements for assaytrum-milter, with an ID for each one. [Constraints](constraints.md) lists the rules that come from assaytrum, the milter protocol and the mail servers. Those rules hold too, and this document doesn't repeat them. The [glossary](glossary.md) explains the milter's own words, such as verifier milter, signer milter and store entry. The [ADRs](../adr/README.md) hold the reasons for the larger decisions and the options that were considered.

assaytrum-milter is a program that Postfix and Sendmail call for each message. It checks mail that enters the operator's systems with SPF, DKIM, DKIM2 and DMARC, and it signs mail that leaves them with DKIM and DKIM2. When a system between the two changes a message, the milter still has the original and describes the change in the DKIM2 signature.

A section number without a document, and "draft-12", mean [draft-ietf-dkim-dkim2-spec-12](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-spec-12). "The practices draft" is [draft-ietf-dkim-dkim2-bcp-01](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-bcp-01), and "authres-03" is [draft-gondwana-dkim2-authres-03](https://datatracker.ietf.org/doc/html/draft-gondwana-dkim2-authres-03). The cases 1 to 3 and scenario numbers such as 1.5 are those of the deployment scenarios [without DKIM2](../explanation/deployment-scenarios-without-dkim2.md) and [with DKIM2](../explanation/deployment-scenarios-with-dkim2.md).

## Contents

- [Context](#context)
- [Scope](#scope)
- [Supported environments](#supported-environments)
- [Functional requirements](#functional-requirements)
  - [Roles](#roles)
  - [Configuration](#configuration)
  - [Checking mail](#checking-mail)
  - [Acting on the results](#acting-on-the-results)
  - [Users' mail from a cloud ESP](#users-mail-from-a-cloud-esp)
  - [Original messages](#original-messages)
  - [Stores](#stores)
  - [Signing](#signing)
  - [The next DKIM2 signature](#the-next-dkim2-signature)
  - [Recipients](#recipients)
  - [Key rotation](#key-rotation)
  - [DNS](#dns)
- [Non-functional requirements](#non-functional-requirements)
  - [Failures and time](#failures-and-time)
  - [Protection of data](#protection-of-data)
  - [Logs and metrics](#logs-and-metrics)
  - [Packages](#packages)
  - [Quality](#quality)
- [Limits](#limits)
- [Known limitations](#known-limitations)

## Context

```mermaid
flowchart LR
    internet["Internet"] --> first["First MTA"]
    esp["Cloud ESP of the<br/>operator's users"] --> first
    first --> filter["Filters<br/>and aliases"]
    first --> list["Mailing list<br/>software"]
    filter -->|"relayed mail"| last["Last MTA"]
    list -->|"mailing list mail"| last
    own["The operator's own<br/>users and systems"] -->|"own mail"| last
    last --> next["Internet and the<br/>operator's mailboxes"]
    first <-->|"milter protocol"| verifier["Verifier milter"]
    last <-->|"milter protocol"| signer["Signer milter"]
    verifier -->|"store entries with<br/>original messages"| store[("Directory or<br/>S3-compatible storage")]
    store --> signer
```

The verifier milter runs at the first MTA and sees a message as it arrived. It checks mail from the Internet (case 1), and the mail that a cloud email service provider (ESP) such as Gmail or Microsoft 365 hands over for the operator's users (case 2). Mail from the operator's own users and systems goes to the last MTA without a check (case 3). The signer milter runs at the last MTA and sees the message as it leaves, with the MAIL FROM and RCPT TO that go into the DKIM2 signature. The store connects the two milters, since they often run on different hosts.

## Scope

In scope:

- SPF, DKIM, DKIM2 and DMARC checks, and an Authentication-Results field with the results
- DKIM and DKIM2 signatures on the mail of the operator's users, systems and mailing lists, for each domain whose key the operator has
- The next DKIM2 signature on received mail that goes on to a cloud mailbox, another mail system or a mailing list, changed or not
- A new MAIL FROM for changed mail to cloud mailboxes, or the tag `nd=` by arrangement with the ESP
- Original messages in a directory or in S3-compatible storage
- A REST API with which a program of the operator changes the signing keys

Out of scope:

- Changing a message for the operator, such as a footer, a subject tag or a new From field. The list software or the filter does that.
- Rewriting MAIL FROM for a forward to another mail system or for a mailing list. An MTA or the list software does that. The MTAs also keep the list of domains that support DKIM2.
- Splitting a message by its recipients. An MTA does that before the signer milter gets the message (SIG-020).
- Making keys and publishing them in DNS. The operator or its rotation system does that ([Key rotation](#key-rotation)).
- DMARC aggregate and failure reports
- Passing a bounce on to the outside sender (draft-12 §16.3), and checking which message a bounce reports (§16.4). assaytrum reads no MIME structure.
- ARC, BIMI, Sender ID and ADSP
- Spam and virus filtering, and refusing forged bounces

## Supported environments

| ID | What | Supported |
|---|---|---|
| ENV-001 | Operating systems | Debian 12 and later, Rocky Linux 8 and later. CI runs the program on the oldest and the newest version of each: Debian 12 and 13, Rocky Linux 8 and 10 |
| ENV-002 | Processor | x86-64 |
| ENV-003 | MTAs | The newest stable release of Postfix and of Sendmail. Both have to offer version 6 of the milter protocol with `SMFIP_HDR_LEADSPC`, and with `SMFIF_CHGFROM` for a new MAIL FROM (SIG-018). The MTA can run on another host and another operating system |
| ENV-004 | Connection to the MTA | TCP over IPv4 and IPv6. miltertrum has no Unix domain sockets and no TLS |
| ENV-005 | Stores | A directory on a local or shared file system, and storage with an S3-compatible API |
| ENV-006 | Specifications | RFC 7208, RFC 6376 with RFC 8301, RFC 8463 and RFC 8616, RFC 8601, RFC 9989 and RFC 7489. For DKIM2, draft-ietf-dkim-dkim2-spec-12, draft-ietf-dkim-dkim2-dns-04 and draft-gondwana-dkim2-authres-03 |
| ENV-007 | Domains and addresses | ASCII domains, internationalized domains, and the UTF-8 addresses of SMTPUTF8 (RFC 6531) |
| ENV-008 | Keys for signing | DKIM: `rsa-sha256` and `ed25519-sha256`. DKIM2: these two, `nistp384-sha384` and `mldsa44`. RSA keys have 1,024 to 4,096 bits, and the milter warns about a key under 2,048 bits (RFC 8301 §3.2) |

## Functional requirements

### Roles

| ID | Requirement |
|---|---|
| ROL-001 | The program has two roles: verifier milter and signer milter. The verifier milter checks mail that comes in from the Internet or from a cloud ESP, and the signer milter signs mail that leaves. Each listener has one role, and one process can run both. |
| ROL-002 | The verifier milter runs at the first MTA, the one that takes mail in from the Internet and from the cloud ESPs of the operator's users (OUT-001). It is the first milter of that MTA. A milter in front of it could change the message before the check. |
| ROL-003 | The signer milter runs at the last MTA before the message leaves (practices draft §3.4). Nothing changes the message or its envelope after it: no alias, no address rewriting, no header change, no conversion of 8-bit text. Postfix gives a milter the recipients as the client sent them, before it expands aliases, so aliases have to be expanded before this MTA. |
| ROL-004 | One host can run both roles when mail passes through the MTA twice, for example with a second Postfix instance. A how-to guide shows the setup for Postfix and for Sendmail. |
| ROL-005 | The operator gives each listener of the signer milter one mail type: own mail, mailing list mail or relayed mail. Own mail comes from the operator's own users and systems (case 3), and the bounces that the last MTA writes belong to it. Mailing list mail comes from the operator's own list software. Relayed mail has passed the first MTA (cases 1 and 2). The setting has no default ([ADR 0010](../adr/0010-the-listener-gives-the-mail-type.md)). |
| ROL-006 | The MTA sends each mail type to its own listener. The signer milter signs every message of own mail, so a stranger would get the operator's signature if the MTA sent relayed mail to that listener. A how-to guide shows the settings for Postfix and for Sendmail. |

### Configuration

| ID | Requirement |
|---|---|
| CFG-001 | The settings are in one TOML file. [Configuration file](configuration.md) lists them. An unknown key, a missing setting that has no default, or a value outside its range stops the start with an error that names the key. |
| CFG-002 | A command makes the same check as the start (CFG-006) without starting the milter. It also checks the access to the store and to the directories that the settings name. |
| CFG-003 | On `SIGHUP`, the milter reads the file, the key files and the token of the key API (ROT-003) again and closes no connection. When the new settings have an error, it keeps the old ones and logs the error. The form of the log (LOG-002), the settings of the metrics (LOG-003) and the other settings of the key API need a restart, so a change to them counts as an error too. |
| CFG-004 | Private keys, the S3 credentials and the token of the key API are in files of their own, never in the TOML file or on the command line. The milter refuses such a file when users other than its owner and its group can read it. |
| CFG-005 | A setting belongs to the process or to one role. Only the address, the role, the mail type (ROL-005) and the MTA-ID (ORG-004) belong to a listener. An operator that needs different settings for two listeners of one role runs a second process with its own file ([ADR 0021](../adr/0021-a-listener-has-only-its-address-role-mail-type-and-mta-id-and-all-other-settings-belong-to-a-role-or-the-process.md)). |
| CFG-006 | The check of the settings is strict. The milter takes a value only in the form that [Configuration file](configuration.md#values) gives, and never corrects or ignores one. Settings that contradict each other are errors too, and so are settings that can't have an effect. The same document lists [these rules](configuration.md#rules-between-settings). With a listener of the signer milter, the milter also signs a test message for each signing domain that has keys, and verifies the signatures. It reports all errors that it finds, and only warns when it can't know whether a setting is wrong ([ADR 0026](../adr/0026-the-check-of-the-configuration-file-is-strict.md)). |
| CFG-007 | The operator can set other names for the X-Assaytrum-ID field (ORG-005) and the X-Assaytrum-Sign field (SIG-028). Each name begins with `X-`, because DKIM2 leaves fields with such a name out of its hashes (draft-12 §4). The verifier milter and the signer milter need the same names. Otherwise the signer milter finds no store entry (SIG-008), and the Assaytrum ID leaves the operator's systems. The documents use the default names ([ADR 0034](../adr/0034-the-operator-can-set-the-names-of-the-milters-own-header-fields-and-each-name-begins-with-x.md)). |

### Checking mail

| ID | Requirement |
|---|---|
| VFY-001 | The verifier milter runs SPF, DKIM, DKIM2 and DMARC on each message. The operator can turn off each of them, and DMARC needs SPF and DKIM. |
| VFY-002 | It checks every message that reaches the first MTA, except mail from networks that the operator lists as internal. |
| VFY-003 | It adds one Authentication-Results field with all results at the top of the message. The operator sets the authserv-id. |
| VFY-004 | DMARC follows RFC 9989. The operator can choose RFC 7489 instead. |
| VFY-005 | DNS questions go out as soon as the envelope or the header fields allow it, while the body still arrives. |
| VFY-006 | When DMARC follows RFC 7489 (VFY-004), it needs the Public Suffix List. Each release contains a copy, and the milter uses it until it has downloaded a newer one. It downloads the list at most once a day, as [publicsuffix.org](https://publicsuffix.org/list/) asks, and saves it for the next start. The operator can set the path of the saved file with `public_suffix_list_file`. The default is `/var/lib/assaytrum-milter/public_suffix_list.dat`. When a download fails, it goes on with the list that it has ([ADR 0022](../adr/0022-each-release-contains-a-copy-of-the-public-suffix-list.md)). |
| VFY-007 | SPF checks the domain of MAIL FROM and, as RFC 7208 §2.3 recommends, also the HELO name. The operator turns both on or off together (VFY-001). Only the result for MAIL FROM changes the action, and these requirements mean this one wherever they name a result of SPF. A `fail`, `temperror` or `permerror` for the HELO name is therefore no reason to quarantine, refuse or defer a message. Both results are in Authentication-Results and in the log. When MAIL FROM is empty, SPF takes the HELO name as its domain (§2.4), and this result counts as the one for MAIL FROM ([ADR 0038](../adr/0038-the-verifier-milter-checks-spf-for-the-helo-name-too-and-only-the-result-for-mail-from-changes-the-action.md)). |
| VFY-008 | When the transaction has more than one RCPT TO, the DKIM2 result in the Authentication-Results field has no comment. The verifier milter sets `Dkim2Result::text` of assaytrum to `None` for this. The comment can name a RCPT TO that no `rt=` lists, such as a blind copy, and all the other recipients could read it ([ADR 0117 of assaytrum](https://github.com/photom/assaytrum/blob/main/docs/adr/0117-a-dkim2-result-other-than-pass-carries-a-text-and-its-authentication-results-comment-shows-it-in-ascii-up-to-400-characters.md)). This departs from authres-03 §3.3, which says that the comment SHOULD include the string that draft-12 defines for the failure. The log has the reason of the result in any case (LOG-001). |
| VFY-009 | The verifier milter deletes three kinds of Authentication-Results fields that came with the message. RFC 8601 §5 asks for the first two. The first kind has the operator's authserv-id (VFY-003). Small and capital letters count as equal there, and so do an A-label and its U-label. Whatever follows the authserv-id makes no difference ([AR-005 of assaytrum](https://github.com/photom/assaytrum/blob/main/docs/reference/design/authentication-results.md#reading-a-field)). The second kind has a version other than `1`, such as `2` or `01`, whatever its authserv-id is and whatever follows the version ([AR-008 of assaytrum](https://github.com/photom/assaytrum/blob/main/docs/reference/design/authentication-results.md#reading-a-field)). RFC 8601 defines version 1, and a field without a version has this one (§2.2). The third kind can't be read up to the place of the version: its authserv-id or a comment before the version breaks the grammar, or an octet stands there that fits nowhere, such as a CR without LF. The milter can't tell whether such a field belongs to the first two kinds, and a more tolerant program may take it for one of the operator. The rules hold for every message, users' mail (OUT-002) included, except for mail from internal networks (VFY-002). The hosts in these networks are the trusted MTAs of §5. §5 says that an MTA SHOULD remove a field with an unknown version in their mail too, and the milter departs from this. The checks still see the deleted fields, because a DKIM signature can cover them ([ADR 0043](../adr/0043-the-verifier-milter-deletes-authentication-results-fields-with-the-operators-authserv-id-an-unknown-version-or-an-unreadable-beginning-except-in-mail-from-internal-networks.md)). |
| VFY-010 | A DKIM signature counts the same when its key is in test mode (`t=y`): DMARC uses its signing domain, and it can show that a message is users' mail (OUT-002). This departs from RFC 6376 §3.6.1, which says that verifiers MUST NOT treat a message from a signer in testing mode differently from an unsigned one. RFC 9989 §4.4.1 counts each signature that validates, and says nothing about the flag. The DKIM result in Authentication-Results has a comment that names the test mode ([ADR 0042](../adr/0042-a-dkim-signature-counts-the-same-when-its-key-is-in-test-mode.md)). |

### Acting on the results

| ID | Requirement |
|---|---|
| ACT-001 | The operator sets an action for each of these outcomes: SPF `fail`, DKIM2 FAIL, DKIM2 PERMERROR, an untrusted DKIM2 LOCALPASS (ACT-005), and DMARC `fail` under the effective policy `quarantine` and under the effective policy `reject` (ACT-008). The verifier milter accepts a message with any other result, and records the result in Authentication-Results, unless another requirement says otherwise. This includes SPF `softfail`, for which alone a receiver SHOULD NOT reject a message (RFC 7208 §8.5), and an SPF `permerror` that comes from a broken SPF record. |
| ACT-002 | The actions are to accept the message, to quarantine it in the MTA, and to reject it with 550 and an enhanced status code 5.7.x (ACT-017). |
| ACT-003 | The default action is to accept the message and to add the results. RFC 9989 §7.4 says that a receiver MUST NOT reject a message solely because of `p=reject`. A receiver that knows nothing else about the message MUST treat it as under `p=quarantine`. The milter has no quarantine of its own. The filter or the mail server behind it can put the message into the spam folder by the results, or the operator sets the action that quarantines it in the MTA (ACT-002). An operator who sets the action to reject for the effective policy `reject` departs from §7.4, unless the action is only for its own domains (ACT-013). The description of the setting says so ([ADR 0016](../adr/0016-the-milter-accepts-mail-by-default-and-the-operator-sets-the-actions.md)). |
| ACT-004 | On DKIM2 TEMPERROR, the verifier milter defers the message with 451 4.7.5 (draft-12 §13.2 and §13.3), because it can still pass and get a store entry when the sending server tries again. The operator can choose to accept the message instead: when the DNS of a signing domain stays broken, the sending server gives up and returns the message, even if the operator accepts a DKIM2 FAIL. The original of a message accepted this way isn't stored, and Authentication-Results says `temperror`. |
| ACT-005 | LOCALPASS never counts as a pass. The operator lists the signing domains whose null body recipes it trusts, and its own signing domains always count as trusted. A LOCALPASS is trusted when every null body recipe that the result names comes from such a domain, and the verifier milter then accepts the message. For an untrusted one, the operator sets the action (ACT-001), because §13.1 leaves this to the local policy. The same action applies to a message under an arrangement (ACT-011) that has an untrusted null body recipe. |
| ACT-006 | The log names the outcome, the published policy, the test mode and the action, also when the action is to accept the message. |
| ACT-014 | On SPF `temperror`, the verifier milter defers the message with 451 4.7.24 when the operator has set an action other than to accept for SPF `fail` (ACT-001). Otherwise it accepts the message and records `temperror` in Authentication-Results. RFC 7208 §8.6 allows both, and RFC 7372 §3.2 defines this code in place of the 4.4.3 that §8.6 names. Where the action for SPF `fail` doesn't apply (ACT-011, ACT-012, OUT-005), this rule doesn't apply either. |
| ACT-015 | When SPF gives `permerror` because the check reached a limit of assaytrum, the verifier milter takes the action for SPF `fail` (ACT-001). The most likely limit is `dns_question_count`, which all checks of a message share. The check of the settings keeps this limit high enough for all of them (CFG-006), and this rule is a second barrier: a sender that used up the questions with another check could otherwise get around an action for `fail`. The limits of RFC 7208 §4.6.4, such as ten terms with a DNS lookup, are no limits of assaytrum: an SPF record that goes over them is broken. Where the action for SPF `fail` doesn't apply (ACT-011, ACT-012, OUT-005), this rule doesn't apply either ([ADR 0047](../adr/0047-spf-and-dmarc-count-as-failed-when-a-limit-of-assaytrum-stops-them.md)). |
| ACT-007 | On DMARC `temperror`, the verifier milter defers the message with 451 4.4.3 when it would quarantine or reject a `fail` under the same effective policy (ACT-008). When the policy isn't known, because the policy tag is undetermined or the DMARC record couldn't be read, it defers the message if the operator has set an action other than to accept for either policy. Otherwise it accepts the message and records `temperror` in Authentication-Results. It never reports `temperror` as a pass. RFC 9989 §4.10.1 allows both ([ADR 0018](../adr/0018-the-verifier-milter-defers-a-message-when-a-temporary-error-hides-a-result-that-matters.md)). |
| ACT-008 | The effective policy decides the action for DMARC `fail`, `temperror` and `permerror`, where it is known (ACT-001, ACT-007, ACT-010). It is the published value of the policy tag that applied (`p`, `sp` or `np`). In test mode it is one level below: `quarantine` for `reject`, and `none` for `quarantine`. The test mode is `t=y` (RFC 9989 §4.7) or, in RFC 7489 mode, `pct=0` (RFC 7489 §6.6.4). Under `none`, DMARC is no reason to quarantine, reject or defer a message, also when `none` comes from an invalid policy tag (RFC 9989 §4.10.1). |
| ACT-009 | When the outcomes of one message ask for different actions, the first of these decides: reject, defer, quarantine, accept. Outcomes with the same action are in this order: the refusal of OUT-006, SPF, DKIM2, DMARC, users' mail (OUT-003). The first one gives the code of the reply, except where ACT-017 gives 5.7.26. A retry can't help a message that is rejected anyway, but it can give a clear result to one that would be quarantined. |
| ACT-010 | On DMARC `threat`, the verifier milter takes the action for the effective policy `reject`, unless the operator sets one for `threat`. The From fields of such a message give no single domain that DMARC can check, so a sender could use them to get around `p=reject`. RFC 9989 §11.5 allows refusing the message. DMARC `permerror` means that the check reached a limit of assaytrum, and the sender may have caused this on purpose. When assaytrum already knew the policy of the From domain, the message gets the action for a `fail` under the effective policy (ACT-008, ACT-013). When the policy wasn't known yet, the message gets the action for `threat`. If its From domain is one of the operator's own, it gets the action that the operator has set for `reject` under ACT-013 instead, when there is one ([ADR 0047](../adr/0047-spf-and-dmarc-count-as-failed-when-a-limit-of-assaytrum-stops-them.md)). |
| ACT-011 | An arrangement with a cloud ESP lets the verifier milter accept a message whose highest DKIM2 signature has `nd=` (§12.3). For each arrangement, the operator sets the signing domains that the ESP uses for such a signature, and the operator's own domain that `nd=` names. When the signature fits an arrangement, and the message has a DKIM2 FAIL only because the next signature is missing, the actions for DKIM2 FAIL, SPF and DMARC don't apply (2.8, 2.9). |
| ACT-012 | The actions for SPF and DMARC also don't apply when DKIM2 gives PASS or a trusted LOCALPASS (ACT-005), and the highest signature is from a signing domain of the operator. This is mail that the cloud ESP of the operator's users forwards and signs (2.4). SPF can fail there when the operator's SPF record doesn't name the ESP. DMARC can fail because the From field names the outside sender, whose DKIM signature is broken when the operator's filter changed the message on its way in (1.3, 1.4). A lower signature of the operator isn't enough: anyone who gets a signed message from the operator can change its Subject or Reply-To field, record the change in a recipe, and send it back with DKIM2 PASS ([ADR 0017](../adr/0017-only-the-highest-dkim2-signature-can-turn-off-the-actions-for-spf-and-dmarc.md)). |
| ACT-013 | The operator can set the two DMARC actions of ACT-001 separately for its own domains, which means for a From domain that is one of its signing domains or a subdomain of one. Without this setting, the general actions apply. The operator can reject forged mail this way and still accept the mail of other domains with `p=reject`. RFC 9989 §7.4 asks for knowledge beyond the policy, and the operator knows which systems send mail for its own domains. Mail that its users sent to an outside mailing list can also fail when it comes back, if the list changes the message and keeps the From field. The how-to guide states this. |
| ACT-016 | When the first line of the header section begins with a space or a tab, the verifier milter refuses the message with 550 5.6.0. The results of the checks and the actions of ACT-001 make no difference, and mail from internal networks isn't checked for this (VFY-002). No correct message begins this way (RFC 5322 §2.2). The line would become a part of the Authentication-Results field that the milter puts above it (§2.2.3), and a sender could add a result such as `dmarc=pass` with it. Postfix and Sendmail end the header section before such a line and never hand it to a milter, so this rule is a second barrier ([ADR 0040](../adr/0040-the-verifier-milter-refuses-a-message-whose-header-section-begins-with-a-space-or-a-tab.md)). |
| ACT-017 | When an action rejects a message, the reply is 550 with the enhanced status code of the check that failed. It is 5.7.23 for SPF `fail` and 5.7.24 for an SPF `permerror` (RFC 7372 §3.2), 5.7.20 for DKIM2 FAIL and PERMERROR (draft-12 §13.3), and 5.7.1 for an untrusted LOCALPASS and for DMARC (RFC 9989 §7.2). When the actions for more than one of SPF, DKIM2 and DMARC reject the message, it is 5.7.26 (RFC 7372 §4). A message that OUT-006 refuses gets 5.7.1 (RFC 3463 §3.8), also when one of these actions rejects it too ([ADR 0046](../adr/0046-the-refusal-of-other-mail-from-a-cloud-esp-has-the-code-5-7-1-and-comes-before-the-results-of-the-checks.md)). The text of a 550 or 451 reply names each check that the code stands for, such as `DMARC`. For OUT-006, it says that the server takes only mail of its own users from this service. No text holds anything from the message or from DNS ([ADR 0044](../adr/0044-a-rejected-message-gets-the-enhanced-status-code-of-the-check-that-failed-and-a-fixed-text.md)). |
| ACT-018 | The actions for SPF and DMARC don't apply to some messages (OUT-005, ACT-011, ACT-012), and a temporary error can hide that a message is one of them. This is the case under OUT-003. It is also the case when DKIM2 gives TEMPERROR, and the highest DKIM2 signature has the domains of ACT-011 or ACT-012. The verifier milter then leaves out the actions for SPF and DMARC and the refusal of OUT-006, and defers the message, because a rejected message couldn't pass at the next try. When the operator accepts messages with DKIM2 TEMPERROR (ACT-004), this error is no reason to leave them out. A sender could otherwise get around them with a signing domain whose DNS doesn't answer ([ADR 0045](../adr/0045-the-verifier-milter-defers-a-message-while-a-temporary-error-hides-that-the-actions-for-spf-and-dmarc-dont-apply.md)). |

### Users' mail from a cloud ESP

The operator's users at a cloud ESP send their mail through the first MTA (case 2). The ESP also forwards mail of outside senders from their mailboxes. The signer milter signs only the users' mail in the name of the operator, and it has to tell the two apart.

| ID | Requirement |
|---|---|
| OUT-001 | For each cloud ESP, the operator lists the signing domains of the DKIM signatures that the ESP adds to users' mail, and the From domains that the users may use. The ESP has to use such a signing domain for this operator alone. All customers of an ESP share its IP addresses, so an address doesn't show whose mail it is. |
| OUT-002 | A message counts as users' mail when it has a DKIM signature from a listed signing domain that passes, and when its From domain is one that the operator has listed for the same ESP, or a subdomain of it. A message that the ESP forwards for an outside sender has another From domain. |
| OUT-003 | When a temporary error keeps a DKIM signature from a listed signing domain from being checked, the verifier milter defers the message with 451 4.7.5. The signer milter couldn't recognize the users' mail without this result. |
| OUT-005 | The actions for SPF and DMARC (ACT-001, ACT-007, ACT-010, ACT-014, ACT-015) don't apply to users' mail. Both can fail there: SPF when the operator's SPF record doesn't name the ESP, and DMARC when the signing domain of the ESP isn't aligned with the From domain. |
| OUT-006 | The operator can list the networks of a cloud ESP and have the verifier milter refuse each message from them that is neither users' mail nor under an arrangement (ACT-011). ACT-009 and ACT-017 give the reply. This also refuses the mail that the ESP forwards without an arrangement, and the mail of its other customers to the operator's users. It suits a first MTA that takes only outgoing mail. |
| OUT-007 | The MTA decides who may relay mail, not the milter. An MTA that relays for all addresses of a cloud ESP is an open relay for every customer of this ESP, unless the milter refuses their messages (OUT-006). The how-to guide explains how to prevent this. |
| OUT-008 | The signer milter reads the DKIM results from the topmost Authentication-Results field that has the authserv-id set by the operator. It doesn't check the signature of the ESP itself, because a filter may have broken it. Anyone can write such a field, and only the verifier milter deletes forged ones (VFY-009). Mail may therefore reach a listener for relayed mail only through the first MTA. The how-to guide states this ([ADR 0009](../adr/0009-the-signer-milter-recognizes-the-users-mail-by-the-dkim-result-in-authentication-results.md)). |

### Original messages

A forwarded message gives the signer milter two problems. The signer milter MUST NOT sign the message unless it was fully verified when it arrived, or an arrangement covers it (draft-12 §12). When something changed the message, the signer milter also has to describe how to get the earlier version back (§12.1). The store entry of the verifier milter solves both.

```mermaid
sequenceDiagram
    participant M as First MTA
    participant V as Verifier milter
    participant S as Store
    participant L as List or filter
    participant X as Last MTA
    participant N as Signer milter
    M->>V: Message
    V->>V: Check with DKIM2, result PASS
    V->>V: Remove X-Assaytrum-ID fields that came with it
    V->>S: Write the store entry
    V->>M: Add X-Assaytrum-ID, accept
    M->>L: Message
    L->>X: Changed message
    X->>N: Changed message
    N->>S: Read the store entry of the topmost X-Assaytrum-ID
    N->>N: Compare the two messages
    N->>X: Add Message-Instance and DKIM2-Signature, delete X-Assaytrum-ID
```

| ID | Requirement |
|---|---|
| ORG-001 | The verifier milter writes a store entry for each message that the signer milter may sign again, before it accepts or quarantines the message. This is a message with DKIM2 PASS, or one that misses PASS only because an arrangement leaves the next signature to the operator (ACT-011), because of null body recipes from the operator's own signing domains, or because of both (2.9). The verifier milter doesn't know where a message will go, so the destination makes no difference. A quarantined message needs the store entry too: when the operator releases it, the MTA sends it on without calling the verifier milter again. It writes no store entry for other messages: §12 forbids another signature on one that didn't pass, and one without DKIM2 fields needs no recipe. |
| ORG-002 | A store entry holds the version of its format, the Assaytrum ID, the time, the reason why the message may get the next DKIM2 signature (ORG-001), and the message. The message is as the verifier milter received it, but without X-Assaytrum-ID fields. When it has more than `store_entry_size` bytes (LIM-001), the store entry holds only its header fields. A store entry is one file or one S3 object, so no reader finds half of it. [Store entry](store-entry.md) specifies the format. |
| ORG-003 | The Assaytrum ID is `<MTA-ID>.<queue ID>.<random part>`. The random part has 128 bits from the operating system. The first two parts help an operator to find the message in the log of the MTA. They can name two messages, because Postfix uses its short queue IDs again by default (`enable_long_queue_ids = no`). The random part makes the Assaytrum ID unique, and nobody can guess the one of another message ([ADR 0008](../adr/0008-the-signer-milter-finds-the-original-by-an-assaytrum-id-with-a-random-part-in-an-x-header-field.md)). |
| ORG-004 | The MTA-ID is the host name that the MTA sends in the macro `j`, unless the operator sets one for the listener. Several MTAs can share one milter process, and each then has its own MTA-ID. |
| ORG-005 | The verifier milter puts the Assaytrum ID in an X-Assaytrum-ID field at the top of the message that it hands on. DKIM2 leaves `X-*` fields out of its hashes (§4), so the field needs no recipe. For this reason the name starts with `X-`, although RFC 6648 §3 advises against that in new names. |
| ORG-006 | The verifier milter removes every X-Assaytrum-ID field that a message has when it arrives, before it stores the message and adds its own field. Mail from an internal network keeps the fields (VFY-002): a filter there can hand a message back to the first MTA, and the signer milter then still finds its store entry. The signer milter reads the topmost one and deletes them all, so that no Assaytrum ID leaves the operator's systems. |
| ORG-007 | The signer milter checks the form of the Assaytrum ID before it makes a file name or an S3 key from it. An Assaytrum ID with another character, such as `/`, counts as none. Spaces, tabs and line breaks around the Assaytrum ID in its field don't count. The milter asks the MTA for the leading space of each value ([constraints](constraints.md#from-the-callbacks-to-assaytrum)), and other software can fold the field. |
| ORG-008 | When the message still has the hashes of its highest Message-Instance, the next DKIM2 signature needs no new Message-Instance. Otherwise the signer milter compares the message with the original, as assaytrum's guide [Forward a changed message with DKIM2](https://github.com/photom/assaytrum/blob/main/docs/how-to/forward-a-changed-message.md#compare-two-versions-of-the-message) describes. It finds every change between the two MTAs, so the operator doesn't have to say what a filter does. |
| ORG-009 | A store entry counts for a message only when the original fits the highest Message-Instance of the message. Otherwise, it can belong to another message, and the signer milter goes on as without a store entry (SIG-008). When the header fields changed, assaytrum finds this during the signing. When they didn't change, the signer milter itself compares them with those of the original. A user can see the Assaytrum ID of a message in an on-premises mailbox and put it into another message. |
| ORG-010 | The milter keeps a store entry after its first use, because a list can send one message in many copies. |
| ORG-011 | The signer milter reads a store entry only for a message that needs the next DKIM2 signature. A store that can't be reached then delays no other message, such as unchanged mail to a cloud mailbox (1.2). When the header fields changed, the message needs the signature in any case. Otherwise, the signer milter knows only at the end of the message whether it needs one, and reads the store entry then. With a null body recipe (SIG-009), it needs only the header fields of the original. |

### Stores

| ID | Requirement |
|---|---|
| STO-001 | The operator chooses a directory, S3-compatible storage or no store. The verifier milter and the signer milter use the same one. Without a store, the signer milter can't add the next DKIM2 signature (SIG-027). An operator that doesn't use DKIM2, or that signs only its own mail, needs no store. |
| STO-002 | In a directory, the verifier milter writes a store entry under a temporary name, syncs it to the disk, renames it and syncs each directory that changed. The store entries are in subdirectories ([Store entry](store-entry.md#place-in-the-store)). The directory can be on a file system that several hosts share. |
| STO-003 | For S3, the operator sets the endpoint, the region, the bucket, a key prefix, and whether the bucket goes in the path or in the host name. Requests are signed with AWS Signature Version 4. |
| STO-004 | The milter checks the certificate of the S3 endpoint. It accepts an `http://` endpoint only when the operator allows it. |
| STO-005 | The verifier milter only writes to S3, and the signer milter only reads, so the operator can give each of them credentials for that alone. |
| STO-006 | Store entries expire (`store_entry_lifetime`). The verifier milter deletes expired ones from a directory, by the time of the last change to the file. In S3, the operator sets a lifecycle rule, and a how-to guide shows one. |
| STO-007 | When the verifier milter can't write a store entry, it defers the message with 451 4.3.0. The operator can choose to accept the message without a store entry. |
| STO-008 | When the signer milter can't reach the store, it defers the message with 451 4.3.0. |
| STO-009 | When the milter has to keep a whole message until its end, the message stays in memory up to `message_memory` and goes into a temporary file when it is larger. The verifier milter keeps a message for its store entry, and the signer milter keeps one to compare the bodies. With a directory store, the verifier milter writes the file into the store (STO-002). All other temporary files are in `temp_directory`. The default is `/var/tmp`, because `/tmp` is in memory by default on Debian 13. The milter removes the name of such a file right after it opens the file. No file then stays behind when the milter stops early. The verifier milter also deletes temporary files in the store that are older than one day. |

### Signing

The mail type of the listener (ROL-005) decides which messages get the operator's signatures. The operator can limit this to marked messages (SIG-028). A DKIM2 signature is either the first one of a message, or the next one after those of other systems. The signer milter chooses as follows, and each next signature also needs a store entry (SIG-027):

```mermaid
flowchart TD
    has(["Does the message<br/>have DKIM2 fields?"])
    has -->|"No"| type(["Is it own mail,<br/>users' mail, or mailing<br/>list mail with a From field<br/>of the operator?"])
    has -->|"Yes"| nd(["Does the highest<br/>signature have nd=?"])
    type -->|"Yes"| first["First signature<br/>(SIG-015)"]
    type -->|"No"| none["No DKIM2 signature<br/>(SIG-014, SIG-023,<br/>SIG-025)"]
    nd -->|"No"| fits(["Does it still fit<br/>the message and<br/>its envelope?"])
    nd -->|"Yes"| next["Next signature<br/>(SIG-016, SIG-024)"]
    fits -->|"Yes"| none
    fits -->|"No"| from(["What is in<br/>MAIL FROM?"])
    from -->|"Nothing, or an address<br/>of the operator"| next
    from -->|"The outside<br/>sender's address"| domain(["What did the operator<br/>set for the recipient<br/>domain?"])
    domain -->|"Nothing"| none
    domain -->|"A new<br/>MAIL FROM"| rewrite["New MAIL FROM and<br/>next signature (SIG-018)"]
    domain -->|"nd="| ndsig["Next signature<br/>with nd= (SIG-019)"]
```

| ID | Requirement |
|---|---|
| SIG-001 | For each signing domain, the operator sets the keys and whether they sign with DKIM, DKIM2 or both. |
| SIG-002 | Each message of own mail gets a DKIM signature and the first DKIM2 signature. |
| SIG-022 | Each message of mailing list mail gets a DKIM signature, because a list should sign what it distributes (RFC 6377 §5.8). It gets the first DKIM2 signature only when its From domain is one of the operator's (1.9). |
| SIG-023 | Users' mail (OUT-002) among the relayed mail gets the same signatures as own mail. The signer milter adds nothing to other relayed mail without DKIM2 fields. That mail comes from outside senders, and a stranger could otherwise get the signature of the operator by naming its domain in the From field. |
| SIG-028 | For each mail type, the operator can have the signer milter sign only marked messages. A message is marked when its topmost X-Assaytrum-Sign field has the value `yes`, in small letters. Spaces, tabs and line breaks around the value don't count. A message without the mark gets no DKIM signature and no first DKIM2 signature, even where SIG-002, SIG-021, SIG-022 or SIG-023 gives it one, and the log says so. The mark never adds a signature that these requirements don't give, because an outside sender can write the field too. The setting is off by default. When it is on, a message that has lost the field goes on unsigned and can fail DMARC ([ADR 0033](../adr/0033-the-operator-can-have-the-signer-milter-sign-only-marked-messages.md)). |
| SIG-029 | A message with an empty MAIL FROM needs no mark, because an MTA normally writes its bounces without the field. The next DKIM2 signature needs none either: a changed message without it gets FAIL at the next hop. |
| SIG-030 | The verifier milter deletes all X-Assaytrum-Sign fields from a message, unless it is users' mail (OUT-002) or comes from an internal network (VFY-002). These two come from the operator's own users and systems, which may mark a message. The signer milter deletes the fields of every message before it leaves, also when it needs no mark. |
| SIG-015 | The first DKIM2 signature goes to a message that has no DKIM2 fields (§12), also when it already has a DKIM signature. |
| SIG-003 | For DKIM2, the signing domain is the MAIL FROM domain or a parent of it (§10.8). For a first signature or after a new From field, it also has to fit the From domain (§12.4). |
| SIG-010 | When MAIL FROM is empty, as in the bounces of the last MTA, the signing domain of the first DKIM2 signature follows from the From field alone. The one of the next signature has to match a recipient in the highest signature (§7.1). |
| SIG-004 | For DKIM, the signing domain is the From domain or a parent of it. When the operator has no key for them, it is the signing domain of the DKIM2 signature that the signer milter adds, or else the MAIL FROM domain or a parent of it. |
| SIG-005 | A domain can have several keys at once, with different algorithms and selectors. With DKIM2, all keys of a domain sign in one field (practices draft §3.2). Their signatures are alternatives, separated by `\|` in `s=`, so one valid signature is enough (§10.9). A receiver that doesn't know the algorithm of one key, such as `mldsa44`, can then still verify the signature of another ([ADR 0037](../adr/0037-several-dkim2-keys-of-a-domain-sign-as-alternatives-and-one-valid-signature-is-enough.md)). |
| SIG-008 | When a message should get a DKIM2 signature and the signer milter can't add it, the message goes on, and the log says why. It keeps any DKIM signature that SIG-002, SIG-021, SIG-022 or SIG-023 gives it. This covers a missing store entry, a changed body that needs a full recipe when the store entry has only the header fields (LIM-001), a signing that stops with an error, and a changed body without a null body recipe while the From field names an outside sender (§11.2). When the message came in with DKIM2, a receiver that checks DKIM2 gets FAIL and may refuse it. |
| SIG-026 | The operator can choose to refuse, with a 550 reply, the messages of SIG-008 that have a store entry. The sender then hears of the failure. Without a store entry, MAIL FROM can be forged, and the bounce would go to someone who never sent the message. The signer milter never refuses a message with an empty MAIL FROM in this way, because a bounce is the only notice of a failure. |
| SIG-009 | A body recipe puts removed lines back into the message, and each recipient can read them. The operator sets for each mail type whether every changed body gets a null body recipe instead. The default is yes for own mail and relayed mail, and no for mailing list mail. When a filter changes the body of relayed mail and leaves the From field of the outside sender, §11.2 allows only a null body recipe (1.4, 1.19). Mailing list mail should do without it: when the software writes an address of the list into the From field, the recipes restore the old body and the old From field, and the subscriber's system can check the original message (1.7). An exception is a list behind a filter that removes viruses or private text, because each subscriber could read them in the recipe (practices draft §7.6; [ADR 0015](../adr/0015-the-operator-turns-null-body-recipes-on-or-off-for-each-mail-type.md)). |
| SIG-011 | For DKIM, the operator can set the header fields to sign, the lifetime of the signature and the canonicalization. The defaults are `relaxed/relaxed`, no expiration, and a list that names From once more than the message has it. |
| SIG-012 | assaytrum verifies each signature with the public key before the signer milter adds it, so a wrong key file doesn't damage mail. The operator can turn this off. |
| SIG-017 | A message from outside can have a forged From field with the operator's domain. When it goes through a mailing list, the DKIM signature of SIG-022 would make it pass DMARC. When an MTA rewrites MAIL FROM for a forward, SPF would do the same. The first MTA therefore has to refuse such messages, for example with the DMARC policy `p=reject` for its domains and the action to reject (ACT-013). For a mailing list, software that writes a new From field into each message prevents this too. The how-to guide states this. |

### The next DKIM2 signature

A message that came in with DKIM2 needs another signature when something behind the first MTA changed the message or its envelope.

| ID | Requirement |
|---|---|
| SIG-014 | When the hashes, MAIL FROM and RCPT TO of a message still fit its highest DKIM2 signature, the signer milter adds no DKIM2 signature (§12.2). The next hop can check the message without one. This is the usual case for mail to a cloud mailbox that no filter changed (1.2), and for mail that a cloud ESP forwards and signs (2.4, 2.5). |
| SIG-027 | The signer milter adds the next DKIM2 signature only to a message that has a store entry (ORG-001). When the message differs from the original, it adds a Message-Instance with a recipe for each change (ORG-008). |
| SIG-016 | When the highest signature no longer fits the message or its envelope, and MAIL FROM is empty or in a domain of the operator, the signer milter adds the next DKIM2 signature. A forward to another mail system (1.5) and mailing list mail (1.6, 1.7) are the usual cases. The domain of the MAIL FROM that the MTA or the list software wrote has to match a recipient in the highest signature (§7.1). |
| SIG-018 | For recipient domains that the operator lists, such as those of its cloud mailboxes, the signer milter writes a new MAIL FROM itself (1.3, 1.4). It does this when MAIL FROM is the address of the outside sender, and the message or a recipient no longer fits the highest signature. The operator lists bounce addresses for its signing domains. One of them fits when its domain is the domain of a recipient in the highest signature, or a subdomain of that domain (§7.1). The signer milter takes an address in the same domain before one in a subdomain, and otherwise the first in the file. When none fits, it adds no next signature (SIG-008). MAIL FROM changes only together with the next signature ([ADR 0013](../adr/0013-the-signer-milter-rewrites-mail-from-for-changed-mail-to-cloud-mailboxes-and-uses-nd-only-by-arrangement.md), [ADR 0027](../adr/0027-a-signing-domain-can-have-several-bounce-addresses.md)). |
| SIG-019 | For a recipient domain whose ESP has an arrangement, the operator sets the signing domain of the ESP instead. Under the conditions of SIG-018, the signer milter then writes this domain into `nd=` of the next signature, and MAIL FROM stays (§12.3; 1.18, 1.19). The operator's signing domain of this signature is the domain of a recipient in the highest signature, or a parent of it (§7.1). |
| SIG-024 | After a signature with `nd=` (ACT-011), the signer milter always adds the next one, also when nothing changed. Its signing domain is the one in `nd=` (§12.3; 2.8, 2.9). |
| SIG-025 | When MAIL FROM is the address of the outside sender and the recipient domains are listed for neither SIG-018 nor SIG-019, the signer milter adds nothing. This is normal for on-premises mailboxes (1.1) and for forwards to a domain that doesn't support DKIM2, so SIG-008 doesn't apply ([ADR 0014](../adr/0014-a-forward-gets-a-signature-only-with-dkim2-and-the-mtas-write-its-mail-from.md)). |
| SIG-021 | A message that is due for the next DKIM2 signature and has a store entry also gets a DKIM signature, for next hops that don't check DKIM2. When all its recipients are in the domains of SIG-018 and SIG-019, it gets none, because their ESP checks DKIM2. |

### Recipients

| ID | Requirement |
|---|---|
| SIG-006 | The next DKIM2 signature gets the flag `exploded` when copies of the message go to more than one address (§12.5). This holds for all mailing list mail, for a transaction with several recipients, and for a message that was sent to an alias with several recipients. The operator lists such an alias only when its copies leave in separate transactions, because the signer milter sees one transaction at a time. It finds the alias in `rt=` of the highest signature. A first signature never gets the flag ([ADR 0012](../adr/0012-the-signer-milter-counts-recipients-for-exploded-and-the-operator-lists-only-aliases-whose-copies-leave-separately.md)). |
| SIG-007 | `rt=` holds every RCPT TO of the transaction, and each recipient can read it. A blind copy MUST NOT appear there (§10.6). When a transaction has several recipients and one of them isn't in To or Cc, the signer milter adds no first DKIM2 signature, and none at all to mailing list mail, and logs why. The next signature of relayed mail needs no such check, because the sender already had to keep blind copies apart. |
| SIG-013 | A mailing list needs one recipient per transaction at the signer milter. The recipients of a list normally aren't in To or Cc, so a list that sends to several of them in one transaction would never get a DKIM2 signature (SIG-007). The how-to guide states this as a requirement for lists and shows the setting of the MTA in front of the signer milter. |
| SIG-020 | A transaction has only one MAIL FROM, so all its recipients have to need the same one. On a listener for relayed mail, when MAIL FROM is the address of the outside sender, the first recipient decides which kind the transaction takes: recipient domains with a new MAIL FROM (SIG-018), those with the same domain in `nd=` (SIG-019), or all others. The signer milter refuses each recipient of another kind with 452 4.5.3 and logs its domain. It hasn't seen the header fields at this point, so this also applies to mail without DKIM2. The MTA sends the message to the refused recipient later. To avoid the delay, the MTA in front of the signer milter uses a route of its own for each kind, by the domain of the recipient. The how-to guide shows this for Postfix and for Sendmail ([ADR 0011](../adr/0011-the-mta-splits-relayed-mail-by-recipient-domain-and-the-signer-milter-refuses-mixed-recipients-with-452.md)). |

### Key rotation

Operators change their signing keys regularly (practices draft §3.5). The keys of a signing domain are in files, or they come through the key API. With the API, a program of the operator makes each key, publishes the public key in DNS and sends the private key to each signer milter. These documents call this program the rotation system. [Key API](key-api.md) specifies the requests and the answers, and the architecture shows [a rotation with two hosts](../explanation/architecture.md#signing-keys).

| ID | Requirement |
|---|---|
| ROT-001 | For each signing domain, the operator chooses whether the keys are in files that the configuration file names, or come through the key API. A signing domain never has keys of both kinds. Keys in files change with `SIGHUP` (CFG-003; [ADR 0035](../adr/0035-each-signer-milter-has-a-rest-api-for-its-signing-keys-and-a-web-server-in-front-of-it-handles-tls.md)). |
| ROT-002 | The key API is a REST API over HTTP. Each process with a listener of the signer milter serves its own. The rotation system can add a key or replace one, list the keys, select those that sign, and remove one. The API reaches only signing domains whose keys come through it. |
| ROT-003 | The key API has no TLS, and its requests carry private keys. It therefore listens only on a loopback address, such as `127.0.0.1`. When the rotation system is on another host, the operator runs a web server such as Apache or NGINX next to the signer milter. The web server handles TLS and certificates and passes the requests on. Each request also needs a token, because every program on the host can reach the address. The milter reads the token from a file (CFG-004). |
| ROT-004 | The signer milters of an operator don't know about each other. When several hosts sign for a domain, the rotation system sends each request to every host and compares the lists of keys that they give. It can repeat a request without harm, because the same key or the same selection again changes nothing. |
| ROT-005 | The milter saves each change in its key directory before it answers. It writes a file under a temporary name, syncs it to the disk, renames it and syncs the directory. After a restart, it signs with the saved selection. Two processes can't use the same key directory: the second one doesn't start. |
| ROT-006 | A new key doesn't sign until it is selected. One request names all keys that sign for the domain, and says for each one whether it signs with DKIM, DKIM2 or both (SIG-001). The selection holds for each SMTP session that begins after the answer. A session that is already open keeps its keys until it ends. |
| ROT-007 | Before a selection takes effect, the milter checks it like keys in files (CFG-006). It also signs a test message with each selected key alone, and verifies it with the key record in DNS, without using its cache. When a signature doesn't verify or DNS gives no answer, the old selection stays. The rotation system therefore publishes a key before it selects the key. When it changes the record of an old selector, it also waits until the TTL of the old record has passed, because other DNS servers can still have that record. The milter can't see this ([ADR 0036](../adr/0036-the-key-api-selects-only-keys-that-are-in-dns-and-takes-a-new-key-under-an-old-selector-after-14-days.md)). |
| ROT-008 | The milter refuses to replace or remove a key that is selected. |
| ROT-009 | A rotation system can use a few selectors in turn, such as `key1`, `key2` and `key3`. Mail that the old key of a selector has signed can still be on its way, and a DKIM2 signature can pass for 14 days (§14.3). The milter therefore refuses a new key under this selector until 14 days after the old one was last selected. It remembers this time also when the old key was removed. A request can ask for an earlier change, for example because somebody has stolen the key. A key that was never selected can be replaced at any time. Reusing a selector departs from the practices draft §3.5, which says that selector names SHOULD NOT be reused: a receiver can't tell a forged message from one that the old key has signed. A new selector for each key follows the practices draft (ADR 0036). |
| ROT-010 | A signing domain whose keys come through the key API can have no selected key, for example after the first start. The signer milter then defers each message that would get a signature of this domain, with 451 4.3.0. Without the signature, the message could fail DMARC. SIG-003 and SIG-004 choose the signing domain as if it had keys. |

### DNS

| ID | Requirement |
|---|---|
| RSV-001 | The milter asks the recursive servers of `/etc/resolv.conf` or the ones that the operator sets. It asks each server at most twice, one server after the other. It asks over UDP, and again over TCP when an answer was cut. It doesn't use the search list of `/etc/resolv.conf`, because each name of a check is complete. |
| RSV-002 | It keeps answers for as long as their TTL allows, up to `dns_cache_count` entries. When CNAME records lead to an answer, the smallest TTL counts. It keeps the answer that a name or a record doesn't exist for the time that the SOA record in the answer gives (RFC 2308 §5), and doesn't keep it without such a record. |
| RSV-003 | A timeout is a temporary failure, and so is each response code other than NOERROR and NXDOMAIN, such as SERVFAIL or REFUSED (RFC 7208 §4.4). An answer that matches the question (RSV-004) but has content that the milter can't read counts like SERVFAIL. The milter never takes any of these for an empty answer, and doesn't keep them. It also reads the upper bits of the response code, which EDNS adds (RFC 6891 §6.1.3). Without them, the code BADVERS looks like NOERROR. |
| RSV-004 | An answer counts only when it comes from the address and port that the question went to, reaches the address and port that the question left from, and has the same ID, name, type and class (RFC 5452 §9.1). The milter ignores any other answer and goes on waiting, so that a forged one can't end a lookup. |
| RSV-005 | Each question over UDP has a random ID and a new socket with a random port from 1,024 to 65,535 (RFC 5452 §9.2). The random numbers come from the operating system. |
| RSV-006 | When several messages have the same question at the same time, the milter asks it once. If it asked several times, a forged answer would only have to match one of the open questions (RFC 5452 §5). |
| RSV-007 | After three wrong answers to one question, the milter asks it over TCP, where answers are harder to forge (RFC 5452 §9.3). |
| RSV-008 | The milter uses and keeps only the records of the name that it asked for, or of a name to which CNAME records in the same answer lead. It ignores all other records (RFC 5452 §6). |
| RSV-009 | The milter takes at most 1,232 bytes over UDP and says so in the question (EDNS, RFC 6891). A larger answer would travel in fragments, which are easier to forge (RFC 9715). A server that doesn't know EDNS answers with the response code FORMERR (RFC 6891 §7). The milter then asks the question again without EDNS. |
| RSV-010 | Somebody who can change the traffic between the milter and the recursive server can still forge answers. The how-to guide therefore recommends a recursive server on the same host that validates DNSSEC. |

## Non-functional requirements

### Failures and time

| ID | Requirement |
|---|---|
| FAI-001 | An error inside the milter defers the message with 451 4.3.0. No error lets a message through as if it had passed a check. |
| FAI-002 | The end-of-message stage ends within `message_time`, before the MTA gives up. Postfix waits 300 seconds (`milter_content_timeout`), and Sendmail 5 minutes. |
| FAI-003 | When the MTA ends a message early, the milter frees its memory and deletes temporary files. |
| FAI-004 | On `SIGTERM`, the milter takes no new connection and serves the open ones for 5 seconds more. Then it closes each connection on which it waits for the MTA, also in the middle of a message. When it still works on a command of the MTA, it first finishes this command, for at most `shutdown_time` (LIM-024). The MTA treats a closed connection like a milter that is down. When it defers mail in this case (FAI-005), the sending server tries again ([ADR 0028](../adr/0028-after-sigterm-the-milter-serves-its-connections-for-5-seconds-and-then-finishes-only-running-commands.md)). |
| FAI-005 | A how-to guide sets the action of the MTA for a milter that is down. Postfix 3.11 and later ends the SMTP session by default (`milter_default_action`). |

### Protection of data

| ID | Requirement |
|---|---|
| PRT-001 | The milter runs as a user of its own without privileges. |
| PRT-002 | Only that user can read the store entries in a directory, the temporary files and the key directory, because they hold whole messages and private keys. |
| PRT-003 | Whoever can write to the store can make the signer milter sign a message that nobody checked. The documents say so and show how to give write access to the verifier milter alone. |
| PRT-004 | The log holds domains, queue IDs, results, and the selectors and fingerprints of keys. It holds no addresses, no client IP address, no message text, and no random part of an Assaytrum ID. An operator can turn on traces, which hold header fields. |
| PRT-005 | The connection to the MTA has no encryption or login. The default listener address is `127.0.0.1`, and the documents say to use a firewall for other addresses. |
| PRT-006 | No answer of the key API, no log entry and no trace holds a private key or the token. |
| PRT-007 | Whoever has the token can decide with which keys the signer milter signs for the domains of the key API. The documents say that the token needs the same protection as a private key. |

### Logs and metrics

[Telemetry](telemetry.md) lists the log entries and the metrics, and has the rules for their levels and values.

| ID | Requirement |
|---|---|
| LOG-001 | For each message, the milter writes one log entry with the role, the MTA-ID, the queue ID, the action and the time it took. The verifier milter adds each result with its reason, the domains that SPF checked, the signing domain of each DKIM signature, the From domain, and whether the message is users' mail. The signer milter adds the mail type, the signing domain of each signature that it made, and whether it wrote a new MAIL FROM. |
| LOG-002 | The log goes to the standard output, as text or as JSON. |
| LOG-003 | The milter offers the metrics of miltertrum over OpenTelemetry. It adds counts of results, actions, signatures and refused recipients (SIG-020), and the time and failures of DNS and the store. |
| LOG-004 | For each request that changes the keys of a signing domain, and for each request that the key API refuses, the milter writes one log entry. It has the kind of request, the signing domain, the selector, the fingerprint of the key and the result. |

### Packages

| ID | Requirement |
|---|---|
| PKG-001 | Each release has one program. It is built for the C library of Rocky Linux 8 (glibc 2.28), the oldest of the supported systems, and runs on all of them. |
| PKG-002 | The program uses no OpenSSL of the system, since the supported systems have different versions of it. |
| PKG-003 | A release has a `.deb` and an `.rpm` package with a systemd unit. The unit works with systemd 239 (Rocky Linux 8). It gives the milter 310 seconds to stop, a little more than FAI-004 can take with the highest `shutdown_time`. It turns off core dumps with `LimitCORE=0`, because a dump can hold private keys. |
| PKG-004 | The milter depends on one exact version of assaytrum from crates.io, because the DKIM2 part of assaytrum's API can change in any release. |
| PKG-005 | Until its first release, the milter depends on a fixed commit of miltertrum. Each release of the milter depends on miltertrum 0.1.0 or later from crates.io. |
| PKG-006 | A release has the license texts of all code and data in the program: the crates with their C code and their data, and the standard library of Rust. The texts come with the program and are also in the `.deb` and the `.rpm` package. Licenses such as MIT and BSD ask for this. For the Public Suffix List (VFY-006), they hold the text of the Mozilla Public License 2.0 and say where to get the list, as §3.2 of that license asks. |

### Quality

| ID | Requirement |
|---|---|
| QLT-001 | Scenarios come before tests, and each scenario names a requirement or a section of a specification. |
| QLT-002 | CI sends mail through the newest Postfix and Sendmail, built from source, with both roles and the three mail types, and checks the result with assaytrum. |
| QLT-003 | CI starts the program on the four versions that ENV-001 names for CI. |
| QLT-004 | Tests of the S3 store run against an S3-compatible server in a container. Test names are under `.test`, and no test needs the internet. |
| QLT-005 | Parsers of outside input, such as the Assaytrum ID, store entries, DNS answers, S3 answers and the requests to the key API, have fuzz targets. |
| QLT-006 | The code follows the style and the size limits of assaytrum. |
| QLT-007 | Tests run the resolver against a DNS server of their own. It sends forged, cut, late and malformed answers, and covers each rule of RSV-001 to RSV-009. |
| QLT-008 | Tests send each request of [Key API](key-api.md) over HTTP, and cover each rule of ROT-001 to ROT-010 and each error. The DNS server of QLT-007 answers the questions about key records. |

## Limits

These are settings with a default and a range. A value outside the range is an error (CFG-001).

| ID | Setting | Default | Range | When it is reached |
|---|---|---|---|---|
| LIM-001 | `store_entry_size`, bytes of one stored message | 50 MiB | 1 MiB to 1 GiB | The verifier milter checks the message as usual, and the store entry holds only the header fields (ORG-002). The message can still get the next DKIM2 signature, except when its body changed and the mail type uses full recipes (SIG-009). By default, Postfix accepts messages up to 10,240,000 bytes, and Sendmail has no limit |
| LIM-002 | `store_entry_lifetime` | 14 days | 1 hour to 14 days | The store entry is deleted. A DKIM2 signature fails 14 days after its time (§14.3), so an older one has no use |
| LIM-003 | `compare_memory`, for all messages held to compare. Each message counts with its bytes plus 160 bytes for each of its lines | 512 MiB | 64 MiB to 64 GiB | The next message waits, and gets a 451 reply when `message_time` ends. A message that needs more than the whole limit goes on as in SIG-008 |
| LIM-004 | `message_time`, for the end-of-message stage | 120 s | 30 s to 240 s | 451 4.3.0 |
| LIM-005 | `dns_query_time`, for one try | 5 s | 1 s to 30 s | The next server or the next try |
| LIM-006 | `dns_time`, for all questions of one message | 30 s | 20 s to 120 s | Temporary failure. RFC 7208 §4.6.4 asks for at least 20 s |
| LIM-007 | `dns_cache_count` | 10,000 | 0 to 1,000,000 | The oldest entry goes |
| LIM-008 | `store_time`, for one try | 10 s | 1 s to 60 s | The next try |
| LIM-009 | `store_retry_count` | 2 | 0 to 5 | As for a store that can't be reached (STO-007, STO-008) |
| LIM-010 | `recipient_count`, in one transaction | 1,000 | 1 to 100,000 | 452 4.5.3 for each further RCPT TO |
| LIM-011 | `added_field_size`, bytes of one added field | 60,000 | 4,096 to 1,048,576 | The signer milter leaves the field out and goes on as in SIG-008. The [constraints](constraints.md#added-header-fields-and-the-next-hop) say why |
| LIM-012 | Signing domains. The signer milter needs at least one | The operator sets them | 0 to 100,000 | An error at the start |
| LIM-013 | Keys of one signing domain, selected or not. When they are in files, the signer milter needs at least one | The operator sets them | 0 to 16 | An error at the start. The key API refuses a new key |
| LIM-014 | `max_connections` | 10,000 | 1 to 1,000,000 | miltertrum closes the new connection |
| LIM-015 | Signing domains of cloud ESPs (OUT-001) | The operator sets them | 0 to 100,000 | An error at the start |
| LIM-016 | Recipient domains with a new MAIL FROM or `nd=` (SIG-018, SIG-019) | The operator sets them | 0 to 100,000 | An error at the start |
| LIM-017 | Aliases with several recipients (SIG-006) | The operator sets them | 0 to 100,000 | An error at the start |
| LIM-018 | Trusted signing domains of other operators (ACT-005) | The operator sets them | 0 to 100,000 | An error at the start |
| LIM-019 | `dns_lookup_count`, lookups at the same time | 1,000 | 1 to 10,000 | The next lookup waits, and `dns_time` goes on |
| LIM-023 | `message_memory`, bytes of one kept message in memory (STO-009) | 256 KiB | 0 to 16 MiB | The message goes into a temporary file |
| LIM-024 | `shutdown_time`, for a command of the MTA that the milter still works on 5 seconds after `SIGTERM`, such as the end-of-message stage (FAI-004) | 30 s | 1 s to 300 s | The milter closes the connections that are still open. The MTA then acts as for a milter that is down (FAI-005) |

These limits are fixed:

| ID | What | Range |
|---|---|---|
| LIM-020 | MTA-ID | 1 to 63 letters, digits and hyphens. In a host name from the macro `j`, each dot becomes a hyphen, and only the first 63 characters count |
| LIM-021 | Queue ID | 1 to 64 letters and digits, with their case kept |
| LIM-022 | Random part | 26 characters of base32 (RFC 4648 §6), with small letters and without padding |
| LIM-025 | The body of a request to the key API | At most 16,384 bytes |
| LIM-026 | Connections to the key API | At most 16 at the same time. A client has 10 seconds to send a request |

A whole Assaytrum ID has at most 155 characters. It fits in a file name (255 bytes on the usual Linux file systems) and in an S3 key (1,024 bytes).

The operator can also set each of [assaytrum's limits](https://github.com/photom/assaytrum/blob/main/docs/reference/design/limits.md#limits-of-a-check-or-a-signing), with the defaults and ranges of that table. The [rules for limits](configuration.md#rules-for-limits) allow fewer values for some of them.

## Known limitations

| Limitation | Effect |
|---|---|
| List software can drop the X-Assaytrum-ID field, or write a new message, such as a digest | The signer milter finds no store entry (SIG-008), or signs the message as a new one |
| Software in front of the signer milter can drop the X-Assaytrum-Sign field | When the operator lets only marked messages be signed, the message goes on without its DKIM signature and its first DKIM2 signature (SIG-028) |
| A filter changes a message that a cloud ESP has signed with DKIM2 | The next hop gets FAIL, because another signature would break the chain of custody (§7.1). The ESP therefore leaves users' mail without a DKIM2 signature (2.1), and forwarded mail needs an arrangement (2.8) |
| A forwarded message has no DKIM2 fields | It goes on without a signature of the operator (SIG-023). The DKIM signature of its sender still passes if nothing changed the message |
| An MTA forwards a message with DKIM2 and keeps the MAIL FROM of the sender | The signer milter adds nothing (SIG-025), and a next hop that checks DKIM2 gets FAIL (§12.2) |
| A list keeps the From field and changes the body of another domain's message | The message gets no DKIM2 signature, because §11.2 asks for a new From field (SIG-008), and the next hop gets FAIL. The list software has to write an address of the list into the From field. With a null body recipe (SIG-009), the best result is LOCALPASS |
| An alias leads to several recipients in one transaction | They can read each other's addresses in `rt=` (SIG-007). An MTA that sends the copies in separate transactions prevents this, and the operator then lists the alias (SIG-006) |
| Sendmail calls no milter for the bounces that it writes itself | They leave without a signature, although §16.2 asks for a DKIM2 signature |
| An MTA writes all its bounces with one From domain | The signing domain of a bounce can differ from the one that §16.2 asks for. The deployment scenarios say [which bounces this concerns](../explanation/deployment-scenarios-with-dkim2.md#hard-bounces-and-their-signing-domain) |
| Postfix cuts a header field of more than 60,000 bytes when it has a milter | A very large DKIM2 field breaks at the next hop. LIM-011 keeps such fields out |
| DKIM2 is a draft | Its fields and the settings of this milter can change in any release |
