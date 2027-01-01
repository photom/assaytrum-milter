# ADR 0033: The operator can have the signer milter sign only marked messages

- Status: Accepted
- Date: 2026-12-31
- Affects: SIG-028 to SIG-030

## Context

The mail type of a listener decides which signatures a message gets ([ADR 0010](0010-the-listener-gives-the-mail-type.md)). An operator can also have mail that shouldn't be signed. When such mail goes to the same listener as other mail, the mail type can't keep the two apart.

An outside sender can write any header field into a message. A field that asks for a signature must not give a stranger the signature of the operator.

## Options considered

How the signer milter learns which messages to sign:

- (a) The MTA sends mail that shouldn't be signed past the signer milter. The milter needs no setting for this.
- (b) A header field marks each message to sign.
- (c) A header field marks each message not to sign.

What marks a message:

- (d) The field alone, with any value.
- (e) The field with the value `yes`.

Where the setting applies:

- (f) To the whole signer milter.
- (g) To each mail type.

## Decision

Options (b), (e) and (g). The setting is off by default, and the field is X-Assaytrum-Sign.

Option (a) stays possible. It needs a separate route in the MTA for each kind of mail, while a field only has to be added to the message. With option (c), a system that doesn't know the field would get signatures that the operator doesn't want.

With option (d), a message with `X-Assaytrum-Sign: no` would be signed. The value has only one spelling, because loosening this rule later is easy, and tightening it could stop signatures that worked before.

One process can sign own mail and mailing list mail, and perhaps only one of them comes from systems that write the field. Option (g) covers this.

The mark only limits which messages get a signature. It never gives one to a message that wouldn't get it without the setting. An outside sender then gains nothing by writing the field, even in mail that no verifier milter has seen.

Two kinds of signature need no mark:

- The next DKIM2 signature. A changed message without it gets FAIL at the next hop, and the system that forwards a message normally doesn't write the field.
- The signatures of a message with an empty MAIL FROM. An MTA normally writes its bounces without the field.

## Consequences

Positive:

- A system decides for each message whether it gets signed, without a route of its own in the MTA.

Negative:

- When the setting is on and a message loses the field, it goes on unsigned and can fail DMARC. Only the log shows this.
- The verifier milter can't delete the field from users' mail and from internal mail, because it may be there for a good reason. Whoever sends such mail can mark it.

## References

- [Requirements: Signing](../reference/requirements.md#signing)
- [Configuration file: Signer milter](../reference/configuration.md#signer-milter)
