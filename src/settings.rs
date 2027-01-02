//! The checked settings (CFG-001).

/// What the operator wants to happen to a message after an outcome (ACT-002).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Action {
    /// Let the message go on, with the results in its header. This is the
    /// default (ACT-003).
    #[default]
    Accept,
    /// Put the message into the quarantine of the MTA.
    Quarantine,
    /// Refuse the message with a 550 reply.
    Reject,
}

/// What the operator wants to happen to a message with DKIM2 TEMPERROR
/// (ACT-004).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TemperrorAction {
    /// Ask the sending server to try again. This is the default, because the
    /// message can still pass (ACT-004).
    #[default]
    Defer,
    /// Let the message go on.
    Accept,
}

/// The table `[verifier.actions]` of the configuration file, with a field for
/// each key.
#[derive(Debug, Clone, Default)]
pub struct Actions {
    /// The action for SPF `fail` (ACT-001).
    pub spf_fail: Action,
    /// The action for DKIM2 FAIL (ACT-001).
    pub dkim2_fail: Action,
    /// The action for DKIM2 PERMERROR (ACT-001).
    pub dkim2_permerror: Action,
    /// What happens on DKIM2 TEMPERROR (ACT-004).
    pub dkim2_temperror: TemperrorAction,
    /// The action for DMARC `fail` under the effective policy `quarantine`
    /// (ACT-001, ACT-008).
    pub dmarc_quarantine: Action,
    /// The action for DMARC `fail` under the effective policy `reject`
    /// (ACT-001, ACT-008).
    pub dmarc_reject: Action,
    /// The action for DMARC `threat` and `permerror`, or `None` when the
    /// operator hasn't set it (ACT-010).
    pub dmarc_threat: Option<Action>,
}
