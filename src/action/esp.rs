//! The refusal of other mail from a cloud ESP (OUT-006).

use super::{Asked, Outcome, Results, exemption::is_expected};
use crate::settings::ActionSettings;

/// The network that a message comes from, as far as an action depends on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Network {
    /// A network of a cloud ESP whose other mail the operator has refused.
    OtherMailRefused,
    /// Any other network.
    Other,
}

/// What the network of a message asks for.
pub(super) fn asked(results: &Results, settings: &ActionSettings) -> Option<(Asked, Outcome)> {
    match results.network {
        Network::OtherMailRefused if !is_expected(results, settings) => {
            Some((Asked::Reject, Outcome::EspRefused))
        }
        Network::OtherMailRefused | Network::Other => None,
    }
}

#[cfg(test)]
mod tests {
    use super::Network;
    use crate::action::tests::{ALL_FAIL, NOTHING, check_all, domain, operator};
    use crate::action::{Decision, Dkim2, HighestSignature, Outcome, Results, UsersMail, pick};
    use crate::settings::{Action, Actions, Domain, TemperrorAction};

    /// A message from a network whose other mail is refused.
    const REFUSED: Results = Results {
        network: Network::OtherMailRefused,
        ..NOTHING
    };

    /// Such a message, whose highest DKIM2 signature has these `d=` and `nd=`.
    /// An empty `nd` stands for none.
    fn signed(dkim2: Dkim2, name: &str, nd: &str) -> Results {
        Results {
            dkim2,
            highest_signature: Some(HighestSignature {
                domain: domain(name),
                nd: Domain::new(nd).ok(),
            }),
            ..REFUSED
        }
    }

    #[test]
    fn action_074_rejects_other_mail() {
        for results in [REFUSED, signed(Dkim2::Pass, "void.test", "")] {
            let outcomes = [Outcome::EspRefused];
            check_all(&results, &Actions::default(), "550 5.7.1", &outcomes);
        }
    }

    #[test]
    fn action_075_accepts_users_mail_and_mail_under_an_arrangement() {
        let users_mail = Results {
            users_mail: UsersMail::Yes,
            ..REFUSED
        };
        let awaiting = Dkim2::AwaitingSignature(Vec::new());
        for results in [users_mail, signed(awaiting, "esp.test", "void.test")] {
            check_all(&results, &Actions::default(), "accept", &[]);
        }
    }

    #[test]
    fn action_076_has_its_own_reply_when_checks_fail_too() {
        let actions = Actions {
            spf_fail: Action::Reject,
            dmarc_reject: Action::Reject,
            ..Actions::default()
        };
        let results = Results {
            spf: ALL_FAIL.spf,
            dmarc: ALL_FAIL.dmarc,
            ..REFUSED
        };
        let outcomes = [Outcome::EspRefused, Outcome::SpfFail, Outcome::DmarcFail];
        check_all(&results, &actions, "550 5.7.1", &outcomes);
        let picked = pick(&results, &operator(&actions));
        let Decision::Reject(reply) = picked.decision else {
            panic!("{picked:?}");
        };
        for check in ["SPF", "DMARC"] {
            assert!(!reply.text().contains(check), "{reply:?}");
        }
    }

    #[test]
    fn action_077_defers_while_a_temporary_error_hides_the_answer() {
        let arranged = signed(Dkim2::Temperror, "esp.test", "void.test");
        let own = signed(Dkim2::Temperror, "void.test", "");
        let unknown = Results {
            users_mail: UsersMail::Unknown,
            ..REFUSED
        };
        let cases = [
            (arranged, Outcome::Dkim2Temperror),
            (own, Outcome::Dkim2Temperror),
            (unknown, Outcome::UsersMailUnknown),
        ];
        for (results, outcome) in cases {
            check_all(&results, &Actions::default(), "451 4.7.5", &[outcome]);
        }
    }

    #[test]
    fn action_078_rejects_when_no_retry_can_help() {
        let accepts = Actions {
            dkim2_temperror: TemperrorAction::Accept,
            ..Actions::default()
        };
        let cases = [
            ("other.test", "", Actions::default()),
            ("esp.test", "void.test", accepts),
        ];
        for (name, nd, actions) in cases {
            let results = signed(Dkim2::Temperror, name, nd);
            let outcomes = [Outcome::EspRefused, Outcome::Dkim2Temperror];
            check_all(&results, &actions, "550 5.7.1", &outcomes);
        }
    }
}
