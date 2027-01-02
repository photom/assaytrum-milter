//! The messages to which the actions for SPF and DMARC don't apply (ACT-011,
//! ACT-012, ACT-018, OUT-005), and those that OUT-006 doesn't refuse.

use super::{Dkim2, Results, dkim2::all_trusted};
use crate::settings::{ActionSettings, Domain, TemperrorAction};

/// The DKIM2 signature with the highest `i=`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HighestSignature {
    /// The signing domain, from `d=`.
    pub domain: Domain,
    /// The signing domain of the next signature, from `nd=`.
    pub nd: Option<Domain>,
}

/// Whether a message is users' mail from a cloud ESP (OUT-002).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsersMail {
    /// It is.
    Yes,
    /// It isn't.
    No,
    /// A temporary error hides it (OUT-003).
    Unknown,
}

/// Whether the actions for SPF and DMARC don't apply to the message. While a
/// temporary error hides this, they are left out too (ACT-018).
pub(super) fn is_exempt(results: &Results, settings: &ActionSettings) -> bool {
    let proven = match &results.dkim2 {
        Dkim2::Pass => is_own(results, settings),
        Dkim2::Localpass(recipes) => is_own(results, settings) && all_trusted(recipes, settings),
        Dkim2::AwaitingSignature(_)
        | Dkim2::Fail
        | Dkim2::Permerror
        | Dkim2::Temperror
        | Dkim2::Other => false,
    };
    proven || is_expected(results, settings)
}

/// Whether the message is mail that OUT-006 doesn't refuse: users' mail, or a
/// message under an arrangement. A temporary error that leaves out the actions
/// for SPF and DMARC leaves out the refusal too (ACT-018).
pub(super) fn is_expected(results: &Results, settings: &ActionSettings) -> bool {
    if results.users_mail != UsersMail::No {
        return true;
    }
    let defers = settings.actions.dkim2_temperror == TemperrorAction::Defer;
    match &results.dkim2 {
        Dkim2::AwaitingSignature(_) => is_arranged(results, settings),
        // When the operator accepts a TEMPERROR, a sender could get around the
        // actions with a signing domain whose DNS doesn't answer.
        Dkim2::Temperror => defers && (is_own(results, settings) || is_arranged(results, settings)),
        Dkim2::Pass | Dkim2::Localpass(_) | Dkim2::Fail | Dkim2::Permerror | Dkim2::Other => false,
    }
}

/// Whether the highest signature is from a signing domain of the operator
/// (ACT-012).
fn is_own(results: &Results, settings: &ActionSettings) -> bool {
    match &results.highest_signature {
        Some(highest) => settings.signing_domains.contains(&highest.domain),
        None => false,
    }
}

/// Whether the highest signature has the two domains of one arrangement
/// (ACT-011).
pub(super) fn is_arranged(results: &Results, settings: &ActionSettings) -> bool {
    let Some(highest) = &results.highest_signature else {
        return false;
    };
    for arrangement in &settings.arrangements {
        let same_nd = highest.nd.as_ref() == Some(&arrangement.nd);
        if same_nd && arrangement.signing_domains.contains(&highest.domain) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::{HighestSignature, UsersMail};
    use crate::action::tests::{ALL_FAIL, NOTHING, check_settings, domain, operator};
    use crate::action::{Dkim2, Dmarc, Outcome, Results, Spf};
    use crate::settings::{Action, Actions, Domain, TemperrorAction};

    /// An operator who rejects on every outcome.
    fn strict() -> Actions {
        Actions {
            spf_fail: Action::Reject,
            dkim2_fail: Action::Reject,
            dkim2_permerror: Action::Reject,
            dkim2_untrusted_localpass: Action::Reject,
            dmarc_quarantine: Action::Reject,
            dmarc_reject: Action::Reject,
            ..Actions::default()
        }
    }

    /// The results of a message that fails SPF and DMARC. Its highest DKIM2
    /// signature has these `d=` and `nd=`, and an empty `nd` stands for none.
    fn signed(dkim2: Dkim2, name: &str, nd: &str) -> Results {
        Results {
            dkim2,
            highest_signature: Some(HighestSignature {
                domain: domain(name),
                nd: Domain::new(nd).ok(),
            }),
            ..ALL_FAIL
        }
    }

    /// Checks the decision of the operator of the scenarios with `actions`.
    #[track_caller]
    fn check(results: &Results, actions: &Actions, decision: &str, outcomes: &[Outcome]) {
        check_settings(results, &operator(actions), decision, outcomes);
    }

    #[test]
    fn action_050_accepts_a_message_under_an_arrangement() {
        for (name, nd) in [("esp.test", "void.test"), ("Cloud.test", "News.void.test")] {
            let results = signed(Dkim2::AwaitingSignature(Vec::new()), name, nd);
            check(&results, &strict(), "accept", &[]);
        }
    }

    #[test]
    fn action_051_judges_null_body_recipes_under_an_arrangement() {
        let awaiting = Dkim2::AwaitingSignature(vec![Some(domain("void.test"))]);
        let results = signed(awaiting, "esp.test", "void.test");
        check(&results, &strict(), "accept", &[]);
        let awaiting = Dkim2::AwaitingSignature(vec![Some(domain("other.test"))]);
        let results = signed(awaiting, "esp.test", "void.test");
        let outcomes = [Outcome::Dkim2Untrusted];
        check(&results, &strict(), "550 5.7.1", &outcomes);
    }

    #[test]
    fn action_052_needs_both_domains_of_one_arrangement() {
        let outcomes = [Outcome::SpfFail, Outcome::Dkim2Fail, Outcome::DmarcFail];
        for (name, nd) in [
            ("esp.test", "news.void.test"),
            ("mail.esp.test", "void.test"),
        ] {
            let results = signed(Dkim2::AwaitingSignature(Vec::new()), name, nd);
            check(&results, &strict(), "550 5.7.26", &outcomes);
        }
    }

    #[test]
    fn action_053_excuses_only_the_missing_signature() {
        let results = signed(Dkim2::Fail, "esp.test", "void.test");
        let outcomes = [Outcome::SpfFail, Outcome::Dkim2Fail, Outcome::DmarcFail];
        check(&results, &strict(), "550 5.7.26", &outcomes);
    }

    /// PASS, and a trusted LOCALPASS.
    fn passes() -> [Dkim2; 2] {
        let recipes = vec![Some(domain("trusted.test"))];
        [Dkim2::Pass, Dkim2::Localpass(recipes)]
    }

    #[test]
    fn action_060_accepts_a_message_with_the_operators_signature_at_the_top() {
        for dkim2 in passes() {
            for name in ["void.test", "VOID.test"] {
                let results = signed(dkim2.clone(), name, "");
                check(&results, &strict(), "accept", &[]);
            }
        }
    }

    #[test]
    fn action_061_rejects_a_message_with_another_signature_at_the_top() {
        let outcomes = [Outcome::SpfFail, Outcome::DmarcFail];
        for dkim2 in passes() {
            for name in ["other.test", "news.void.test"] {
                let results = signed(dkim2.clone(), name, "");
                check(&results, &strict(), "550 5.7.26", &outcomes);
            }
        }
    }

    #[test]
    fn action_062_needs_trusted_null_body_recipes() {
        let localpass = Dkim2::Localpass(vec![Some(domain("other.test"))]);
        let results = signed(localpass, "void.test", "");
        let outcomes = [
            Outcome::SpfFail,
            Outcome::Dkim2Untrusted,
            Outcome::DmarcFail,
        ];
        check(&results, &strict(), "550 5.7.26", &outcomes);
    }

    #[test]
    fn action_063_ignores_a_signature_that_is_not_proven() {
        let actions = Actions {
            dkim2_fail: Action::Accept,
            dkim2_permerror: Action::Accept,
            ..strict()
        };
        let cases = [
            (Dkim2::Fail, Outcome::Dkim2Fail),
            (Dkim2::Permerror, Outcome::Dkim2Permerror),
        ];
        for (dkim2, outcome) in cases {
            let results = signed(dkim2, "void.test", "");
            let outcomes = [Outcome::SpfFail, Outcome::DmarcFail, outcome];
            check(&results, &actions, "550 5.7.26", &outcomes);
        }
    }

    /// Results for users' mail, or for mail that may be users' mail.
    fn from_user(users_mail: UsersMail, spf: Spf, dkim2: Dkim2, dmarc: Dmarc) -> Results {
        Results {
            spf,
            dkim2,
            dmarc,
            users_mail,
            ..NOTHING
        }
    }

    #[test]
    fn action_070_accepts_users_mail_that_fails_spf_and_dmarc() {
        for spf in [Spf::Fail, Spf::Limit, Spf::Temperror] {
            let results = from_user(UsersMail::Yes, spf, Dkim2::Other, Dmarc::Other);
            check(&results, &strict(), "accept", &[]);
        }
        for dmarc in [
            ALL_FAIL.dmarc,
            Dmarc::Temperror(None),
            Dmarc::Permerror(None),
        ] {
            let results = from_user(UsersMail::Yes, Spf::Other, Dkim2::Other, dmarc);
            check(&results, &strict(), "accept", &[]);
        }
    }

    #[test]
    fn action_071_keeps_the_action_for_dkim2_for_users_mail() {
        let results = from_user(UsersMail::Yes, Spf::Fail, Dkim2::Fail, Dmarc::Other);
        check(&results, &strict(), "550 5.7.20", &[Outcome::Dkim2Fail]);
    }

    #[test]
    fn action_072_defers_mail_that_may_be_users_mail() {
        let results = from_user(UsersMail::Unknown, Spf::Fail, Dkim2::Other, ALL_FAIL.dmarc);
        let outcomes = [Outcome::UsersMailUnknown];
        check(&results, &strict(), "451 4.7.5", &outcomes);
    }

    #[test]
    fn action_073_rejects_by_dkim2_what_may_be_users_mail() {
        let results = from_user(UsersMail::Unknown, Spf::Fail, Dkim2::Fail, ALL_FAIL.dmarc);
        let outcomes = [Outcome::Dkim2Fail, Outcome::UsersMailUnknown];
        check(&results, &strict(), "550 5.7.20", &outcomes);
    }

    #[test]
    fn action_090_defers_while_the_signature_at_the_top_is_unknown() {
        for (name, nd) in [("void.test", ""), ("esp.test", "void.test")] {
            let results = signed(Dkim2::Temperror, name, nd);
            let outcomes = [Outcome::Dkim2Temperror];
            check(&results, &strict(), "451 4.7.5", &outcomes);
        }
    }

    /// The outcomes of a message with DKIM2 TEMPERROR that is rejected.
    const REJECTED: [Outcome; 3] = [
        Outcome::SpfFail,
        Outcome::DmarcFail,
        Outcome::Dkim2Temperror,
    ];

    #[test]
    fn action_091_rejects_when_no_retry_can_help() {
        let mut results = signed(Dkim2::Temperror, "other.test", "");
        check(&results, &strict(), "550 5.7.26", &REJECTED);
        results.highest_signature = None;
        check(&results, &strict(), "550 5.7.26", &REJECTED);
        let results = signed(Dkim2::Temperror, "other.test", "void.test");
        check(&results, &strict(), "550 5.7.26", &REJECTED);
    }

    #[test]
    fn action_092_rejects_when_the_operator_accepts_a_temperror() {
        let actions = Actions {
            dkim2_temperror: TemperrorAction::Accept,
            ..strict()
        };
        for (name, nd) in [("void.test", ""), ("esp.test", "void.test")] {
            let results = signed(Dkim2::Temperror, name, nd);
            check(&results, &actions, "550 5.7.26", &REJECTED);
        }
    }
}
