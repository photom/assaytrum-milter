//! The checked settings (CFG-001).

mod checks;
mod domain;
mod field;
mod network;

pub use checks::{Checks, InvalidChecks};
pub use domain::{Domain, Domains, lowercase};
pub use field::{FieldName, FieldNames, InvalidFieldName};
pub use network::{InvalidNetwork, Network, Networks};

use assaytrum::{AuthservId, Limits};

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

/// The settings that the verifier milter applies to a message.
#[derive(Debug, Clone)]
pub struct Verifier {
    /// The checks that are on.
    pub checks: Checks,
    /// The limits of assaytrum for the checks of one message.
    pub limits: Limits,
    /// The authserv-id of the operator (VFY-003).
    pub authserv_id: AuthservId,
    /// The names of the milter's own header fields (CFG-007).
    pub field_names: FieldNames,
    /// The networks whose mail isn't checked (VFY-002).
    pub internal_networks: Networks,
    /// The networks of the cloud ESPs whose other mail the operator refuses
    /// (OUT-006).
    pub refused_networks: Networks,
    /// The domains of users' mail for each cloud ESP (OUT-001).
    pub users_mail: Vec<UsersMailDomains>,
    /// What decides on the action.
    pub action: ActionSettings,
}

/// What the verifier milter needs to pick the action for a message.
#[derive(Debug, Clone)]
pub struct ActionSettings {
    /// The operator's actions.
    pub actions: Actions,
    /// The operator's own signing domains.
    pub signing_domains: Domains,
    /// The signing domains of others whose null body recipes the operator
    /// trusts (ACT-005).
    pub trusted_signing_domains: Domains,
    /// The arrangements with cloud ESPs (ACT-011).
    pub arrangements: Vec<Arrangement>,
}

/// An arrangement with a cloud ESP, which lets the verifier milter accept a
/// message whose highest DKIM2 signature has `nd=` (ACT-011).
#[derive(Debug, Clone)]
pub struct Arrangement {
    /// The signing domains that the ESP uses for such a signature.
    pub signing_domains: Domains,
    /// The operator's own domain that `nd=` of the signature names.
    pub nd: Domain,
}

/// How the verifier milter recognizes the mail that the operator's users write
/// at one cloud ESP (OUT-001).
#[derive(Debug, Clone)]
pub struct UsersMailDomains {
    /// The signing domains of the DKIM signatures that the ESP adds.
    pub dkim_domains: Domains,
    /// The From domains that the users may use.
    pub from_domains: Domains,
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
    /// The action for an untrusted DKIM2 LOCALPASS (ACT-005).
    pub dkim2_untrusted_localpass: Action,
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
    /// The action for DMARC `fail` under the effective policy `quarantine` for
    /// the operator's own domains, or `None` when it isn't set (ACT-013).
    pub own_dmarc_quarantine: Option<Action>,
    /// The action for DMARC `fail` under the effective policy `reject` for the
    /// operator's own domains, or `None` when it isn't set (ACT-013).
    pub own_dmarc_reject: Option<Action>,
}
