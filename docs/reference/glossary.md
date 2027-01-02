# Glossary

The words that the documents of assaytrum-milter use with a meaning of their own. "Defined in" names the requirement that fixes the meaning. Words that an RFC or a draft defines, such as envelope or Message-Instance, keep that meaning and aren't listed here. Words of the library, such as check, trace or limit, are in the [glossary of assaytrum](https://github.com/photom/assaytrum/blob/main/docs/reference/glossary.md).

## Contents

- [The milter and its surroundings](#the-milter-and-its-surroundings)
- [Messages and signatures](#messages-and-signatures)
- [Signing keys](#signing-keys)
- [The store](#the-store)
- [Results and actions](#results-and-actions)

## The milter and its surroundings

| Term | Meaning | Defined in |
|---|---|---|
| Milter | A mail filter: a program that Postfix or Sendmail calls for each message over the milter protocol. It can accept, change or refuse the message. In these documents, "the milter" is assaytrum-milter | [milter protocol](https://github.com/photom/miltertrum/blob/main/docs/reference/milter-protocol.md) |
| Role | What the milter does on one of its listeners: verifier milter or signer milter. One process can run both | [ROL-001](requirements.md#roles) |
| Verifier milter | assaytrum-milter at the first MTA. It checks each message that comes in with SPF, DKIM, DKIM2 and DMARC, adds the results, and stores what the signer milter can need later | [ROL-001, ROL-002](requirements.md#roles) |
| Signer milter | assaytrum-milter at the last MTA. It signs each message that leaves with DKIM and DKIM2. In assaytrum, "signer" alone has another meaning: the part of a program that holds a key and signs with it | [ROL-001, ROL-003](requirements.md#roles) |
| Case | One of the three kinds of mail systems that the milter is made for | [Deployment scenarios without DKIM2](../explanation/deployment-scenarios-without-dkim2.md#three-cases) |
| Listener | An address and a port where the milter waits for connections from an MTA. The operator gives each listener a role, and each listener of the signer milter also a mail type. Only these two, the address and the MTA-ID belong to a listener | [ROL-001, ROL-005](requirements.md#roles), [CFG-005](requirements.md#configuration) |
| Mail type | The kind of mail that an MTA sends to a listener of the signer milter. It decides what the signer milter signs. The three types are own mail (from the operator's own users and systems in case 3, and the bounces of the last MTA), mailing list mail (from the operator's own list software) and relayed mail (from the first MTA, in cases 1 and 2) | [ROL-005](requirements.md#roles) |
| Operator | The person or organization that runs the MTAs and the milter, and writes its configuration | |
| MTA | The operator's Postfix or Sendmail, which calls the milter | [ENV-003](requirements.md#supported-environments) |
| Cloud ESP | An email service provider such as Gmail or Microsoft 365, where the operator's users have their mailboxes. It hands their outgoing mail to the first MTA (case 2), and takes incoming mail from the last MTA (case 1) | [OUT-001](requirements.md#users-mail-from-a-cloud-esp) |
| Arrangement | An agreement between the operator and a cloud ESP that one of them accepts messages whose highest DKIM2 signature has `nd=`. The DKIM2 result of such a message is FAIL until the next signature is added | [Deployment scenarios with DKIM2](../explanation/deployment-scenarios-with-dkim2.md#agree-on-nd-with-the-esp), [ACT-011](requirements.md#acting-on-the-results) |
| First MTA | The operator's MTA that takes mail in, from the Internet and from the cloud ESPs of its users | [ROL-002](requirements.md#roles) |
| Last MTA | The operator's MTA that hands a message to the next hop. Nothing changes the message after it | [ROL-003](requirements.md#roles) |
| Next hop | The mail server that receives a message from the last MTA. It is outside the operator's systems, or it holds the operator's own mailboxes | [Constraints](constraints.md#added-header-fields-and-the-next-hop) |
| End-of-message stage | The time after the MTA has passed the whole message, while it waits for the milter to answer. The milter adds header fields and gives its reply in this stage | [FAI-002](requirements.md#failures-and-time) |
| Internal network | A network that the operator lists in `internal_networks`. The verifier milter doesn't check mail from it, and trusts its Authentication-Results, X-Assaytrum-ID and X-Assaytrum-Sign fields. Its hosts are the "trusted MTAs" of RFC 8601 §5 | [VFY-002, VFY-009](requirements.md#checking-mail) |
| Resolver | The part of the milter that answers the DNS questions of a check and looks up the key records for the key API. It asks a recursive server, which finds the answer in the DNS for it | [RSV-001](requirements.md#dns), [Architecture](../explanation/architecture.md#the-resolver) |
| Lookup | One DNS question that the resolver asks, with all its tries. Several messages can wait for the same one | [RSV-006](requirements.md#dns), [LIM-019](requirements.md#limits) |

## Messages and signatures

| Term | Meaning | Defined in |
|---|---|---|
| Original message, original | A message as the verifier milter received it, before a list or a filter changed it. Only X-Assaytrum-ID fields that it arrived with are removed | [ORG-002](requirements.md#original-messages) |
| Forward | To send a received message on to another mail system, for the same recipient or a new one | Case 1 [without DKIM2](../explanation/deployment-scenarios-without-dkim2.md#forward-to-another-mail-system) and [with DKIM2](../explanation/deployment-scenarios-with-dkim2.md#15-forward-with-an-alias) |
| Hard bounce, bounce | The message that an MTA writes to the MAIL FROM address when the next hop refuses a message with a 5xx reply. A next hop that accepted a message can also write a bounce later, which isn't a hard bounce | [Deployment scenarios without DKIM2](../explanation/deployment-scenarios-without-dkim2.md#two-paths) and [with DKIM2](../explanation/deployment-scenarios-with-dkim2.md#prepare-for-the-bounces) |
| Rewrite MAIL FROM | To replace the address of the outside sender in MAIL FROM with one in the operator's domain. The signer milter can then add a DKIM2 signature, and the bounces go to the operator | [Deployment scenarios with DKIM2](../explanation/deployment-scenarios-with-dkim2.md#rewrite-mail-from), [SIG-018](requirements.md#the-next-dkim2-signature) |
| Bounce address | An address of the operator that the signer milter can write into MAIL FROM. The bounces of the message then go there | [SIG-018](requirements.md#the-next-dkim2-signature), [Configuration file](configuration.md#bounce-addresses) |
| SRS | Sender Rewriting Scheme. A program that follows it writes the address of the outside sender into the new MAIL FROM, so that it can send a bounce back to that sender | [Deployment scenarios with DKIM2](../explanation/deployment-scenarios-with-dkim2.md#forwards-during-the-migration) |
| Topmost field | The first of several header fields with the same name. The milter adds its fields at the top, so the topmost one is the newest | [ORG-006](requirements.md#original-messages) |
| Users' mail | Mail that the operator's users at a cloud ESP write. The milter recognizes it by the DKIM signature of the ESP and the From field. Mail of users who send through the operator's own systems is own mail | [OUT-002](requirements.md#users-mail-from-a-cloud-esp) |
| Mark, marked message | A message is marked when its X-Assaytrum-Sign field says `yes`. The operator can have the signer milter sign only marked messages | [SIG-028](requirements.md#signing) |
| X-Assaytrum-Sign | The header field that marks a message for signing. A system or a user of the operator writes it, and the signer milter deletes it | [SIG-028, SIG-030](requirements.md#signing) |
| Signing domain | The domain in whose name the signer milter signs a message. For DKIM2 it follows from the MAIL FROM address, and for DKIM from the From field | [SIG-003, SIG-004](requirements.md#signing) |
| First signature | The first DKIM2 signature of a message, with `i=1`. The signer milter adds it to the operator's mail | [SIG-015](requirements.md#signing) |
| Next signature | A DKIM2 signature that the signer milter adds after those of other systems, because the message or its envelope changed | [SIG-016, SIG-027](requirements.md#the-next-dkim2-signature) |
| Highest signature | The DKIM2 signature with the highest `i=`, which is the newest one of a message. The next hop compares it with the envelope | [SIG-014](requirements.md#the-next-dkim2-signature) |
| Prepared signature | A signature that the signer milter begins at the end of the header fields, because the message may need it. It uses the private key only when it picks the signature at the end of the message | [Architecture](../explanation/architecture.md#a-message-in-the-signer-milter) |

## Signing keys

| Term | Meaning | Defined in |
|---|---|---|
| Key API | The REST API of a signer milter. A rotation system adds, lists, selects and removes signing keys with it | [ROT-002](requirements.md#key-rotation), [Key API](key-api.md) |
| Rotation system | A program of the operator that changes the signing keys regularly. It makes the keys, publishes the public keys in DNS, and sends the private keys to each signer milter | [ROT-004](requirements.md#key-rotation) |
| Key file | A PEM file with one private key that the configuration file names | [CFG-004](requirements.md#configuration), [Configuration file](configuration.md#key-files) |
| Key directory | The directory where the milter saves the keys that come through the key API. The store is another place | [ROT-005](requirements.md#key-rotation) |
| Selection, selected key | The selection of a signing domain names the keys that sign for it. Only a selected key signs | [ROT-006](requirements.md#key-rotation) |
| Token | The secret text that each request to the key API carries | [ROT-003](requirements.md#key-rotation) |
| Fingerprint | The SHA-256 hash of a public key. It shows whether two hosts have the same key | [Key API](key-api.md#the-description-of-a-key) |

## The store

| Term | Meaning | Defined in |
|---|---|---|
| Store entry | What the verifier milter stores for one message: the original, with a short description of it. The documents always write the name in full, because the log and the DNS cache have entries too. The word "record" alone means a DNS record | [ORG-002](requirements.md#original-messages), [Store entry](store-entry.md) |
| Block | The first 512 bytes of a store entry. They describe the message that follows | [Store entry](store-entry.md#the-block) |
| Store | The place for the store entries: a directory or S3-compatible storage. The verifier milter writes to it, and the signer milter reads from it | [STO-001](requirements.md#stores) |
| S3-compatible storage | Storage with the same API as Amazon S3. It keeps each store entry as one object in a bucket | [STO-003](requirements.md#stores) |
| Assaytrum ID | The name of a store entry. It has three parts: the MTA-ID, the queue ID and 26 random characters, which make it unique and impossible to guess | [ORG-003](requirements.md#original-messages) |
| MTA-ID | The part of an Assaytrum ID that names the MTA. It keeps the messages of several MTAs apart | [ORG-004](requirements.md#original-messages), [LIM-020](requirements.md#limits) |
| Queue ID | The ID that an MTA gives a message in its queue. An MTA can use the same one again later | [ORG-003](requirements.md#original-messages), [LIM-021](requirements.md#limits) |
| X-Assaytrum-ID | The header field that carries the Assaytrum ID from the verifier milter to the signer milter | [ORG-005, ORG-006](requirements.md#original-messages) |
| Kept message | A message that the milter holds in memory or in a temporary file until its end, because it may need the whole message for a store entry or a comparison | [STO-009](requirements.md#stores), [Architecture](../explanation/architecture.md#kept-messages) |

## Results and actions

| Term | Meaning | Defined in |
|---|---|---|
| Result | What a check says about a message, such as SPF `pass` or DKIM2 FAIL. SPF, DKIM and DMARC write their results in small letters, and DKIM2 in capitals | [VFY-003](requirements.md#checking-mail) |
| Outcome | Something that an action applies to, such as SPF `fail` or a store that can't be reached | [ACT-001](requirements.md#acting-on-the-results), [Telemetry](telemetry.md#outcomes) |
| Action | What the verifier milter does with a message after an outcome: accept, quarantine or reject | [ACT-002](requirements.md#acting-on-the-results) |
| Effective policy | The DMARC policy by which the verifier milter picks the action. It is the published one, or one level below when the domain is in test mode | [ACT-008](requirements.md#acting-on-the-results) |
| Accept | Let the message go on to its recipients, with the results in the Authentication-Results field | [ACT-003](requirements.md#acting-on-the-results) |
| Temporary error | A check that couldn't finish, for example because DNS didn't answer. SPF and DMARC call it `temperror`, and DKIM2 calls it TEMPERROR. It is neither a pass nor a fail | [ACT-004, ACT-007, ACT-014](requirements.md#acting-on-the-results) |
