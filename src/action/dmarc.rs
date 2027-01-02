//! The actions for the results of DMARC (ACT-007, ACT-008, ACT-010).

use super::{Asked, Outcome, on_temperror};
use crate::settings::{Action, Actions};

/// The result of DMARC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dmarc {
    /// `fail`, under this policy.
    Fail(PublishedPolicy),
    /// `temperror`, under this policy, or `None` when it isn't known (ACT-007).
    Temperror(Option<PublishedPolicy>),
    /// `permerror`.
    Permerror,
    /// `threat`.
    Threat,
    /// A result without an outcome, or the check is turned off.
    Other,
}

/// The DMARC policy that a domain publishes for a message: the value of the
/// policy tag that applied, and the test mode (ACT-008).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PublishedPolicy {
    /// The value of the policy tag.
    pub policy: Policy,
    /// Whether the domain is in test mode.
    pub test_mode: bool,
}

impl PublishedPolicy {
    /// The policy by which the verifier milter picks the action. In test mode,
    /// it is one level below the published one (ACT-008).
    fn effective(self) -> Policy {
        match (self.policy, self.test_mode) {
            (policy, false) => policy,
            (Policy::Reject, true) => Policy::Quarantine,
            (Policy::Quarantine | Policy::None, true) => Policy::None,
        }
    }
}

/// A DMARC policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Policy {
    /// `none`.
    None,
    /// `quarantine`.
    Quarantine,
    /// `reject`.
    Reject,
}

/// What the result of DMARC asks for.
pub(super) fn asked(dmarc: Dmarc, actions: &Actions) -> Option<(Asked, Outcome)> {
    match dmarc {
        Dmarc::Fail(published) => match published.effective() {
            Policy::None => None,
            policy => Some((on_policy(policy, actions).into(), Outcome::DmarcFail)),
        },
        Dmarc::Temperror(Some(published)) => {
            let hidden = on_policy(published.effective(), actions);
            Some((on_temperror(hidden), Outcome::DmarcTemperror))
        }
        Dmarc::Temperror(None) => {
            let quarantine = on_temperror(actions.dmarc_quarantine);
            let reject = on_temperror(actions.dmarc_reject);
            Some((quarantine.min(reject), Outcome::DmarcTemperror))
        }
        Dmarc::Threat => Some((on_threat(actions).into(), Outcome::DmarcThreat)),
        Dmarc::Permerror => Some((on_threat(actions).into(), Outcome::DmarcPermerror)),
        Dmarc::Other => None,
    }
}

/// The action for DMARC `fail` under an effective policy.
fn on_policy(policy: Policy, actions: &Actions) -> Action {
    match policy {
        // ACT-008: under this policy, DMARC is no reason for another action.
        Policy::None => Action::Accept,
        Policy::Quarantine => actions.dmarc_quarantine,
        Policy::Reject => actions.dmarc_reject,
    }
}

/// The action for DMARC `threat` and `permerror`.
fn on_threat(actions: &Actions) -> Action {
    match actions.dmarc_threat {
        Some(action) => action,
        // ACT-010: without a setting, it is the action for the policy reject.
        None => actions.dmarc_reject,
    }
}

#[cfg(test)]
mod tests {
    use super::{Dmarc, Policy, PublishedPolicy};
    use crate::action::{Dkim2, Outcome, Results, Spf, tests::check_all};
    use crate::settings::{Action, Actions};

    /// Checks the decision for a message that only DMARC has an outcome for.
    #[track_caller]
    fn check(dmarc: Dmarc, actions: &Actions, decision: &str, outcomes: &[Outcome]) {
        let results = Results {
            spf: Spf::Other,
            dkim2: Dkim2::Other,
            dmarc,
        };
        check_all(&results, actions, decision, outcomes);
    }

    /// An operator with these actions under `quarantine` and `reject`.
    fn on_dmarc(dmarc_quarantine: Action, dmarc_reject: Action) -> Actions {
        Actions {
            dmarc_quarantine,
            dmarc_reject,
            ..Actions::default()
        }
    }

    /// A policy that a domain publishes, and whether it is in test mode.
    fn published(policy: Policy, test_mode: bool) -> PublishedPolicy {
        PublishedPolicy { policy, test_mode }
    }

    #[test]
    fn action_030_takes_the_action_for_the_policy() {
        let actions = on_dmarc(Action::Quarantine, Action::Reject);
        let outcomes = [Outcome::DmarcFail];
        let fail = Dmarc::Fail(published(Policy::Reject, false));
        check(fail, &actions, "550 5.7.1", &outcomes);
        let fail = Dmarc::Fail(published(Policy::Quarantine, false));
        check(fail, &actions, "quarantine", &outcomes);
    }

    #[test]
    fn action_031_lowers_the_policy_in_test_mode() {
        let actions = on_dmarc(Action::Quarantine, Action::Reject);
        let fail = Dmarc::Fail(published(Policy::Reject, true));
        check(fail, &actions, "quarantine", &[Outcome::DmarcFail]);
        let fail = Dmarc::Fail(published(Policy::Quarantine, true));
        check(fail, &actions, "accept", &[]);
    }

    #[test]
    fn action_032_picks_the_setting_by_the_effective_policy() {
        let actions = on_dmarc(Action::Reject, Action::Accept);
        let fail = Dmarc::Fail(published(Policy::Reject, true));
        check(fail, &actions, "550 5.7.1", &[Outcome::DmarcFail]);
    }

    #[test]
    fn action_033_has_no_outcome_under_the_policy_none() {
        let actions = on_dmarc(Action::Reject, Action::Reject);
        for test_mode in [false, true] {
            let fail = Dmarc::Fail(published(Policy::None, test_mode));
            check(fail, &actions, "accept", &[]);
        }
    }

    /// Checks the decision on `threat` and on `permerror`.
    #[track_caller]
    fn check_threat(actions: &Actions, decision: &str) {
        check(Dmarc::Threat, actions, decision, &[Outcome::DmarcThreat]);
        let outcomes = [Outcome::DmarcPermerror];
        check(Dmarc::Permerror, actions, decision, &outcomes);
    }

    #[test]
    fn action_034_treats_threat_and_permerror_like_the_policy_reject() {
        let actions = on_dmarc(Action::Quarantine, Action::Reject);
        check_threat(&actions, "550 5.7.1");
    }

    #[test]
    fn action_035_takes_the_action_for_threat() {
        let mut actions = on_dmarc(Action::Accept, Action::Reject);
        actions.dmarc_threat = Some(Action::Quarantine);
        check_threat(&actions, "quarantine");
    }

    /// Checks the decision on `temperror` for each operator of `on_dmarc`.
    #[track_caller]
    fn check_temperror(policy: Option<PublishedPolicy>, cases: &[(Action, Action, &str)]) {
        for (quarantine, reject, decision) in cases {
            let actions = on_dmarc(*quarantine, *reject);
            let outcomes = [Outcome::DmarcTemperror];
            check(Dmarc::Temperror(policy), &actions, decision, &outcomes);
        }
    }

    #[test]
    fn action_082_defers_when_the_policy_has_an_action() {
        let cases = [
            (Action::Accept, Action::Quarantine, "451 4.4.3"),
            (Action::Accept, Action::Reject, "451 4.4.3"),
            (Action::Reject, Action::Accept, "accept"),
        ];
        check_temperror(Some(published(Policy::Reject, false)), &cases);
    }

    #[test]
    fn action_083_defers_by_the_effective_policy() {
        let cases = [
            (Action::Reject, Action::Accept, "451 4.4.3"),
            (Action::Accept, Action::Reject, "accept"),
        ];
        check_temperror(Some(published(Policy::Reject, true)), &cases);
    }

    #[test]
    fn action_084_defers_when_an_unknown_policy_could_have_an_action() {
        let cases = [
            (Action::Reject, Action::Accept, "451 4.4.3"),
            (Action::Accept, Action::Reject, "451 4.4.3"),
            (Action::Accept, Action::Accept, "accept"),
        ];
        check_temperror(None, &cases);
    }

    #[test]
    fn action_086_accepts_under_the_policy_none() {
        let cases = [(Action::Reject, Action::Reject, "accept")];
        check_temperror(Some(published(Policy::None, false)), &cases);
    }
}
