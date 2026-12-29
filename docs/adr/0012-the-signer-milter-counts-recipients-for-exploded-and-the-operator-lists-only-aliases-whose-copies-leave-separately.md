# ADR 0012: The signer milter counts recipients for `exploded`, and the operator lists only aliases whose copies leave separately

- Status: Accepted
- Date: 2026-12-28
- Affects: SIG-006 and SIG-007

## Context

A signature has to have the flag `exploded` when copies of a received message go to more than one address (draft-12 §12.5). An alias such as `team@company.test` can lead to several recipients. The MTA replaces the alias before the message reaches the signer milter, so the signer milter sees only the new recipients. It also sees only one transaction at a time.

## Options considered

- (a) The operator lists every address that leads to several recipients. The signer milter finds the address in `rt=` of the highest signature.
- (b) The MTA gives such mail a MAIL FROM domain of its own, and the signer milter knows this domain.
- (c) The signer milter sets the flag on every forward.
- (d) The signer milter counts the recipients of the transaction. The operator lists an alias as in option (a) only when its copies leave in separate transactions.

## Decision

Option (d).

Relayed mail is split only by recipient domain ([ADR 0011](0011-the-mta-splits-relayed-mail-by-recipient-domain-and-the-signer-milter-refuses-mixed-recipients-with-452.md)), so the copies of an alias usually stay in one transaction. Option (a) would need a list of all aliases for this, and option (b) an extra rule in the MTA. With option (c), the flag would tell a receiver nothing.

The next signature of mailing list mail always gets the flag, because a list sends each copy in a transaction of its own (SIG-013). A first signature never gets it, as §12.5 says.

The signer milter also checks whether each recipient of a transaction is in To or Cc, so that no blind copy appears in `rt=` (SIG-007). It leaves this check out for the next signature of relayed mail. The recipients behind an alias are normally in neither field, and the sender already had to keep blind copies apart (§10.6).

## Consequences

Positive:

- Most operators need no setting for aliases.

Negative:

- The recipients behind an alias can read each other's addresses in `rt=`.
- When the operator forgets to list an alias whose copies leave separately, its copies lack the flag that §12.5 requires. The signer milter can't notice this.

## References

- [Requirements: Recipients](../reference/requirements.md#recipients)
- [Deployment scenarios with DKIM2, scenario 1.5](../explanation/deployment-scenarios-with-dkim2.md#15-forward-with-an-alias)
