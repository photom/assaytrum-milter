# ADR 0013: The signer milter rewrites MAIL FROM for changed mail to cloud mailboxes, and uses `nd=` only by arrangement

- Status: Accepted
- Date: 2026-12-28
- Affects: SIG-018, SIG-019, ACT-011 and ENV-003

## Context

A cloud ESP can check DKIM2 again when it takes a message for one of the operator's mailboxes. When a filter of the operator changed the message, or an alias its recipient, the signature of the outside sender no longer fits. The message then needs another one. The signing domain has to match the MAIL FROM domain (draft-12 §10.8). The operator has no key for the domain of the outside sender.

## Options considered

- (a) A system in front of the last MTA rewrites MAIL FROM for all mail to cloud mailboxes.
- (b) The signer milter rewrites MAIL FROM, only for messages that need another signature.
- (c) MAIL FROM stays, and the signer milter signs with `nd=`, which names the signing domain of the ESP (§12.3).

Options (b) and (c) have different effects:

| | (b) New MAIL FROM | (c) `nd=` |
|---|---|---|
| DKIM2 at the ESP | PASS, or LOCALPASS after a changed body | FAIL, which the ESP accepts by arrangement |
| SPF at the ESP | Passes for the operator's domain | Fails |
| Hard bounce | Goes to the operator | Goes to the outside sender |

## Decision

Option (b) is the normal way. Option (c) is for an ESP that has an arrangement with the operator.

Option (b) needs only the ordinary rules of the draft. For option (c), the ESP has to agree to accept a message with a FAIL. When we decided this, we knew of no ESP that offers it.

With option (a), nobody knows yet whether the filter will change the message. The system would rewrite MAIL FROM for unchanged mail too, and the operator would get all of its bounces.

The operator sets the recipient domains for both ways. For an ESP that doesn't check DKIM2, neither has a use.

## Consequences

Positive:

- Unchanged mail keeps its MAIL FROM and needs no new signature. Its bounces still go to the outside sender.
- The ESP needs no special setting for option (b).

Negative:

- The bounces of changed mail go to the operator, and the outside sender doesn't hear of the failure. The operator needs a mailbox for these bounces.
- After a changed body, the best result is LOCALPASS. The ESP decides whether it accepts that (§13.1).
- The MTA has to let the milter change MAIL FROM (`SMFIF_CHGFROM`).

## References

- [Requirements: The next DKIM2 signature](../reference/requirements.md#the-next-dkim2-signature)
- [Deployment scenarios with DKIM2: Rewrite MAIL FROM](../explanation/deployment-scenarios-with-dkim2.md#rewrite-mail-from) and [Agree on nd= with the ESP](../explanation/deployment-scenarios-with-dkim2.md#agree-on-nd-with-the-esp)
