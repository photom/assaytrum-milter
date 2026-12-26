# Deployment scenarios with DKIM2

What assaytrum-milter does when the operator uses DKIM2 in addition to SPF, DKIM and DMARC. The three cases, the two paths and the example domains are those of [Deployment scenarios without DKIM2](deployment-scenarios-without-dkim2.md). A section number such as §12.2 means [draft-ietf-dkim-dkim2-spec-12](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-spec-12).

## Contents

- [What DKIM2 changes](#what-dkim2-changes)
- [Case 1: receive mail](#case-1-receive-mail)
- [Case 2: send through a cloud ESP](#case-2-send-through-a-cloud-esp)
- [Case 3: send through the operator's own systems](#case-3-send-through-the-operators-own-systems)
- [Hard bounces and their signing domain](#hard-bounces-and-their-signing-domain)

## What DKIM2 changes

A DKIM2 signature names MAIL FROM and RCPT TO, and the next hop compares them with the envelope (§12.2). A system that changes a message or its envelope has to sign again and describe the change (§12.1). These signatures form a chain of custody, and every such system has to take part in it. For the operator, this changes the following:

| | Without DKIM2 | With DKIM2 |
|---|---|---|
| MAIL FROM of forwarded mail (case 1) | Stays as it is | Rewritten to the operator's domain |
| Signer milter for forwarded mail | Adds a DKIM signature | Adds a DKIM signature and the next DKIM2 signature |
| Store for forwarded mail | None | Results and originals |
| SPF of forwarded mail at the next hop | Normally fails | Passes when the SPF record of the operator lists the last MTA |
| Forwarded mail that a filter changed | The signature of the sender fails | DKIM2 passes, because the change is described |
| Hard bounce of forwarded mail | Goes to the outside sender | Goes to the operator |
| Signer milter in case 2 | Adds a DKIM signature | Adds a DKIM signature, and the first DKIM2 signature when the ESP hasn't added one |
| Signer milter in case 3 | Adds a DKIM signature | Adds a DKIM signature and the first DKIM2 signature |

Mail for the operator's own mailboxes takes the same way with and without DKIM2.

The signer milter adds its DKIM signatures as without DKIM2. They don't disturb DKIM2, whose hashes leave out DKIM-Signature fields (§4).

In the diagrams, "DKIM2 i=2 d=company.test" means the second DKIM2 signature of a message, made in the name of `company.test`.

## Case 1: receive mail

### Deliver to own mailboxes

```mermaid
flowchart LR
    sender["Outside sender<br/>alice@sender.test"] --> first["First MTA,<br/>verifier milter"]
    first --> filter["Filter"]
    filter --> last["Last MTA,<br/>signer milter"]
    last --> box["Operator's mailbox<br/>bob@company.test"]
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
    participant M as Operator's mailbox
    S->>F: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test<br/>DKIM2 i=1 d=sender.test
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC, acts on the<br/>results, adds<br/>Authentication-Results
    F->>C: same envelope
    Note over C: Can change the message
    C->>L: same envelope
    Note over L: Adds nothing
    L->>M: same envelope
```

No other mail system checks the message after the last MTA. It therefore needs no DKIM2 signature, and MAIL FROM can stay.

The verifier milter doesn't know whether a message will be delivered or forwarded. When both kinds of mail pass the same first MTA, it writes the record for a forwarded message (below) for each message with DKIM2 PASS.

#### Hard bounce of delivery

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant O as Outside sender
    participant L as Last MTA,<br/>signer milter
    participant N as Operator's mailbox
    L->>N: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test
    N-->>L: 5xx
    Note over L: The MTA writes the bounce,<br/>the signer milter signs it
    L->>O: MAIL FROM empty<br/>RCPT TO alice@sender.test<br/>DKIM2 i=1 d=company.test
```

The refused message was sent to `company.test`, and the signature of the bounce is for the same domain. A sender that uses DKIM2 can therefore check that the bounce comes from the right system (§16.4).

### Forward to another mail system

A filter, an alias, a mailing list or a mailbox between the two MTAs can change the message or its recipient.

```mermaid
flowchart LR
    sender["Outside sender<br/>alice@sender.test"] --> first["First MTA,<br/>verifier milter"]
    first --> between["Filter, alias, list or<br/>mailbox of bob@company.test"]
    between --> last["Last MTA,<br/>signer milter"]
    last --> next["Next hop, mailbox of<br/>carol@other.test"]
    first -->|"results, original"| store[("Store")]
    store --> last
    next -.->|"5xx"| last
    last -.->|"hard bounce"| operator["Operator's mailbox<br/>bounces@company.test"]
```

#### Normal path of forwarding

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
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC, acts on the<br/>results, adds<br/>Authentication-Results
    F->>D: results, and the original<br/>when DKIM2 gives PASS
    F->>B: message with X-Assaytrum-ID
    Note over F,B: MAIL FROM is rewritten here.<br/>The message and the<br/>recipient can change
    B->>L: MAIL FROM bounces@company.test<br/>RCPT TO carol@other.test
    D->>L: results and original
    Note over L: Compares the message<br/>with the original,<br/>describes the change,<br/>signs with DKIM and DKIM2
    L->>N: MAIL FROM bounces@company.test<br/>RCPT TO carol@other.test<br/>DKIM2 i=1 d=sender.test<br/>DKIM2 i=2 d=company.test
    Note over N: DKIM2 PASS, or LOCALPASS<br/>with a null recipe
```

The signing domain has to match the MAIL FROM domain (§10.8), and the operator has no key for `sender.test`. So the operator can sign only when MAIL FROM is rewritten. Without that, DKIM2 passes at the next hop only while the message and its envelope stay as they came in.

The new MAIL FROM is an address in the domain that the message was sent to. It then matches the recipient in the signature of the sender, which keeps the chain of custody whole (§7.1). Its mailbox belongs to the operator, because the bounces go there. RCPT TO can stay or change, since the new signature names the recipient again.

Postfix and Sendmail give a milter the MAIL FROM address as the client sent it. A rewrite by the last MTA itself comes too late for the signer milter, so the first MTA or a system between the two has to do it. The verifier milter still sees the address of the sender.

The rewriting has a side effect: SPF then passes at the next hop for the operator's domain. A message from a stranger with a forged From field of this domain, such as `ceo@company.test`, would pass DMARC there. The first MTA has to refuse such messages, for example because the operator publishes the DMARC policy `p=reject` for the domain and the verifier milter follows it.

A message that arrived with DKIM2 fields and didn't get PASS receives no DKIM2 signature, since §12 forbids it. One that arrived without DKIM2 receives none either, because the operator adds a first signature only to its own mail.

The comparison finds any change between the two MTAs, whoever made it. The operator doesn't have to tell the milter what the filter or the list does to a message. When the body changed and the From field names an outside domain, the draft also asks for a new From field or a null recipe (§11.2). A null recipe says that the original body can't be restored, and the best result at the next hop is then LOCALPASS (§13, §14.1).

The draft also has the `nd=` tag, with which MAIL FROM can stay when the next hop has an arrangement with the operator (§12.3). Writing `nd=` is out of scope.

#### Hard bounce of forwarding

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant O as Operator's mailbox
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    L->>N: MAIL FROM bounces@company.test<br/>RCPT TO carol@other.test
    N-->>L: 5xx
    Note over L: The MTA writes the bounce,<br/>the signer milter signs it
    L->>O: MAIL FROM empty<br/>RCPT TO bounces@company.test<br/>DKIM2 i=1 d=company.test
    Note over S: Hears nothing<br/>of the failure
```

The draft allows a forwarder to pass the bounce on to the outside sender (§16.3). This is out of scope, because the forwarder has to take its own signature and changes out of the message inside the bounce, and assaytrum reads no MIME structure. An operator can keep such failures rare: a first MTA that knows the valid recipients refuses the others with a 5xx reply, and the sending system then tells the sender.

The next hop can also accept the message and send a bounce later. That bounce arrives at the first MTA as new mail with an empty MAIL FROM, and the verifier milter checks it like other mail.

## Case 2: send through a cloud ESP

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
    Note over L: Adds a DKIM signature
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
    participant O as Cloud ESP
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    L->>N: MAIL FROM alice@company.test<br/>RCPT TO carol@other.test
    N-->>L: 5xx
    Note over L: The MTA writes the bounce,<br/>the signer milter signs it
    L->>O: MAIL FROM empty<br/>RCPT TO alice@company.test<br/>DKIM2 i=1 d=company.test
```

§16.2 asks for a signature of the domain that the message was sent to, here `other.test`, and the last MTA has no key for it. The signature for `company.test` shows the ESP who wrote the bounce, but it doesn't make the bounce one that the ESP may pass on under §16.4.

## Case 3: send through the operator's own systems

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
    Note over L: Adds a DKIM signature and<br/>the first DKIM2 signature
    L->>N: same envelope<br/>DKIM2 i=1 d=company.test
    Note over N: DKIM2 PASS
```

The chain of custody starts at the last MTA. Systems in front of it can change the message as they like, because no DKIM2 signature exists yet.

A MUA can send a message with a blind copy (Bcc) to all recipients in one transaction. A DKIM2 signature names every RCPT TO of the transaction, and each recipient can read it. A blind copy must not appear there (§10.6), so the signer milter adds no DKIM2 signature to such a message. An MTA in front of the last one solves this when it hands over the message once for each recipient.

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

## Hard bounces and their signing domain

A bounce gets its first DKIM2 signature in the name of the domain in its From field. It reaches the signer milter [as without DKIM2](deployment-scenarios-without-dkim2.md#hard-bounces-and-the-signer-milter).

§16.2 asks that the signing domain match the domain that the refused message was sent to. The receiver of the bounce can then check that the right system wrote it (§16.4). An MTA uses one From domain for all its bounces, so an operator with several unrelated domains can fulfil this for one of them per MTA. Bounces for the other domains still have a valid signature, but the receiver can't authenticate them as bounces.
