//! What SPF says, and what the operator wants to happen then (ACT-001,
//! ACT-014, ACT-015).

use super::{Asked, Outcome, on_temperror};
use crate::settings::Actions;
use assaytrum::{CheckResults, SpfOutcome, SpfReason};

/// The result of SPF for MAIL FROM (VFY-007).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spf {
    /// `fail`.
    Fail,
    /// `permerror`, because the check reached a limit of assaytrum.
    Limit,
    /// `temperror`.
    Temperror,
    /// A result without an outcome, or the check is turned off.
    Other,
}

impl From<&CheckResults> for Spf {
    fn from(checked: &CheckResults) -> Spf {
        let Some(result) = &checked.spf_mail_from else {
            return Spf::Other;
        };
        match (result.outcome, &result.reason) {
            (SpfOutcome::Fail, _) => Spf::Fail,
            (SpfOutcome::Temperror, _) => Spf::Temperror,
            (SpfOutcome::Permerror, SpfReason::CheckLimit { .. }) => Spf::Limit,
            // Any other `permerror` means that the SPF record is broken.
            (SpfOutcome::Permerror, _) => Spf::Other,
            (SpfOutcome::None | SpfOutcome::Neutral, _) => Spf::Other,
            (SpfOutcome::Pass | SpfOutcome::Softfail, _) => Spf::Other,
        }
    }
}

/// What the result of SPF asks for.
pub(super) fn asked(spf: Spf, actions: &Actions) -> Option<(Asked, Outcome)> {
    match spf {
        Spf::Fail => Some((actions.spf_fail.into(), Outcome::SpfFail)),
        Spf::Limit => Some((actions.spf_fail.into(), Outcome::SpfLimit)),
        Spf::Temperror => Some((on_temperror(actions.spf_fail), Outcome::SpfTemperror)),
        Spf::Other => None,
    }
}

#[cfg(test)]
mod tests {
    use super::Spf;
    use crate::action::checked::{check, options};
    use crate::action::tests::{NOTHING, check_all};
    use crate::action::{Outcome, Results};
    use crate::settings::{Action, Actions};
    use assaytrum::{CheckResults, Kind, SpfOutcome};

    /// The SPF records of `name`, and two other names that they can ask for:
    /// one has an address, and the other one 11 MX records.
    fn zone(name: &str, records: &[&str]) -> String {
        let mut zone = "host.test. A 198.51.100.1\n".to_owned();
        for number in 1..=11 {
            zone += &format!("many.test. MX 10 mx{number}.test.\n");
        }
        for record in records {
            zone += &format!("{name}. TXT \"{record}\"\n");
        }
        zone
    }

    /// Runs SPF for both identities, with at most this many DNS questions.
    fn spf(records: &str, questions: u32) -> CheckResults {
        check(
            options(&[Kind::SpfHelo, Kind::SpfMailFrom], questions),
            "",
            records,
        )
    }

    /// Checks the decision of an operator with this action for SPF `fail`.
    #[track_caller]
    fn picks(checked: &CheckResults, spf_fail: Action, decision: &str, outcomes: &[Outcome]) {
        let results = Results {
            spf: Spf::from(checked),
            ..NOTHING
        };
        let actions = Actions {
            spf_fail,
            ..Actions::default()
        };
        check_all(&results, &actions, decision, outcomes);
    }

    #[test]
    fn action_001_accepts_on_each_outcome_of_spf_by_default() {
        let limit = spf(&zone("sender.test", &["v=spf1 a:host.test -all"]), 2);
        picks(&limit, Action::Accept, "accept", &[Outcome::SpfLimit]);
        let fail = spf(&zone("sender.test", &["v=spf1 -all"]), 2);
        picks(&fail, Action::Accept, "accept", &[Outcome::SpfFail]);
    }

    #[test]
    fn action_002_accepts_a_message_that_spf_doesnt_fail() {
        let cases = [
            (SpfOutcome::None, "v=other"),
            (SpfOutcome::Neutral, "v=spf1 ?all"),
            (SpfOutcome::Pass, "v=spf1 +all"),
            (SpfOutcome::Softfail, "v=spf1 ~all"),
        ];
        for (outcome, record) in cases {
            let checked = spf(&zone("sender.test", &[record]), 512);
            assert_eq!(checked.spf_mail_from.as_ref().unwrap().outcome, outcome);
            picks(&checked, Action::Reject, "accept", &[]);
        }
    }

    #[test]
    fn action_003_accepts_a_message_with_a_broken_spf_record() {
        let eleven = format!("v=spf1{} -all", " a:host.test".repeat(11));
        let broken: [(&str, &[&str]); 5] = [
            ("Syntax", &["v=spf1 ip4:host.test -all"]),
            ("SeveralRecords", &["v=spf1 -all", "v=spf1 ~all"]),
            ("LookupLimit", &[&eleven]),
            (
                "VoidLookupLimit",
                &["v=spf1 a:x.test a:y.test a:z.test -all"],
            ),
            ("MxLimit", &["v=spf1 mx:many.test -all"]),
        ];
        for (reason, records) in broken {
            let own = spf(&zone("sender.test", records), 512);
            let given = format!("{:?}", own.spf_mail_from.as_ref().unwrap().reason);
            assert!(given.starts_with(reason), "{given}");
            picks(&own, Action::Reject, "accept", &[]);
            let include = zone("sender.test", &["v=spf1 include:inner.test -all"]);
            let included = spf(&(include + &zone("inner.test", records)), 512);
            let outcome = included.spf_mail_from.as_ref().unwrap().outcome;
            assert_eq!(outcome, SpfOutcome::Permerror);
            picks(&included, Action::Reject, "accept", &[]);
        }
    }

    #[test]
    fn action_005_has_no_action_for_the_helo_name() {
        let cases = [
            (SpfOutcome::Fail, "v=spf1 -all", 512),
            (SpfOutcome::Temperror, "v=spf1 a:timeout.test -all", 512),
            (SpfOutcome::Permerror, "v=spf1 a:host.test -all", 2),
        ];
        for (outcome, record, questions) in cases {
            let zone = zone("mail.sender.test", &[record]) + &zone("sender.test", &["v=spf1 +all"]);
            let checked = spf(&zone, questions);
            assert_eq!(checked.spf_helo.as_ref().unwrap().outcome, outcome);
            picks(&checked, Action::Reject, "accept", &[]);
        }
    }

    #[test]
    fn action_010_takes_the_action_for_spf_fail() {
        let checked = spf(&zone("sender.test", &["v=spf1 -all"]), 512);
        let outcomes = [Outcome::SpfFail];
        picks(&checked, Action::Quarantine, "quarantine", &outcomes);
        picks(&checked, Action::Reject, "550 5.7.23", &outcomes);
    }

    #[test]
    fn action_011_takes_the_action_for_spf_fail_at_a_limit() {
        let first = spf(&zone("sender.test", &["v=spf1 -all"]), 1);
        let include = zone("sender.test", &["v=spf1 include:inner.test -all"]);
        let inner = zone("inner.test", &["v=spf1 a:host.test -all"]);
        for checked in [first, spf(&(include + &inner), 3)] {
            let outcomes = [Outcome::SpfLimit];
            picks(&checked, Action::Quarantine, "quarantine", &outcomes);
            picks(&checked, Action::Reject, "550 5.7.24", &outcomes);
        }
    }

    #[test]
    fn action_081_defers_when_an_error_hides_what_matters() {
        let checked = spf(&zone("sender.test", &["v=spf1 a:timeout.test -all"]), 512);
        let outcomes = [Outcome::SpfTemperror];
        picks(&checked, Action::Accept, "accept", &outcomes);
        picks(&checked, Action::Quarantine, "451 4.7.24", &outcomes);
        picks(&checked, Action::Reject, "451 4.7.24", &outcomes);
    }
}
