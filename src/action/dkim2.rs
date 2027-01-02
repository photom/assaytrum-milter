//! What DKIM2 says, and what the operator wants to happen then (ACT-001,
//! ACT-004, ACT-005, ACT-011).

use super::{Asked, Outcome, Results, exemption};
use crate::settings::{Domain, TemperrorAction, Verifier};
use assaytrum::{CheckResults, Dkim2Reason, Dkim2State};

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

/// What the result of DKIM2 asks for.
pub(super) fn asked(results: &Results, settings: &Verifier) -> Option<(Asked, Outcome)> {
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
pub(super) fn all_trusted(recipes: &[Option<Domain>], settings: &Verifier) -> bool {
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
    use crate::action::checked::{self, TIME};
    use crate::action::tests::domain;
    use crate::settings::Domain;
    use assaytrum::{
        BodyRevision, Dkim2Signer, Dkim2Signing, Kind, MemorySigner, Revision, Signing,
        SigningOptions, SigningOutcome, VerificationTime,
    };

    /// The example key of RFC 8463 Appendix A.1.
    const KEY: [u8; 32] = [
        0x9d, 0x61, 0xb1, 0x9d, 0xef, 0xfd, 0x5a, 0x60, 0xba, 0x84, 0x4a, 0xf4, 0x92, 0xec, 0x2c,
        0xc4, 0x44, 0x49, 0xc5, 0x69, 0x7b, 0x32, 0x69, 0x19, 0x70, 0x3b, 0xac, 0x03, 0x1c, 0xae,
        0x7f, 0x60,
    ];

    /// Its key record, at the name for the selector `sel` of `sender.test`.
    const KEY_RECORD: &str = "sel._domainkey.sender.test. TXT \
        \"k=ed25519; p=11qYAYKxCrfVS/7TyWQHOg7hcvPapiMlrwIaaPcHURo=\"";

    /// The message, without a signature.
    const MESSAGE: &str = "From: alice@sender.test\r\n\r\nHi.\r\n";

    /// The message with a DKIM2 signature of `sender.test`. An empty `nd`
    /// stands for none, and the signature can have a null body recipe.
    fn signed(nd: &str, null_recipe: bool) -> String {
        let mut keys = MemorySigner::new();
        let statement = keys.add_ed25519_key(&KEY).unwrap();
        let signer = Dkim2Signer::new(b"sel".to_vec(), statement);
        let mut dkim2 = Dkim2Signing::new("sender.test".to_owned(), vec![vec![signer]]);
        if nd.is_empty() {
            dkim2.mail_from = Some(b"<alice@sender.test>".to_vec());
            dkim2.rcpt_to = vec![b"<bob@void.test>".to_vec()];
        } else {
            dkim2.next_domain = Some(nd.to_owned());
        }
        if null_recipe {
            let mut revision = Revision::default();
            revision.body = Some(BodyRevision::NullRecipe);
            dkim2.revision = Some(revision);
        }
        let time = VerificationTime::from_unix_seconds(TIME).unwrap();
        let mut options = SigningOptions::new(time);
        options.dkim2 = Some(dkim2);
        let mut signing = Signing::new(options).unwrap();
        signing.whole_message(MESSAGE.as_bytes()).unwrap();
        for request in signing.take_requests() {
            let signature = keys.sign_now(&request, None);
            signing.answer(request.id, signature).unwrap();
        }
        let outcome = signing.take_results().unwrap().dkim2;
        let Some(SigningOutcome::Written(fields)) = outcome else {
            panic!("{outcome:?}");
        };
        let mut message = String::new();
        for field in fields {
            let value = str::from_utf8(field.value()).unwrap();
            message += &format!("{}:{value}\r\n", field.name());
        }
        message + MESSAGE
    }

    /// The result of DKIM2 for a message, for a caller that signs as
    /// `void.test` and takes this many header fields.
    fn read(message: &str, header_fields: u32) -> Dkim2 {
        let mut options = checked::options(&[Kind::Dkim2], 512);
        options.limits.header_field_count = header_fields;
        options.dkim2_next_domains.push("void.test".to_owned());
        Dkim2::from(&checked::check(options, message, KEY_RECORD))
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
}
