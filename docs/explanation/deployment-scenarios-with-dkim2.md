# Deployment scenarios with DKIM2

What assaytrum-milter does when the operator uses DKIM2 in addition to SPF, DKIM and DMARC. The three cases, the two paths and the example domains are those of [Deployment scenarios without DKIM2](deployment-scenarios-without-dkim2.md). A section number such as §12.2 means [draft-ietf-dkim-dkim2-spec-12](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-spec-12).

## Contents

- [What DKIM2 changes](#what-dkim2-changes)
- [All scenarios](#all-scenarios)
- [Case 1: receive mail](#case-1-receive-mail)
- [Case 2: send through a cloud ESP](#case-2-send-through-a-cloud-esp)
- [Case 3: send through the operator's own systems](#case-3-send-through-the-operators-own-systems)
- [Hard bounces and their signing domain](#hard-bounces-and-their-signing-domain)
- [What the draft leaves open](#what-the-draft-leaves-open)

## What DKIM2 changes

A DKIM2 signature names MAIL FROM and RCPT TO, and the next hop compares them with the envelope (§12.2). A system that changes a message or its envelope has to sign again and describe the change (§12.1). These signatures form a chain of custody, and every such system has to take part in it. For the operator, this changes the following:

| | Without DKIM2 | With DKIM2 |
|---|---|---|
| MAIL FROM of mail for cloud mailboxes and other mail systems (case 1) | Stays as it is | Rewritten to the operator's domain, except when it is empty or the ESP has an arrangement with the operator |
| Signer milter for this mail | Adds nothing | Adds the next DKIM2 signature, and a DKIM signature unless the ESP has an arrangement |
| SPF of this mail at the next hop | Normally fails | Passes after the rewrite, when the SPF record of the operator lists the last MTA |
| This mail after a filter changed it | The DKIM signature of the sender fails | DKIM2 can pass, because the signer milter describes the change |
| Hard bounce of this mail | Goes to the outside sender | Goes to the operator after the rewrite, and otherwise to the outside sender |
| Signer milter for the operator's own mailing lists (case 1) | Adds a DKIM signature | Adds a DKIM signature and the next DKIM2 signature |
| Store | None | Holds the originals of received and forwarded mail (cases 1 and 2) |
| Signer milter in case 2 | Adds a DKIM signature | Adds a DKIM signature and the first DKIM2 signature, or the next one when the ESP forwards the mail |
| Signer milter in case 3 | Adds a DKIM signature | Adds a DKIM signature and the first DKIM2 signature |

Mail for on-premises mailboxes takes the same way with and without DKIM2.

The hashes of DKIM2 leave out DKIM-Signature fields (§4), so the signer milter can add both signatures to one message.

The diagrams show each DKIM2 signature with its main tags:

- `i=2` means the second DKIM2 signature of the message.
- `m=2` means that the message has two Message-Instance fields. The first one holds the hashes of the message as the sender signed it. Each change adds another one, with a recipe that restores the earlier version.
- `d=company.test` is the domain in whose name the signature is made.

## All scenarios

A scenario follows one message on one path. The columns for the two milters and the store say what the scenario needs. The signer milter has to run at each last MTA, because it also signs the bounces.

These are the normal paths:

| Scenario | Mail comes from | Mail goes to | Verifier milter | Signer milter | Store | DKIM2 at the next hop |
|---|---|---|---|---|---|---|
| [1.1](#11-deliver-to-an-on-premises-mailbox) On-premises mailbox | The Internet | The operator's on-premises mailbox | Yes | Adds nothing | No | Not checked |
| [1.2](#12-deliver-to-a-cloud-mailbox-without-a-change) Cloud mailbox, no change | The Internet | The operator's cloud mailbox | Yes | DKIM and the next DKIM2 signature | Yes | PASS |
| [1.3](#13-deliver-to-a-cloud-mailbox-with-a-changed-header) Cloud mailbox, changed header | The Internet | The operator's cloud mailbox | Yes | DKIM and the next DKIM2 signature, with a header recipe | Yes | PASS |
| [1.4](#14-deliver-to-a-cloud-mailbox-with-a-changed-body) Cloud mailbox, changed body | The Internet | The operator's cloud mailbox | Yes | DKIM and the next DKIM2 signature, with a null recipe | Yes | LOCALPASS |
| [1.5](#15-forward-with-an-alias) Alias | The Internet | Another mail system | Yes | DKIM and the next DKIM2 signature | Yes | PASS |
| [1.6](#16-distribute-with-a-changed-subject) Mailing list, changed Subject field | The Internet | The subscribers of the operator's own mailing list | Yes | DKIM and the next DKIM2 signature, with a header recipe | Yes | PASS |
| [1.7](#17-distribute-with-a-footer) Mailing list, footer | The Internet | The subscribers of the operator's own mailing list | Yes | DKIM and the next DKIM2 signature, with a header and a body recipe | Yes | PASS |
| [1.8](#18-deliver-or-forward-mail-without-dkim2) Sender without DKIM2 | The Internet | The operator's cloud mailbox or another mail system | Yes | Adds nothing | No | NONE |
| [1.9](#19-distribute-mail-without-dkim2) Mailing list, sender without DKIM2 | The Internet | The subscribers of the operator's own mailing list | Yes | DKIM, and the first DKIM2 signature when the From field names the list | No | PASS or NONE |
| [1.10](#110-receive-mail-without-dkim2-pass) DKIM2 without PASS at the first MTA | The Internet | The operator's cloud mailbox or another mail system | Yes | No DKIM2 signature | No | FAIL |
| [1.11](#111-deliver-by-arrangement-without-a-change) Arrangement with the ESP, no change | The Internet | The operator's cloud mailbox | Yes | Adds nothing | Yes | PASS |
| [1.12](#112-deliver-by-arrangement-with-a-changed-header) Arrangement with the ESP, changed header | The Internet | The operator's cloud mailbox | Yes | The next DKIM2 signature with `nd=` and a header recipe | Yes | PASS after the signature of the ESP |
| [1.13](#113-deliver-by-arrangement-with-a-changed-body) Arrangement with the ESP, changed body | The Internet | The operator's cloud mailbox | Yes | The next DKIM2 signature with `nd=` and a null recipe | Yes | LOCALPASS after the signature of the ESP |
| [1.14](#114-deliver-or-forward-mail-with-an-empty-mail-from) Empty MAIL FROM | The Internet | The operator's cloud mailbox or another mail system | Yes | DKIM and the next DKIM2 signature, or nothing | Yes | PASS, or LOCALPASS with a null recipe |
| [2.1](#21-send-mail-of-the-operators-users) Mail of the users | The operator's users at the ESP | The Internet | Yes | DKIM and the first DKIM2 signature | No | PASS |
| [2.2](#22-send-mail-that-the-esp-forwards) Forward with `nd=` | The ESP, for an outside sender | The Internet | Yes | DKIM and the next DKIM2 signature | Yes | PASS, or LOCALPASS with a null recipe |
| [2.3](#23-send-mail-that-the-esp-forwards-without-dkim2) Forward, sender without DKIM2 | The ESP, for an outside sender | The Internet | Yes | Adds nothing | No | NONE |
| [2.4](#24-send-mail-that-the-esp-forwards-without-signing) Forward that the ESP didn't sign | The ESP, for an outside sender | The Internet | Yes | Adds nothing | No | FAIL |
| [2.5](#25-forward-a-message-that-the-gateway-changed-before) Forward of a message that the gateway changed before | The ESP, for an outside sender | The Internet | Yes | DKIM and the next DKIM2 signature | Yes | LOCALPASS |
| [3.1](#31-send-from-a-mail-program) Mail program | The operator's users with an MUA | The Internet | No | DKIM and the first DKIM2 signature | No | PASS |
| [3.2](#32-send-from-a-mail-program-with-a-blind-copy) Mail program, blind copy | The operator's users with an MUA | The Internet | No | DKIM, and the first DKIM2 signature with one transaction for each recipient | No | PASS or NONE |
| [3.3](#33-send-from-a-server-an-application-or-a-program) Server, application or program | The operator's own systems | The Internet | No | DKIM and the first DKIM2 signature | No | PASS |

And these are the hard bounces. The last column says whether the signing domain matches the recipient of the refused message, as §16.2 asks:

| Scenario | Refused message | Mail comes from | Mail goes to | Verifier milter | Signer milter | Store | Match |
|---|---|---|---|---|---|---|---|
| [1.15](#115-hard-bounce-from-an-on-premises-mailbox) | 1.1 | The last MTA | The outside sender | No | DKIM and the first DKIM2 signature | No | Yes |
| [1.16](#116-hard-bounce-from-a-cloud-mailbox) | 1.2 to 1.4, 1.8, 1.10 | The last MTA | The operator's mailbox | No | DKIM and the first DKIM2 signature | No | Yes |
| [1.17](#117-hard-bounce-from-a-cloud-mailbox-by-arrangement) | 1.11 to 1.13, and 1.8 by arrangement | The last MTA | The outside sender | No | DKIM and the first DKIM2 signature | No | Yes after 1.8 and 1.11, [open](#what-the-draft-leaves-open) after 1.12 and 1.13 |
| [1.18](#118-hard-bounce-of-a-forward) | 1.5, 1.8, 1.10 | The last MTA | The operator's mailbox | No | DKIM and the first DKIM2 signature | No | No |
| [1.19](#119-hard-bounce-of-a-mailing-list) | 1.6, 1.7, 1.9 | The last MTA | The list software | No | DKIM and the first DKIM2 signature | No | No |
| [2.6](#26-hard-bounce-of-the-users-mail) | 2.1 | The last MTA | The user's mailbox at the ESP | No | DKIM and the first DKIM2 signature | No | No |
| [2.7](#27-hard-bounce-of-mail-that-the-esp-forwards) | 2.2 to 2.5 | The last MTA | The ESP | No | DKIM and the first DKIM2 signature | No | No |
| [3.4](#34-hard-bounce-to-the-operators-own-user) | 3.1 to 3.3 | The last MTA | The operator's own user | No | DKIM and the first DKIM2 signature | No | No |

## Case 1: receive mail

An on-premises mailbox server normally trusts the last MTA and doesn't check the message again. Other next hops can check DKIM2, and this decides what the operator's systems have to do.

| Mail goes to | MAIL FROM at the last MTA | Original in the store |
|---|---|---|
| The operator's on-premises mailboxes | The address of the sender | Not needed |
| The operator's cloud mailboxes | Rewritten by the operator | Needed |
| The operator's cloud mailboxes, by arrangement with the ESP | The address of the sender | Needed |
| Another mail system | Rewritten by the operator | Needed |
| The operator's own mailing list | Written by the list software | Needed |

### Rewrite MAIL FROM

The signing domain has to match the MAIL FROM domain (§10.8), and the operator has no key for `sender.test`. A signature that names MAIL FROM and RCPT TO is therefore possible only after MAIL FROM is rewritten. Without a new signature, DKIM2 passes at the next hop only while the message and its envelope stay as they came in.

The new MAIL FROM is an address in the domain that the message was sent to. It then matches the recipient in the signature of the sender, which keeps the chain of custody whole (§7.1). Its mailbox belongs to the operator, because the bounces go there. RCPT TO can stay or change, since the new signature names the recipient again.

Postfix and Sendmail give a milter the MAIL FROM address as the client sent it. A rewrite by the last MTA itself comes too late for the signer milter, so the first MTA or a system between the two has to do it. The verifier milter still sees the address of the sender.

The rewriting has a side effect: SPF then passes at the next hop for the operator's domain. A message from a stranger with a forged From field of this domain, such as `ceo@company.test`, would pass DMARC there. The first MTA has to refuse such messages, for example because the operator publishes the DMARC policy `p=reject` for the domain and the verifier milter follows it.

MAIL FROM isn't rewritten in two cases: when the ESP has [an arrangement](#agree-on-nd-with-the-esp) with the operator, and when it is empty ([1.14](#114-deliver-or-forward-mail-with-an-empty-mail-from)).

### Compare and sign

The verifier milter adds the results to the message in an Authentication-Results field, as without DKIM2. It also stores each message with DKIM2 PASS as it came in, whatever its destination, because it doesn't know where the message will go. An X-Assaytrum-ID field leads the signer milter to the original. The filter and the list software have to keep this field.

The signer milter compares the message with the original. The comparison finds any change between the two MTAs, whoever made it, so the operator doesn't have to tell the milter what the filter or the list does to a message.

The signer milter then adds the next DKIM2 signature and a DKIM signature. It adds nothing when the message and its envelope still match the highest signature, because that signature passes at the next hop too (§12.2). The DKIM signature is for next hops that don't check DKIM2. It counts for DMARC only when the From field names the operator's domain too.

### Agree on nd= with the ESP

The tag `nd=` in a DKIM2 signature names the domain that has to add the next signature. It takes the place of MAIL FROM and RCPT TO (§10.7). A message with this tag in its highest signature may go to another system only when the two have an arrangement (§12.3), and the operator should document it ([practices draft §5.6](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-bcp-01#section-5.6)).

With an arrangement, MAIL FROM can stay for mail to the operator's cloud mailboxes, and a bounce reaches the outside sender. The signing domain `company.test` only has to match the recipient `bob@company.test` in the signature of the sender (§7.1). The operator and the ESP agree on these points:

- The ESP signs in the name of one domain, `mailbox.test` in the examples. The signer milter writes this domain into `nd=`.
- The ESP takes messages with a missing signature from the operator's last MTA. If the filter changes bodies, the ESP also accepts null recipes for `company.test`, because `nd=` repairs only the chain of custody and a changed body still falls under §11.2.
- SPF fails at the ESP, and DMARC depends on the DKIM signature of the sender, as [without DKIM2](deployment-scenarios-without-dkim2.md#normal-path-of-delivery). The ESP accepts the messages anyway.
- When the ESP accepts a message and refuses it later, the two need their own way to report this (§13.2).

The operator tells the signer milter for which recipient domains the arrangement holds, and the system that rewrites MAIL FROM leaves the messages for them alone. The signer milter adds no DKIM signature to these messages. The ESP checks DKIM2, and a DKIM signature for `company.test` wouldn't count for DMARC.

The draft doesn't settle every point of this ([What the draft leaves open](#what-the-draft-leaves-open)).

### 1.1 Deliver to an on-premises mailbox

```mermaid
flowchart LR
    sender["Outside sender<br/>alice@sender.test"] --> first["First MTA,<br/>verifier milter"]
    first --> filter["Filter"]
    filter --> last["Last MTA,<br/>signer milter"]
    last --> box["On-premises mailbox<br/>bob@company.test"]
    box -.->|"5xx"| last
    last -.->|"hard bounce, signed<br/>for company.test"| sender
```

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant F as First MTA,<br/>verifier milter
    participant C as Filter
    participant L as Last MTA,<br/>signer milter
    participant X as On-premises<br/>mailbox
    S->>F: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test<br/>DKIM2 i=1 m=1 d=sender.test
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC. DKIM2 PASS
    F->>C: same envelope
    Note over C: Can change the message
    C->>L: same envelope
    Note over L: Adds nothing
    L->>X: same envelope
```

No other mail system checks the message after the last MTA. It therefore needs no DKIM2 signature, and MAIL FROM can stay.

### 1.2 Deliver to a cloud mailbox without a change

The mailboxes are at a cloud ESP such as Gmail or Microsoft 365. An ESP that supports DKIM2 checks the message again when it takes it from the last MTA. Scenarios 1.2 to 1.4 share this system:

```mermaid
flowchart LR
    sender["Outside sender<br/>alice@sender.test"] --> first["First MTA,<br/>verifier milter"]
    first --> filter["Filter"]
    filter --> last["Last MTA,<br/>signer milter"]
    last --> box["Cloud mailbox<br/>bob@company.test"]
    first -->|"original"| store[("Store")]
    store --> last
    box -.->|"5xx"| last
    last -.->|"hard bounce"| operator["Operator's mailbox<br/>bounces@company.test"]
```

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant F as First MTA,<br/>verifier milter
    participant D as Store
    participant C as Filter
    participant L as Last MTA,<br/>signer milter
    participant Q as Cloud mailbox
    S->>F: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test<br/>DKIM2 i=1 m=1 d=sender.test
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC. DKIM2 PASS
    F->>D: original
    F->>C: message with X-Assaytrum-ID
    Note over F,C: MAIL FROM is rewritten here
    C->>L: MAIL FROM bounces@company.test<br/>RCPT TO bob@company.test
    D->>L: original
    Note over L: Finds no change, adds a<br/>DKIM signature and the<br/>next DKIM2 signature
    L->>Q: MAIL FROM bounces@company.test<br/>RCPT TO bob@company.test<br/>DKIM2 i=1 m=1 d=sender.test<br/>DKIM2 i=2 m=1 d=company.test
    Note over Q: DKIM2 PASS
```

The message needs the second signature because of the new MAIL FROM. It has no second Message-Instance field, since nothing changed that DKIM2 covers. Fields that the filter adds with a name such as `X-Spam-Score` don't count as a change, because DKIM2 ignores all `X-` fields (§4).

### 1.3 Deliver to a cloud mailbox with a changed header

The filter writes `[external]` in front of the Subject field.

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant F as First MTA,<br/>verifier milter
    participant D as Store
    participant C as Filter
    participant L as Last MTA,<br/>signer milter
    participant Q as Cloud mailbox
    S->>F: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test<br/>DKIM2 i=1 m=1 d=sender.test
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC. DKIM2 PASS
    F->>D: original
    F->>C: message with X-Assaytrum-ID
    Note over F,C: MAIL FROM is rewritten here
    Note over C: Changes the<br/>Subject field
    C->>L: MAIL FROM bounces@company.test<br/>RCPT TO bob@company.test
    D->>L: original
    Note over L: Finds the old Subject field,<br/>adds a header recipe, a DKIM<br/>signature and the next<br/>DKIM2 signature
    L->>Q: MAIL FROM bounces@company.test<br/>RCPT TO bob@company.test<br/>DKIM2 i=1 m=1 d=sender.test<br/>DKIM2 i=2 m=2 d=company.test
    Note over Q: DKIM2 PASS
```

The header recipe is in the second Message-Instance field and restores the old Subject field. With it, the ESP can check the signature of the sender. The From field can stay, because §11.2 asks for a new one only when the body changes.

### 1.4 Deliver to a cloud mailbox with a changed body

The filter removes an attachment or rewrites the links in the text.

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant F as First MTA,<br/>verifier milter
    participant D as Store
    participant C as Filter
    participant L as Last MTA,<br/>signer milter
    participant Q as Cloud mailbox
    S->>F: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test<br/>DKIM2 i=1 m=1 d=sender.test
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC. DKIM2 PASS
    F->>D: original
    F->>C: message with X-Assaytrum-ID
    Note over F,C: MAIL FROM is rewritten here
    Note over C: Changes the body
    C->>L: MAIL FROM bounces@company.test<br/>RCPT TO bob@company.test
    D->>L: original
    Note over L: Finds the changed body,<br/>adds a null recipe, a DKIM<br/>signature and the next<br/>DKIM2 signature
    L->>Q: MAIL FROM bounces@company.test<br/>RCPT TO bob@company.test<br/>DKIM2 i=1 m=1 d=sender.test<br/>DKIM2 i=2 m=2 d=company.test
    Note over Q: DKIM2 LOCALPASS
```

A changed body needs a new From field or a null recipe (§11.2). This filter leaves the From field alone, so the operator sets a null recipe for the signing domain ([SIG-009](../reference/requirements.md#signing)). It says that the old body can't be restored, and it also keeps the removed attachment out of the recipe.

The best result with a null recipe is LOCALPASS (§14.1), and the ESP decides by its local policy whether it accepts the message. The draft gives a receiver that sends its mail through such a filter as an example (§13.1).

Without the null recipe, the signer milter adds no DKIM2 signature, and the ESP gets FAIL.

### 1.5 Forward with an alias

The alias `bob@company.test` leads to `carol@other.test`.

```mermaid
flowchart LR
    sender["Outside sender<br/>alice@sender.test"] --> first["First MTA,<br/>verifier milter"]
    first --> between["Filter and alias of<br/>bob@company.test"]
    between --> last["Last MTA,<br/>signer milter"]
    last --> next["Next hop, mailbox of<br/>carol@other.test"]
    first -->|"original"| store[("Store")]
    store --> last
    next -.->|"5xx"| last
    last -.->|"hard bounce"| operator["Operator's mailbox<br/>bounces@company.test"]
```

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant F as First MTA,<br/>verifier milter
    participant D as Store
    participant A as Filter and alias
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    S->>F: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test<br/>DKIM2 i=1 m=1 d=sender.test
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC. DKIM2 PASS
    F->>D: original
    F->>A: message with X-Assaytrum-ID
    Note over F,A: MAIL FROM is rewritten here
    Note over A: Changes the<br/>recipient
    A->>L: MAIL FROM bounces@company.test<br/>RCPT TO carol@other.test
    D->>L: original
    Note over L: Finds no change, adds a<br/>DKIM signature and the<br/>next DKIM2 signature
    L->>N: MAIL FROM bounces@company.test<br/>RCPT TO carol@other.test<br/>DKIM2 i=1 m=1 d=sender.test<br/>DKIM2 i=2 m=1 d=company.test
    Note over N: DKIM2 PASS
```

The second signature leads from `bob@company.test`, the recipient in the first one, to `carol@other.test`.

When the filter changes the message too, the signer milter adds a recipe as in 1.3 and 1.4. Another mail system may refuse a message with a null recipe, because it has no arrangement with the operator (§13.1).

### 1.6 Distribute with a changed Subject

The operator runs the mailing list software itself, as in the [scenario without DKIM2](deployment-scenarios-without-dkim2.md#distribute-through-a-mailing-list). It writes the name of the list in front of the Subject field.

```mermaid
flowchart LR
    sender["Outside sender<br/>alice@sender.test"] --> first["First MTA,<br/>verifier milter"]
    first --> list["Mailing list software,<br/>list@company.test"]
    list --> last["Last MTA,<br/>signer milter"]
    last --> next["Next hop, mailbox of<br/>carol@other.test"]
    first -->|"original"| store[("Store")]
    store --> last
    next -.->|"5xx"| last
    last -.->|"hard bounce"| list
```

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant F as First MTA,<br/>verifier milter
    participant D as Store
    participant M as Mailing list<br/>software
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    S->>F: MAIL FROM alice@sender.test<br/>RCPT TO list@company.test<br/>DKIM2 i=1 m=1 d=sender.test
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC. DKIM2 PASS
    F->>D: original
    F->>M: message with X-Assaytrum-ID
    Note over M: Changes MAIL FROM,<br/>the recipient and the<br/>Subject field
    M->>L: MAIL FROM list-bounces@company.test<br/>RCPT TO carol@other.test
    D->>L: original
    Note over L: Finds the old Subject field,<br/>adds a header recipe, a DKIM<br/>signature and the next<br/>DKIM2 signature
    L->>N: MAIL FROM list-bounces@company.test<br/>RCPT TO carol@other.test<br/>DKIM2 i=1 m=1 d=sender.test<br/>DKIM2 i=2 m=2 d=company.test<br/>f=exploded
    Note over N: DKIM2 PASS
```

The software, or an MTA behind it, uses one transaction for each subscriber ([SIG-013](../reference/requirements.md#signing)). A DKIM2 signature names every recipient of the transaction, so subscribers could otherwise read each other's addresses.

The flag `exploded` says that the list sends copies of the message to more than one address (§12.5). The signer milter sees one copy at a time, so the operator tells it which MAIL FROM domains belong to lists ([SIG-006](../reference/requirements.md#signing)).

DKIM2 passes with the From field of the sender, but DMARC can fail. The DKIM signature of the sender normally covers the Subject field, and SPF passes only for the domain of the list. A list address in the From field avoids this, as in 1.7.

### 1.7 Distribute with a footer

The list software adds a footer to the text and writes an address of the list into the From field.

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant F as First MTA,<br/>verifier milter
    participant D as Store
    participant M as Mailing list<br/>software
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    S->>F: MAIL FROM alice@sender.test<br/>RCPT TO list@company.test<br/>From: alice@sender.test<br/>DKIM2 i=1 m=1 d=sender.test
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC. DKIM2 PASS
    F->>D: original
    F->>M: message with X-Assaytrum-ID
    Note over M: Changes MAIL FROM,<br/>the recipient, the body<br/>and the From field
    M->>L: MAIL FROM list-bounces@company.test<br/>RCPT TO carol@other.test<br/>From: list@company.test
    D->>L: original
    Note over L: Finds the changes, adds a<br/>header and a body recipe,<br/>a DKIM signature and the<br/>next DKIM2 signature
    L->>N: MAIL FROM list-bounces@company.test<br/>RCPT TO carol@other.test<br/>From: list@company.test<br/>DKIM2 i=1 m=1 d=sender.test<br/>DKIM2 i=2 m=2 d=company.test<br/>f=exploded
    Note over N: DKIM2 PASS
```

§11.2 asks for the new From field because the body changed. The signing domain `company.test` fits it, and DMARC passes too. The recipes restore the old body and the old From field, so the next hop can check the signature of the sender.

When the software adds a footer and keeps the From field of the sender, only a null recipe is possible, as in 1.4.

### 1.8 Deliver or forward mail without DKIM2

The sender doesn't use DKIM2. The next hop is a cloud mailbox or another mail system.

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant F as First MTA,<br/>verifier milter
    participant C as Filter
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    S->>F: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test<br/>DKIM d=sender.test
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC. DKIM2 NONE
    F->>C: message
    Note over F,C: MAIL FROM is<br/>rewritten here.<br/>The message<br/>and the recipient<br/>can change
    C->>L: MAIL FROM bounces@company.test<br/>RCPT TO carol@other.test
    Note over L: Adds nothing
    L->>N: MAIL FROM bounces@company.test<br/>RCPT TO carol@other.test<br/>DKIM d=sender.test
    Note over N: DKIM2 NONE
```

For a cloud mailbox with an arrangement, MAIL FROM stays as it is.

The operator adds a first DKIM2 signature only to its own mail. A first signature for `company.test` would also not match the From field of the sender (§12.4). The next hop checks the message as without DKIM2.

### 1.9 Distribute mail without DKIM2

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant F as First MTA,<br/>verifier milter
    participant M as Mailing list<br/>software
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    S->>F: MAIL FROM alice@sender.test<br/>RCPT TO list@company.test<br/>DKIM d=sender.test
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC. DKIM2 NONE
    F->>M: message
    Note over M: Changes MAIL FROM and the<br/>recipient, can change<br/>the message
    M->>L: MAIL FROM list-bounces@company.test<br/>RCPT TO carol@other.test
    alt From field names the list
        Note over L: Adds a DKIM signature<br/>and the first DKIM2<br/>signature
        L->>N: DKIM d=company.test<br/>DKIM2 i=1 m=1 d=company.test
        Note over N: DKIM2 PASS
    else From field names the sender
        Note over L: Adds a DKIM signature
        L->>N: DKIM d=company.test
        Note over N: DKIM2 NONE
    end
```

With an address of the list in the From field, the message is the operator's own mail, and the chain of custody starts at the last MTA. With the From field of the sender, a first signature for `company.test` would give FAIL at the next hop (§12.4).

### 1.10 Receive mail without DKIM2 PASS

The message has DKIM2 fields, but the result at the first MTA isn't PASS.

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant F as First MTA,<br/>verifier milter
    participant C as Filter
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    S->>F: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test<br/>DKIM2 i=1 m=1 d=sender.test
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC. DKIM2 FAIL
    alt The operator refuses such mail
        F-->>S: 550
    else The operator accepts such mail
        F->>C: message
        C->>L: MAIL FROM bounces@company.test<br/>RCPT TO carol@other.test
        Note over L: Adds no DKIM2 signature
        L->>N: DKIM2 i=1 m=1 d=sender.test
        Note over N: DKIM2 FAIL
    end
```

§12 forbids a DKIM2 signature on such a message, so the verifier milter doesn't store it. The operator sets the action for FAIL and PERMERROR ([ACT-001](../reference/requirements.md#acting-on-the-results)). After TEMPERROR, the sending server tries again ([ACT-004](../reference/requirements.md#acting-on-the-results)).

§12 also forbids a signature after LOCALPASS, unless an arrangement covers it. The verifier milter refuses such a message unless the operator trusts the domain that added the null recipe ([ACT-005](../reference/requirements.md#acting-on-the-results)).

### 1.11 Deliver by arrangement without a change

The ESP has an [arrangement](#agree-on-nd-with-the-esp) with the operator. Scenarios 1.11 to 1.13 share this system:

```mermaid
flowchart LR
    sender["Outside sender<br/>alice@sender.test"] --> first["First MTA,<br/>verifier milter"]
    first --> filter["Filter"]
    filter --> last["Last MTA,<br/>signer milter"]
    last --> box["Cloud mailbox<br/>bob@company.test"]
    first -->|"original"| store[("Store")]
    store --> last
    box -.->|"5xx"| last
    last -.->|"hard bounce"| sender
```

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant F as First MTA,<br/>verifier milter
    participant D as Store
    participant C as Filter
    participant L as Last MTA,<br/>signer milter
    participant Q as Cloud mailbox
    S->>F: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test<br/>DKIM2 i=1 m=1 d=sender.test
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC. DKIM2 PASS
    F->>D: original
    F->>C: message with X-Assaytrum-ID
    C->>L: same envelope
    D->>L: original
    Note over L: Finds no change,<br/>adds nothing
    L->>Q: same envelope<br/>DKIM2 i=1 m=1 d=sender.test
    Note over Q: DKIM2 PASS
```

The signature of the sender still matches the message, MAIL FROM and RCPT TO, so it passes at the ESP by itself.

### 1.12 Deliver by arrangement with a changed header

The filter writes `[external]` in front of the Subject field, as in 1.3.

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant F as First MTA,<br/>verifier milter
    participant D as Store
    participant C as Filter
    participant L as Last MTA,<br/>signer milter
    participant Q as Cloud mailbox
    S->>F: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test<br/>DKIM2 i=1 m=1 d=sender.test
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC. DKIM2 PASS
    F->>D: original
    F->>C: message with X-Assaytrum-ID
    Note over C: Changes the<br/>Subject field
    C->>L: same envelope
    D->>L: original
    Note over L: Finds the old Subject field,<br/>adds a header recipe and<br/>the next DKIM2 signature<br/>with nd=
    L->>Q: same envelope<br/>DKIM2 i=1 m=1 d=sender.test<br/>DKIM2 i=2 m=2 d=company.test<br/>nd=mailbox.test
    Note over Q: Adds the next signature,<br/>then DKIM2 PASS
```

Until the ESP adds a signature for `mailbox.test`, the DKIM2 result is FAIL (§14.1), also when nothing else is wrong.

### 1.13 Deliver by arrangement with a changed body

The filter removes an attachment or rewrites the links in the text, as in 1.4.

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant F as First MTA,<br/>verifier milter
    participant D as Store
    participant C as Filter
    participant L as Last MTA,<br/>signer milter
    participant Q as Cloud mailbox
    S->>F: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test<br/>DKIM2 i=1 m=1 d=sender.test
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC. DKIM2 PASS
    F->>D: original
    F->>C: message with X-Assaytrum-ID
    Note over C: Changes the body
    C->>L: same envelope
    D->>L: original
    Note over L: Finds the changed body,<br/>adds a null recipe and<br/>the next DKIM2 signature<br/>with nd=
    L->>Q: same envelope<br/>DKIM2 i=1 m=1 d=sender.test<br/>DKIM2 i=2 m=2 d=company.test<br/>nd=mailbox.test
    Note over Q: Adds the next signature,<br/>then DKIM2 LOCALPASS
```

As in 1.12, the DKIM2 result is FAIL until the ESP adds its signature. After that, LOCALPASS is the best result, because of the null recipe.

### 1.14 Deliver or forward mail with an empty MAIL FROM

A bounce or another automatic message arrives from outside for `bob@company.test`. The address is a cloud mailbox, or an alias for `carol@other.test`.

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant F as First MTA,<br/>verifier milter
    participant D as Store
    participant A as Filter and alias
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    S->>F: MAIL FROM empty<br/>RCPT TO bob@company.test<br/>DKIM2 i=1 m=1 d=sender.test
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC. DKIM2 PASS
    F->>D: original
    F->>A: message with X-Assaytrum-ID
    alt Cloud mailbox
        A->>L: same envelope
        D->>L: original
        Note over L: Finds no change,<br/>adds nothing
        L->>N: same envelope<br/>DKIM2 i=1 m=1 d=sender.test
        Note over N: DKIM2 PASS
    else Alias
        A->>L: MAIL FROM empty<br/>RCPT TO carol@other.test
        D->>L: original
        Note over L: Finds no change, adds a<br/>DKIM signature and the<br/>next DKIM2 signature
        L->>N: MAIL FROM empty<br/>RCPT TO carol@other.test<br/>DKIM2 i=1 m=1 d=sender.test<br/>DKIM2 i=2 m=1 d=company.test
        Note over N: DKIM2 PASS
    end
```

A system that forwards such a message should not write an address into the empty MAIL FROM ([RFC 5321 §4.5.5](https://www.rfc-editor.org/rfc/rfc5321#section-4.5.5)), so the operator doesn't rewrite it. The signer milter can still sign. When MAIL FROM is empty, the signing domain `company.test` has to match the recipient `bob@company.test` in the signature of the sender (§7.1).

After a change by the filter, the message for the cloud mailbox gets the next DKIM2 signature too, with a recipe as in 1.3 and 1.4. This needs no `nd=`, also when the ESP has an arrangement.

When the next hop refuses the message, the last MTA sends no bounce, because MAIL FROM has no address (§16).

### 1.15 Hard bounce from an on-premises mailbox

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant L as Last MTA,<br/>signer milter
    participant X as On-premises<br/>mailbox
    L->>X: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test
    X-->>L: 5xx
    Note over L: The MTA writes the bounce,<br/>the signer milter signs it
    L->>S: MAIL FROM empty<br/>RCPT TO alice@sender.test<br/>DKIM2 i=1 m=1 d=company.test
```

The refused message was sent to `company.test`, and the signature of the bounce is for the same domain. A sender that uses DKIM2 can therefore check that the bounce comes from the right system (§16.4).

### 1.16 Hard bounce from a cloud mailbox

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant O as Operator's mailbox
    participant L as Last MTA,<br/>signer milter
    participant Q as Cloud mailbox
    L->>Q: MAIL FROM bounces@company.test<br/>RCPT TO bob@company.test
    Q-->>L: 5xx
    Note over L: The MTA writes the bounce,<br/>the signer milter signs it
    L->>O: MAIL FROM empty<br/>RCPT TO bounces@company.test<br/>DKIM2 i=1 m=1 d=company.test
    Note over S: Hears nothing<br/>of the failure
```

The outside sender doesn't learn that the address has a typing error, for example. The operator avoids this with a first MTA that knows the valid recipients and refuses the others with a 5xx reply. The sending system then tells the sender. With an arrangement about `nd=`, the bounce reaches the sender too (1.17).

### 1.17 Hard bounce from a cloud mailbox by arrangement

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant L as Last MTA,<br/>signer milter
    participant Q as Cloud mailbox
    L->>Q: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test
    Q-->>L: 5xx
    Note over L: The MTA writes the bounce,<br/>the signer milter signs it
    L->>S: MAIL FROM empty<br/>RCPT TO alice@sender.test<br/>DKIM2 i=1 m=1 d=company.test
```

The bounce goes to the outside sender, because MAIL FROM is still the sender's address. Its signing domain matches the recipient `bob@company.test`. After 1.12 and 1.13, however, the highest signature of the refused message has `nd=` and names no recipient, and the draft has no rule for this bounce ([What the draft leaves open](#what-the-draft-leaves-open)).

### 1.18 Hard bounce of a forward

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
    L->>O: MAIL FROM empty<br/>RCPT TO bounces@company.test<br/>DKIM2 i=1 m=1 d=company.test
    Note over S: Hears nothing<br/>of the failure
```

The draft allows a forwarder to pass the bounce on to the outside sender (§16.3). This is out of scope, because the forwarder has to take its own signature and changes out of the message inside the bounce, and assaytrum reads no MIME structure.

The next hop can also accept the message and send a bounce later. That bounce arrives at the first MTA as new mail with an empty MAIL FROM, and the verifier milter checks it like other mail.

### 1.19 Hard bounce of a mailing list

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant M as Mailing list<br/>software
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    L->>N: MAIL FROM list-bounces@company.test<br/>RCPT TO carol@other.test
    N-->>L: 5xx
    Note over L: The MTA writes the bounce,<br/>the signer milter signs it
    L->>M: MAIL FROM empty<br/>RCPT TO list-bounces@company.test<br/>DKIM2 i=1 m=1 d=company.test
```

The bounce goes to the list software, as without DKIM2.

## Case 2: send through a cloud ESP

The ESP hands two kinds of mail to the operator's MTA. The operator's users write one kind, and the ESP forwards the other from their mailboxes. DKIM2 needs a different setting at the ESP for each:

| Mail | DKIM2 at the ESP | Signer milter adds | Original in the store |
|---|---|---|---|
| Written by the operator's users | No signature | A DKIM signature and the first DKIM2 signature | Not needed |
| Forwarded by the ESP | A signature with `nd=company.test` | A DKIM signature and the next DKIM2 signature | Needed |

A usual DKIM2 signature of the ESP, with MAIL FROM and RCPT TO, passes at the next hop only while the filter changes nothing. The signer milter can't add another one after it, because the MAIL FROM domain `company.test` doesn't match the recipient `carol@other.test` in the signature of the ESP (§7.1). The operator therefore has to agree on the two settings with the ESP. Scenario 2.4 shows forwarded mail without the second one.

### 2.1 Send mail of the operator's users

MAIL FROM is `alice@company.test` and RCPT TO is `carol@other.test` on the whole way.

```mermaid
flowchart LR
    user["Cloud ESP, mailbox of<br/>alice@company.test"] --> first["First MTA,<br/>verifier milter"]
    first --> filter["Filter"]
    filter --> last["Last MTA,<br/>signer milter"]
    last --> next["Next hop, mailbox of<br/>carol@other.test"]
    next -.->|"5xx"| last
    last -.->|"hard bounce, signed<br/>for company.test"| user
```

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant E as Cloud ESP
    participant F as First MTA,<br/>verifier milter
    participant C as Filter
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    E->>F: DKIM of the ESP,<br/>no DKIM2 signature
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC, adds<br/>Authentication-Results
    F->>C: message with<br/>Authentication-Results
    C->>L: message, changed or not
    Note over L: Reads that the DKIM of the<br/>ESP passed, adds a DKIM<br/>signature and the first<br/>DKIM2 signature
    L->>N: DKIM2 i=1 m=1 d=company.test
    Note over N: DKIM2 PASS
```

The chain of custody starts at the last MTA, so the filter can change the message as it likes. The [motivation draft](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-motivation-02#section-2.4.1) expects outgoing gateways that add a disclaimer to be the "first hop" in this way.

The ESP still has to add its DKIM signature. It shows that the message comes from a user of the operator, and the signer milter reads this from the Authentication-Results field, under the same conditions as [without DKIM2](deployment-scenarios-without-dkim2.md#case-2-send-through-a-cloud-esp). Its signing domain can be `company.test` or a domain that the ESP uses only for this operator.

### 2.2 Send mail that the ESP forwards

The outside sender `alice@sender.test` writes to `bob@company.test`. This mailbox is at the ESP and forwards its mail to `carol@other.test`, through the operator's MTA.

```mermaid
flowchart LR
    sender["Outside sender<br/>alice@sender.test"] --> esp["Cloud ESP, mailbox of<br/>bob@company.test"]
    esp --> first["First MTA,<br/>verifier milter"]
    first --> filter["Filter"]
    filter --> last["Last MTA,<br/>signer milter"]
    last --> next["Next hop, mailbox of<br/>carol@other.test"]
    first -->|"original"| store[("Store")]
    store --> last
    next -.->|"5xx"| last
    last -.->|"hard bounce"| esp
```

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant E as Cloud ESP
    participant F as First MTA,<br/>verifier milter
    participant D as Store
    participant C as Filter
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    Note over E: Rewrites MAIL FROM,<br/>signs with nd=
    E->>F: MAIL FROM bounces@company.test<br/>RCPT TO carol@other.test<br/>DKIM2 i=1 m=1 d=sender.test<br/>DKIM2 i=2 m=1 d=company.test<br/>nd=company.test
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC, finds that only<br/>the next signature is missing
    F->>D: original
    F->>C: message with X-Assaytrum-ID
    C->>L: message, changed or not
    D->>L: original
    Note over L: Compares the message<br/>with the original, adds a<br/>recipe for a change, a DKIM<br/>signature and the next<br/>DKIM2 signature
    L->>N: same envelope<br/>DKIM2 i=1 m=1 d=sender.test<br/>DKIM2 i=2 m=1 d=company.test<br/>nd=company.test<br/>DKIM2 i=3 m=1 d=company.test<br/>(m=2 after a change)
    Note over N: DKIM2 PASS, or LOCALPASS<br/>with a null recipe
```

The roles are those of the [arrangement for received mail](#agree-on-nd-with-the-esp), with the two systems exchanged: the ESP writes `nd=`, and the signer milter adds the signature that it asks for. The ESP needs a key for `company.test`, because the signing domain has to match the recipient `bob@company.test` in the signature of the sender (§7.1). `d=` and `nd=` then name the same domain, which the draft neither allows nor forbids ([What the draft leaves open](#what-the-draft-leaves-open)).

DKIM2 doesn't give PASS at the first MTA yet, because the next signature is missing. The operator tells the verifier milter for which domains it accepts this (§12.3). When nothing else is wrong, the verifier milter stores the original as for a message with PASS.

The signer milter always adds the next signature, also to a message that nobody changed. Its signing domain has to be the one in `nd=` and has to match the MAIL FROM domain (§10.8), so the ESP rewrites MAIL FROM to an address in `company.test`. The recipes for a change are those of 1.3 and 1.4.

### 2.3 Send mail that the ESP forwards without DKIM2

The outside sender doesn't use DKIM2.

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant E as Cloud ESP
    participant F as First MTA,<br/>verifier milter
    participant C as Filter
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    Note over E: Rewrites MAIL FROM
    E->>F: MAIL FROM bounces@company.test<br/>RCPT TO carol@other.test<br/>From: alice@sender.test
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC. DKIM2 NONE
    F->>C: message
    C->>L: message, changed or not
    Note over L: Adds nothing
    L->>N: same envelope
    Note over N: DKIM2 NONE
```

The message isn't the operator's own mail, as in 1.8. The signer milter sees this from the From field, which names `sender.test`.

### 2.4 Send mail that the ESP forwards without signing

The outside sender uses DKIM2. The ESP forwards the message without a DKIM2 signature of its own, because it doesn't support `nd=` or DKIM2.

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant E as Cloud ESP
    participant F as First MTA,<br/>verifier milter
    participant C as Filter
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    Note over E: Rewrites MAIL FROM
    E->>F: MAIL FROM bounces@company.test<br/>RCPT TO carol@other.test<br/>DKIM2 i=1 m=1 d=sender.test
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC. DKIM2 FAIL
    alt The operator refuses such mail
        F-->>E: 550
    else The operator accepts such mail
        F->>C: message
        C->>L: message, changed or not
        Note over L: Adds nothing
        L->>N: same envelope<br/>DKIM2 i=1 m=1 d=sender.test
        Note over N: DKIM2 FAIL
    end
```

The signature of the sender names `alice@sender.test` and `bob@company.test`. Neither MAIL FROM nor RCPT TO matches it, and the new recipient alone would be enough for FAIL (§14.4). The message is handled as in 1.10.

An operator that refuses mail with FAIL here also refuses each forwarded message of a sender with DKIM2.

### 2.5 Forward a message that the gateway changed before

The operator's gateway handles mail in both directions. It changes the body of a message for `bob@company.test`, as in 1.4, and the ESP then forwards the message through the same gateway, as in 2.2.

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant G as Operator's gateway,<br/>both milters
    participant E as Cloud ESP
    participant N as Next hop
    S->>G: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test<br/>DKIM2 i=1 m=1 d=sender.test
    Note over G: The filter changes the body,<br/>the signer milter adds<br/>a null recipe
    G->>E: MAIL FROM bounces@company.test<br/>RCPT TO bob@company.test<br/>DKIM2 i=2 m=2 d=company.test
    Note over E: Forwards for bob,<br/>signs with nd=
    E->>G: MAIL FROM bounces@company.test<br/>RCPT TO carol@other.test<br/>DKIM2 i=3 m=2 d=company.test<br/>nd=company.test
    Note over G: The verifier milter finds the<br/>operator's own null recipe<br/>and the missing signature,<br/>stores the original
    Note over G: The signer milter adds a<br/>DKIM signature and the<br/>next DKIM2 signature
    G->>N: same envelope<br/>DKIM2 i=4 m=2 d=company.test
    Note over N: DKIM2 LOCALPASS
```

The null recipe rules out PASS (§14.1), and §12 then allows the next signature only when an arrangement covers the message. The operator's own null recipe counts as one, because it describes a change of the operator's own filter. The verifier milter therefore stores the message when every null recipe comes from the operator's own domains and nothing else is wrong.

The best result at the next hop is LOCALPASS. Another mail system may refuse the message, as in 1.5.

If the gateway delivered the message by arrangement (1.13), its signature has `nd=mailbox.test`. The ESP then signs with `d=mailbox.test` and `nd=company.test`, and needs no key for `company.test`.

### 2.6 Hard bounce of the users' mail

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant E as Cloud ESP
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    L->>N: MAIL FROM alice@company.test<br/>RCPT TO carol@other.test
    N-->>L: 5xx
    Note over L: The MTA writes the bounce,<br/>the signer milter signs it
    L->>E: MAIL FROM empty<br/>RCPT TO alice@company.test<br/>DKIM2 i=1 m=1 d=company.test
```

The refused message was sent to `other.test`, and the last MTA has no key for this domain. The signature for `company.test` shows the ESP who wrote the bounce, but it doesn't make the bounce one that the ESP may pass on under §16.4.

### 2.7 Hard bounce of mail that the ESP forwards

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant E as Cloud ESP
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    L->>N: MAIL FROM bounces@company.test<br/>RCPT TO carol@other.test
    N-->>L: 5xx
    Note over L: The MTA writes the bounce,<br/>the signer milter signs it
    L->>E: MAIL FROM empty<br/>RCPT TO bounces@company.test<br/>DKIM2 i=1 m=1 d=company.test
```

The bounce goes to the ESP, which wrote the MAIL FROM address.

When the verifier milter refuses a message with `nd=` at the first MTA, the ESP writes the bounce itself. The draft has no complete rules for this one either ([What the draft leaves open](#what-the-draft-leaves-open)).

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

The chain of custody starts at the last MTA. Systems in front of it can change the message as they like, because no DKIM2 signature exists yet.

### 3.1 Send from a mail program

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant U as MUA of alice
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    U->>L: SMTP AUTH as alice<br/>MAIL FROM alice@company.test<br/>RCPT TO carol@other.test<br/>RCPT TO dave@other.test
    Note over L: Adds a DKIM signature and<br/>the first DKIM2 signature
    L->>N: same envelope<br/>DKIM2 i=1 m=1 d=company.test
    Note over N: DKIM2 PASS
```

The signature names both recipients, and each of them can read it. This is no problem when both are in the To or Cc field.

### 3.2 Send from a mail program with a blind copy

`dave@other.test` gets a blind copy (Bcc). The address must not appear in the copy of `carol@other.test` (§10.6).

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant U as MUA of alice
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    alt One transaction for both recipients
        U->>L: RCPT TO carol@other.test<br/>RCPT TO dave@other.test
        Note over L: Adds only a DKIM signature
        L->>N: DKIM d=company.test
        Note over N: DKIM2 NONE
    else One transaction for each recipient
        U->>L: RCPT TO carol@other.test
        Note over L: Adds a DKIM signature and<br/>the first DKIM2 signature
        L->>N: DKIM2 i=1 m=1 d=company.test
        U->>L: RCPT TO dave@other.test
        Note over L: Adds a DKIM signature and<br/>the first DKIM2 signature
        L->>N: DKIM2 i=1 m=1 d=company.test
        Note over N: DKIM2 PASS
    end
```

The signer milter sees that a recipient is neither in the To nor in the Cc field ([SIG-007](../reference/requirements.md#signing)). A mail program normally uses one transaction. An MTA in front of the last one can split it, and both copies then get a DKIM2 signature.

### 3.3 Send from a server, an application or a program

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant W as On-premises mail<br/>server or application
    participant P as Program on<br/>the MTA host
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    alt Over SMTP
        W->>L: MAIL FROM app@company.test<br/>RCPT TO carol@other.test
    else With the sendmail command
        P->>L: MAIL FROM report@company.test<br/>RCPT TO carol@other.test
    end
    Note over L: Adds a DKIM signature and<br/>the first DKIM2 signature
    L->>N: same envelope<br/>DKIM2 i=1 m=1 d=company.test
    Note over N: DKIM2 PASS
```

The domains of the From field and of MAIL FROM both have to match the signing domain (§12.4). An application that sends with a From field of `company.test` and a MAIL FROM of another domain gets no DKIM2 signature.

### 3.4 Hard bounce to the operator's own user

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant B as Mailbox of<br/>alice@company.test
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    L->>N: MAIL FROM alice@company.test<br/>RCPT TO carol@other.test
    N-->>L: 5xx
    Note over L: The MTA writes the bounce,<br/>the signer milter signs it
    L->>B: MAIL FROM empty<br/>RCPT TO alice@company.test<br/>DKIM2 i=1 m=1 d=company.test
```

The bounce stays inside the operator's systems.

## Hard bounces and their signing domain

A bounce gets its first DKIM2 signature in the name of the domain in its From field. It reaches the signer milter [as without DKIM2](deployment-scenarios-without-dkim2.md#hard-bounces-and-the-signer-milter).

§16.2 asks that the signing domain match the domain that the refused message was sent to. The receiver of the bounce can then check that the right system wrote it (§16.4). An MTA uses one From domain for all its bounces, so an operator with several unrelated domains can fulfil this for one of them per MTA. Bounces for the other domains still have a valid signature, but the receiver can't authenticate them as bounces.

## What the draft leaves open

A later version of the draft can change the scenarios with `nd=`, because draft-12 doesn't settle these questions:

| Question | Scenarios | Assumption in this document |
|---|---|---|
| May MAIL FROM stay the address of the outside sender when the highest signature has `nd=`? | 1.12, 1.13 | Yes |
| Does an ESP that only delivers to a mailbox have to add the signature that `nd=` asks for? | 1.12, 1.13 | It adds the signature, or it accepts the message without one because of the arrangement |
| May `nd=` name the domain that is in `d=` of the same signature? | 2.2, 2.5 | Yes |
| How does a bounce report a message whose highest signature has `nd=`? | 1.17, 2.7 | The MTA writes the bounce like any other |

[assaytrum#571](https://github.com/photom/assaytrum/issues/571) quotes the draft on the first three questions, and [assaytrum#570](https://github.com/photom/assaytrum/issues/570) on the last one.
