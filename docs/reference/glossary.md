# Glossary

The words that the documents of assaytrum-milter use, in plain English. "Defined in" names the requirement or the specification that fixes the meaning. Words of the library, such as check, trace or limit, are in the [glossary of assaytrum](https://github.com/photom/assaytrum/blob/main/docs/reference/glossary.md).

"Draft-12" means [draft-ietf-dkim-dkim2-spec-12](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-spec-12).

## Contents

- [The milter and its surroundings](#the-milter-and-its-surroundings)
- [Messages](#messages)
- [Records and the store](#records-and-the-store)
- [Results and actions](#results-and-actions)
- [Words of DKIM2](#words-of-dkim2)

## The milter and its surroundings

| Term | Meaning | Defined in |
|---|---|---|
| Milter | A mail filter: a program that Postfix or Sendmail calls for each message over the milter protocol. It can accept, change or refuse the message. In these documents, "the milter" is assaytrum-milter | [milter protocol](https://github.com/photom/miltertrum/blob/main/docs/reference/milter-protocol.md) |
| Role | What the milter does on one of its listeners: gateway milter or signer milter. One process can run both | [ROL-001](requirements.md#roles) |
| Gateway milter | assaytrum-milter at the first MTA. It checks each message that comes from outside with SPF, DKIM, DKIM2 and DMARC, adds the results, and stores the messages that the signer milter can need later | [ROL-001, ROL-002](requirements.md#roles) |
| Signer milter | assaytrum-milter at the last MTA. It signs each message that leaves with DKIM and DKIM2. In assaytrum, "signer" alone has another meaning: the part of a program that holds a key and signs with it | [ROL-001, ROL-003](requirements.md#roles) |
| Listener | An address and a port where the milter waits for connections from an MTA | [ROL-001](requirements.md#roles) |
| Operator | The person or organization that runs the MTAs and the milter, and writes its configuration | |
| MTA | Mail transfer agent: the mail server program, here Postfix or Sendmail | [ENV-003](requirements.md#supported-environments) |
| First MTA | The operator's MTA that takes mail from outside | [ROL-002](requirements.md#roles) |
| Last MTA | The operator's MTA that sends mail out. Nothing changes a message after it | [ROL-003](requirements.md#roles) |
| Next hop | The mail server that receives a message from the last MTA | [Constraints](constraints.md#added-header-fields-and-the-next-hop) |
| Macro | A named value that the MTA sends to the milter. The macro `j` holds the host name of the MTA, and `i` holds the queue ID | [milter protocol](https://github.com/photom/miltertrum/blob/main/docs/reference/milter-protocol.md) |
| End-of-message stage | The time after the MTA has passed the whole message, while it waits for the milter to answer. The milter adds header fields and gives its reply in this stage | [FAI-002](requirements.md#failures-and-time) |

## Messages

| Term | Meaning | Defined in |
|---|---|---|
| Transaction | The sending of one message over SMTP: one MAIL FROM, one or more RCPT TO, and the message | RFC 5321 §3.3 |
| Envelope | The MAIL FROM and the RCPT TO addresses of a transaction. They can differ from the From, To and Cc fields | RFC 5321 §2.3.1 |
| Original message, original | A message byte for byte as the gateway milter received it, before a list or a filter changed it | [ORG-002](requirements.md#original-messages) |
| Forwarded message | A message that came from outside and leaves again, for example through a mailing list or an alias | [Original messages](requirements.md#original-messages) |
| Blind copy | A copy for a recipient whom the To and Cc fields don't show | [SIG-007](requirements.md#signing) |
| Topmost field | The first of several header fields with the same name. The milter adds its fields at the top, so the topmost one is the newest | [ORG-006](requirements.md#original-messages) |

## Records and the store

| Term | Meaning | Defined in |
|---|---|---|
| Record | What the gateway milter stores for one message: the original, the record ID, the time, the DKIM2 result and the version of the format. A line of the log is called an entry, not a record | [ORG-002](requirements.md#original-messages) |
| Store | The place for the records: a directory or S3-compatible storage. The gateway milter writes to it, and the signer milter reads from it | [STO-001](requirements.md#stores) |
| S3-compatible storage | Storage with the same API as Amazon S3. It keeps each record as one object in a bucket | [STO-003](requirements.md#stores) |
| Record ID | The name of a record. It has three parts: the MTA-ID, the queue ID and the random part | [ORG-003](requirements.md#original-messages) |
| MTA-ID | The part of a record ID that names the MTA. It keeps the messages of several MTAs apart | [ORG-004](requirements.md#original-messages), [LIM-020](requirements.md#limits) |
| Queue ID | The ID that an MTA gives a message in its queue. An MTA can use the same one again later | [ORG-003](requirements.md#original-messages), [LIM-021](requirements.md#limits) |
| Random part | The part of a record ID that makes it unique and impossible to guess | [ORG-003](requirements.md#original-messages), [LIM-022](requirements.md#limits) |
| X-Assaytrum-ID | The header field that carries the record ID from the gateway milter to the signer milter | [ORG-005, ORG-006](requirements.md#original-messages) |

## Results and actions

| Term | Meaning | Defined in |
|---|---|---|
| Result | What a check says about a message, such as SPF `pass` or DKIM2 FAIL. SPF, DKIM and DMARC write their results in small letters, and DKIM2 in capitals | RFC 7208 §2.6, RFC 8601 §2.7, RFC 9989, draft-12 §14.1 |
| Outcome | A result for which the operator can set an action | [ACT-001](requirements.md#acting-on-the-results) |
| Action | What the gateway milter does with a message after an outcome: accept, quarantine or reject | [ACT-002](requirements.md#acting-on-the-results) |
| Accept | Let the message go on to its recipients, with the results in the Authentication-Results field | [ACT-003](requirements.md#acting-on-the-results) |
| Quarantine | Make the MTA keep the message in its queue until the operator releases or deletes it | [ACT-002](requirements.md#acting-on-the-results) |
| Reject | Refuse the message with a 5xx reply. The sending server doesn't try again, and tells the sender | [ACT-002](requirements.md#acting-on-the-results) |
| Defer | Refuse the message for now with a 4xx reply. The sending server tries again later | [ACT-004, ACT-007](requirements.md#acting-on-the-results) |
| Temporary error | A check that couldn't finish, for example because DNS didn't answer. SPF and DMARC call it `temperror`, and DKIM2 calls it TEMPERROR. It is neither a pass nor a fail | [ACT-004, ACT-007](requirements.md#acting-on-the-results) |
| Authentication-Results | The header field with the results of all checks | [VFY-003](requirements.md#checking-incoming-mail), RFC 8601 |
| authserv-id | The name in an Authentication-Results field of the server that made the checks | [VFY-003](requirements.md#checking-incoming-mail), RFC 8601 §2.5 |
| LOCALPASS | A DKIM2 result for a message that passes every check and has a null body recipe. It isn't a pass | [ACT-005](requirements.md#acting-on-the-results), [glossary of assaytrum](https://github.com/photom/assaytrum/blob/main/docs/reference/glossary.md#checks) |

## Words of DKIM2

| Term | Meaning | Defined in |
|---|---|---|
| Signing domain | The domain in whose name a message is signed, in the tag `d=` of the signature. Its public key is in DNS | [SIG-003, SIG-004](requirements.md#signing) |
| DKIM2-Signature | The header field with a DKIM2 signature. Each system that signs a message adds one, with the envelope that it uses to send the message on | draft-12 §2.11 |
| Message-Instance | The header field with the hashes of one version of a message. When a system changes the message, it adds a new one, with recipes | draft-12 §2.11 |
| Recipe | Instructions in a Message-Instance that rebuild the version of the message before a change | draft-12 §2.11 and §5 |
| Null body recipe | A recipe that says that nobody can rebuild the body as it was before the change. The draft calls it Null Recipe | draft-12 §2.11 |
| First signature | The first DKIM2 signature of a message, with `i=1`. The signer milter adds it to a message that has no DKIM2 fields | [ORG-001](requirements.md#original-messages), [SIG-006](requirements.md#signing) |
| Chain of custody | The DKIM2 signatures of a message in their order. They show the way of the message from its first sender to its recipient | draft-12 §2.11 and §12.2 |
| `rt=` | The tag of a DKIM2 signature with the RCPT TO addresses | [SIG-007](requirements.md#signing) |
| `exploded` | A flag in a DKIM2 signature. It says that a system received the message once and sends it to more than one address | [SIG-006](requirements.md#signing), draft-12 §12.5 |
