//! The actions for the results of DMARC (ACT-007, ACT-008, ACT-010, ACT-013).

use super::{Asked, Outcome, Results, on_temperror};
use crate::settings::{Action, ActionSettings, Actions, Domain};
use assaytrum::{CheckResults, DmarcOutcome, DmarcResult, PolicyTag};

/// The result of DMARC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dmarc {
    /// `fail`, under this policy.
    Fail(PublishedPolicy),
    /// `temperror`, under this policy, or `None` when it isn't known (ACT-007).
    Temperror(Option<PublishedPolicy>),
    /// `permerror`, under this policy, or `None` when it isn't known (ACT-010).
    Permerror(Option<PublishedPolicy>),
    /// `threat`.
    Threat,
    /// A result without an outcome, or the check is turned off.
    Other,
}

impl From<&CheckResults> for Dmarc {
    fn from(checked: &CheckResults) -> Dmarc {
        let Some(result) = &checked.dmarc else {
            return Dmarc::Other;
        };
        match (result.outcome, PublishedPolicy::read(result)) {
            (DmarcOutcome::Fail, Some(published)) => Dmarc::Fail(published),
            // assaytrum gives no `fail` without a policy. If it did, the policy
            // would be as unknown as with a `temperror`.
            (DmarcOutcome::Fail | DmarcOutcome::Temperror, published) => {
                Dmarc::Temperror(published)
            }
            (DmarcOutcome::Permerror, published) => Dmarc::Permerror(published),
            (DmarcOutcome::Threat, _) => Dmarc::Threat,
            (DmarcOutcome::Pass | DmarcOutcome::None | DmarcOutcome::NotApplied, _) => Dmarc::Other,
        }
    }
}

/// The From domain, or `None` when the From fields give no single one or DMARC
/// is turned off.
pub(super) fn from_domain(checked: &CheckResults) -> Option<Domain> {
    match &checked.dmarc {
        Some(DmarcResult {
            author_domain: Some(domain),
            ..
        }) => Domain::from_result(domain),
        _ => None,
    }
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
    /// Reads the policy of a result, or gives `None` when it isn't known.
    fn read(result: &DmarcResult) -> Option<PublishedPolicy> {
        let policy = match &result.policy_tag {
            PolicyTag::Applied { value, .. } => Policy::read(&value.bytes),
            PolicyTag::InvalidTag => Policy::None,
            // It is undetermined, or the DMARC record couldn't be read.
            _ => return None,
        };
        Some(PublishedPolicy {
            policy,
            test_mode: result.test_mode.is_some(),
        })
    }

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

impl Policy {
    /// Reads the value of a policy tag.
    fn read(value: &[u8]) -> Policy {
        match value.to_ascii_lowercase().as_slice() {
            b"quarantine" => Policy::Quarantine,
            b"reject" => Policy::Reject,
            // RFC 9989 §4.10.1: a value that isn't valid counts as `none`.
            _ => Policy::None,
        }
    }
}

/// The operator's actions for mail from one From domain.
struct SenderActions {
    /// For `fail` under the effective policy `quarantine`.
    quarantine: Action,
    /// For `fail` under the effective policy `reject`.
    reject: Action,
    /// For `permerror` when the policy isn't known.
    unknown_policy: Action,
}

impl SenderActions {
    /// Gives the actions for `from_domain`. The operator can set those for its
    /// own domains separately (ACT-010, ACT-013).
    fn new(from_domain: Option<&Domain>, settings: &ActionSettings) -> SenderActions {
        let set = &settings.actions;
        let mut actions = SenderActions {
            quarantine: set.dmarc_quarantine,
            reject: set.dmarc_reject,
            unknown_policy: on_threat(set),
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
            actions.unknown_policy = action;
        }
        actions
    }

    /// The action for `fail` under an effective policy, which a `permerror`
    /// with this policy gets too (ACT-010).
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
pub(super) fn asked(results: &Results, settings: &ActionSettings) -> Option<(Asked, Outcome)> {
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
        Dmarc::Permerror(Some(published)) => {
            let action = actions.on_policy(published.effective());
            Some((action.into(), Outcome::DmarcPermerror))
        }
        Dmarc::Permerror(None) => Some((actions.unknown_policy.into(), Outcome::DmarcPermerror)),
        Dmarc::Other => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{Dmarc, Policy, PublishedPolicy};
    use crate::action::tests::{NOTHING, check_all, check_settings, domain, operator};
    use crate::action::{Outcome, Results};
    use crate::checked;
    use crate::settings::{Action, Actions};
    use assaytrum::{CheckOptions, DkimSource, DmarcMode, Kind};

    /// Checks the decision for a message that only DMARC has an outcome for.
    #[track_caller]
    fn check(dmarc: Dmarc, actions: &Actions, decision: &str, outcomes: &[Outcome]) {
        let results = Results { dmarc, ..NOTHING };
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

    /// The result of DMARC for a message with these From fields. SPF is the
    /// only other check, and `sender.test` has these records for the two.
    fn read(options: CheckOptions, from: &[&str], spf: &str, tags: &str) -> Dmarc {
        let mut message = String::new();
        for domain in from {
            message += &format!("From: alice@{domain}\r\n");
        }
        message += "\r\nHi.\r\n";
        let zone = format!(
            "news.sender.test. A 198.51.100.1\n\
             sender.test. TXT \"v=spf1 {spf}\"\n\
             _dmarc.sender.test. TXT \"v=DMARC1; {tags}\"\n"
        );
        Dmarc::from(&checked::check(options, &message, &zone))
    }

    /// The options of such a check.
    fn options(questions: u32) -> CheckOptions {
        let mut options = checked::options(&[Kind::SpfMailFrom, Kind::Dmarc], questions);
        options.dmarc_dkim = DkimSource::Absent;
        options
    }

    #[test]
    fn action_002_accepts_a_message_that_dmarc_doesnt_fail() {
        let actions = on_dmarc(Action::Reject, Action::Reject);
        let cases: [(&[&str], &str); 3] = [
            (&["sender.test"], "+all"),
            (&["other.test"], "-all"),
            (&[], "-all"),
        ];
        for (from, spf) in cases {
            let dmarc = read(options(512), from, spf, "p=reject");
            check(dmarc, &actions, "accept", &[]);
        }
    }

    #[test]
    fn action_030_takes_the_action_for_the_policy() {
        let actions = on_dmarc(Action::Quarantine, Action::Reject);
        let (own, sub, missing) = ("sender.test", "news.sender.test", "no.sender.test");
        let cases = [
            (own, "p=reject", "550 5.7.1"),
            (sub, "p=none; sp=reject", "550 5.7.1"),
            (missing, "p=none; np=reject", "550 5.7.1"),
            (own, "p=Reject", "550 5.7.1"),
            (own, "p=quarantine", "quarantine"),
            (sub, "p=none; sp=quarantine", "quarantine"),
            (missing, "p=none; np=quarantine", "quarantine"),
        ];
        for (from, tags, decision) in cases {
            let dmarc = read(options(512), &[from], "-all", tags);
            check(dmarc, &actions, decision, &[Outcome::DmarcFail]);
        }
    }

    #[test]
    fn action_031_lowers_the_policy_in_test_mode() {
        let actions = on_dmarc(Action::Quarantine, Action::Reject);
        for (mode, tag) in [(DmarcMode::Rfc9989, "t=y"), (DmarcMode::Rfc7489, "pct=0")] {
            let mut options = options(512);
            options.dmarc_mode = mode;
            let tags = format!("p=reject; {tag}");
            let dmarc = read(options.clone(), &["sender.test"], "-all", &tags);
            check(dmarc, &actions, "quarantine", &[Outcome::DmarcFail]);
            let tags = format!("p=quarantine; {tag}");
            let dmarc = read(options, &["sender.test"], "-all", &tags);
            check(dmarc, &actions, "accept", &[]);
        }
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
        for tags in ["p=none", "p=none; t=y", "p=other; rua=mailto:a@sender.test"] {
            let dmarc = read(options(512), &["sender.test"], "-all", tags);
            assert!(matches!(dmarc, Dmarc::Fail(_)), "{dmarc:?}");
            check(dmarc, &actions, "accept", &[]);
        }
    }

    #[test]
    fn action_034_reads_threat_and_permerror() {
        let from = ["sender.test", "void.test"];
        let dmarc = read(options(512), &from, "-all", "p=reject");
        assert_eq!(dmarc, Dmarc::Threat);
        // SPF and the record of the subdomain need the two questions.
        let dmarc = read(options(2), &["news.sender.test"], "-all", "p=reject");
        assert_eq!(dmarc, Dmarc::Permerror(None));
    }

    /// Checks the decision on `threat`, and on `permerror` without a policy.
    #[track_caller]
    fn check_threat(actions: &Actions, decision: &str) {
        check(Dmarc::Threat, actions, decision, &[Outcome::DmarcThreat]);
        let outcomes = [Outcome::DmarcPermerror];
        check(Dmarc::Permerror(None), actions, decision, &outcomes);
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

    #[test]
    fn action_036_takes_the_action_for_fail_under_a_known_policy() {
        let actions = on_dmarc(Action::Quarantine, Action::Reject);
        let cases = [
            (Policy::Reject, false, "550 5.7.1"),
            (Policy::Reject, true, "quarantine"),
            (Policy::Quarantine, false, "quarantine"),
            (Policy::Quarantine, true, "accept"),
            // An invalid policy tag counts as `none` too.
            (Policy::None, false, "accept"),
        ];
        for (policy, test_mode, decision) in cases {
            let error = Dmarc::Permerror(Some(published(policy, test_mode)));
            check(error, &actions, decision, &[Outcome::DmarcPermerror]);
        }
    }

    /// The policy of each `permerror` that a message from this domain gets while
    /// the check has too few DNS questions. SPF passes for `sender.test`.
    fn policies_at_the_limit(from: &str) -> Vec<Option<PublishedPolicy>> {
        let zone = "sender.test. TXT \"v=spf1 +all\"\n\
             news.sender.test. A 198.51.100.1\n\
             _dmarc.news.sender.test. TXT \"v=DMARC1; p=reject; t=y\"\n\
             _dmarc.sender.test. TXT \"v=DMARC1; p=none; sp=quarantine; np=reject\"\n";
        let message = format!("From: alice@{from}\r\n\r\nHi.\r\n");
        let mut policies = Vec::new();
        for questions in 1..=20 {
            let results = checked::check(options(questions), &message, zone);
            if let Dmarc::Permerror(policy) = Dmarc::from(&results) {
                policies.push(policy);
            }
        }
        policies
    }

    #[test]
    fn action_037_knows_no_wrong_policy_at_a_limit() {
        let right = Some(published(Policy::Reject, true));
        let policies = policies_at_the_limit("news.sender.test");
        assert!(policies.contains(&right) && policies.contains(&None));
        for policy in policies {
            assert!(policy.is_none() || policy == right, "{policy:?}");
        }
        let right = Some(published(Policy::Reject, false));
        let policies = policies_at_the_limit("no.sender.test");
        assert!(policies.contains(&None));
        for policy in policies {
            assert!(policy.is_none() || policy == right, "{policy:?}");
        }
    }

    /// Checks the decision for mail from each of `senders`, and its outcome.
    /// The operator also has the signing domain `bücher.test`.
    #[track_caller]
    fn check_senders(dmarc: Dmarc, actions: &Actions, senders: &[(&str, &str)], outcome: Outcome) {
        let mut settings = operator(actions);
        settings.signing_domains.insert(domain("bücher.test"));
        for (sender, decision) in senders {
            let results = Results {
                dmarc,
                from_domain: Some(domain(sender)),
                ..NOTHING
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
        let error = Dmarc::Permerror(None);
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
        let error = Dmarc::Permerror(None);
        check_senders(error, &actions, &senders, Outcome::DmarcPermerror);
    }

    #[test]
    fn action_045_takes_the_action_for_own_domains_under_a_known_policy() {
        let mut actions = on_own(Some(Action::Quarantine), None);
        actions.dmarc_threat = Some(Action::Reject);
        let senders = [("void.test", "quarantine"), ("sender.test", "accept")];
        let error = Dmarc::Permerror(Some(published(Policy::Quarantine, false)));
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
    fn action_082_to_084_read_temperror_with_its_policy() {
        let spf = "a:timeout.test -all";
        let from = ["sender.test"];
        let policy = published(Policy::Reject, false);
        let dmarc = read(options(512), &from, spf, "p=reject");
        assert_eq!(dmarc, Dmarc::Temperror(Some(policy)));
        let policy = published(Policy::Reject, true);
        let dmarc = read(options(512), &from, spf, "p=reject; t=y");
        assert_eq!(dmarc, Dmarc::Temperror(Some(policy)));
        for from in ["timeout.sender.test", "timeout.test"] {
            let dmarc = read(options(512), &[from], "-all", "p=none; np=reject");
            assert_eq!(dmarc, Dmarc::Temperror(None));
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
