//! The actions for the results of DMARC (ACT-007, ACT-008, ACT-010, ACT-013).

use super::{Asked, Outcome, Results, on_temperror};
use crate::settings::{Action, Actions, Domain, Verifier};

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

/// The operator's actions for mail from one From domain.
struct SenderActions {
    /// For `fail` under the effective policy `quarantine`.
    quarantine: Action,
    /// For `fail` under the effective policy `reject`.
    reject: Action,
    /// For `permerror`.
    permerror: Action,
}

impl SenderActions {
    /// Gives the actions for `from_domain`. The operator can set those for its
    /// own domains separately (ACT-010, ACT-013).
    fn new(from_domain: Option<&Domain>, settings: &Verifier) -> SenderActions {
        let set = &settings.actions;
        let mut actions = SenderActions {
            quarantine: set.dmarc_quarantine,
            reject: set.dmarc_reject,
            permerror: on_threat(set),
        };
        let own = match from_domain {
            Some(domain) => settings.signing_domains.cover(domain),
            None => false,
        };
        if !own {
            return actions;
        }
        if let Some(action) = set.own_dmarc_quarantine {
            actions.quarantine = action;
        }
        if let Some(action) = set.own_dmarc_reject {
            actions.reject = action;
            actions.permerror = action;
        }
        actions
    }

    /// The action for `fail` under an effective policy.
    fn on_policy(&self, policy: Policy) -> Action {
        match policy {
            // ACT-008: under this policy, DMARC is no reason for another action.
            Policy::None => Action::Accept,
            Policy::Quarantine => self.quarantine,
            Policy::Reject => self.reject,
        }
    }
}

/// The action for `threat`.
fn on_threat(actions: &Actions) -> Action {
    match actions.dmarc_threat {
        Some(action) => action,
        // ACT-010: without a setting, it is the action for the policy reject.
        None => actions.dmarc_reject,
    }
}

/// What the result of DMARC asks for.
pub(super) fn asked(results: &Results, settings: &Verifier) -> Option<(Asked, Outcome)> {
    let actions = SenderActions::new(results.from_domain.as_ref(), settings);
    match results.dmarc {
        Dmarc::Fail(published) => match published.effective() {
            Policy::None => None,
            policy => Some((actions.on_policy(policy).into(), Outcome::DmarcFail)),
        },
        Dmarc::Temperror(Some(published)) => {
            let hidden = actions.on_policy(published.effective());
            Some((on_temperror(hidden), Outcome::DmarcTemperror))
        }
        Dmarc::Temperror(None) => {
            let quarantine = on_temperror(actions.quarantine);
            let reject = on_temperror(actions.reject);
            Some((quarantine.min(reject), Outcome::DmarcTemperror))
        }
        Dmarc::Threat => {
            let asked = on_threat(&settings.actions).into();
            Some((asked, Outcome::DmarcThreat))
        }
        Dmarc::Permerror => Some((actions.permerror.into(), Outcome::DmarcPermerror)),
        Dmarc::Other => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{Dmarc, Policy, PublishedPolicy};
    use crate::action::tests::{check_all, check_settings, domain, operator};
    use crate::action::{Dkim2, Outcome, Results, Spf};
    use crate::settings::{Action, Actions};

    /// Checks the decision for a message that only DMARC has an outcome for.
    #[track_caller]
    fn check(dmarc: Dmarc, actions: &Actions, decision: &str, outcomes: &[Outcome]) {
        let results = Results {
            spf: Spf::Other,
            dkim2: Dkim2::Other,
            dmarc,
            from_domain: None,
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

    /// Checks the decision for mail from each of `senders`, and its outcome.
    /// The operator also has the signing domain `bücher.test`.
    #[track_caller]
    fn check_senders(dmarc: Dmarc, actions: &Actions, senders: &[(&str, &str)], outcome: Outcome) {
        let mut settings = operator(actions);
        settings.signing_domains.insert(domain("bücher.test"));
        for (sender, decision) in senders {
            let results = Results {
                spf: Spf::Other,
                dkim2: Dkim2::Other,
                dmarc,
                from_domain: Some(domain(sender)),
            };
            check_settings(&results, &settings, decision, &[outcome]);
        }
    }

    /// An operator that sets only the actions for its own domains.
    fn on_own(own_dmarc_quarantine: Option<Action>, own_dmarc_reject: Option<Action>) -> Actions {
        Actions {
            own_dmarc_quarantine,
            own_dmarc_reject,
            ..Actions::default()
        }
    }

    #[test]
    fn action_040_has_actions_for_own_domains() {
        let actions = on_own(Some(Action::Quarantine), Some(Action::Reject));
        let cases = [
            (Policy::Quarantine, "quarantine"),
            (Policy::Reject, "550 5.7.1"),
        ];
        for (policy, decision) in cases {
            let senders = [
                ("void.test", decision),
                ("news.void.test", decision),
                ("notvoid.test", "accept"),
                ("sender.test", "accept"),
            ];
            let fail = Dmarc::Fail(published(policy, false));
            check_senders(fail, &actions, &senders, Outcome::DmarcFail);
        }
    }

    #[test]
    fn action_041_compares_domains_in_their_lookup_form() {
        let actions = on_own(None, Some(Action::Reject));
        let fail = Dmarc::Fail(published(Policy::Reject, false));
        for sender in ["VOID.test", "news.xn--bcher-kva.test"] {
            let senders = [(sender, "550 5.7.1")];
            check_senders(fail, &actions, &senders, Outcome::DmarcFail);
        }
    }

    #[test]
    fn action_042_can_accept_what_it_rejects_from_others() {
        let mut actions = on_own(None, Some(Action::Accept));
        actions.dmarc_reject = Action::Reject;
        let fail = Dmarc::Fail(published(Policy::Reject, false));
        let senders = [("void.test", "accept"), ("sender.test", "550 5.7.1")];
        check_senders(fail, &actions, &senders, Outcome::DmarcFail);
        actions.own_dmarc_reject = None;
        let senders = [("void.test", "550 5.7.1"), ("sender.test", "550 5.7.1")];
        check_senders(fail, &actions, &senders, Outcome::DmarcFail);
    }

    #[test]
    fn action_043_takes_the_action_for_own_domains_on_permerror() {
        let mut actions = on_own(None, Some(Action::Reject));
        actions.dmarc_threat = Some(Action::Quarantine);
        let senders = [("void.test", "550 5.7.1"), ("sender.test", "quarantine")];
        let error = Dmarc::Permerror;
        check_senders(error, &actions, &senders, Outcome::DmarcPermerror);
        // Without a From domain.
        check_threat(&actions, "quarantine");
        let senders = [("void.test", "quarantine")];
        check_senders(Dmarc::Threat, &actions, &senders, Outcome::DmarcThreat);
    }

    #[test]
    fn action_044_takes_the_action_for_threat_without_one_for_own_domains() {
        let mut actions = on_dmarc(Action::Accept, Action::Quarantine);
        actions.dmarc_threat = Some(Action::Reject);
        let senders = [("void.test", "550 5.7.1")];
        let error = Dmarc::Permerror;
        check_senders(error, &actions, &senders, Outcome::DmarcPermerror);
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
    fn action_085_defers_by_the_actions_for_own_domains() {
        let senders = [("void.test", "451 4.4.3"), ("sender.test", "accept")];
        let cases = [
            (on_own(None, Some(Action::Reject)), Policy::Reject),
            (on_own(Some(Action::Quarantine), None), Policy::Quarantine),
        ];
        for (actions, policy) in cases {
            for policy in [Some(published(policy, false)), None] {
                let error = Dmarc::Temperror(policy);
                check_senders(error, &actions, &senders, Outcome::DmarcTemperror);
            }
        }
    }

    #[test]
    fn action_086_accepts_under_the_policy_none() {
        let cases = [(Action::Reject, Action::Reject, "accept")];
        check_temperror(Some(published(Policy::None, false)), &cases);
    }
}
