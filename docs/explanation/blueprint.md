# Blueprint

The mail systems that assaytrum-milter is made for, and what each of its two roles does in them. The [requirements](../reference/requirements.md) state the rules with an ID for each one, and the [glossary](../reference/glossary.md) explains the milter's own words. A section number such as §12.2 means [draft-ietf-dkim-dkim2-spec-12](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-spec-12).

## Contents

- [Three cases](#three-cases)
- [Two paths](#two-paths)
- [Case 1: receive and forward](#case-1-receive-and-forward)
- [Case 2: send through a cloud ESP](#case-2-send-through-a-cloud-esp)
- [Case 3: send from the operator's own systems](#case-3-send-from-the-operators-own-systems)
- [Hard bounces and the signer milter](#hard-bounces-and-the-signer-milter)

## Three cases

| Case | Mail comes from | Mail goes to | MAIL FROM | Verifier milter | Signer milter | Store |
|---|---|---|---|---|---|---|
| 1, without DKIM2 | The Internet | Another mail system | Stays as it is | Yes | For bounces only | No |
| 1, with DKIM2 | The Internet | Another mail system | Rewritten to the operator's domain | Yes | Yes | Results and originals |
| 2 | The operator's users at a cloud email service provider (ESP) | The Internet | The operator's domain | Yes | Yes | Results |
| 3 | The operator's own systems | The Internet | The operator's domain | No | Yes | No |

Two questions decide the case:

```mermaid
flowchart TD
    origin(["Where does the mail<br/>come from?"])
    origin -->|"Outside sender"| dkim2(["Does the operator<br/>sign it with DKIM2?"])
    origin -->|"Operator's users<br/>or systems"| cloud(["Does it come through<br/>a cloud ESP?"])
    dkim2 -->|"No"| a["Case 1 without DKIM2:<br/>MAIL FROM stays"]
    dkim2 -->|"Yes"| b["Case 1 with DKIM2:<br/>MAIL FROM is rewritten"]
    cloud -->|"Yes"| c["Case 2: send through<br/>a cloud ESP"]
    cloud -->|"No"| d["Case 3: send from<br/>own systems"]
```

Each last MTA belongs to one case. An MTA that forwards mail from outside (1) sends no mail of the operator's own users (2, 3). The signer milter relies on this: in case 3 it signs what it gets, and in case 1 it signs only what the verifier milter has checked.

The examples use `company.test` for the operator, `sender.test` for an outside sender and `other.test` for an outside recipient.

## Two paths

A message takes one of two paths when the last MTA hands it to the next hop.

- Normal: the next hop accepts the message.
- Hard bounce: the next hop refuses it with a 5xx reply. The last MTA then writes a new message, the bounce, and sends it to the MAIL FROM address of the refused one. MAIL FROM of the bounce is empty.

The verifier milter can also refuse a message with a 5xx reply at the first MTA. The sending system writes the bounce in that case, and assaytrum-milter has no part in it.

In the diagrams, "DKIM2 i=2 d=company.test" means the second DKIM2 signature of a message, made in the name of `company.test`. The hard bounces are those of Postfix. Sendmail sends its bounces without a signature ([Hard bounces and the signer milter](#hard-bounces-and-the-signer-milter)).

## Case 1: receive and forward

The operator checks incoming mail and forwards it to another mail system. A filter, an alias, a mailing list or a mailbox between the two MTAs can change the message or its recipient.

Whether the operator signs this mail with DKIM2 decides what happens to MAIL FROM:

| | Without DKIM2 | With DKIM2 |
|---|---|---|
| MAIL FROM | Stays as it is | Rewritten to the operator's domain |
| SPF at the next hop | Normally fails, because the next hop sees the IP address of the last MTA | Passes when the SPF record of the operator lists the last MTA |
| DKIM2 at the next hop | A signature of the sender passes only when nothing changed | Passes also after a change, if it passed at the first MTA |
| Hard bounce goes to | The outside sender | The operator |

### Without DKIM2

```mermaid
flowchart LR
    sender["Outside sender<br/>alice@sender.test"] --> first["First MTA,<br/>verifier milter"]
    first --> between["Filter, alias,<br/>list or mailbox"]
    between --> last["Last MTA,<br/>signer milter"]
    last --> next["Next hop, mailbox of<br/>bob@company.test"]
    next -.->|"5xx"| last
    last -.->|"hard bounce, signed<br/>for company.test"| sender
```

#### Normal path

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant F as First MTA,<br/>verifier milter
    participant B as Filter, alias,<br/>list or mailbox
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    S->>F: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test<br/>DKIM d=sender.test
    Note over F: Checks the message,<br/>acts on the results, adds<br/>Authentication-Results
    F->>B: same envelope
    Note over B: Can change<br/>the message
    B->>L: same envelope
    Note over L: Adds nothing
    L->>N: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test<br/>DKIM d=sender.test
    Note over N: SPF fails, DKIM passes<br/>if nothing changed
```

A sender can sign with DKIM2 although the operator doesn't. Its signature then passes at the next hop only when the message, MAIL FROM and RCPT TO stay as they came in (§12.2). After a change, DKIM2 fails. The operator can't add a signature that repairs this while MAIL FROM is `alice@sender.test`, because the signing domain has to match the MAIL FROM domain (§10.8).

#### Hard bounce

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    L->>N: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test
    N-->>L: 5xx
    Note over L: The MTA writes the bounce,<br/>the signer milter signs it
    L->>S: MAIL FROM empty<br/>RCPT TO alice@sender.test<br/>DKIM d=company.test
```

### With DKIM2

```mermaid
flowchart LR
    sender["Outside sender<br/>alice@sender.test"] --> first["First MTA,<br/>verifier milter"]
    first --> between["Filter, alias,<br/>list or mailbox"]
    between --> last["Last MTA,<br/>signer milter"]
    last --> next["Next hop, mailbox of<br/>bob@company.test"]
    first -->|"results, original"| store[("Store")]
    store --> last
    next -.->|"5xx"| last
    last -.->|"hard bounce"| operator["Operator's mailbox<br/>bounces@company.test"]
```

#### Normal path

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant F as First MTA,<br/>verifier milter
    participant D as Store
    participant B as Filter, alias,<br/>list or mailbox
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    S->>F: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test<br/>DKIM2 i=1 d=sender.test
    Note over F: Checks the message,<br/>acts on the results, adds<br/>Authentication-Results
    F->>D: results, and the original<br/>when DKIM2 gives PASS
    F->>B: message with X-Assaytrum-ID
    Note over F,B: MAIL FROM is rewritten here,<br/>and the message can change
    B->>L: MAIL FROM bounces@company.test<br/>RCPT TO bob@company.test
    D->>L: results and original
    Note over L: Compares the message<br/>with the original,<br/>describes the change,<br/>signs with DKIM and DKIM2
    L->>N: MAIL FROM bounces@company.test<br/>RCPT TO bob@company.test<br/>DKIM2 i=1 d=sender.test<br/>DKIM2 i=2 d=company.test
    Note over N: DKIM2 PASS, or LOCALPASS<br/>with a null recipe
```

The new MAIL FROM is an address in the domain that the message was sent to. It then matches the recipient in the signature of the sender, which keeps the chain of custody whole (§7.1). Its mailbox belongs to the operator, because the bounces go there. RCPT TO can stay or change, since the new signature names the recipient again.

Postfix and Sendmail give a milter the MAIL FROM address as the client sent it. A rewrite by the last MTA itself comes too late for the signer milter, so the first MTA or a system between the two has to do it. The verifier milter still sees the address of the sender.

A message that arrived with DKIM2 fields and didn't get PASS receives no DKIM2 signature, since §12 forbids it. One that arrived without DKIM2 receives none either, because the operator adds a first signature only to its own mail.

The comparison finds any change between the two MTAs, whoever made it. The operator doesn't have to tell the milter what the filter or the list does to a message. When the body changed and the From field names an outside domain, the draft also asks for a new From field or a null recipe (§11.2). A null recipe says that the original body can't be restored, and the best result at the next hop is then LOCALPASS (§13, §14.1).

The draft also has the `nd=` tag, with which MAIL FROM can stay when the next hop has an arrangement with the operator (§12.3). Writing `nd=` is out of scope.

#### Hard bounce

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant O as Operator's mailbox
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    L->>N: MAIL FROM bounces@company.test<br/>RCPT TO bob@company.test
    N-->>L: 5xx
    Note over L: The MTA writes the bounce,<br/>the signer milter signs it
    L->>O: MAIL FROM empty<br/>RCPT TO bounces@company.test<br/>DKIM2 i=1 d=company.test
    Note over S: Hears nothing<br/>of the failure
```

The draft allows a forwarder to pass the bounce on to the outside sender (§16.3). This is out of scope, because the forwarder has to take its own signature and changes out of the message inside the bounce, and assaytrum reads no MIME structure. An operator can keep such failures rare: a first MTA that knows the valid recipients refuses the others with a 5xx reply, and the sending system then tells the sender.

The next hop can also accept the message and send a bounce later. That bounce arrives at the first MTA as new mail with an empty MAIL FROM, and the verifier milter checks it like other mail.

## Case 2: send through a cloud ESP

The operator's users have their mailboxes at a cloud ESP such as Gmail or Microsoft 365. The ESP hands their outgoing mail to the operator's MTA, which sends it to the Internet.

```mermaid
flowchart LR
    user["Cloud ESP, mailbox of<br/>alice@company.test"] --> first["First MTA,<br/>verifier milter"]
    first --> filter["Filter"]
    filter --> last["Last MTA,<br/>signer milter"]
    last --> next["Next hop, mailbox of<br/>carol@other.test"]
    first -->|"results"| store[("Store")]
    store --> last
    next -.->|"5xx"| last
    last -.->|"hard bounce, signed<br/>for company.test"| user
```

### Normal path

MAIL FROM is `alice@company.test` and RCPT TO is `carol@other.test` on the whole way.

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant E as Cloud ESP
    participant F as First MTA,<br/>verifier milter
    participant D as Store
    participant C as Filter
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    E->>F: message, signed by the ESP
    Note over F: Checks the message and finds<br/>that it comes from a user<br/>of the operator
    F->>D: results, authorized<br/>for company.test
    F->>C: message with X-Assaytrum-ID
    C->>L: message, changed or not
    D->>L: results
    alt No DKIM2 signature of the ESP
        Note over L: Adds the first<br/>DKIM2 signature
        L->>N: DKIM2 i=1 d=company.test
        Note over N: DKIM2 PASS
    else DKIM2 signature, no change
        Note over L: Adds no DKIM2 signature
        L->>N: DKIM2 i=1 of the ESP
        Note over N: DKIM2 PASS
    else DKIM2 signature, changed by the filter
        Note over L: Open, see below
    end
```

All customers of an ESP share its IP addresses, so the address alone doesn't show whether a message comes from the operator's own users. A signature of the ESP shows it when it passes and its signing domain is one that the operator listed.

The DKIM2 signature of the ESP still fits an unchanged message (§12.2). A second DKIM2 signature would break the chain of custody (§7.1), because MAIL FROM `alice@company.test` doesn't match the recipient `carol@other.test` in the first one. This also rules out a second signature for a changed message, which leaves two answers for the open branch:

| Answer | Effect |
|---|---|
| The signer milter adds no DKIM2 signature | The message leaves with a DKIM2 signature that fails, and the next hop may refuse it |
| The signer milter removes the DKIM2 fields of the ESP and adds a first signature for `company.test` | DKIM2 passes, and the signature of the ESP is lost. The draft doesn't describe this step. The [motivation draft](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-motivation-02#section-2.4.1) expects outgoing gateways that add a disclaimer to be the "first hop" |

Neither answer needs the original, so the store holds only results.

### Hard bounce

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant E as Cloud ESP
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    L->>N: MAIL FROM alice@company.test<br/>RCPT TO carol@other.test
    N-->>L: 5xx
    Note over L: The MTA writes the bounce,<br/>the signer milter signs it
    L->>E: MAIL FROM empty<br/>RCPT TO alice@company.test<br/>DKIM2 i=1 d=company.test
```

The bounce goes back to the user's mailbox at the ESP. §16.2 asks for a signature of the domain that the message was sent to, here `other.test`, and the last MTA has no key for it. The signature for `company.test` shows the ESP who wrote the bounce, but it doesn't make the bounce one that the ESP may pass on under §16.4.

## Case 3: send from the operator's own systems

An on-premises mail server or an application sends mail through the last MTA. So does a program on the MTA host itself, for example with the report of a scheduled job or an automatic reply.

```mermaid
flowchart LR
    own["On-premises mail server<br/>or application"] --> last["Last MTA,<br/>signer milter"]
    program["Program on<br/>the MTA host"] --> last
    last --> next["Next hop, mailbox of<br/>carol@other.test"]
    next -.->|"5xx"| last
    last -.->|"hard bounce"| own
```

### Normal path

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant O as On-premises mail<br/>server or application
    participant P as Program on<br/>the MTA host
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    alt Over SMTP
        O->>L: MAIL FROM alice@company.test<br/>RCPT TO carol@other.test
    else With the sendmail command
        P->>L: MAIL FROM report@company.test<br/>RCPT TO carol@other.test
    end
    Note over L: Adds a DKIM signature and<br/>the first DKIM2 signature
    L->>N: same envelope<br/>DKIM2 i=1 d=company.test
    Note over N: DKIM2 PASS
```

The chain of custody starts at the last MTA. Nothing has to be checked or stored before it, so other MTAs in front of the last one don't need assaytrum-milter.

A program writes its message and hands the finished text to the MTA. Postfix passes mail from the `sendmail` command to the milters in `non_smtpd_milters`. The `sendmail` command of Sendmail hands the mail to the local MTA over SMTP, so the usual milters get it.

### Hard bounce

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant O as Mailbox of<br/>alice@company.test
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    L->>N: MAIL FROM alice@company.test<br/>RCPT TO carol@other.test
    N-->>L: 5xx
    Note over L: The MTA writes the bounce,<br/>the signer milter signs it
    L->>O: MAIL FROM empty<br/>RCPT TO alice@company.test<br/>DKIM2 i=1 d=company.test
```

The bounce goes to the operator's own user and stays inside. A refused automatic reply with an empty MAIL FROM gets no bounce, since §16 forbids it.

## Hard bounces and the signer milter

A bounce is a new message that the last MTA writes itself. The signer milter treats it like the mail of case 3 in all cases, and signs it in the name of the domain in its From field.

| MTA | How its own bounces reach the signer milter |
|---|---|
| Postfix | Through `non_smtpd_milters`, with `internal_mail_filter_classes = bounce`. Mail that arrives over SMTP goes through `smtpd_milters`, so case 1 without DKIM2 needs the signer milter only in `non_smtpd_milters` |
| Sendmail | They don't. Sendmail calls milters only for mail that it receives over SMTP, so its bounces leave without a signature |

The signer milter never refuses a bounce, because the bounce is the only notice of the failure.

An MTA writes all its bounces with one From domain, in Postfix the one in `myorigin`. §16.2 asks that the signing domain match the domain that the refused message was sent to. An operator with several unrelated domains can fulfil this for one of them per MTA. Bounces for the other domains still have a valid signature, but the sender can't authenticate them as bounces under §16.4.

Backscatter is out of scope for assaytrum-milter. It is a bounce that goes to someone who never sent the message, because a stranger forged MAIL FROM (§16). The filter has to refuse such messages before they reach the last MTA. The filter also has to refuse forged bounces that come in from outside, and the signer milter doesn't look for them.
