# ADR 0015: The operator turns null body recipes on or off for each mail type

- Status: Accepted
- Date: 2026-12-28
- Affects: SIG-009

## Context

A body recipe puts the old lines back into a message. A receiver can then check the original, and each recipient can read what was removed. When a filter removes a virus or private text, the recipe would send it on (practices draft §7.6). A null body recipe only says that the body changed.

The draft also limits the choice. When a system changes the body of an outside sender's message, it has to write a new From field too, unless the recipe is null (draft-12 §11.2). A filter normally leaves the From field alone.

## Options considered

- (a) A setting for each signing domain.
- (b) A setting for each mail type.

## Decision

Option (b). Null body recipes are on by default for relayed mail, and off for mailing list mail.

The mail type says who changed the message, and the signing domain doesn't. An operator can use one signing domain both for mail that a filter changed and for its mailing lists. With option (a), both would get the same kind of recipe.

A subscriber should be able to get the original of a list message back. List software that writes its own address into the From field can have full recipes under §11.2. For relayed mail, §11.2 normally leaves only the null recipe.

## Consequences

Positive:

- The systems of the subscribers can check the original message.
- With the default for relayed mail, the signer milter needs no copy of the message ([ADR 0005](0005-the-signer-milter-prepares-the-signatures-that-a-message-may-need-and-picks-one-at-the-end.md)).

Negative:

- Relayed mail with a changed body gets LOCALPASS at best (§14.1).
- When a filter in front of a list removes viruses or private text, the operator has to turn null body recipes on for mailing list mail. Otherwise each subscriber can read them in the recipe.

## References

- [Requirements: Signing](../reference/requirements.md#signing)
- [Practices draft §7.6](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-bcp-01#section-7.6)
