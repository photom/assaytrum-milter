//! The action for a message, picked from the results of its checks (ACT-001).

mod dmarc;
mod reply;

pub use dmarc::{Dmarc, Policy, PublishedPolicy};
pub use reply::Reply;

use crate::settings::{Action, Actions, TemperrorAction};

/// What the checks of a message say, as far as an action depends on it.
#[derive(Debug, Clone)]
pub struct Results {
    /// The result of SPF for MAIL FROM (VFY-007).
    pub spf: Spf,
    /// The result of DKIM2.
    pub dkim2: Dkim2,
    /// The result of DMARC.
    pub dmarc: Dmarc,
}

/// The result of SPF.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spf {
    /// `fail`.
    Fail,
    /// `temperror`.
    Temperror,
    /// A result without an outcome, or the check is turned off.
    Other,
}

/// The result of DKIM2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dkim2 {
    /// FAIL.
    Fail,
    /// PERMERROR.
    Permerror,
    /// TEMPERROR.
    Temperror,
    /// A result without an outcome, or the check is turned off.
    Other,
}

/// Something that an action applies to. Outcomes with the same action are in
/// the order of the variants: SPF, DKIM2, DMARC (ACT-009).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Outcome {
    /// SPF `fail` (ACT-001).
    SpfFail,
    /// SPF `temperror` (ACT-014).
    SpfTemperror,
    /// DKIM2 FAIL (ACT-001).
    Dkim2Fail,
    /// DKIM2 PERMERROR (ACT-001).
    Dkim2Permerror,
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

/// Picks the action for a message. It doesn't know ACT-005, ACT-011 to
/// ACT-013, ACT-015, ACT-018, OUT-003 and OUT-005 yet, so nothing may call it
/// before it does.
pub fn pick(results: &Results, actions: &Actions) -> Picked {
    let mut asked = Vec::new();
    asked.extend(spf(results.spf, actions));
    asked.extend(dkim2(results.dkim2, actions));
    asked.extend(dmarc::asked(results.dmarc, actions));
    asked.sort();
    let decision = match asked.first() {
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

/// What the result of SPF asks for.
fn spf(spf: Spf, actions: &Actions) -> Option<(Asked, Outcome)> {
    match spf {
        Spf::Fail => Some((actions.spf_fail.into(), Outcome::SpfFail)),
        Spf::Temperror => Some((on_temperror(actions.spf_fail), Outcome::SpfTemperror)),
        Spf::Other => None,
    }
}

/// What the result of DKIM2 asks for.
fn dkim2(dkim2: Dkim2, actions: &Actions) -> Option<(Asked, Outcome)> {
    match dkim2 {
        Dkim2::Fail => Some((actions.dkim2_fail.into(), Outcome::Dkim2Fail)),
        Dkim2::Permerror => Some((actions.dkim2_permerror.into(), Outcome::Dkim2Permerror)),
        Dkim2::Temperror => {
            let asked = match actions.dkim2_temperror {
                TemperrorAction::Defer => Asked::Defer,
                TemperrorAction::Accept => Asked::Accept,
            };
            Some((asked, Outcome::Dkim2Temperror))
        }
        Dkim2::Other => None,
    }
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
    use super::{Decision, Dkim2, Dmarc, Outcome, Policy, PublishedPolicy, Results, Spf, pick};
    use crate::settings::{Action, Actions, TemperrorAction};

    /// Checks the decision for a message without an outcome of DMARC.
    #[track_caller]
    fn check(spf: Spf, dkim2: Dkim2, actions: &Actions, decision: &str, outcomes: &[Outcome]) {
        let results = Results {
            spf,
            dkim2,
            dmarc: Dmarc::Other,
        };
        check_all(&results, actions, decision, outcomes);
    }

    /// Checks the decision for a message with `results`, and its outcomes. A
    /// reply is written as its code and its enhanced status code.
    #[track_caller]
    pub(super) fn check_all(
        results: &Results,
        actions: &Actions,
        decision: &str,
        outcomes: &[Outcome],
    ) {
        let picked = pick(results, actions);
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

    #[test]
    fn action_010_takes_the_action_for_spf_fail() {
        let outcomes = [Outcome::SpfFail];
        let actions = on_spf_fail(Action::Quarantine);
        check(Spf::Fail, Dkim2::Other, &actions, "quarantine", &outcomes);
        let actions = on_spf_fail(Action::Reject);
        check(Spf::Fail, Dkim2::Other, &actions, "550 5.7.23", &outcomes);
    }

    #[test]
    fn action_012_has_an_action_for_each_dkim2_error() {
        let fail = (Dkim2::Fail, [Outcome::Dkim2Fail]);
        let permerror = (Dkim2::Permerror, [Outcome::Dkim2Permerror]);
        let mut actions = Actions {
            dkim2_fail: Action::Reject,
            dkim2_permerror: Action::Quarantine,
            ..Actions::default()
        };
        check(Spf::Other, fail.0, &actions, "550 5.7.20", &fail.1);
        let outcomes = &permerror.1;
        check(Spf::Other, permerror.0, &actions, "quarantine", outcomes);
        actions.dkim2_fail = Action::Quarantine;
        actions.dkim2_permerror = Action::Reject;
        check(Spf::Other, fail.0, &actions, "quarantine", &fail.1);
        check(Spf::Other, permerror.0, &actions, "550 5.7.20", outcomes);
    }

    #[test]
    fn action_080_defers_on_dkim2_temperror_by_default() {
        let outcomes = [Outcome::Dkim2Temperror];
        let mut actions = Actions::default();
        let error = Dkim2::Temperror;
        check(Spf::Other, error, &actions, "451 4.7.5", &outcomes);
        actions.dkim2_temperror = TemperrorAction::Accept;
        check(Spf::Other, error, &actions, "accept", &outcomes);
    }

    #[test]
    fn action_081_defers_on_spf_temperror_when_a_fail_has_an_action() {
        let outcomes = [Outcome::SpfTemperror];
        let cases = [
            (Action::Accept, "accept"),
            (Action::Quarantine, "451 4.7.24"),
            (Action::Reject, "451 4.7.24"),
        ];
        for (action, decision) in cases {
            let actions = on_spf_fail(action);
            check(Spf::Temperror, Dkim2::Other, &actions, decision, &outcomes);
        }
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
    const ALL_FAIL: Results = Results {
        spf: Spf::Fail,
        dkim2: Dkim2::Fail,
        dmarc: Dmarc::Fail(PublishedPolicy {
            policy: Policy::Reject,
            test_mode: false,
        }),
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
}
