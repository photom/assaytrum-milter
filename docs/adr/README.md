# Architecture decision records

Decisions that shape assaytrum-milter's design and specification, with their context and consequences. These records sit outside the Diátaxis structure of the rest of `docs/`: each one is a dated record of a decision, kept as it was made.

| ADR | Title | Status |
|-----|-------|--------|
| [0001](0001-the-milter-answers-dns-questions-with-a-resolver-of-its-own.md) | The milter answers DNS questions with a resolver of its own | Accepted |
| [0002](0002-the-verifier-milter-drives-each-check-itself-and-runs-the-lookups-in-tasks-of-their-own.md) | The verifier milter drives each check itself and runs the lookups in tasks of their own | Accepted |
| [0003](0003-the-milter-sends-s3-requests-with-hyper-and-rustls-and-signs-them-itself.md) | The milter sends S3 requests with `hyper` and `rustls` and signs them itself | Accepted |
| [0004](0004-a-kept-message-is-in-memory-up-to-a-limit-and-in-a-temporary-file-above-it.md) | A kept message is in memory up to a limit and in a temporary file above it | Superseded by ADR 0029 |
| [0005](0005-the-signer-milter-prepares-the-signatures-that-a-message-may-need-and-picks-one-at-the-end.md) | The signer milter prepares the signatures that a message may need, and picks one at the end | Accepted |
| [0006](0006-one-server-runs-the-listeners-of-both-roles.md) | One server runs the listeners of both roles | Accepted |
| [0007](0007-the-metrics-go-out-through-the-crates-of-opentelemetry.md) | The metrics go out through the crates of OpenTelemetry | Accepted |
| [0008](0008-the-signer-milter-finds-the-original-by-an-assaytrum-id-with-a-random-part-in-an-x-header-field.md) | The signer milter finds the original by an Assaytrum ID with a random part, in an `X-` header field | Accepted |
| [0009](0009-the-signer-milter-recognizes-the-users-mail-by-the-dkim-result-in-authentication-results.md) | The signer milter recognizes the users' mail by the DKIM result in Authentication-Results | Accepted |
| [0010](0010-the-listener-gives-the-mail-type.md) | The listener gives the mail type | Accepted |
| [0011](0011-the-mta-splits-relayed-mail-by-recipient-domain-and-the-signer-milter-refuses-mixed-recipients-with-452.md) | The MTA splits relayed mail by recipient domain, and the signer milter refuses mixed recipients with 452 | Accepted |
| [0012](0012-the-signer-milter-counts-recipients-for-exploded-and-the-operator-lists-only-aliases-whose-copies-leave-separately.md) | The signer milter counts recipients for `exploded`, and the operator lists only aliases whose copies leave separately | Accepted |
| [0013](0013-the-signer-milter-rewrites-mail-from-for-changed-mail-to-cloud-mailboxes-and-uses-nd-only-by-arrangement.md) | The signer milter rewrites MAIL FROM for changed mail to cloud mailboxes, and uses `nd=` only by arrangement | Accepted |
| [0014](0014-a-forward-gets-a-signature-only-with-dkim2-and-the-mtas-write-its-mail-from.md) | A forward gets a signature only with DKIM2, and the MTAs write its MAIL FROM | Accepted |
| [0015](0015-the-operator-turns-null-body-recipes-on-or-off-for-each-mail-type.md) | The operator turns null body recipes on or off for each mail type | Accepted |
| [0016](0016-the-milter-accepts-mail-by-default-and-the-operator-sets-the-actions.md) | The milter accepts mail by default, and the operator sets the actions | Accepted |
| [0017](0017-only-the-highest-dkim2-signature-can-turn-off-the-actions-for-spf-and-dmarc.md) | Only the highest DKIM2 signature can turn off the actions for SPF and DMARC | Accepted |
| [0018](0018-the-verifier-milter-defers-a-message-when-a-temporary-error-hides-a-result-that-matters.md) | The verifier milter defers a message when a temporary error hides a result that matters | Accepted |
| [0019](0019-the-milter-reads-the-public-suffix-list-with-its-own-code.md) | The milter reads the Public Suffix List with its own code | Accepted |
| [0020](0020-spf-and-dmarc-get-the-action-for-a-forged-message-when-a-limit-of-assaytrum-stops-them.md) | SPF and DMARC get the action for a forged message when a limit of assaytrum stops them | Superseded by ADR 0047 |
| [0021](0021-a-listener-has-only-its-address-role-mail-type-and-mta-id-and-all-other-settings-belong-to-a-role-or-the-process.md) | A listener has only its address, role, mail type and MTA-ID, and all other settings belong to a role or the process | Accepted |
| [0022](0022-each-release-contains-a-copy-of-the-public-suffix-list.md) | Each release contains a copy of the Public Suffix List | Accepted |
| [0023](0023-settings-that-both-roles-need-are-in-shared-tables.md) | Settings that both roles need are in shared tables | Accepted |
| [0024](0024-times-and-sizes-in-the-configuration-file-have-a-unit.md) | Times and sizes in the configuration file have a unit | Accepted |
| [0025](0025-a-key-file-is-a-pem-file-and-its-key-gives-the-algorithm.md) | A key file is a PEM file, and its key gives the algorithm | Accepted |
| [0026](0026-the-check-of-the-configuration-file-is-strict.md) | The check of the configuration file is strict | Accepted |
| [0027](0027-a-signing-domain-can-have-several-bounce-addresses.md) | A signing domain can have several bounce addresses | Accepted |
| [0028](0028-after-sigterm-the-milter-serves-its-connections-for-5-seconds-and-then-finishes-only-running-commands.md) | After `SIGTERM`, the milter serves its connections for 5 seconds and then finishes only running commands | Accepted |
| [0029](0029-a-kept-message-is-in-memory-up-to-a-limit-and-the-signer-milter-counts-the-lines-of-the-original.md) | A kept message is in memory up to a limit, and the signer milter counts the lines of the original | Accepted |
| [0030](0030-a-store-entry-begins-with-a-text-block-of-512-bytes-and-the-message-follows.md) | A store entry begins with a text block of 512 bytes, and the message follows | Accepted |
| [0031](0031-the-store-entry-of-a-large-message-holds-its-header-fields.md) | The store entry of a large message holds its header fields | Accepted |
| [0032](0032-a-directory-store-spreads-its-store-entries-over-1024-subdirectories.md) | A directory store spreads its store entries over 1,024 subdirectories | Accepted |
| [0033](0033-the-operator-can-have-the-signer-milter-sign-only-marked-messages.md) | The operator can have the signer milter sign only marked messages | Accepted |
| [0034](0034-the-operator-can-set-the-names-of-the-milters-own-header-fields-and-each-name-begins-with-x.md) | The operator can set the names of the milter's own header fields, and each name begins with `X-` | Accepted |
| [0035](0035-each-signer-milter-has-a-rest-api-for-its-signing-keys-and-a-web-server-in-front-of-it-handles-tls.md) | Each signer milter has a REST API for its signing keys, and a web server in front of it handles TLS | Accepted |
| [0036](0036-the-key-api-selects-only-keys-that-are-in-dns-and-takes-a-new-key-under-an-old-selector-after-14-days.md) | The key API selects only keys that are in DNS, and takes a new key under an old selector after 14 days | Accepted |
| [0037](0037-several-dkim2-keys-of-a-domain-sign-as-alternatives-and-one-valid-signature-is-enough.md) | Several DKIM2 keys of a domain sign as alternatives, and one valid signature is enough | Accepted |
| [0038](0038-the-verifier-milter-checks-spf-for-the-helo-name-too-and-only-the-result-for-mail-from-changes-the-action.md) | The verifier milter checks SPF for the HELO name too, and only the result for MAIL FROM changes the action | Accepted |
| [0039](0039-the-milter-warns-about-dns-after-one-minute-without-a-successful-lookup.md) | The milter warns about DNS after one minute without a successful lookup | Accepted |
| [0040](0040-the-verifier-milter-refuses-a-message-whose-header-section-begins-with-a-space-or-a-tab.md) | The verifier milter refuses a message whose header section begins with a space or a tab | Accepted |
| [0041](0041-the-verifier-milter-deletes-authentication-results-fields-with-the-operators-authserv-id-or-an-unknown-version-except-in-mail-from-internal-networks.md) | The verifier milter deletes Authentication-Results fields with the operator's authserv-id or an unknown version, except in mail from internal networks | Superseded by ADR 0043 |
| [0042](0042-a-dkim-signature-counts-the-same-when-its-key-is-in-test-mode.md) | A DKIM signature counts the same when its key is in test mode | Accepted |
| [0043](0043-the-verifier-milter-deletes-authentication-results-fields-with-the-operators-authserv-id-an-unknown-version-or-an-unreadable-beginning-except-in-mail-from-internal-networks.md) | The verifier milter deletes Authentication-Results fields with the operator's authserv-id, an unknown version or an unreadable beginning, except in mail from internal networks | Accepted |
| [0044](0044-a-rejected-message-gets-the-enhanced-status-code-of-the-check-that-failed-and-a-fixed-text.md) | A rejected message gets the enhanced status code of the check that failed, and a fixed text | Accepted |
| [0045](0045-the-verifier-milter-defers-a-message-while-a-temporary-error-hides-that-the-actions-for-spf-and-dmarc-dont-apply.md) | The verifier milter defers a message while a temporary error hides that the actions for SPF and DMARC don't apply | Accepted |
| [0046](0046-the-refusal-of-other-mail-from-a-cloud-esp-has-the-code-5-7-1-and-comes-before-the-results-of-the-checks.md) | The refusal of other mail from a cloud ESP has the code 5.7.1 and comes before the results of the checks | Accepted |
| [0047](0047-spf-and-dmarc-count-as-failed-when-a-limit-of-assaytrum-stops-them.md) | SPF and DMARC count as failed when a limit of assaytrum stops them | Accepted |

Conventions:
- One file per decision, named `NNNN-short-title.md`, numbered in order.
- Sections: status and date, context, options considered, decision, consequences, references.
- Status is `Proposed`, `Accepted`, `Superseded by ADR NNNN`, or `Deprecated`.
- An accepted record is not rewritten; only its status line changes, and the target of a link when the linked text moves.
- When a decision turns out wrong or changes, a new ADR restates the whole decision, so that it can be read alone. The old record's status becomes `Superseded by ADR NNNN`, and its body stays as it was.
- Specifications and other documents link only to records in force, and describe current behavior without its history.
