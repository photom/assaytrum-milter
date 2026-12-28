# Deployment scenarios without DKIM2

What assaytrum-milter does in three kinds of mail systems when the operator uses SPF, DKIM and DMARC. [Deployment scenarios with DKIM2](deployment-scenarios-with-dkim2.md) shows how the same systems work when the operator uses DKIM2 too. The [requirements](../reference/requirements.md) state the rules with an ID for each one, and the [glossary](../reference/glossary.md) explains the milter's own words.

## Contents

- [Three cases](#three-cases)
- [Two paths](#two-paths)
- [Case 1: receive mail](#case-1-receive-mail)
- [Case 2: send through a cloud ESP](#case-2-send-through-a-cloud-esp)
- [Case 3: send through the operator's own systems](#case-3-send-through-the-operators-own-systems)
- [Hard bounces and the signer milter](#hard-bounces-and-the-signer-milter)

## Three cases

| Case | Mail comes from | Mail goes to | Verifier milter | Signer milter |
|---|---|---|---|---|
| 1 | The Internet | The operator's own mailboxes, on-premises or in the cloud, or another mail system | Yes | For bounces and for the operator's own mailing lists |
| 2 | The operator's users at a cloud email service provider (ESP) | The Internet | Yes | Yes |
| 3 | The operator's users with a mail program (MUA), and the operator's own systems | The Internet | No | Yes |

Two questions decide the case:

```mermaid
flowchart TD
    origin(["Where does the mail<br/>come from?"])
    origin -->|"Outside sender"| goes(["Where does it go?"])
    goes -->|"Operator's<br/>own mailboxes"| a["Case 1: receive<br/>and deliver"]
    goes -->|"Another<br/>mail system"| f["Case 1: receive<br/>and forward"]
    goes -->|"Operator's own<br/>mailing list"| m["Case 1: receive<br/>and distribute"]
    origin -->|"Operator's users<br/>or systems"| cloud(["Does it come through<br/>a cloud ESP?"])
    cloud -->|"Yes"| b["Case 2: send through<br/>a cloud ESP"]
    cloud -->|"No"| c["Case 3: send through<br/>own systems"]
```

One last MTA can have several of these jobs. It then sends each mail type to its own listener of the signer milter ([ROL-005, ROL-006](../reference/requirements.md#roles)). The signer milter relies on this, because it signs every message that arrives on the listener for own mail (3).

The examples use `company.test` for the operator, `sender.test` for an outside sender and `other.test` for an outside recipient. In the diagrams, "DKIM d=company.test" means a DKIM signature made in the name of `company.test`.

## Two paths

A message takes one of two paths when the last MTA hands it to the next hop.

- Normal: the next hop accepts the message.
- Hard bounce: the next hop refuses it with a 5xx reply. The last MTA then writes a new message, the bounce, and sends it to the MAIL FROM address of the refused one. MAIL FROM of the bounce is empty.

The verifier milter can also refuse a message with a 5xx reply at the first MTA. The sending system writes the bounce in that case, and assaytrum-milter has no part in it.

The bounce diagrams show Postfix. Sendmail sends its bounces without a signature ([Hard bounces and the signer milter](#hard-bounces-and-the-signer-milter)).

## Case 1: receive mail

The operator checks mail from the Internet. It then goes to the operator's own mailboxes, to another mail system, or to the subscribers of a mailing list. The signer milter signs the hard bounces and the mail of the operator's own mailing lists.

### Deliver to own mailboxes

The mailboxes are on a server of the operator (on-premises) or at a cloud ESP such as Gmail or Microsoft 365. The last MTA hands the message to either of them in the same way.

```mermaid
flowchart LR
    sender["Outside sender<br/>alice@sender.test"] --> first["First MTA,<br/>verifier milter"]
    first --> filter["Filter"]
    filter --> last["Last MTA,<br/>signer milter"]
    last --> box["Own mailbox of<br/>bob@company.test,<br/>on-premises or cloud"]
    box -.->|"5xx"| last
    last -.->|"hard bounce, signed<br/>for company.test"| sender
```

#### Normal path of delivery

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant F as First MTA,<br/>verifier milter
    participant C as Filter
    participant L as Last MTA,<br/>signer milter
    participant M as Own mailbox,<br/>on-premises or cloud
    S->>F: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test<br/>DKIM d=sender.test
    Note over F: Checks SPF, DKIM and DMARC,<br/>acts on the results, adds<br/>Authentication-Results
    F->>C: same envelope
    Note over C: Can change the message
    C->>L: same envelope
    Note over L: Adds nothing
    L->>M: same envelope
```

An on-premises mailbox server normally trusts the last MTA and doesn't check the message again. A cloud ESP does check it. SPF normally fails there, because the ESP sees the IP address of the last MTA, and the DKIM signature of the sender passes only when nothing that it covers has changed.

#### Hard bounce of delivery

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant O as Outside sender
    participant L as Last MTA,<br/>signer milter
    participant N as Own mailbox,<br/>on-premises or cloud
    L->>N: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test
    N-->>L: 5xx
    Note over L: The MTA writes the bounce,<br/>the signer milter signs it
    L->>O: MAIL FROM empty<br/>RCPT TO alice@sender.test<br/>DKIM d=company.test
```

### Forward to another mail system

A filter or an alias between the two MTAs can change the message or its recipient.

```mermaid
flowchart LR
    sender["Outside sender<br/>alice@sender.test"] --> first["First MTA,<br/>verifier milter"]
    first --> between["Filter or alias of<br/>bob@company.test"]
    between --> last["Last MTA,<br/>signer milter"]
    last --> next["Next hop, mailbox of<br/>carol@other.test"]
    next -.->|"5xx"| last
    last -.->|"hard bounce, signed<br/>for company.test"| sender
```

#### Normal path of forwarding

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant F as First MTA,<br/>verifier milter
    participant B as Filter or alias
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    S->>F: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test<br/>DKIM d=sender.test
    Note over F: Checks SPF, DKIM and DMARC,<br/>acts on the results, adds<br/>Authentication-Results
    F->>B: same envelope
    Note over B: Can change the message<br/>and the recipient
    B->>L: MAIL FROM alice@sender.test<br/>RCPT TO carol@other.test
    Note over L: Adds nothing
    L->>N: MAIL FROM alice@sender.test<br/>RCPT TO carol@other.test<br/>DKIM d=sender.test
    Note over N: SPF fails, DKIM passes<br/>if nothing changed
```

SPF normally fails at the next hop, which sees the IP address of the last MTA. DMARC then depends on the DKIM signature of the sender, which passes only when nothing that it covers has changed.

MAIL FROM stays `alice@sender.test`. A DKIM signature of the operator would have little effect. The From field still names `sender.test`, so a signature for `company.test` isn't aligned and doesn't count for DMARC.

#### Hard bounce of forwarding

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant O as Outside sender
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    L->>N: MAIL FROM alice@sender.test<br/>RCPT TO carol@other.test
    N-->>L: 5xx
    Note over L: The MTA writes the bounce,<br/>the signer milter signs it
    L->>O: MAIL FROM empty<br/>RCPT TO alice@sender.test<br/>DKIM d=company.test
```

### Distribute through a mailing list

The operator runs the mailing list software itself. It takes a message for the address of the list and sends it on to the subscribers.

```mermaid
flowchart LR
    sender["Outside sender<br/>alice@sender.test"] --> first["First MTA,<br/>verifier milter"]
    first --> list["Mailing list software,<br/>list@company.test"]
    list --> last["Last MTA,<br/>signer milter"]
    last --> next["Next hop, mailbox of<br/>carol@other.test"]
    next -.->|"5xx"| last
    last -.->|"hard bounce"| list
```

#### Normal path of a mailing list

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant F as First MTA,<br/>verifier milter
    participant M as Mailing list<br/>software
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    S->>F: MAIL FROM alice@sender.test<br/>RCPT TO list@company.test<br/>DKIM d=sender.test
    Note over F: Checks SPF, DKIM and DMARC,<br/>acts on the results, adds<br/>Authentication-Results
    F->>M: same envelope
    Note over M: Changes MAIL FROM and the<br/>recipient, can change<br/>the message
    M->>L: MAIL FROM list-bounces@company.test<br/>RCPT TO carol@other.test
    Note over L: Adds a DKIM signature
    L->>N: MAIL FROM list-bounces@company.test<br/>RCPT TO carol@other.test<br/>DKIM d=sender.test<br/>DKIM d=company.test
    Note over N: SPF and DKIM pass<br/>for company.test
```

Mailing list software has to change MAIL FROM to an address of the list ([RFC 5321 §3.9](https://www.rfc-editor.org/rfc/rfc5321#section-3.9)). It should also sign every message that it distributes, because the list is responsible for its changes and builds its own reputation with the signature ([RFC 6377 §5.8](https://www.rfc-editor.org/rfc/rfc6377#section-5.8)). When the software can't sign, the MTA behind it can do that ([RFC 6377 §4.4](https://www.rfc-editor.org/rfc/rfc6377#section-4.4)), and this is the task of the signer milter here.

DMARC passes at the next hop when the software also writes an address of the list into the From field ([RFC 7960 §4.1.3.1](https://www.rfc-editor.org/rfc/rfc7960#section-4.1.3.1)). When the From field still names `sender.test`, DMARC depends on the DKIM signature of the sender, as for other forwarded mail.

SPF and the new DKIM signature also pass for a message with a forged From field of the operator's domain, such as `ceo@company.test`. The first MTA or the list software has to refuse such a message.

#### Hard bounce of a mailing list

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant O as Mailing list<br/>software
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    L->>N: MAIL FROM list-bounces@company.test<br/>RCPT TO carol@other.test
    N-->>L: 5xx
    Note over L: The MTA writes the bounce,<br/>the signer milter signs it
    L->>O: MAIL FROM empty<br/>RCPT TO list-bounces@company.test<br/>DKIM d=company.test
```

The bounce goes to the list software, which can then remove the subscriber. The outside sender doesn't hear of it.

## Case 2: send through a cloud ESP

The operator's users have their mailboxes at a cloud ESP such as Gmail or Microsoft 365. The ESP hands their outgoing mail to the operator's MTA, which sends it to the Internet.

```mermaid
flowchart LR
    user["Cloud ESP, mailbox of<br/>alice@company.test"] --> first["First MTA,<br/>verifier milter"]
    first --> filter["Filter"]
    filter --> last["Last MTA,<br/>signer milter"]
    last --> next["Next hop, mailbox of<br/>carol@other.test"]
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
    participant C as Filter
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    E->>F: DKIM of the ESP
    Note over F: Checks SPF, DKIM and DMARC,<br/>adds Authentication-Results
    F->>C: message with<br/>Authentication-Results
    C->>L: message, changed or not
    Note over L: Reads that the DKIM of<br/>the ESP passed, adds<br/>a DKIM signature
    L->>N: DKIM of the ESP<br/>DKIM d=company.test
    Note over N: DKIM passes<br/>for company.test
```

All customers of an ESP share its IP addresses, so the address alone doesn't show whether a message comes from the operator's own users. A DKIM signature of the ESP shows it when it passes and its signing domain is one that the operator listed. The verifier milter checks this signature before the filter can break it, and writes the result into an Authentication-Results field, such as `dkim=pass header.d=company.test`. The signer milter reads the field and signs the message when it has `dkim=pass` for a listed domain and the From field names the operator's domain.

Anyone can write such a field ([RFC 8601 §7.1](https://www.rfc-editor.org/rfc/rfc8601#section-7.1)), so the signer milter can rely on it only under these conditions:

- The verifier milter deletes the fields that arrive with the operator's own authserv-id, the name at the start of the field ([What the milter does](../reference/constraints.md#what-the-milter-does)).
- Mail reaches the last MTA only through the first MTA.
- The operator tells the signer milter which authserv-id to trust ([RFC 8601 §4.1](https://www.rfc-editor.org/rfc/rfc8601#section-4.1)).

The filter has to keep the field. Without it, the message leaves without a signature of the operator.

A message can have several DKIM signatures. The one of the ESP fails when the filter changed the message, and the one of the signer milter passes in any case.

### Hard bounce

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant O as Cloud ESP
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    L->>N: MAIL FROM alice@company.test<br/>RCPT TO carol@other.test
    N-->>L: 5xx
    Note over L: The MTA writes the bounce,<br/>the signer milter signs it
    L->>O: MAIL FROM empty<br/>RCPT TO alice@company.test<br/>DKIM d=company.test
```

The bounce goes back to the user's mailbox at the ESP.

## Case 3: send through the operator's own systems

The operator's users send with a mail program (MUA) and log in to the MTA with SMTP AUTH. On-premises mail servers and applications send through the same MTA. So does a program on the MTA host itself, for example with the report of a scheduled job or an automatic reply.

```mermaid
flowchart LR
    mua["Mail program (MUA) of<br/>alice@company.test"] --> last["Last MTA,<br/>signer milter"]
    own["On-premises mail server<br/>or application"] --> last
    program["Program on<br/>the MTA host"] --> last
    last --> next["Next hop, mailbox of<br/>carol@other.test"]
    next -.->|"5xx"| last
    last -.->|"hard bounce"| mua
```

### Normal path

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant U as MUA of alice
    participant O as On-premises mail<br/>server or application
    participant P as Program on<br/>the MTA host
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    alt With SMTP AUTH
        U->>L: MAIL FROM alice@company.test<br/>RCPT TO carol@other.test
    else Over SMTP
        O->>L: MAIL FROM app@company.test<br/>RCPT TO carol@other.test
    else With the sendmail command
        P->>L: MAIL FROM report@company.test<br/>RCPT TO carol@other.test
    end
    Note over L: Adds a DKIM signature
    L->>N: same envelope<br/>DKIM d=company.test
    Note over N: DKIM passes<br/>for company.test
```

The signer milter signs what the last MTA accepts. The MTA therefore decides who may send, and with which addresses.

Nothing has to be checked before the last MTA, so other MTAs in front of it don't need assaytrum-milter.

A program on the MTA host writes its message and hands the finished text to the MTA. Postfix passes mail from the `sendmail` command to the milters in `non_smtpd_milters`. The `sendmail` command of Sendmail hands the mail to the local MTA over SMTP, so the usual milters get it.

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
    L->>O: MAIL FROM empty<br/>RCPT TO alice@company.test<br/>DKIM d=company.test
```

The bounce goes to the operator's own user and stays inside. A refused message with an empty MAIL FROM, such as an automatic reply, gets no bounce.

## Hard bounces and the signer milter

A bounce is a new message that the last MTA writes itself. The signer milter treats it like the mail of case 3 in all cases, and signs it in the name of the domain in its From field. An MTA writes all its bounces with one From domain, in Postfix the one in `myorigin`.

| MTA | How its own bounces reach the signer milter |
|---|---|
| Postfix | Through `non_smtpd_milters`, with `internal_mail_filter_classes = bounce`. Mail that arrives over SMTP goes through `smtpd_milters`, so in case 1 only mailing lists need the signer milter there |
| Sendmail | They don't. Sendmail calls milters only for mail that it receives over SMTP, so its bounces leave without a signature |

The signer milter never refuses a bounce, because the bounce is the only notice of the failure.

Backscatter is out of scope for assaytrum-milter. It is a bounce that goes to someone who never sent the message, because a stranger forged MAIL FROM. The filter has to refuse such messages before they reach the last MTA. The filter also has to refuse forged bounces that come in from outside, and the signer milter doesn't look for them.
