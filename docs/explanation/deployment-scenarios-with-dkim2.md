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
| Received mail after a filter changed it (case 1) | The DKIM signature of the sender fails | The next hop can still check the DKIM2 signature of the sender, because the signer milter describes the change |
| Signer milter for mail to the operator's cloud mailboxes (case 1) | Adds nothing | Adds the next DKIM2 signature to a message that a filter changed |
| MAIL FROM of such a changed message | Stays as it is | Rewritten to the operator's domain, except when it is empty or the ESP supports `nd=` |
| MAIL FROM of a forward to another mail system (case 1) | Stays as it is | Rewritten to the operator's domain, except when it is empty or the next hop [doesn't support DKIM2](#forwards-during-the-migration) |
| Signer milter for this forward | Adds nothing | Adds a DKIM signature and the next DKIM2 signature, except when MAIL FROM keeps the address of the sender |
| SPF of such a changed message or a forward, at the next hop | Normally fails | Passes after the rewrite, when the SPF record of the operator lists the last MTA |
| Bounce of such a changed message or a forward | Goes to the outside sender | Goes to the operator after the rewrite |
| Signer milter for the operator's own mailing lists (case 1) | Adds a DKIM signature | Adds a DKIM signature and the next DKIM2 signature |
| Store | None | Holds the originals of received and forwarded mail (cases 1 and 2) |
| Signer milter in case 2 | Adds a DKIM signature | Adds a DKIM signature and the first DKIM2 signature, or the next one when the ESP forwards the mail with `nd=` |
| Signer milter in case 3 | Adds a DKIM signature | Adds a DKIM signature and the first DKIM2 signature |

Mail for on-premises mailboxes takes the same way with and without DKIM2. So does mail for cloud mailboxes that no filter changed.

The hashes of DKIM2 leave out DKIM-Signature fields (§4), so the signer milter can add both signatures to one message.

The diagrams show each DKIM2 signature with its main tags:

- `i=2` means the second DKIM2 signature of the message.
- `m=2` means that the message has two Message-Instance fields. The first one holds the hashes of the message as the sender signed it. Each change adds another one, with a recipe that restores the earlier version.
- `d=company.test` is the domain in whose name the signature is made.

## All scenarios

A scenario follows one message on one path. The columns for the two milters and the store say what the scenario needs. The signer milter has to run at each last MTA, because it also signs the bounces. Scenarios with `nd=` are a special case, because they need an arrangement with the ESP. They have the last numbers of their case.

These are the normal paths:

| Scenario | Mail comes from | Mail goes to | Verifier milter | Signer milter | Store | DKIM2 at the next hop |
|---|---|---|---|---|---|---|
| [1.1](#11-deliver-to-an-on-premises-mailbox) On-premises mailbox | The Internet | The operator's on-premises mailbox | Yes | Adds nothing | No | Not checked |
| [1.2](#12-deliver-to-a-cloud-mailbox-without-a-change) Cloud mailbox, no change | The Internet | The operator's cloud mailbox | Yes | Adds nothing | Yes | PASS |
| [1.3](#13-deliver-to-a-cloud-mailbox-with-a-changed-header) Cloud mailbox, changed header | The Internet | The operator's cloud mailbox | Yes | Rewrites MAIL FROM, adds the next DKIM2 signature with a header recipe | Yes | PASS |
| [1.4](#14-deliver-to-a-cloud-mailbox-with-a-changed-body) Cloud mailbox, changed body | The Internet | The operator's cloud mailbox | Yes | Rewrites MAIL FROM, adds the next DKIM2 signature with a null recipe | Yes | LOCALPASS |
| [1.5](#15-forward-with-an-alias) Alias | The Internet | Another mail system | Yes | DKIM and the next DKIM2 signature | Yes | PASS |
| [1.6](#16-distribute-with-a-changed-subject) Mailing list, changed Subject field | The Internet | The subscribers of the operator's own mailing list | Yes | DKIM and the next DKIM2 signature, with a header recipe | Yes | PASS |
| [1.7](#17-distribute-with-a-footer) Mailing list, footer | The Internet | The subscribers of the operator's own mailing list | Yes | DKIM and the next DKIM2 signature, with a header and a body recipe | Yes | PASS |
| [1.8](#18-deliver-or-forward-mail-without-dkim2) Sender without DKIM2 | The Internet | The operator's cloud mailbox or another mail system | Yes | Adds nothing | No | NONE |
| [1.9](#19-distribute-mail-without-dkim2) Mailing list, sender without DKIM2 | The Internet | The subscribers of the operator's own mailing list | Yes | DKIM, and the first DKIM2 signature when the From field names the list | No | PASS or NONE |
| [1.10](#110-receive-mail-without-dkim2-pass) DKIM2 without PASS at the first MTA | The Internet | The operator's cloud mailbox or another mail system | Yes | No DKIM2 signature | No | FAIL |
| [1.11](#111-deliver-or-forward-mail-with-an-empty-mail-from) Empty MAIL FROM | The Internet | The operator's cloud mailbox or another mail system | Yes | DKIM and the next DKIM2 signature, or nothing | Yes | PASS, or LOCALPASS with a null recipe |
| [1.18](#118-deliver-to-a-cloud-mailbox-with-nd-and-a-changed-header) Cloud mailbox, changed header, `nd=` | The Internet | The operator's cloud mailbox | Yes | The next DKIM2 signature with `nd=` and a header recipe | Yes | FAIL, accepted by arrangement |
| [1.19](#119-deliver-to-a-cloud-mailbox-with-nd-and-a-changed-body) Cloud mailbox, changed body, `nd=` | The Internet | The operator's cloud mailbox | Yes | The next DKIM2 signature with `nd=` and a null recipe | Yes | FAIL, accepted by arrangement |
| [2.1](#21-send-mail-of-the-operators-users) Mail of the users | The operator's users at the ESP | The Internet | Yes | DKIM and the first DKIM2 signature | No | PASS |
| [2.2](#22-send-mail-that-the-esp-forwards-without-dkim2) Forward, sender without DKIM2 | The ESP, for an outside sender | The Internet | Yes | Adds nothing | No | NONE |
| [2.3](#23-send-mail-that-the-esp-forwards-without-signing) Forward that the ESP didn't sign | The ESP, for an outside sender | The Internet | Yes | Adds nothing | No | FAIL |
| [2.4](#24-send-mail-that-the-esp-forwards-and-signs) Forward that the ESP signed | The ESP, for an outside sender | The Internet | Yes | Adds nothing | No | PASS |
| [2.5](#25-send-a-bounce-that-the-esp-forwards) Bounce that the ESP forwards | The ESP, for an outside sender | The Internet | Yes | Adds nothing | No | PASS |
| [2.8](#28-send-mail-that-the-esp-forwards-with-nd) Forward with `nd=` | The ESP, for an outside sender | The Internet | Yes | DKIM and the next DKIM2 signature | Yes | PASS, or LOCALPASS with a null recipe |
| [2.9](#29-forward-a-message-that-the-gateway-changed-before) Forward of a message that the gateway changed before | The ESP, for an outside sender | The Internet | Yes | DKIM and the next DKIM2 signature | Yes | LOCALPASS |
| [3.1](#31-send-from-a-mail-program) Mail program | The operator's users with an MUA | The Internet | No | DKIM and the first DKIM2 signature | No | PASS |
| [3.2](#32-send-from-a-mail-program-with-a-blind-copy) Mail program, blind copy | The operator's users with an MUA | The Internet | No | DKIM, and the first DKIM2 signature with one transaction for each recipient | No | PASS or NONE |
| [3.3](#33-send-from-a-server-an-application-or-a-program) Server, application or program | The operator's own systems | The Internet | No | DKIM and the first DKIM2 signature | No | PASS |

And these are the bounces. The last column says whether the signing domain matches the recipient of the refused message, as §16.2 asks:

| Scenario | Refused message | Mail comes from | Mail goes to | Verifier milter | Signer milter | Store | Match |
|---|---|---|---|---|---|---|---|
| [1.12](#112-hard-bounce-from-an-on-premises-mailbox) | 1.1 | The last MTA | The outside sender | No | DKIM and the first DKIM2 signature | No | Yes |
| [1.13](#113-hard-bounce-from-a-cloud-mailbox) | 1.2, 1.8, 1.10, 1.18, 1.19 | The last MTA | The outside sender | No | DKIM and the first DKIM2 signature | No | Yes after 1.2, 1.8 and 1.10, [open](#what-the-draft-leaves-open) after 1.18 and 1.19 |
| [1.14](#114-hard-bounce-from-a-cloud-mailbox-after-a-rewrite) | 1.3, 1.4 | The last MTA | The operator's mailbox | No | DKIM and the first DKIM2 signature | No | Yes |
| [1.15](#115-hard-bounce-of-a-forward) | 1.5, 1.8, 1.10 | The last MTA | The operator's mailbox | No | DKIM and the first DKIM2 signature | No | No |
| [1.16](#116-hard-bounce-of-a-mailing-list) | 1.6, 1.7, 1.9 | The last MTA | The list software | No | DKIM and the first DKIM2 signature | No | No |
| [1.17](#117-receive-a-bounce-from-another-mail-system) | 1.3 to 1.10 | The ESP or another mail system | The operator's mailbox or the list software | Yes | Adds nothing | No | Depends on that system |
| [2.6](#26-hard-bounce-of-the-users-mail) | 2.1 | The last MTA | The user's mailbox at the ESP | No | DKIM and the first DKIM2 signature | No | No |
| [2.7](#27-hard-bounce-of-mail-that-the-esp-forwards) | 2.2, 2.3, 2.4, 2.8, 2.9 | The last MTA | The ESP | No | DKIM and the first DKIM2 signature | No | No |
| [3.4](#34-hard-bounce-to-the-operators-own-user) | 3.1 to 3.3 | The last MTA | The operator's own user | No | DKIM and the first DKIM2 signature | No | No |
| [3.5](#35-send-a-bounce-from-a-mail-server) | 1.1 | The operator's own mail server | The outside sender | No | DKIM and the first DKIM2 signature | No | Yes |

## Case 1: receive mail

An on-premises mailbox server normally trusts the last MTA and doesn't check the message again. Other next hops can check DKIM2, and this decides what the operator's systems have to do.

| Mail goes to | MAIL FROM after the last MTA | Original in the store |
|---|---|---|
| The operator's on-premises mailboxes | The address of the sender | Not needed |
| The operator's cloud mailboxes | The address of the sender, or rewritten when a filter changed the message | Needed |
| Another mail system | Rewritten by the operator, or the address of the sender when the next hop [doesn't support DKIM2](#forwards-during-the-migration) | Needed |
| The operator's own mailing list | Written by the list software | Needed |

### Rewrite MAIL FROM

A message needs a new DKIM2 signature in two cases: when the operator forwards it to a new recipient at another mail system, and when a filter changed it, or an alias its recipient, on the way to a cloud mailbox. The signing domain has to match the MAIL FROM domain (§10.8), and the operator has no key for `sender.test`, so MAIL FROM has to be rewritten first.

The new MAIL FROM is an address in the domain that the message was sent to. It then matches the recipient in the signature of the sender, which keeps the chain of custody whole (§7.1). An empty MAIL FROM stays empty (1.11).

For a forward, the first MTA or a system between the two MTAs rewrites MAIL FROM. Postfix and Sendmail give a milter the address as the client sent it, so a rewrite by the last MTA itself comes too late for the signer milter. The rewrite has a side effect: SPF then passes at the next hop for the operator's domain. A message from a stranger with a forged From field of this domain, such as `ceo@company.test`, would pass DMARC there. The first MTA has to refuse such messages, for example because the operator publishes the DMARC policy `p=reject` for the domain and sets the action to reject for its own domains ([ACT-013](../reference/requirements.md#acting-on-the-results)).

For a cloud mailbox, the signer milter rewrites MAIL FROM itself, because no system before it knows whether the filter will change the message. Postfix and Sendmail let a milter replace MAIL FROM at the end of the message. A message without a change keeps its MAIL FROM, and its hard bounce still goes to the outside sender. An alias from `sales@company.test` to `bob@company.test` counts as a change, because the signature of the sender doesn't name the new recipient. The side effect doesn't occur here: the signer milter rewrites MAIL FROM only after DKIM2 PASS, which a message with a forged From field doesn't get (§11).

The operator tells the signer milter for which recipient domains it rewrites MAIL FROM. For an ESP that supports it, [`nd=`](#agree-on-nd-with-the-esp) is another way, and MAIL FROM then stays. When the operator has set up neither, the signer milter can't sign a changed message, and an ESP that checks DKIM2 gets FAIL.

One message can go to recipients that need different MAIL FROM addresses, for example to a cloud mailbox and to another mail system. The MTA in front of the signer milter then sends each kind on a route of its own. When they still arrive in one transaction, the signer milter gives a 452 reply for each recipient that doesn't go with the first one, and the MTA sends the message to it later ([SIG-020](../reference/requirements.md#recipients)).

### Forwards during the migration

A next hop that doesn't check DKIM2 gains nothing from the new MAIL FROM, but the operator gets the bounces all the same. The operator can keep a list of domains that support DKIM2, and rewrite MAIL FROM only for them. After the alias, an MTA then splits the recipients of a forward by this list, because a transaction has only one MAIL FROM:

| Domain of the recipient | MAIL FROM | Signer milter | A bounce goes to |
|---|---|---|---|
| Supports DKIM2, according to the list | Rewritten | Signs a message with DKIM2 PASS (1.5) | The operator |
| Doesn't support it, according to the list | Stays | Adds nothing | The outside sender |

When MAIL FROM stays, the forward takes the same way as [without DKIM2](deployment-scenarios-without-dkim2.md#forward-to-another-mail-system). For a message with DKIM2, this doesn't follow the draft: §12.3 says that a forwarder MUST set MAIL FROM so that the chain of custody isn't broken.

Postfix and Sendmail can choose a route by the domain of the recipient. The route for the domains with DKIM2 leads through the system that rewrites MAIL FROM. The signer milter needs no list: after DKIM2 PASS, it signs a forward when MAIL FROM is in a domain of the operator or empty (1.11).

The drafts give an MTA no way to learn whether a domain supports DKIM2, so the operator keeps the list by hand and starts with a few domains:

| Phase | The list names | MAIL FROM for the other domains |
|---|---|---|
| Start | A few domains that passed a test | Stays |
| Growth | Each further domain that passed a test | Stays |
| Most domains support DKIM2 | The domains that don't support it | Rewritten |

For the test, the operator forwards a message with DKIM2 to a mailbox at the domain and looks there for the DKIM2 result. A second message, to an address that doesn't exist, shows whether the operator gets the bounce.

A domain can start to check DKIM2 before the operator adds it to the list. Forwards with DKIM2 then get FAIL there, because the new recipient doesn't match the signature of the sender (§14.4), and the domain may refuse them. The bounce goes to the outside sender, and the operator only sees the 5xx reply in the log of the last MTA. Such a reply is a reason to test the domain.

An operator that wants no list can rewrite MAIL FROM for every forward, for example with a program for the Sender Rewriting Scheme (SRS). The program writes the address of the outside sender into the new MAIL FROM, so that it can send a bounce back to that sender ([RFC 7208, Appendix D.2](https://www.rfc-editor.org/rfc/rfc7208#appendix-D.2)). For a message with DKIM2, this bounce fails the check at the outside sender: the highest signature in the returned message is the operator's, and the check asks for one of the sender's own (§16.4). The outside sender may refuse such a bounce. Sending it back unchanged doesn't follow the draft either: for a bounce with DKIM2, §16.3 says that the forwarder MUST remove its own signatures and undo its changes first.

### Prepare for the bounces

After a rewrite, the operator gets the bounces that would otherwise go to the outside sender. They come in two ways:

- The next hop refuses the message with a 5xx reply, and the operator's last MTA writes the bounce (1.14, 1.15).
- The next hop accepts the message and can't deliver it later. Its bounce then comes from the Internet to the first MTA (1.17).

The outside sender hears nothing of the failure. The draft allows the operator to pass a bounce on (§16.3). This is out of scope, because the operator would have to take its own signature and changes out of the message inside the bounce, and assaytrum reads no MIME structure.

With [SRS](#forwards-during-the-migration), the program sends the bounces of forwards back instead, and the operator needs no mailbox for them.

The operator prepares for these bounces before it turns on the rewriting:

| Preparation | Reason |
|---|---|
| Rewrite MAIL FROM only for cloud mailboxes whose ESP checks DKIM2 | An ESP that doesn't check DKIM2 gains nothing from the new signature, and the operator would get the bounces all the same |
| Check at the first MTA whether the recipient exists | The first MTA then refuses an unknown address itself, and the outside sender hears of it |
| Set up a mailbox for the new MAIL FROM on the operator's own systems, and have someone read it | A mailbox at the ESP can refuse the bounce too, and a bounce that can't be delivered is lost |
| Accept bounces without DKIM2 for this mailbox, and don't pass them on | Other systems start to use DKIM2 at different times, so a message with DKIM2 can come back in a bounce without it |

The number of these bounces grows during the migration to DKIM2. For cloud mailboxes, the signer milter rewrites MAIL FROM only when the message has DKIM2, so each sender that starts to use DKIM2 adds some. For forwards, each domain that the operator adds to its [list](#forwards-during-the-migration) brings more.

The software of a mailing list writes MAIL FROM and gets the bounces without DKIM2 too, so a mailing list needs no new mailbox. The last row also holds for mailing lists.

### Compare and sign

The verifier milter adds the results to the message in an Authentication-Results field, as without DKIM2. It also stores each message with DKIM2 PASS as it came in, whatever its destination, because it doesn't know where the message will go. An X-Assaytrum-ID field leads the signer milter to the original. The filter and the list software have to keep this field.

The signer milter compares the message with the original. The comparison finds any change between the two MTAs, whoever made it, so the operator doesn't have to tell the milter what the filter or the list does to a message.

A changed message gets a second Message-Instance field with a recipe for the change:

| Change | Recipe | From field |
|---|---|---|
| A header field | A header recipe, which restores the old field | Can stay |
| The body and the From field | A header and a body recipe, which restore both | An address of the operator (1.7) |
| Only the body | A null recipe, which says that the old body can't be restored. The signer milter uses it for relayed mail unless the operator turns it off ([SIG-009](../reference/requirements.md#signing)) | Can stay |

A changed body needs a new From field or a null recipe (§11.2). A filter that removes an attachment or rewrites links leaves the From field alone, so it needs the null recipe. A body recipe would put the removed attachment back into the message. The best result with a null recipe is LOCALPASS (§14.1).

The signer milter then adds the next DKIM2 signature and a DKIM signature. It adds nothing when the message and its envelope still match the highest signature, because that signature passes at the next hop too (§12.2). The DKIM signature is for next hops that don't check DKIM2. It counts for DMARC only when the From field names the operator's domain too. A message for a cloud mailbox gets none, because the operator knows that the ESP checks DKIM2.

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

The mailboxes are at a cloud ESP such as Gmail or Microsoft 365. An ESP that supports DKIM2 checks the message again when it takes it from the last MTA. This scenario and the next two differ in what the filter does.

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

The signature of the sender still matches the message, MAIL FROM and RCPT TO, so it passes at the ESP by itself. Fields that the filter adds with a name such as `X-Spam-Score` don't count as a change, because DKIM2 ignores all `X-` fields (§4).

### 1.3 Deliver to a cloud mailbox with a changed header

The filter writes `[external]` in front of the Subject field.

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
    Note over C: Changes the<br/>Subject field
    C->>L: same envelope
    D->>L: original
    Note over L: Finds the old Subject field,<br/>rewrites MAIL FROM, adds a<br/>header recipe and the next<br/>DKIM2 signature
    L->>Q: MAIL FROM bounces@company.test<br/>RCPT TO bob@company.test<br/>DKIM2 i=1 m=1 d=sender.test<br/>DKIM2 i=2 m=2 d=company.test
    Note over Q: DKIM2 PASS
```

With the header recipe, the ESP can restore the old Subject field and check the signature of the sender.

DMARC can fail at the ESP, as in 1.6: the From field names `sender.test`, and the DKIM signature of the sender normally covers the Subject field.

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
    Note over C: Changes the body
    C->>L: same envelope
    D->>L: original
    Note over L: Finds the changed body,<br/>rewrites MAIL FROM, adds a<br/>null recipe and the next<br/>DKIM2 signature
    L->>Q: MAIL FROM bounces@company.test<br/>RCPT TO bob@company.test<br/>DKIM2 i=1 m=1 d=sender.test<br/>DKIM2 i=2 m=2 d=company.test
    Note over Q: DKIM2 LOCALPASS
```

The ESP decides by its local policy whether it accepts a message with a null recipe. The draft gives a receiver that sends its mail through such a filter as an example (§13.1).

Without the null recipe, the signer milter adds no DKIM2 signature, and the ESP gets FAIL.

### 1.5 Forward with an alias

The alias `bob@company.test` leads to `carol@other.test`, and `other.test` supports DKIM2.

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

An alias can also lead to several recipients, such as `carol@other.test` and `dan@other.test`. They stay in one transaction. The new signature names both of them, so each can read the address of the other. It also gets the flag `exploded`, which says that copies of the message go to more than one address (§12.5). When the copies leave in separate transactions, the signer milter can't count the recipients, and the operator lists the alias instead ([SIG-006](../reference/requirements.md#recipients)).

When the filter changes the message too, the signer milter adds a recipe for the change. Another mail system may refuse a message with a null recipe, because it has no arrangement with the operator (§13.1).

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

The software, or an MTA behind it, uses one transaction for each subscriber ([SIG-013](../reference/requirements.md#recipients)). A DKIM2 signature names every recipient of the transaction, so subscribers could otherwise read each other's addresses.

The new signature gets the flag `exploded`, as for an alias with several recipients (1.5). The signer milter sees one copy at a time, so it sets the flag for all mail from its listener for mailing list mail ([SIG-006](../reference/requirements.md#recipients)).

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

When the software adds a footer and keeps the From field of the sender, §11.2 allows only a null recipe. Subscribers couldn't check the original message then, so the signer milter uses no null recipe for mailing list mail unless the operator turns it on ([SIG-009](../reference/requirements.md#signing)). Without one, it adds no DKIM2 signature, and the next hop gets FAIL.

### 1.8 Deliver or forward mail without DKIM2

The sender doesn't use DKIM2. The next hop is a cloud mailbox or another mail system.

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant F as First MTA,<br/>verifier milter
    participant A as Filter and alias
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    S->>F: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test<br/>DKIM d=sender.test
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC. DKIM2 NONE
    F->>A: message
    Note over A: Can change<br/>the message
    alt Cloud mailbox
        A->>L: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test
    else Alias
        A->>L: MAIL FROM bounces@company.test<br/>RCPT TO carol@other.test
    end
    Note over L: Adds nothing
    L->>N: same envelope<br/>DKIM d=sender.test
    Note over N: DKIM2 NONE
```

The operator adds a first DKIM2 signature only to its own mail. A first signature for `company.test` would also not match the From field of the sender (§12.4). The next hop checks the message as without DKIM2.

For the alias, the diagram shows the new MAIL FROM. It stays `alice@sender.test` when `other.test` doesn't support DKIM2, according to the [operator's list](#forwards-during-the-migration).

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
        C->>L: message
        Note over L: Adds no DKIM2 signature
        L->>N: DKIM2 i=1 m=1 d=sender.test
        Note over N: DKIM2 FAIL
    end
```

§12 forbids a DKIM2 signature on such a message, so the verifier milter doesn't store it. The operator sets the action for FAIL and PERMERROR ([ACT-001](../reference/requirements.md#acting-on-the-results)). After TEMPERROR, the sending server tries again ([ACT-004](../reference/requirements.md#acting-on-the-results)).

§12 also forbids a signature after LOCALPASS, unless an arrangement covers it. The verifier milter accepts such a message when the operator trusts the domain that added the null recipe. For other domains, the operator sets the action ([ACT-005](../reference/requirements.md#acting-on-the-results)).

### 1.11 Deliver or forward mail with an empty MAIL FROM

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

After a change by the filter, the message for the cloud mailbox gets the next DKIM2 signature too, with a recipe for the change. It needs neither a new MAIL FROM nor `nd=`, because the signing domain doesn't have to match an empty one (§10.8).

When the next hop refuses the message, the last MTA sends no bounce, because MAIL FROM has no address (§16).

### 1.12 Hard bounce from an on-premises mailbox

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

The refused message was sent to `company.test`, and the signature of the bounce is for the same domain. A sender that uses DKIM2 can therefore check that the bounce comes from the right system (§16.4). This works only when no filter changed the message ([Hard bounces and their signing domain](#hard-bounces-and-their-signing-domain)).

### 1.13 Hard bounce from a cloud mailbox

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

The bounce goes to the outside sender, because MAIL FROM is still the sender's address. Its signing domain matches the recipient `bob@company.test`. After 1.18 and 1.19, however, the highest signature of the refused message has `nd=` and names no recipient, and the draft has no rule for this bounce ([What the draft leaves open](#what-the-draft-leaves-open)).

### 1.14 Hard bounce from a cloud mailbox after a rewrite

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

The bounce stays inside the operator's systems. [Prepare for the bounces](#prepare-for-the-bounces) lists what the operator needs for it.

### 1.15 Hard bounce of a forward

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

The bounce takes the same way as in 1.14. Its signing domain doesn't match the recipient `carol@other.test`, but only the operator receives it.

When MAIL FROM stayed the address of the outside sender ([Forwards during the migration](#forwards-during-the-migration)), the bounce goes to that sender, [as without DKIM2](deployment-scenarios-without-dkim2.md#hard-bounce-of-forwarding).

### 1.16 Hard bounce of a mailing list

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

### 1.17 Receive a bounce from another mail system

The next hop accepted a message with the new MAIL FROM and can't deliver it. It sends a bounce to this address.

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant N as Next hop
    participant F as First MTA,<br/>verifier milter
    participant O as Operator's mailbox
    alt Bounce with DKIM2
        N->>F: MAIL FROM empty<br/>RCPT TO bounces@company.test<br/>DKIM2 i=1 m=1 d=other.test
        Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC. DKIM2 PASS
    else Bounce without DKIM2
        N->>F: MAIL FROM empty<br/>RCPT TO bounces@company.test
        Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC. DKIM2 NONE
    end
    F->>O: bounce with<br/>Authentication-Results
```

DKIM2 PASS says that the bounce itself has a valid signature. It doesn't say that the bounce reports a message of the operator. For this, §16.4 compares the signing domain of the bounce with the recipient in the returned message, and looks there for the operator's own signature. assaytrum reads no MIME structure, so assaytrum-milter leaves this check to the software that handles the bounces.

For a message to `bob@company.test`, the ESP has to sign the bounce in the name of `company.test` (§16.2), so it needs a key for this domain. A bounce signed for `mailbox.test` doesn't pass the check of §16.4.

A bounce without DKIM2 can't pass this check either, because the check needs a signature of the bounce. The verifier milter lets it through, because the operator can't set an action for NONE ([ACT-001](../reference/requirements.md#acting-on-the-results)). The draft doesn't describe such a bounce for a message with DKIM2 ([What the draft leaves open](#what-the-draft-leaves-open)).

The later bounces of mail that the operator's users sent (cases 2 and 3) also arrive at the first MTA. They go to the mailbox of the user, as in 1.1 or 1.11.

### Agree on nd= with the ESP

The tag `nd=` in a DKIM2 signature names the domain that has to add the next signature. It takes the place of MAIL FROM and RCPT TO (§10.7). A message with this tag in its highest signature may go to another system only when the two have an arrangement (§12.3), and the operator should document it ([practices draft §5.6](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-bcp-01#section-5.6)).

When the filter changes a message for a cloud mailbox, the signer milter signs it with `nd=`. MAIL FROM can then stay, because the signing domain `company.test` only has to match the recipient `bob@company.test` in the signature of the sender (§7.1). The two ways differ as follows:

| | Rewrite MAIL FROM (1.3, 1.4) | `nd=` (1.18, 1.19) |
|---|---|---|
| The ESP has to | Check DKIM2, and accept null recipes when the filter changes bodies | Agree to each point below |
| DKIM2 at the ESP | PASS, or LOCALPASS with a null recipe | FAIL, accepted by arrangement |
| SPF at the ESP | Passes | Fails |
| Hard bounce | Goes to the operator | Goes to the outside sender |

The operator and the ESP agree on these points:

- The ESP has one signing domain, `mailbox.test` in the examples, and the signer milter writes it into `nd=`. The ESP signs in this name only when it sends a message on (2.9).
- The ESP takes messages with a missing signature from the operator's last MTA. If the filter changes bodies, the ESP also accepts null recipes for `company.test`, because `nd=` repairs only the chain of custody and a changed body still falls under §11.2.
- SPF fails at the ESP, and DMARC depends on the DKIM signature of the sender, as [without DKIM2](deployment-scenarios-without-dkim2.md#normal-path-of-delivery). The ESP accepts the messages anyway.
- When the ESP accepts a message and refuses it later, the two need their own way to report this (§13.2).

The operator tells the signer milter for which recipient domains the arrangement holds.

The draft doesn't settle every point of this ([What the draft leaves open](#what-the-draft-leaves-open)).

### Proposal: check the envelope at the ESP

The draft says that the receiver can't validate MAIL FROM and RCPT TO when the highest signature has `nd=` (§12.3). When the operator's systems change neither address, as in 1.18 and 1.19, the arrangement can include a check that the draft doesn't describe.

The ESP takes the highest signature that has `mf=` and `rt=`, and compares MAIL FROM and RCPT TO with it by the rules of §12.2. It accepts the message only when both match. In the examples, that signature is the sender's, and it names `alice@sender.test` and `bob@company.test` like the envelope.

A copy that someone sends to another mailbox fails this check, although its signatures are still valid. The message also fails when the operator's systems replace `bob@company.test` with another address at the ESP.

The check only helps the ESP to decide whether it accepts the message. The DKIM2 result stays FAIL (§14.4).

### 1.18 Deliver to a cloud mailbox with nd= and a changed header

The system is that of 1.2, and the ESP has an [arrangement](#agree-on-nd-with-the-esp) with the operator. The filter changes the Subject field, as in 1.3.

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
    Note over Q: Accepts the message<br/>by arrangement
```

The ESP puts the message into a mailbox and doesn't send it on. It can't add the signature that `nd=` asks for, because `rt=` holds the recipients of the next transmission (§12.2) and there is none. The DKIM2 result is therefore FAIL (§14.4), even when nothing else is wrong, and the ESP accepts the message because of the arrangement (§12.3). With the [proposed check](#proposal-check-the-envelope-at-the-esp), it first compares the envelope with `i=1`.

### 1.19 Deliver to a cloud mailbox with nd= and a changed body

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
    Note over C: Changes the body
    C->>L: same envelope
    D->>L: original
    Note over L: Finds the changed body,<br/>adds a null recipe and<br/>the next DKIM2 signature<br/>with nd=
    L->>Q: same envelope<br/>DKIM2 i=1 m=1 d=sender.test<br/>DKIM2 i=2 m=2 d=company.test<br/>nd=mailbox.test
    Note over Q: Accepts the message<br/>by arrangement
```

As in 1.18, the ESP adds no signature and accepts the message because of the arrangement, which here covers the null recipe too.

## Case 2: send through a cloud ESP

The ESP hands two kinds of mail to the operator's MTA. The operator's users write one kind, and the ESP forwards the other from their mailboxes. DKIM2 needs a different setting at the ESP for each:

| Mail | DKIM2 at the ESP | Signer milter adds | Original in the store |
|---|---|---|---|
| Written by the operator's users | No signature | A DKIM signature and the first DKIM2 signature | Not needed |
| Forwarded by the ESP | A signature with MAIL FROM and RCPT TO (2.4, 2.5) | Nothing | Not needed |
| Forwarded by the ESP, by arrangement | A signature with `nd=company.test` (2.8) | A DKIM signature and the next DKIM2 signature | Needed |

A DKIM2 signature with MAIL FROM and RCPT TO passes at the next hop only while the filter changes nothing. The signer milter can't add another one after it, because the MAIL FROM domain `company.test` doesn't match the recipient `carol@other.test` in the signature of the ESP (§7.1). The ESP therefore leaves the users' mail unsigned. Forwarded mail has to pass the filter without a change, or it needs the arrangement. Scenario 2.3 shows forwarded mail that the ESP doesn't sign at all.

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

### 2.2 Send mail that the ESP forwards without DKIM2

The outside sender `alice@sender.test` writes to `bob@company.test`. This mailbox is at the ESP and forwards its mail to `carol@other.test`, through the operator's MTA. The sender doesn't use DKIM2.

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

### 2.3 Send mail that the ESP forwards without signing

The message takes the same way as in 2.2, but its sender uses DKIM2. The ESP forwards it without a DKIM2 signature of its own, because it doesn't support DKIM2.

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

### 2.4 Send mail that the ESP forwards and signs

The message takes the same way as in 2.2, but its sender uses DKIM2. The ESP adds the next DKIM2 signature, for the new envelope.

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant E as Cloud ESP
    participant F as First MTA,<br/>verifier milter
    participant C as Filter
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    Note over E: Rewrites MAIL FROM,<br/>adds the next DKIM2<br/>signature
    E->>F: MAIL FROM bounces@company.test<br/>RCPT TO carol@other.test<br/>DKIM2 i=1 m=1 d=sender.test<br/>DKIM2 i=2 m=1 d=company.test
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC. DKIM2 PASS
    F->>C: message
    C->>L: message without a change
    Note over L: Adds nothing
    L->>N: same envelope<br/>DKIM2 i=1 m=1 d=sender.test<br/>DKIM2 i=2 m=1 d=company.test
    Note over N: DKIM2 PASS
```

The new MAIL FROM has to match the recipient `bob@company.test` in the signature of the sender (§7.1), and the signing domain has to match MAIL FROM (§10.8). The ESP therefore needs a key for `company.test`.

When the filter changes the message, the signature of the ESP no longer fits, the signer milter can't add another one, and the next hop gets FAIL. The operator then has to keep the filter away from forwarded mail, or agree on `nd=` with the ESP (2.8).

After 1.4, the message has the operator's null recipe. The ESP may sign it only by arrangement (§12), and the best result at the next hop is LOCALPASS.

DMARC can fail at the first MTA when the operator's filter changed the message on its way in (1.3, 1.4). The verifier milter accepts it anyway, because DKIM2 passes and the highest signature is from the operator's own domain ([ACT-012](../reference/requirements.md#acting-on-the-results)).

### 2.5 Send a bounce that the ESP forwards

A bounce or another automatic message arrives from outside for `bob@company.test`. The ESP forwards and signs it as in 2.4, but MAIL FROM stays empty (1.11).

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant E as Cloud ESP
    participant F as First MTA,<br/>verifier milter
    participant C as Filter
    participant L as Last MTA,<br/>signer milter
    participant N as Next hop
    Note over E: Keeps MAIL FROM<br/>empty, adds the next<br/>DKIM2 signature
    E->>F: MAIL FROM empty<br/>RCPT TO carol@other.test<br/>DKIM2 i=1 m=1 d=sender.test<br/>DKIM2 i=2 m=1 d=company.test
    Note over F: Checks SPF, DKIM, DKIM2<br/>and DMARC. DKIM2 PASS
    F->>C: message
    C->>L: message without a change
    Note over L: Adds nothing
    L->>N: same envelope<br/>DKIM2 i=1 m=1 d=sender.test<br/>DKIM2 i=2 m=1 d=company.test
    Note over N: DKIM2 PASS
```

The signing domain of the ESP has to match the recipient `bob@company.test` in the signature of the sender, because MAIL FROM is empty (§7.1). The ESP needs a key for `company.test` here too.

The other results are those of a usual forward:

| Difference | DKIM2 at the next hop | As in |
|---|---|---|
| The bounce arrives without DKIM2 | NONE | 2.2 |
| The ESP doesn't sign | FAIL | 2.3 |
| The filter changes the message | FAIL | 2.4 |
| The ESP signs with `nd=` | PASS, or LOCALPASS with a null recipe | 2.8 |

When the next hop refuses the message, the last MTA sends no bounce, as in 1.11.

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

### 2.8 Send mail that the ESP forwards with nd=

The message takes the same way as in 2.2. Its sender uses DKIM2, and the ESP has an [arrangement](#agree-on-nd-with-the-esp) with the operator.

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

DKIM2 doesn't give PASS at the first MTA yet, because the next signature is missing. The operator tells the verifier milter for which domains it accepts this (§12.3, [ACT-011](../reference/requirements.md#acting-on-the-results)). When nothing else is wrong with DKIM2, the verifier milter accepts the message, also when SPF or DMARC fails, and stores the original as for a message with PASS.

The signer milter always adds the next signature, also to a message that nobody changed. Its signing domain has to be the one in `nd=` and has to match the MAIL FROM domain (§10.8), so the ESP rewrites MAIL FROM to an address in `company.test`.

### 2.9 Forward a message that the gateway changed before

The operator's gateway handles mail in both directions. It changes the body of a message for `bob@company.test`, as in 1.19, and the ESP then forwards the message through the same gateway, as in 2.8.

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant G as Operator's gateway,<br/>both milters
    participant E as Cloud ESP
    participant N as Next hop
    S->>G: MAIL FROM alice@sender.test<br/>RCPT TO bob@company.test<br/>DKIM2 i=1 m=1 d=sender.test
    Note over G: The filter changes the body,<br/>the signer milter adds<br/>a null recipe
    G->>E: same envelope<br/>DKIM2 i=2 m=2 d=company.test<br/>nd=mailbox.test
    Note over E: Forwards for bob,<br/>rewrites MAIL FROM,<br/>signs with nd=
    E->>G: MAIL FROM bounces@company.test<br/>RCPT TO carol@other.test<br/>DKIM2 i=3 m=2 d=mailbox.test<br/>nd=company.test
    Note over G: The verifier milter finds the<br/>operator's own null recipe<br/>and the missing signature,<br/>stores the original
    Note over G: The signer milter adds a<br/>DKIM signature and the<br/>next DKIM2 signature
    G->>N: same envelope<br/>DKIM2 i=4 m=2 d=company.test
    Note over N: DKIM2 LOCALPASS
```

The null recipe rules out PASS (§14.1), and §12 then allows the next signature only when an arrangement covers the message. This document counts the operator's own null recipe as one, because it describes a change of the operator's own filter ([What the draft leaves open](#what-the-draft-leaves-open)). The verifier milter therefore stores the message when every null recipe comes from the operator's own domains and nothing else is wrong.

The best result at the next hop is LOCALPASS. Another mail system may refuse the message, as in 1.5.

The first signature of the gateway has `nd=mailbox.test`, so the ESP signs with `d=mailbox.test`. Unlike in 2.8, it needs no key for `company.test`.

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

The signer milter sees that a recipient is neither in the To nor in the Cc field ([SIG-007](../reference/requirements.md#recipients)). A mail program normally uses one transaction. An MTA in front of the last one can split it, and both copies then get a DKIM2 signature.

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

### 3.5 Send a bounce from a mail server

The operator's on-premises mail server accepted a message for `bob@company.test` (1.1) and can't deliver it later, for example because the mailbox is full. It writes a bounce and sends it through the last MTA.

```mermaid
%%{init: {"sequence": {"actorMargin": 15, "width": 130, "mirrorActors": false}}}%%
sequenceDiagram
    participant S as Outside sender
    participant L as Last MTA,<br/>signer milter
    participant Y as On-premises<br/>mail server
    Note over Y: Writes the bounce
    Y->>L: MAIL FROM empty<br/>RCPT TO alice@sender.test
    Note over L: Adds a DKIM signature and<br/>the first DKIM2 signature
    L->>S: same envelope<br/>DKIM2 i=1 m=1 d=company.test
    Note over S: DKIM2 PASS
```

The mail server has to write an address of `company.test` into the From field of its bounces, because the signing domain follows from this field. The signature then matches the recipient `bob@company.test` of the returned message, as §16.2 asks.

## Hard bounces and their signing domain

A bounce gets its first DKIM2 signature in the name of the domain in its From field. It reaches the signer milter [as without DKIM2](deployment-scenarios-without-dkim2.md#hard-bounces-and-the-signer-milter). The bounces of Sendmail don't reach it and leave without a signature, although §16.2 says that a bounce MUST have a DKIM2 signature.

§16.2 says that the signing domain MUST match the domain that the refused message was sent to. The receiver of the bounce can then check that the right system wrote it (§16.4). The bounces with "No" in the [table of bounces](#all-scenarios) don't follow this, because the last MTA has no key for the domain of the next hop. An MTA uses one From domain for all its bounces, so an operator with several unrelated domains can fulfil this for one of them per MTA. Bounces for the other domains still have a valid signature, but the receiver can't authenticate them as bounces.

§16.4 also compares the returned message with the hashes in its highest Message-Instance field. When a filter changed the message and no signature describes the change, the bounce fails this check, and the outside sender may refuse it. This happens to a changed message in three situations:

- It goes to an on-premises mailbox (1.12, 3.5).
- It goes to a cloud mailbox, and the operator has set up neither the rewriting of MAIL FROM nor `nd=`.
- It is a forward that keeps its MAIL FROM (1.15).

## What the draft leaves open

Draft-12 doesn't settle these questions, so a later version of the draft can change the scenarios:

| Question | Scenarios | Assumption in this document |
|---|---|---|
| May MAIL FROM stay the address of the outside sender when the highest signature has `nd=`? | 1.18, 1.19 | Yes |
| Does an ESP that only delivers to a mailbox have to add the signature that `nd=` asks for? | 1.18, 1.19 | No, it accepts the message without one because of the arrangement. §12.3 says that the system MUST add it, but not when. This document reads it as "when the system sends the message on", because `mf=` and `rt=` hold the values of the next transmission (§12.2) |
| May `nd=` name the domain that is in `d=` of the same signature? | 2.8 | Yes |
| How does a bounce report a message whose highest signature has `nd=`? | 1.13, 2.7 | The MTA writes the bounce like any other |
| Does the operator's own null recipe count as an arrangement that allows the next signature? | 2.9 | Yes. §12 asks for an arrangement, but doesn't say whether the operator needs one for a change of its own systems. §20 expects a contract between the system that made the change and the next recipient, and doesn't cover a message that comes back to that system |
| May a receiver accept a bounce without DKIM2 that reports a message with DKIM2? | 1.17 | Yes. §16.4 describes a bounce with DKIM2, and says that the specification doesn't apply when the returned message has no DKIM2. This bounce fits neither. The practices draft says that a receiver should refuse a bounce that fails the checks of §16.4 (§6.3 there), but also that a missing DKIM2 signature alone shouldn't be a reason to refuse mail during the transition (§6.1 there) |

On the second question, §12.3 ("The system MUST then provide") and §14.4 ("it is about to be added") can also be read as "add it on receipt". MAIL FROM is still `alice@sender.test`, so an ESP that only delivers can't write an `mf=` that matches `d=mailbox.test` (§10.8), and the assumption stands.

These issues quote the draft and give an example for each question:

- [assaytrum#571](https://github.com/photom/assaytrum/issues/571) for the first three
- [assaytrum#570](https://github.com/photom/assaytrum/issues/570) for the fourth
- [assaytrum#572](https://github.com/photom/assaytrum/issues/572) for the fifth
- [assaytrum#573](https://github.com/photom/assaytrum/issues/573) for the sixth
