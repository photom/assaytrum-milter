# ADR 0026: The check of the configuration file is strict

- Status: Accepted
- Date: 2026-12-30
- Affects: CFG-001, CFG-002, CFG-006 and the configuration file

## Context

The operator writes all settings into one file (CFG-001). A file can hold only valid values and still not work:

- With `dkim = false`, the verifier milter can't recognize the mail of users at a cloud ESP. With `refuse_other_mail`, it then refuses all of it.
- With the store type `"none"`, changed mail to a cloud mailbox never gets the next signature. The signer milter still delays some of its recipients (SIG-020).
- When only `dkim2_sig_set_count` of assaytrum is raised, a sender can use up the DNS questions of a message. SPF and DMARC then give `permerror`.

## Options considered

- (a) Only a value that the milter can't use is an error. The milter starts with every other file.
- (b) As (a), with a warning in the log for settings that don't work together.
- (c) Each value has one documented form, and every other form is an error. So are settings that contradict each other and settings that can't have an effect.

## Decision

Option (c).

With option (a), the operator learns of a mistake only from the mail, for example when users' mail is refused. The warning of option (b) is easy to miss, above all after a reload. With option (c), the milter doesn't start, or it keeps the old settings after a reload (CFG-003).

A later release can accept a file that is an error today. The other way round, an update would stop the milter of an operator whose file worked before. The check is therefore strict from the first release on.

No list of rules covers every mistake with keys and limits. The signer milter therefore also signs a test message for each signing domain. This finds, for example, a limit that is too low for the signatures of all keys.

A warning remains for the cases in which the milter can't know whether a setting is wrong. One of them is a recipient domain without a bounce address that fits. Changed mail that arrived for this domain gets no next signature, but an alias can lead to a domain in which no mail arrives.

## Consequences

Positive:

- The operator sees a mistake before it affects mail, and sees all mistakes at once.

Negative:

- An operator that turns off a check also has to remove the settings that need it. The errors name each of them.
- A new rule in a later release can refuse a file that worked before. The release notes have to name such a rule.
- With many signing domains, the test messages make the start and a reload slower.

## References

- [Configuration file: Values](../reference/configuration.md#values) and [Rules between settings](../reference/configuration.md#rules-between-settings)
- [Requirements: Configuration](../reference/requirements.md#configuration)
