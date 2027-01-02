# Threat model

What assaytrum-milter protects, who can reach it, the threats, and the requirement that answers each one. IDs such as VFY-009 are [requirements](requirements.md), and "draft-12" means [draft-ietf-dkim-dkim2-spec-12](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-spec-12). The [threat model of assaytrum](https://github.com/photom/assaytrum/blob/main/docs/reference/design/threat-model.md) covers the checks and the signatures themselves, and [one section below](#what-assaytrum-leaves-to-the-milter) says what the milter does about each risk that it leaves to its caller.

## Contents

- [Data flow and trust boundaries](#data-flow-and-trust-boundaries)
- [What the milter protects](#what-the-milter-protects)
- [Who can reach it](#who-can-reach-it)
- [Threats](#threats)
- [What assaytrum leaves to the milter](#what-assaytrum-leaves-to-the-milter)
- [Risks that stay with the operator](#risks-that-stay-with-the-operator)

## Data flow and trust boundaries

```mermaid
flowchart LR
    subgraph outside["Outside, not trusted"]
        direction TB
        sender["Senders and their<br/>mail servers"]
        esp["Cloud ESP and its<br/>other customers"]
        zones["DNS of other<br/>domains"]
        next["Next hop and<br/>recipients"]
    end
    subgraph operator["Systems of the operator"]
        direction TB
        first["First MTA"]
        verifier["Verifier milter"]
        resolver["Recursive<br/>DNS server"]
        store[("Store")]
        between["Filters, aliases and<br/>list software"]
        last["Last MTA"]
        signer["Signer milter"]
        rotation["Rotation system"]
        log["Log and metrics"]
    end
    sender -->|"messages"| first
    esp -->|"messages"| first
    first <-->|"milter protocol"| verifier
    zones -->|"records"| resolver
    resolver -->|"answers"| verifier
    resolver -->|"answers"| signer
    verifier -->|"store entries"| store
    first --> between
    between --> last
    last <-->|"milter protocol"| signer
    store -->|"store entries"| signer
    rotation -->|"private keys"| signer
    verifier --> log
    signer --> log
    last -->|"signed messages"| next
```

| Boundary | What crosses it | What the milter assumes |
|---|---|---|
| Outside to the first MTA | Messages, envelopes and HELO names | All of it can be hostile, also when a signature is valid |
| MTA to the milter | The same, in commands of the milter protocol | The MTA is trusted, and the content of its commands isn't. The connection has no login (PRT-005) |
| DNS server to the milter | Records of other domains | The server is trusted, and the records aren't. Somebody else can send answers in its name (RSV-004) |
| First MTA to the last MTA | Messages that filters and list software can change | These programs may change a message in any way. The signer milter describes each change (ORG-008) |
| Store to the signer milter | Store entries | Whoever can write to the store is trusted (PRT-003). The signer milter still checks the form of a store entry and whether it fits the message (ORG-009) |
| Rotation system to the signer milter | Private keys and selections | Whoever has the token is trusted (PRT-007) |
| Last MTA to the next hop | Signed messages | Everybody who gets a message can read its signatures, recipes and results |

## What the milter protects

| Asset | Why it matters | Requirements |
|---|---|---|
| Private keys, the token of the key API and the S3 credentials | Whoever has a private key can sign in the name of the domain | CFG-004, PRT-002, PRT-006, PRT-007 |
| The operator's signature | On a message of somebody else, it makes that message look like the operator's | ROL-006, SIG-023, SIG-027 |
| The results in Authentication-Results | Filters, mail programs and the signer milter act on them | VFY-003, VFY-009, OUT-008 |
| Original messages in the store | They are whole messages, and stay there for up to 14 days | PRT-002, PRT-003, STO-006 |
| Who gets a message | A blind copy has to stay unknown to the other recipients | VFY-008, SIG-007 |
| Personal data in the log | Addresses and message text concern only the people who write to each other | PRT-004 |
| The flow of mail | Lost mail does harm, and mail that waits does less | FAI-001 to FAI-005 |

## Who can reach it

| Who | What they control | Trust |
|---|---|---|
| Outside sender | The message, MAIL FROM, RCPT TO and the HELO name, its own signatures and recipes, and the DNS of its own domains | None |
| Other customer of a cloud ESP | The same. Their mail also comes from the addresses of the ESP | None |
| Cloud ESP | The DKIM and DKIM2 signatures that it adds | It uses the signing domains of OUT-001 for this operator alone, and keeps to an arrangement (ACT-011) |
| User of the operator | The content of their own mail and its X-Assaytrum-Sign field. They can read the fields of messages in an on-premises mailbox | Their mail gets the operator's signature. They don't decide about the mail of others (ORG-009) |
| Recipient | Nothing. They read a whole message with its signatures and recipes | None |
| Filter and list software | Changes to messages between the two MTAs | Trusted |
| Host in an internal network | Mail that isn't checked, and the fields in it | Trusted (VFY-002, VFY-009) |
| Somebody on the network | Traffic between the milter and the MTA, the DNS server or S3 | None |
| Other program on the same host | Connections to loopback addresses | None without the token and the rights of the milter's user |
| Rotation system | The keys of the domains of the key API | Trusted |
| Operator | The settings, the files and the rights to them | Trusted. The check of the settings finds many mistakes (CFG-006) |

## Threats

Each ID begins with THM, because THR-001 and the others with THR are the threats of assaytrum.

### Forged messages and results

| ID | Threat | What the milter does | Requirements |
|---|---|---|---|
| THM-001 | A message names a From domain that it doesn't come from | The verifier milter checks it, writes the results into the message, and takes the action that the operator has set. The default is to accept the message. The operator can have a stricter action for its own domains | VFY-001, ACT-001, ACT-003, ACT-013 |
| THM-002 | An outside sender writes an Authentication-Results field with the operator's authserv-id, and a filter or the signer milter believes it. The field can be broken, in a way that only some programs still read | The verifier milter deletes such fields, and those that it can't read up to the version. It puts its own at the top | VFY-003, VFY-009, OUT-008 |
| THM-003 | The header section begins with a space or a tab, so that the line adds a result to the verifier milter's own field | The verifier milter refuses the message | ACT-016 |
| THM-004 | A sender keeps a check from a clear result to get around the action for `fail`. It writes several From domains, makes the check reach a limit, or names a domain whose DNS doesn't answer | The verifier milter takes an action that the operator has set for a failed check, or defers the message | ACT-004, ACT-007, ACT-010, ACT-014, ACT-015, ACT-018, CFG-006 |
| THM-005 | Somebody sends forged DNS answers to the milter, for example with a key of their own | The resolver takes only an answer that fits its question, and makes the question hard to guess | RSV-004 to RSV-010 |
| THM-006 | A message has a body that its From domain never signed, under a null body recipe | LOCALPASS never counts as a pass. The operator names the signing domains that it trusts | ACT-005 |
| THM-007 | Somebody changes a message that the operator has signed, records the change in a recipe and sends it back. DKIM2 then gives PASS, and could turn off the actions for SPF and DMARC | Only the highest signature can turn them off | ACT-012 |
| THM-008 | A sender uses `nd=` to have a message accepted whose next signature is missing | The verifier milter accepts it only under an arrangement, with the domains that the operator has set for it | ACT-011 |
| THM-009 | Nobody can tell afterwards why a message was accepted, refused or deferred | Each message leaves one entry in the log, with its results, their reasons, the policy and the action | LOG-001, ACT-006 |

### The operator's signature on the wrong message

| ID | Threat | What the milter does | Requirements |
|---|---|---|---|
| THM-010 | An outside sender writes the operator's domain into the From field of a message that goes on to another system | The signer milter signs only users' mail among the relayed mail without DKIM2 | SIG-023, OUT-002 |
| THM-011 | Another customer of the cloud ESP sends mail in the name of the operator | Users' mail is recognized by a signing domain that the ESP uses for this operator alone, never by an IP address. The operator can have all other mail of the ESP refused | OUT-001, OUT-002, OUT-006, OUT-007 |
| THM-012 | Mail of a stranger reaches the listener for own mail or for mailing list mail, where each message gets a signature | The MTA keeps the mail types apart. By default, a listener takes connections only from its own host | ROL-005, ROL-006, PRT-005 |
| THM-013 | A forged message goes through a mailing list and gets the DKIM signature of the operator | The first MTA has to refuse it. The operator can set this action for its own domains alone | SIG-017, ACT-013 |
| THM-014 | An outside sender marks its message with an X-Assaytrum-Sign field | The verifier milter deletes the field. The mark also never adds a signature | SIG-028, SIG-030 |
| THM-015 | The signer milter adds the next DKIM2 signature to a message that nobody has checked | It does this only for a message with a store entry. The verifier milter writes one only after PASS, or for one of the exceptions in ORG-001 | ORG-001, SIG-027 |
| THM-016 | A message has the Assaytrum ID of another one, because a sender made it up or a user copied it from a mailbox | The verifier milter deletes each X-Assaytrum-ID field that arrives from outside. Nobody can guess the random part. The signer milter compares the original with the message | ORG-003, ORG-006, ORG-009 |
| THM-017 | Somebody writes a store entry of their own, or changes one | Only the verifier milter has to be able to write to the store, and the documents show how to set this up | PRT-002, PRT-003, STO-005 |
| THM-018 | A program without permission adds or selects a key with the key API | The API listens only on a loopback address, asks for the token, and selects only a key that is in DNS | ROT-003, ROT-007, PRT-007 |
| THM-019 | Somebody has stolen a private key | The operator can replace the key at once, without a restart and before the 14 days of ROT-009 have passed | ROT-002, ROT-009, CFG-003 |
| THM-020 | Somebody sends a message with a valid signature of the operator again, to other recipients | DKIM2 signs the recipients, and its signature fails after 14 days (draft-12 §10.6, §14.3). For DKIM, the operator can set a lifetime | SIG-002, SIG-011 |
| THM-021 | Somebody with the token changes the signing keys, and nobody notices | Each change leaves an entry in the log with the domain, the selector and the fingerprint of the key. A refused request leaves one too | LOG-004 |

### Data that reaches the wrong reader

| ID | Threat | What the milter does | Requirements |
|---|---|---|---|
| THM-030 | A private key, the token or an S3 credential gets into the log, into an answer of the key API, or to another user of the host | Each of them has a file of its own, which only its owner and the group of the file can read. No output holds one | CFG-004, PRT-002, PRT-006 |
| THM-031 | The log shows who writes to whom | It holds domains and no addresses. Traces are off by default | PRT-004, LOG-001 |
| THM-032 | A recipient learns of a blind copy from the Authentication-Results field or from `rt=` | The verifier milter leaves out the comment that can name it. The signer milter adds no first DKIM2 signature when a recipient isn't in To or Cc | VFY-008, SIG-007 |
| THM-033 | A recipient reads in a recipe what a filter has removed from the body, such as private text | The operator can have null body recipes for each mail type. They are the default, except for mailing list mail | SIG-009 |
| THM-034 | Somebody reads original messages in the store or in a temporary file | Only the milter's user can read the files. Store entries expire, and a temporary file outside the store has no name while it is in use | PRT-002, STO-006, STO-009 |
| THM-035 | An Assaytrum ID leaves the operator's systems, with the name of an MTA and a queue ID in it | The signer milter deletes the field from every message | ORG-006, CFG-007 |
| THM-036 | Somebody on the network reads or changes messages between the milter and the MTA or S3 | The connection to S3 uses HTTPS, unless the operator allows HTTP. The one to the MTA has no encryption, so its default address is on the same host | STO-004, PRT-005 |

### Stopped or slow mail

| ID | Threat | What the milter does | Requirements |
|---|---|---|---|
| THM-040 | A message is very large, or has very many fields, signatures, recipients or recipe steps | Each of these has a limit, in the milter or in assaytrum | LIM-001, LIM-003, LIM-010, LIM-011, LIM-023 |
| THM-041 | A message, a DNS answer or a store entry makes the program crash | The code of the milter calls nothing that can panic, the parsers have fuzz targets, and an error defers only its own message | FAI-001, QLT-005, QLT-006 |
| THM-042 | The DNS of a sender answers slowly or never | One try, one message and all lookups together have limits, and so does the whole stage at the end of a message | LIM-004 to LIM-006, LIM-019, VFY-005 |
| THM-043 | Somebody opens very many connections, or keeps them open | The listeners and the key API have a limit for them, and the MTA normally is the only client | LIM-014, LIM-026, PRT-005 |
| THM-044 | Outside senders fill the store, because every message with DKIM2 PASS gets a store entry | Store entries expire, and a very large message leaves only its header fields. When the store is full, mail waits at the sending server | LIM-001, LIM-002, STO-006, STO-007 |
| THM-045 | Outside senders fill the log | A finished message writes one entry. A failure that a sender can cause writes no warning, and each value has a maximum length | LOG-001, [rules 3, 4 and 6](telemetry.md#rules) |
| THM-046 | The store or the milter stops working | Mail waits in the queue of the server that sends it, and isn't lost. The signer milter needs the store only for a message that gets the next DKIM2 signature | FAI-004, FAI-005, ORG-011, STO-007, STO-008 |
| THM-047 | A sender forges MAIL FROM, so that the bounce of a refused message goes to somebody else | The verifier milter refuses a message while the sending server is still connected. The signer milter refuses only a message with a store entry, and never one with an empty MAIL FROM | ACT-002, SIG-026 |

### Values from outside, and mistakes in the program

| ID | Threat | What the milter does | Requirements |
|---|---|---|---|
| THM-050 | A value from a message becomes a part of a file name or an S3 key, such as `../` | Only an Assaytrum ID in the right form becomes one. It has only letters, digits, hyphens and dots between its parts | ORG-007, LIM-020 to LIM-022 |
| THM-051 | A value from a message, DNS or a request begins a new line in the log | The milter escapes each value and cuts it to a maximum length | [Rule 6](telemetry.md#rules) |
| THM-052 | A value from a message adds a field or a result to the header section | assaytrum writes the fields with results and signatures, and lets no such value out of its place (its THR-023). The X-Assaytrum-ID field holds only an Assaytrum ID | ORG-003, LIM-020, LIM-021 |
| THM-053 | A mistake in the program gives somebody control over it | The program runs as a user without privileges | PRT-001 |
| THM-054 | A crate that the program uses has a vulnerability, or somebody publishes a hostile version of it | The program uses [few crates](../explanation/architecture.md#outside-crates), in fixed versions. CI compares them with the known vulnerabilities each day | PKG-004, PKG-005 |

## What assaytrum leaves to the milter

These are the rows of [Risks left to the caller](https://github.com/photom/assaytrum/blob/main/docs/reference/design/threat-model.md#risks-left-to-the-caller) in the threat model of assaytrum, in the same order:

| Risk | What the milter does | Requirements |
|---|---|---|
| Forged DNS answers | See THM-005. The how-to guide recommends a recursive server on the same host that validates DNSSEC | RSV-004 to RSV-010 |
| The keys of the memory signer stay in the memory of the process | It signs with this signer, and doesn't support an HSM or a key service. This risk [stays with the operator](#risks-that-stay-with-the-operator) | PRT-001, PRT-002 |
| `rsa` can leave parts of a key in memory that it has freed | The same | PRT-001, PRT-002 |
| Zeroing the stack can fail to remove a part of a key | The same | PRT-001, PRT-002 |
| A P-384 signature of the same hash is the same each time, which helps somebody who measures the signer or makes it compute wrong results | It verifies each signature before it adds it, so a wrong one doesn't leave. It does nothing against measuring | SIG-012 |
| A signature made with the wrong key leaves when verification is off | Verification is on by default. The milter also signs a test message with the keys at the start, and with a new selection of the key API | SIG-012, CFG-006, ROT-007 |
| Replay inside the time windows of the specifications | As a verifier milter, nothing more: it doesn't remember the messages that it has seen. As a signer milter, see THM-020 | SIG-011 |
| Personal data in stored traces | Traces are off by default, and the description of the setting says what a trace can hold | PRT-004 |
| Acting on test modes | For DMARC, it takes the action of the policy one level below the published one. A DKIM signature whose key is in test mode counts like any other, for the reason in VFY-010 | ACT-008, [VFY-010](requirements.md#checking-mail) |
| A first header line that continues the Authentication-Results field above it | It refuses the message | ACT-016 |
| The address of a blind copy in the comment of a `dkim2` result | It leaves the comment out when the message has several recipients | VFY-008 |
| A LOCALPASS message can have a body that its From domain never signed | The operator lists the signing domains that it trusts, and sets the action for all others | ACT-005 |
| Text that a system removed from a message goes out again in a recipe | For the body, the operator can have null body recipes. The old value of a changed header field always goes out in the recipe. This risk [stays with the operator](#risks-that-stay-with-the-operator) | SIG-009 |
| Another site shows the demo page in a frame | This doesn't concern the milter, which has no web page | |

## Risks that stay with the operator

| Risk | Why the milter leaves it | What the operator can do |
|---|---|---|
| A forged message reaches the mailbox with the default actions | RFC 9989 §7.4 asks for more than the policy before a message is refused (ACT-003) | Put the message into the spam folder by its results, or set stricter actions |
| A host in an internal network passes on mail from outside, with forged fields | The milter can't see where the host got a message from (VFY-002, VFY-009) | List only networks in which no host does this |
| A user of the operator, or somebody with a stolen account, writes another person's address into the From field. The message gets a valid signature, and passes DMARC when the address is in a signing domain of the operator | The signer milter signs all own mail (SIG-002), and doesn't know which addresses a user may write | Let the MTA that takes mail from users compare the MAIL FROM address with the login, as Postfix does with `reject_authenticated_sender_login_mismatch`. This doesn't check the From field, for which Postfix needs a filter |
| Mail reaches a listener for relayed mail without passing the first MTA | The signer milter can't tell who wrote an Authentication-Results field (OUT-008) | Let only the first MTA and the systems behind it send mail to this listener |
| Somebody who can read the memory of the process, or a core dump of it, gets the private keys | The program signs in its own process. The systemd unit of the packages turns off core dumps (PKG-003). The kernel ignores this limit when it gives the dumps to another program ([core(5)](https://man7.org/linux/man-pages/man5/core.5.html)). systemd-coredump follows the limit by itself and saves no dump, but another program may save one | Run nothing else under the milter's user. Without the packages, or with another program that collects core dumps, turn them off there |
| A filter removes private text from a header field, and the recipe sends the old value on | A recipe MUST be provided for each changed header field, and it has no null form (draft-12 §5.1) | Have the filter delete the X-Assaytrum-ID field of this message too. The signer milter then finds no store entry and adds neither a recipe nor the next DKIM2 signature (SIG-027). A next hop that checks DKIM2 gets FAIL |
| The store grows until the disk is full | Each message has a limit, and all of them together have none | Give the store a file system of its own, and watch its free space |
| A cloud ESP lets other customers sign with the domain of OUT-001 | The milter sees only the signature | Agree on a signing domain that is for this operator alone |
