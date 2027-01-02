//! What DKIM2 says, and what the operator wants to happen then (ACT-001,
//! ACT-004, ACT-005, ACT-011).

use super::{Asked, HighestSignature, Outcome, Results, exemption};
use crate::settings::{ActionSettings, Domain, TemperrorAction};
use assaytrum::{CheckResults, Dkim2Next, Dkim2Reason, Dkim2State};

/// The result of DKIM2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dkim2 {
    /// PASS.
    Pass,
    /// LOCALPASS, with the signing domain of each null body recipe. `None`
    /// stands for a name without a lookup form, which no operator can trust.
    Localpass(Vec<Option<Domain>>),
    /// FAIL, only because the signature is missing that `nd=` of the highest
    /// one announces. It has the null body recipes too.
    AwaitingSignature(Vec<Option<Domain>>),
    /// FAIL for any other reason.
    Fail,
    /// PERMERROR.
    Permerror,
    /// TEMPERROR.
    Temperror,
    /// A result without an outcome, or the check is turned off.
    Other,
}

impl From<&CheckResults> for Dkim2 {
    fn from(checked: &CheckResults) -> Dkim2 {
        let Some(result) = &checked.dkim2 else {
            return Dkim2::Other;
        };
        let mut recipes = Vec::new();
        for recipe in &result.null_recipes {
            recipes.push(Domain::from_result(&recipe.domain));
        }
        match (result.state, &result.reason) {
            (Dkim2State::Pass, _) => Dkim2::Pass,
            (Dkim2State::Localpass, _) => Dkim2::Localpass(recipes),
            (Dkim2State::Fail, Dkim2Reason::AwaitingSignature { .. }) => {
                Dkim2::AwaitingSignature(recipes)
            }
            (Dkim2State::Fail, _) => Dkim2::Fail,
            (Dkim2State::Permerror, _) => Dkim2::Permerror,
            (Dkim2State::Temperror, _) => Dkim2::Temperror,
            (Dkim2State::None, _) => Dkim2::Other,
        }
    }
}

/// The DKIM2 signature with the highest `i=`. A domain that can't be compared
/// counts as missing, because the operator can't have set it.
pub(super) fn highest_signature(checked: &CheckResults) -> Option<HighestSignature> {
    let highest = checked.dkim2.as_ref()?.highest_signature.as_ref()?;
    let nd = match &highest.next {
        Dkim2Next::Domain(domain) => Domain::from_result(domain),
        Dkim2Next::Recipients(_) => None,
    };
    Some(HighestSignature {
        domain: Domain::from_result(&highest.domain)?,
        nd,
    })
}

/// What the result of DKIM2 asks for.
pub(super) fn asked(results: &Results, settings: &ActionSettings) -> Option<(Asked, Outcome)> {
    let actions = &settings.actions;
    let fail = Some((actions.dkim2_fail.into(), Outcome::Dkim2Fail));
    match &results.dkim2 {
        Dkim2::AwaitingSignature(_) if !exemption::is_arranged(results, settings) => fail,
        Dkim2::Localpass(recipes) | Dkim2::AwaitingSignature(recipes) => {
            if all_trusted(recipes, settings) {
                return None;
            }
            let asked = actions.dkim2_untrusted_localpass.into();
            Some((asked, Outcome::Dkim2Untrusted))
        }
        Dkim2::Fail => fail,
        Dkim2::Permerror => Some((actions.dkim2_permerror.into(), Outcome::Dkim2Permerror)),
        Dkim2::Temperror => {
            let asked = match actions.dkim2_temperror {
                TemperrorAction::Defer => Asked::Defer,
                TemperrorAction::Accept => Asked::Accept,
            };
            Some((asked, Outcome::Dkim2Temperror))
        }
        Dkim2::Pass | Dkim2::Other => None,
    }
}

/// Whether each null body recipe comes from a signing domain that the operator
/// trusts. Its own signing domains always count as trusted (ACT-005).
pub(super) fn all_trusted(recipes: &[Option<Domain>], settings: &ActionSettings) -> bool {
    for recipe in recipes {
        let Some(domain) = recipe else {
            return false;
        };
        let own = settings.signing_domains.contains(domain);
        if !own && !settings.trusted_signing_domains.contains(domain) {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::Dkim2;
    use crate::action::tests::domain;
    use crate::action::{HighestSignature, Network, Results, UsersMail};
    use crate::checked::{self, key_record, sign_dkim2};
    use crate::settings::Domain;
    use assaytrum::{BodyRevision, CheckResults, Dkim2Next, Kind, Revision};

    /// The message, without a signature.
    const MESSAGE: &str = "From: alice@sender.test\r\n\r\nHi.\r\n";

    /// The message with a DKIM2 signature of `sender.test`. An empty `nd`
    /// stands for none, and the signature can have a null body recipe.
    fn signed(nd: &str, null_recipe: bool) -> String {
        let next = if nd.is_empty() { "bob@void.test" } else { nd };
        let mut revision = Revision::default();
        revision.body = Some(BodyRevision::NullRecipe);
        let revision = if null_recipe { Some(revision) } else { None };
        sign_dkim2(MESSAGE, "sender.test", next, revision)
    }

    /// The results for a message, for a caller that signs as `void.test` and
    /// takes this many header fields.
    fn check(message: &str, header_fields: u32) -> CheckResults {
        let mut options = checked::options(&[Kind::Dkim2], 512);
        options.limits.header_field_count = header_fields;
        options.dkim2_next_domains.push("void.test".to_owned());
        let mut records = key_record("sel._domainkey.sender.test");
        records += &key_record("sel._domainkey.other.test");
        checked::check(options, message, &records)
    }

    fn read(message: &str, header_fields: u32) -> Dkim2 {
        Dkim2::from(&check(message, header_fields))
    }

    #[test]
    fn action_002_accepts_dkim2_none_and_pass() {
        assert_eq!(read(MESSAGE, 9), Dkim2::Other);
        assert_eq!(read(&signed("", false), 9), Dkim2::Pass);
    }

    #[test]
    fn action_012_reads_fail_and_permerror() {
        let changed = signed("", false).replace("Hi.", "Ho.");
        assert_eq!(read(&changed, 9), Dkim2::Fail);
        let broken = format!("DKIM2-Signature: broken\r\n{MESSAGE}");
        assert_eq!(read(&broken, 9), Dkim2::Permerror);
        // The signed message has three header fields.
        assert_eq!(read(&signed("", false), 2), Dkim2::Permerror);
    }

    /// The signing domain of each null body recipe in the tests.
    fn recipes() -> Vec<Option<Domain>> {
        vec![Some(domain("sender.test"))]
    }

    #[test]
    fn action_021_reads_the_signing_domain_of_a_null_body_recipe() {
        let localpass = read(&signed("", true), 9);
        assert_eq!(localpass, Dkim2::Localpass(recipes()));
    }

    #[test]
    fn action_050_and_051_read_a_missing_signature() {
        let awaiting = read(&signed("void.test", false), 9);
        assert_eq!(awaiting, Dkim2::AwaitingSignature(Vec::new()));
        let awaiting = read(&signed("void.test", true), 9);
        assert_eq!(awaiting, Dkim2::AwaitingSignature(recipes()));
    }

    #[test]
    fn action_053_reads_another_failure_next_to_the_missing_signature() {
        let changed = signed("void.test", false).replace("Hi.", "Ho.");
        assert_eq!(read(&changed, 9), Dkim2::Fail);
        // This caller doesn't sign for the domain.
        let other = signed("other.test", false);
        assert_eq!(read(&other, 9), Dkim2::Fail);
    }

    #[test]
    fn action_080_reads_a_temperror() {
        let message = signed("", false).replace("sel:", "timeout:");
        assert_eq!(read(&message, 9), Dkim2::Temperror);
    }

    fn highest_signature(checked: &CheckResults) -> Option<HighestSignature> {
        Results::new(checked, UsersMail::No, Network::Other, false).highest_signature
    }

    #[test]
    fn action_064_reads_the_highest_signature() {
        let mut expected = HighestSignature {
            domain: domain("sender.test"),
            nd: None,
        };
        let message = MESSAGE.replace("sender", "other");
        let first = sign_dkim2(&message, "other.test", "alice@sender.test", None);
        let unknown = first.replace("sel:", "timeout:");
        for (first, result) in [(first, Dkim2::Pass), (unknown, Dkim2::Temperror)] {
            let message = sign_dkim2(&first, "sender.test", "bob@void.test", None);
            let checked = check(&message, 9);
            assert_eq!(Dkim2::from(&checked), result);
            assert_eq!(highest_signature(&checked).as_ref(), Some(&expected));
        }
        expected.nd = Some(domain("void.test"));
        let checked = check(&signed("void.test", false), 9);
        assert_eq!(highest_signature(&checked), Some(expected));
    }

    #[test]
    fn action_065_has_no_signature_without_a_domain() {
        let broken = format!("DKIM2-Signature: broken\r\n{MESSAGE}");
        for message in [MESSAGE, &broken] {
            assert_eq!(highest_signature(&check(message, 9)), None);
        }
        let mut checked = check(&signed("void.test", false), 9);
        let result = checked.dkim2.as_mut().unwrap();
        let signature = result.highest_signature.as_mut().unwrap();
        signature.domain.lookup = None;
        assert_eq!(highest_signature(&checked), None);
        let mut checked = check(&signed("void.test", false), 9);
        let result = checked.dkim2.as_mut().unwrap();
        let signature = result.highest_signature.as_mut().unwrap();
        let Dkim2Next::Domain(nd) = &mut signature.next else {
            panic!("{signature:?}");
        };
        nd.lookup = None;
        assert_eq!(highest_signature(&checked).unwrap().nd, None);
        checked.dkim2 = None;
        assert_eq!(highest_signature(&checked), None);
    }
}
