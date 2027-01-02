//! Rules that hold for every combination of results.

use super::tests::{NOTHING, domain, operator};
use super::{
    Asked, Decision, Dkim2, Dmarc, HighestSignature, Network, Outcome, Policy, PublishedPolicy,
    Reply, Results, Spf, UsersMail, pick,
};
use crate::settings::{Action, Actions, Domain, TemperrorAction};
use std::collections::BTreeSet;

/// Each result of DKIM2, with null body recipes from a trusted signing domain
/// and from another one.
fn dkim2_results() -> Vec<Dkim2> {
    let trusted = vec![Some(domain("trusted.test"))];
    let other = vec![Some(domain("other.test"))];
    vec![
        Dkim2::Other,
        Dkim2::Pass,
        Dkim2::Localpass(trusted.clone()),
        Dkim2::Localpass(other.clone()),
        Dkim2::AwaitingSignature(trusted),
        Dkim2::AwaitingSignature(other),
        Dkim2::Fail,
        Dkim2::Permerror,
        Dkim2::Temperror,
    ]
}

/// Each result of DMARC.
fn dmarc_results() -> Vec<Dmarc> {
    let mut results = vec![Dmarc::Other, Dmarc::Threat];
    results.push(Dmarc::Temperror(None));
    results.push(Dmarc::Permerror(None));
    for policy in [Policy::None, Policy::Quarantine, Policy::Reject] {
        for test_mode in [false, true] {
            let published = PublishedPolicy { policy, test_mode };
            results.push(Dmarc::Fail(published));
            results.push(Dmarc::Temperror(Some(published)));
            results.push(Dmarc::Permerror(Some(published)));
        }
    }
    results
}

/// No highest signature, one of the operator, one under an arrangement, and
/// one of somebody else.
fn highest_signatures() -> Vec<Option<HighestSignature>> {
    let mut signatures = vec![None];
    for (name, nd) in [("void.test", ""), ("esp.test", "void.test"), ("a.test", "")] {
        signatures.push(Some(HighestSignature {
            domain: domain(name),
            nd: Domain::new(nd).ok(),
        }));
    }
    signatures
}

/// Every combination of the network, the first header line, the results of
/// DKIM2, its highest signature, DMARC and the From domain.
fn without_spf() -> Vec<Results> {
    let (other, refused) = (Network::Other, Network::OtherMailRefused);
    let origins = [
        (other, false),
        (refused, false),
        (other, true),
        (refused, true),
    ];
    let mut signed = Vec::new();
    for highest_signature in highest_signatures() {
        for dkim2 in dkim2_results() {
            for (network, first_line_folded) in origins {
                signed.push(Results {
                    dkim2: dkim2.clone(),
                    highest_signature: highest_signature.clone(),
                    network,
                    first_line_folded,
                    ..NOTHING
                });
            }
        }
    }
    let mut all = Vec::new();
    for signed in signed {
        for dmarc in dmarc_results() {
            for from_domain in [None, Some(domain("void.test"))] {
                all.push(Results {
                    dmarc,
                    from_domain,
                    ..signed.clone()
                });
            }
        }
    }
    all
}

/// Every combination of results.
fn combinations() -> Vec<Results> {
    let mut all = Vec::new();
    for results in without_spf() {
        for spf in [Spf::Other, Spf::Fail, Spf::Limit, Spf::Temperror] {
            for users_mail in [UsersMail::No, UsersMail::Yes, UsersMail::Unknown] {
                all.push(Results {
                    spf,
                    users_mail,
                    ..results.clone()
                });
            }
        }
    }
    all
}

/// A number that looks random and is the same in each run (SplitMix64). The
/// actions would otherwise follow the order of the combinations, and some
/// would never meet.
fn mixed(number: u64) -> u64 {
    let mut mixed = (number + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    mixed ^ (mixed >> 31)
}

/// One of the three actions: the digit of `number` at this place, in base 3.
fn action(number: u64, place: u32) -> Action {
    match number / 3_u64.pow(place) % 3 {
        0 => Action::Accept,
        1 => Action::Quarantine,
        _ => Action::Reject,
    }
}

/// The actions of an operator, which differ from one number to the next. The
/// optional ones are set for about half of the numbers.
fn actions(number: u64) -> Actions {
    let number = mixed(number);
    let rest = number / 3_u64.pow(9);
    let mut actions = Actions {
        spf_fail: action(number, 0),
        dkim2_fail: action(number, 1),
        dkim2_permerror: action(number, 2),
        dkim2_untrusted_localpass: action(number, 3),
        dmarc_quarantine: action(number, 4),
        dmarc_reject: action(number, 5),
        ..Actions::default()
    };
    if rest % 2 == 1 {
        actions.dkim2_temperror = TemperrorAction::Accept;
    }
    if rest % 4 > 1 {
        actions.dmarc_threat = Some(action(number, 6));
        actions.own_dmarc_quarantine = Some(action(number, 7));
        actions.own_dmarc_reject = Some(action(number, 8));
    }
    actions
}

/// What a decision does with the message, and its reply.
fn taken(decision: &Decision) -> (Asked, Option<&Reply>) {
    match decision {
        Decision::Reject(reply) => (Asked::Reject, Some(reply)),
        Decision::Defer(reply) => (Asked::Defer, Some(reply)),
        Decision::Quarantine => (Asked::Quarantine, None),
        Decision::Accept => (Asked::Accept, None),
    }
}

/// The results without those of the checks that have nothing to do with
/// `outcome`.
fn alone(results: &Results, outcome: Outcome) -> Results {
    let results = results.clone();
    match outcome {
        Outcome::FirstLineFolded => Results {
            first_line_folded: results.first_line_folded,
            ..NOTHING
        },
        Outcome::EspRefused => Results {
            network: results.network,
            ..NOTHING
        },
        Outcome::SpfFail | Outcome::SpfLimit | Outcome::SpfTemperror => Results {
            spf: results.spf,
            ..NOTHING
        },
        Outcome::Dkim2Fail
        | Outcome::Dkim2Permerror
        | Outcome::Dkim2Untrusted
        | Outcome::Dkim2Temperror => Results {
            dkim2: results.dkim2,
            highest_signature: results.highest_signature,
            ..NOTHING
        },
        Outcome::DmarcFail
        | Outcome::DmarcTemperror
        | Outcome::DmarcThreat
        | Outcome::DmarcPermerror => Results {
            dmarc: results.dmarc,
            from_domain: results.from_domain,
            ..NOTHING
        },
        Outcome::UsersMailUnknown => Results {
            users_mail: results.users_mail,
            ..NOTHING
        },
    }
}

#[test]
fn action_120_has_the_outcome_that_decided_first() {
    let mut seen = BTreeSet::new();
    for (number, results) in (0..).zip(&combinations()) {
        let settings = operator(&actions(number));
        let picked = pick(results, &settings);
        let mut asked = Vec::new();
        for outcome in &picked.outcomes {
            let single = pick(&alone(results, *outcome), &settings);
            assert_eq!(single.outcomes, [*outcome], "{results:?}");
            asked.push((taken(&single.decision).0, *outcome));
        }
        assert!(asked.is_sorted(), "{results:?} {settings:?}");
        seen.extend(asked.iter().copied());
        let first = match asked.first() {
            Some((first, _)) => *first,
            None => Asked::Accept,
        };
        assert_eq!(taken(&picked.decision).0, first, "{results:?}");
    }
    // Eight outcomes with three actions each, three with a temporary error,
    // which is accepted or deferred, one that always defers, and two that
    // always reject.
    assert_eq!(seen.len(), 8 * 3 + 3 * 2 + 1 + 2, "{seen:?}");
}

#[test]
fn action_121_accepts_without_an_action_of_the_operator() {
    let settings = operator(&Actions {
        dkim2_temperror: TemperrorAction::Accept,
        ..Actions::default()
    });
    for results in combinations() {
        let refused = results.network == Network::OtherMailRefused || results.first_line_folded;
        if !refused && results.users_mail != UsersMail::Unknown {
            let picked = pick(&results, &settings);
            assert_eq!(picked.decision, Decision::Accept, "{results:?}");
        }
    }
}

#[test]
fn action_122_lets_an_spf_fail_through_only_with_a_reason() {
    let arranged = highest_signatures().swap_remove(2);
    let own = highest_signatures().swap_remove(1);
    for (number, results) in (0..).zip(&combinations()) {
        let mut actions = actions(number);
        actions.spf_fail = Action::Reject;
        let picked = pick(results, &operator(&actions));
        let through = matches!(picked.decision, Decision::Accept | Decision::Quarantine);
        if results.spf != Spf::Fail || !through {
            continue;
        }
        let proven = match &results.dkim2 {
            Dkim2::Pass => results.highest_signature == own,
            Dkim2::Localpass(recipes) => {
                results.highest_signature == own && *recipes == [Some(domain("trusted.test"))]
            }
            Dkim2::AwaitingSignature(_) => results.highest_signature == arranged,
            _ => false,
        };
        let reason = proven || results.users_mail == UsersMail::Yes;
        assert!(reason, "{results:?} {actions:?}");
    }
}

#[test]
fn action_111_has_a_reply_of_the_right_class() {
    for (number, results) in (0..).zip(&combinations()) {
        let picked = pick(results, &operator(&actions(number)));
        let (code, class, reply) = match taken(&picked.decision) {
            (Asked::Reject, Some(reply)) if results.first_line_folded => (550, "5.6.0", reply),
            (Asked::Reject, Some(reply)) => (550, "5.7.", reply),
            (Asked::Defer, Some(reply)) => (451, "4.", reply),
            (Asked::Quarantine | Asked::Accept, None) => continue,
            other => panic!("{other:?}"),
        };
        assert_eq!(reply.code(), code);
        assert!(reply.enhanced_code().starts_with(class), "{reply:?}");
        for character in reply.text().chars() {
            assert!(matches!(character, ' '..='~'), "{reply:?}");
        }
    }
}
