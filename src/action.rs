//! The action for a message, picked from the results of its checks (ACT-001).

#[cfg(test)]
mod combinations;
mod dkim2;
mod dmarc;
mod esp;
mod exemption;
mod reply;
mod spf;

pub use dkim2::Dkim2;
pub use dmarc::{Dmarc, Policy, PublishedPolicy};
pub use esp::Network;
pub use exemption::{HighestSignature, UsersMail};
pub use reply::Reply;
pub use spf::Spf;

use crate::settings::{Action, ActionSettings, Domain};
use assaytrum::CheckResults;

/// What the checks of a message say, as far as an action depends on it.
#[derive(Debug, Clone)]
pub struct Results {
    /// The result of SPF for MAIL FROM (VFY-007).
    pub spf: Spf,
    /// The result of DKIM2.
    pub dkim2: Dkim2,
    /// The highest DKIM2 signature, or `None` when the message has none that
    /// assaytrum can read.
    pub highest_signature: Option<HighestSignature>,
    /// The result of DMARC.
    pub dmarc: Dmarc,
    /// The From domain, or `None` when the From fields give no single one.
    pub from_domain: Option<Domain>,
    /// Whether the message is users' mail (OUT-002).
    pub users_mail: UsersMail,
    /// The network that the message comes from.
    pub network: Network,
    /// Whether the first line of the header section begins with a space or a
    /// tab (ACT-016).
    pub first_line_folded: bool,
}

impl Results {
    /// Reads the results of a check. The caller finds out the highest DKIM2
    /// signature, whether the message is users' mail, the network that it comes
    /// from, and how its header section begins, because they need more than
    /// these results.
    pub fn new(
        checked: &CheckResults,
        highest_signature: Option<HighestSignature>,
        users_mail: UsersMail,
        network: Network,
        first_line_folded: bool,
    ) -> Results {
        Results {
            spf: checked.into(),
            dkim2: checked.into(),
            highest_signature,
            dmarc: checked.into(),
            from_domain: dmarc::from_domain(checked),
            users_mail,
            network,
            first_line_folded,
        }
    }
}

/// Something that an action applies to. Outcomes with the same action are in
/// the order of the variants: the first header line, other mail from a cloud
/// ESP, SPF, DKIM2, DMARC, users' mail (ACT-009, ACT-016).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Outcome {
    /// The first line of the header section begins with a space or a tab
    /// (ACT-016).
    FirstLineFolded,
    /// A message from a network of a cloud ESP whose other mail the operator
    /// has refused. It is neither users' mail nor under an arrangement
    /// (OUT-006).
    EspRefused,
    /// SPF `fail` (ACT-001).
    SpfFail,
    /// SPF `permerror`, because the check reached a limit of assaytrum
    /// (ACT-015).
    SpfLimit,
    /// SPF `temperror` (ACT-014).
    SpfTemperror,
    /// DKIM2 FAIL (ACT-001).
    Dkim2Fail,
    /// DKIM2 PERMERROR (ACT-001).
    Dkim2Permerror,
    /// A null body recipe from a signing domain that the operator doesn't trust
    /// (ACT-005).
    Dkim2Untrusted,
    /// DKIM2 TEMPERROR (ACT-004).
    Dkim2Temperror,
    /// DMARC `fail` under an effective policy other than `none` (ACT-001).
    DmarcFail,
    /// DMARC `temperror` (ACT-007).
    DmarcTemperror,
    /// DMARC `threat` (ACT-010).
    DmarcThreat,
    /// DMARC `permerror` (ACT-010).
    DmarcPermerror,
    /// A temporary error hides whether the message is users' mail (OUT-003).
    UsersMailUnknown,
}

/// What the verifier milter does with a message, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picked {
    /// What it does.
    pub decision: Decision,
    /// The outcomes of the message, in the order of ACT-009. The first one
    /// decided.
    pub outcomes: Vec<Outcome>,
}

/// What the verifier milter does with a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// Refuse the message with this 550 reply.
    Reject(Reply),
    /// Ask the sending server to try again, with this 451 reply.
    Defer(Reply),
    /// Put the message into the quarantine of the MTA.
    Quarantine,
    /// Let the message go on.
    Accept,
}

/// What one outcome asks for. The first variant that an outcome of a message
/// asks for decides (ACT-009).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Asked {
    Reject,
    Defer,
    Quarantine,
    Accept,
}

impl From<Action> for Asked {
    fn from(action: Action) -> Asked {
        match action {
            Action::Accept => Asked::Accept,
            Action::Quarantine => Asked::Quarantine,
            Action::Reject => Asked::Reject,
        }
    }
}

/// Picks the action for a message.
pub fn pick(results: &Results, settings: &ActionSettings) -> Picked {
    let actions = &settings.actions;
    let mut asked = Vec::new();
    if results.first_line_folded {
        asked.push((Asked::Reject, Outcome::FirstLineFolded));
    }
    asked.extend(esp::asked(results, settings));
    if !exemption::is_exempt(results, settings) {
        asked.extend(spf::asked(results.spf, actions));
        asked.extend(dmarc::asked(results, settings));
    }
    asked.extend(dkim2::asked(results, settings));
    if results.users_mail == UsersMail::Unknown {
        asked.push((Asked::Defer, Outcome::UsersMailUnknown));
    }
    asked.sort();
    let decision = match asked.first() {
        // ACT-016, ACT-017: this reply stays the same when a check rejects the
        // message too.
        Some((Asked::Reject, outcome @ (Outcome::FirstLineFolded | Outcome::EspRefused))) => {
            Decision::Reject(Reply::rejected(*outcome))
        }
        Some((Asked::Reject, outcome)) => {
            let mut reply = Reply::rejected(*outcome);
            for (also, outcome) in asked.iter().skip(1) {
                if *also == Asked::Reject {
                    reply.add(*outcome);
                }
            }
            Decision::Reject(reply)
        }
        Some((Asked::Defer, outcome)) => Decision::Defer(Reply::deferred(*outcome)),
        Some((Asked::Quarantine, _)) => Decision::Quarantine,
        Some((Asked::Accept, _)) | None => Decision::Accept,
    };
    let mut outcomes = Vec::new();
    for (_, outcome) in asked {
        outcomes.push(outcome);
    }
    Picked { decision, outcomes }
}

/// What a temporary error asks for, when it hides a result that would have
/// gotten `action` (ACT-007, ACT-014).
fn on_temperror(action: Action) -> Asked {
    match action {
        Action::Accept => Asked::Accept,
        Action::Quarantine | Action::Reject => Asked::Defer,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Decision, Dkim2, Dmarc, HighestSignature, Network, Outcome, Policy, PublishedPolicy,
        Results, Spf, UsersMail, pick,
    };
    use crate::checked;
    use crate::settings::{
        Action, ActionSettings, Actions, Arrangement, Domain, Domains, TemperrorAction,
    };
    use assaytrum::{CheckResults, Kind};

    /// The results of a message without an outcome.
    pub(super) const NOTHING: Results = Results {
        spf: Spf::Other,
        dkim2: Dkim2::Other,
        highest_signature: None,
        dmarc: Dmarc::Other,
        from_domain: None,
        users_mail: UsersMail::No,
        network: Network::Other,
        first_line_folded: false,
    };

    /// Checks the decision for a message without an outcome of DMARC.
    #[track_caller]
    fn check(spf: Spf, dkim2: Dkim2, actions: &Actions, decision: &str, outcomes: &[Outcome]) {
        let results = Results {
            spf,
            dkim2,
            ..NOTHING
        };
        check_all(&results, actions, decision, outcomes);
    }

    /// Checks the decision of the operator of the scenarios with these actions.
    #[track_caller]
    pub(super) fn check_all(
        results: &Results,
        actions: &Actions,
        decision: &str,
        outcomes: &[Outcome],
    ) {
        check_settings(results, &operator(actions), decision, outcomes);
    }

    /// The settings of the operator of the scenarios with these actions.
    pub(super) fn operator(actions: &Actions) -> ActionSettings {
        let mut settings = ActionSettings {
            actions: actions.clone(),
            signing_domains: Domains::default(),
            trusted_signing_domains: Domains::default(),
            arrangements: Vec::new(),
        };
        settings.signing_domains.insert(domain("void.test"));
        let trusted = domain("trusted.test");
        settings.trusted_signing_domains.insert(trusted);
        for (name, nd) in [("esp.test", "void.test"), ("cloud.test", "news.void.test")] {
            let mut signing_domains = Domains::default();
            signing_domains.insert(domain(name));
            let nd = domain(nd);
            settings.arrangements.push(Arrangement {
                signing_domains,
                nd,
            });
        }
        settings
    }

    /// The domain with this name.
    pub(super) fn domain(name: &str) -> Domain {
        Domain::new(name).unwrap()
    }

    /// Checks the decision for a message with `results`, and its outcomes. A
    /// reply is written as its code and its enhanced status code.
    #[track_caller]
    pub(super) fn check_settings(
        results: &Results,
        settings: &ActionSettings,
        decision: &str,
        outcomes: &[Outcome],
    ) {
        let picked = pick(results, settings);
        let short = match &picked.decision {
            Decision::Reject(reply) | Decision::Defer(reply) => {
                format!("{} {}", reply.code(), reply.enhanced_code())
            }
            Decision::Quarantine => "quarantine".to_owned(),
            Decision::Accept => "accept".to_owned(),
        };
        assert_eq!(short, decision);
        assert_eq!(picked.outcomes, outcomes);
    }

    /// An operator that sets only the action for SPF `fail`.
    fn on_spf_fail(spf_fail: Action) -> Actions {
        Actions {
            spf_fail,
            ..Actions::default()
        }
    }

    #[test]
    fn action_001_accepts_on_each_outcome_by_default() {
        let actions = Actions::default();
        let (spf, dkim2) = ([Outcome::SpfFail], [Outcome::Dkim2Fail]);
        check(Spf::Fail, Dkim2::Other, &actions, "accept", &spf);
        check(Spf::Other, Dkim2::Fail, &actions, "accept", &dkim2);
        let permerror = [Outcome::Dkim2Permerror];
        check(Spf::Other, Dkim2::Permerror, &actions, "accept", &permerror);
    }

    #[test]
    fn action_002_accepts_a_message_without_an_outcome() {
        let actions = Actions {
            dkim2_fail: Action::Reject,
            dkim2_permerror: Action::Reject,
            ..on_spf_fail(Action::Reject)
        };
        check(Spf::Other, Dkim2::Other, &actions, "accept", &[]);
    }

    /// Runs a check with these kinds. The From domain is `news.sender.test`,
    /// and DNS has no record.
    fn checked(kinds: &[Kind]) -> CheckResults {
        let message = "From: alice@News.sender.test\r\n\r\nHi.\r\n";
        checked::check(checked::options(kinds, 512), message, "")
    }

    #[test]
    fn action_004_has_no_outcome_when_the_checks_are_off() {
        let checked = checked(&[Kind::Dkim]);
        let results = Results::new(&checked, None, UsersMail::No, Network::Other, false);
        let actions = Actions {
            dkim2_fail: Action::Reject,
            dmarc_reject: Action::Reject,
            ..on_spf_fail(Action::Reject)
        };
        check_all(&results, &actions, "accept", &[]);
        assert_eq!(results.from_domain, None);
    }

    #[test]
    fn action_040_reads_the_from_domain() {
        let checked = checked(&[Kind::SpfMailFrom, Kind::Dkim, Kind::Dmarc]);
        let highest = Some(HighestSignature {
            domain: domain("void.test"),
            nd: None,
        });
        let (users_mail, network) = (UsersMail::Yes, Network::OtherMailRefused);
        let results = Results::new(&checked, highest.clone(), users_mail, network, true);
        assert_eq!(results.from_domain, Some(domain("news.sender.test")));
        // What the caller found out stays as it is.
        assert_eq!(results.highest_signature, highest);
        assert_eq!(results.users_mail, users_mail);
        assert_eq!(results.network, network);
        assert!(results.first_line_folded);
    }

    #[test]
    fn action_012_has_an_action_for_each_dkim2_error() {
        let (fail, permerror) = ([Outcome::Dkim2Fail], [Outcome::Dkim2Permerror]);
        let cases = [
            (
                Action::Reject,
                "550 5.7.20",
                Action::Quarantine,
                "quarantine",
            ),
            (
                Action::Quarantine,
                "quarantine",
                Action::Reject,
                "550 5.7.20",
            ),
        ];
        for (dkim2_fail, on_fail, dkim2_permerror, on_permerror) in cases {
            let actions = Actions {
                dkim2_fail,
                dkim2_permerror,
                ..Actions::default()
            };
            check(Spf::Other, Dkim2::Fail, &actions, on_fail, &fail);
            let error = Dkim2::Permerror;
            check(Spf::Other, error, &actions, on_permerror, &permerror);
        }
    }

    /// Checks the decision of an operator who rejects on an untrusted
    /// LOCALPASS with null body recipes from `domains`.
    #[track_caller]
    fn check_recipes(domains: &[&str], decision: &str, outcomes: &[Outcome]) {
        let mut settings = operator(&Actions {
            dkim2_untrusted_localpass: Action::Reject,
            ..Actions::default()
        });
        for name in ["bücher.test", "ΒΌΛΟΣ.test"] {
            settings.trusted_signing_domains.insert(domain(name));
        }
        let mut recipes = Vec::new();
        for name in domains {
            recipes.push(Domain::new(name).ok());
        }
        let results = Results {
            dkim2: Dkim2::Localpass(recipes),
            ..NOTHING
        };
        check_settings(&results, &settings, decision, outcomes);
    }

    #[test]
    fn action_020_accepts_null_body_recipes_from_trusted_domains() {
        check_recipes(&["trusted.test"], "accept", &[]);
        check_recipes(&["void.test"], "accept", &[]);
        check_recipes(&["trusted.test", "void.test"], "accept", &[]);
    }

    #[test]
    fn action_021_rejects_a_null_body_recipe_from_another_domain() {
        let outcomes = [Outcome::Dkim2Untrusted];
        check_recipes(&["other.test"], "550 5.7.1", &outcomes);
        check_recipes(&["trusted.test", "other.test"], "550 5.7.1", &outcomes);
        check_recipes(&["news.trusted.test"], "550 5.7.1", &outcomes);
    }

    #[test]
    fn action_022_compares_domains_in_their_lookup_form() {
        let names = ["Trusted.TEST", "xn--bcher-kva.test", "xn--nxasmm1c.test"];
        check_recipes(&names, "accept", &[]);
    }

    #[test]
    fn action_023_never_trusts_a_name_without_a_lookup_form() {
        check_recipes(&["a..test"], "550 5.7.1", &[Outcome::Dkim2Untrusted]);
    }

    #[test]
    fn action_080_defers_on_dkim2_temperror_by_default() {
        let outcomes = [Outcome::Dkim2Temperror];
        let mut actions = Actions::default();
        let error = Dkim2::Temperror;
        check(Spf::Other, error.clone(), &actions, "451 4.7.5", &outcomes);
        actions.dkim2_temperror = TemperrorAction::Accept;
        check(Spf::Other, error, &actions, "accept", &outcomes);
    }

    #[test]
    fn action_100_rejects_rather_than_defers() {
        let actions = on_spf_fail(Action::Reject);
        let outcomes = [Outcome::SpfFail, Outcome::Dkim2Temperror];
        let error = Dkim2::Temperror;
        check(Spf::Fail, error, &actions, "550 5.7.23", &outcomes);
    }

    #[test]
    fn action_101_defers_rather_than_quarantines() {
        let actions = on_spf_fail(Action::Quarantine);
        let outcomes = [Outcome::Dkim2Temperror, Outcome::SpfFail];
        let error = Dkim2::Temperror;
        check(Spf::Fail, error, &actions, "451 4.7.5", &outcomes);
    }

    /// The results of a message that fails SPF, DKIM2 and DMARC.
    pub(super) const ALL_FAIL: Results = Results {
        spf: Spf::Fail,
        dkim2: Dkim2::Fail,
        dmarc: Dmarc::Fail(PublishedPolicy {
            policy: Policy::Reject,
            test_mode: false,
        }),
        highest_signature: None,
        from_domain: None,
        users_mail: UsersMail::No,
        network: Network::Other,
        first_line_folded: false,
    };

    #[test]
    fn action_102_has_the_outcome_that_decided_first() {
        let actions = Actions {
            dkim2_fail: Action::Quarantine,
            ..Actions::default()
        };
        let outcomes = [Outcome::Dkim2Fail, Outcome::SpfFail, Outcome::DmarcFail];
        check_all(&ALL_FAIL, &actions, "quarantine", &outcomes);
    }

    #[test]
    fn action_103_has_a_code_for_several_failed_checks() {
        let actions = Actions {
            dkim2_fail: Action::Reject,
            dmarc_reject: Action::Reject,
            ..on_spf_fail(Action::Reject)
        };
        let all = [Outcome::SpfFail, Outcome::Dkim2Fail, Outcome::DmarcFail];
        check(Spf::Fail, Dkim2::Fail, &actions, "550 5.7.26", &all[..2]);
        let mut results = ALL_FAIL;
        check_all(&results, &actions, "550 5.7.26", &all);
        results.spf = Spf::Other;
        check_all(&results, &actions, "550 5.7.26", &all[1..]);
        results = ALL_FAIL;
        results.dkim2 = Dkim2::Other;
        let outcomes = [Outcome::SpfFail, Outcome::DmarcFail];
        check_all(&results, &actions, "550 5.7.26", &outcomes);
    }

    #[test]
    fn action_104_counts_only_the_checks_that_reject() {
        let actions = Actions {
            dmarc_reject: Action::Reject,
            ..Actions::default()
        };
        let mut results = ALL_FAIL;
        results.dkim2 = Dkim2::Other;
        let outcomes = [Outcome::DmarcFail, Outcome::SpfFail];
        check_all(&results, &actions, "550 5.7.1", &outcomes);
    }

    #[test]
    fn action_105_defers_with_the_code_of_the_first_error() {
        let results = Results {
            spf: Spf::Temperror,
            dkim2: Dkim2::Temperror,
            dmarc: Dmarc::Temperror(None),
            ..NOTHING
        };
        let actions = Actions {
            dmarc_quarantine: Action::Reject,
            dmarc_reject: Action::Reject,
            ..on_spf_fail(Action::Reject)
        };
        let outcomes = [
            Outcome::SpfTemperror,
            Outcome::Dkim2Temperror,
            Outcome::DmarcTemperror,
        ];
        check_all(&results, &actions, "451 4.7.24", &outcomes);
    }

    #[test]
    fn action_106_refuses_a_folded_first_line() {
        let mut results = Results {
            first_line_folded: true,
            ..NOTHING
        };
        let alone = [Outcome::FirstLineFolded];
        check_all(&results, &Actions::default(), "550 5.6.0", &alone);
        results.network = Network::OtherMailRefused;
        results.spf = Spf::Fail;
        results.dkim2 = Dkim2::Temperror;
        let actions = on_spf_fail(Action::Reject);
        let outcomes = [
            Outcome::FirstLineFolded,
            Outcome::EspRefused,
            Outcome::SpfFail,
            Outcome::Dkim2Temperror,
        ];
        check_all(&results, &actions, "550 5.6.0", &outcomes);
    }
}
