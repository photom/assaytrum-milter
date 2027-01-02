//! Whether a message is mail that the operator's users write at a cloud ESP
//! (OUT-001 to OUT-003).

use crate::action::UsersMail;
use crate::settings::{Domain, UsersMailDomains};
use assaytrum::{DkimOutcome, DkimResult, DkimResults};

/// Whether a message with these DKIM results and this From domain is users'
/// mail. `esps` has the domains for each cloud ESP, and `from_domain` is `None`
/// when the From fields give no single domain.
pub fn users_mail(
    dkim: &DkimResults,
    from_domain: Option<&Domain>,
    esps: &[UsersMailDomains],
) -> UsersMail {
    let mut answer = UsersMail::No;
    for signature in &dkim.signatures {
        for esp in esps {
            if !is_from(esp, signature) {
                continue;
            }
            match signature.outcome {
                DkimOutcome::Success if may_use(esp, from_domain) => return UsersMail::Yes,
                // Any From domain: OUT-003 looks only at the signing domain.
                DkimOutcome::Tempfail => answer = UsersMail::Unknown,
                DkimOutcome::Success | DkimOutcome::Permfail => {}
            }
        }
    }
    answer
}

/// Whether the ESP adds signatures of this domain to users' mail.
fn is_from(esp: &UsersMailDomains, signature: &DkimResult) -> bool {
    let Some(domain) = &signature.domain else {
        return false;
    };
    match Domain::from_result(domain) {
        Some(domain) => esp.dkim_domains.contains(&domain),
        None => false,
    }
}

/// Whether the users at the ESP may use this From domain.
fn may_use(esp: &UsersMailDomains, from_domain: Option<&Domain>) -> bool {
    match from_domain {
        Some(domain) => esp.from_domains.cover(domain),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::users_mail;
    use crate::action::UsersMail;
    use crate::checked::{self, KEY, TIME, key_record, sign};
    use crate::settings::{Domain, Domains, UsersMailDomains};
    use assaytrum::{
        DkimSigning, DmarcResult, Kind, MemorySigner, SigningOptions, VerificationTime,
    };

    /// The domains of an ESP with one signing domain and one From domain.
    fn esp(dkim_domain: &str, from_domain: &str) -> UsersMailDomains {
        let mut lists = [Domains::default(), Domains::default()];
        for (list, name) in lists.iter_mut().zip([dkim_domain, from_domain]) {
            list.insert(Domain::new(name).unwrap());
        }
        let [dkim_domains, from_domains] = lists;
        UsersMailDomains {
            dkim_domains,
            from_domains,
        }
    }

    /// A message with these From fields, and a DKIM signature for each signing
    /// domain and selector.
    fn message(from: &[&str], signatures: &[(&str, &str)]) -> String {
        let mut keys = MemorySigner::new();
        let statement = keys.add_ed25519_key(&KEY).unwrap();
        let time = VerificationTime::from_unix_seconds(TIME).unwrap();
        let mut message = format!("From: {}\r\n\r\nHi.\r\n", from[0]);
        for (domain, selector) in signatures {
            let mut options = SigningOptions::new(time);
            let selector = selector.as_bytes().to_vec();
            let mut dkim = DkimSigning::new((*domain).to_owned(), selector, statement.clone());
            // Another From field doesn't break the signature then.
            dkim.oversign = Vec::new();
            options.dkim = vec![dkim];
            message = sign(&keys, options, &message);
        }
        for address in &from[1..] {
            message = format!("From: {address}\r\n{message}");
        }
        message
    }

    /// Whether the operator of the scenarios takes the message for users' mail.
    /// DNS has a key for the selector `sel` of each signing domain.
    fn read(message: &str) -> UsersMail {
        let mut zone = String::new();
        for domain in ["void.esp.test", "mail.void.esp.test", "other.esp.test"] {
            zone += &key_record(&format!("sel._domainkey.{domain}"));
        }
        let options = checked::options(&[Kind::Dkim, Kind::SpfMailFrom, Kind::Dmarc], 512);
        let results = checked::check(options, message, &zone);
        let Some(DmarcResult { author_domain, .. }) = &results.dmarc else {
            panic!("{results:?}");
        };
        let from_domain = match author_domain {
            Some(domain) => Domain::from_result(domain),
            None => None,
        };
        let esps = [
            esp("void.esp.test", "void.test"),
            esp("void.cloud.test", "brand.test"),
        ];
        users_mail(&results.dkim.unwrap(), from_domain.as_ref(), &esps)
    }

    #[test]
    fn verifier_060_recognizes_users_mail() {
        for from in ["alice@void.test", "alice@News.void.test"] {
            for domain in ["void.esp.test", "Void.ESP.test"] {
                let message = message(&[from], &[(domain, "sel")]);
                assert_eq!(read(&message), UsersMail::Yes, "{message}");
            }
        }
    }

    #[test]
    fn verifier_061_needs_both_domains_and_a_valid_signature() {
        let listed = ("void.esp.test", "sel");
        for (from, signature) in [
            ("bob@sender.test", listed),
            ("bob@notvoid.test", listed),
            ("alice@void.test", ("other.esp.test", "sel")),
            ("alice@void.test", ("mail.void.esp.test", "sel")),
        ] {
            let message = message(&[from], &[signature]);
            assert_eq!(read(&message), UsersMail::No, "{message}");
        }
        let changed = message(&["alice@void.test"], &[listed]).replace("Hi.", "Ho.");
        assert_eq!(read(&changed), UsersMail::No);
        assert_eq!(read(&message(&["alice@void.test"], &[])), UsersMail::No);
    }

    #[test]
    fn verifier_062_takes_both_domains_from_the_same_esp() {
        let message = message(&["alice@brand.test"], &[("void.esp.test", "sel")]);
        assert_eq!(read(&message), UsersMail::No);
    }

    #[test]
    fn verifier_063_needs_only_one_valid_signature() {
        let valid = ("void.esp.test", "sel");
        for other in ["none", "timeout"] {
            let other = ("void.esp.test", other);
            for signatures in [[valid, other], [other, valid]] {
                let message = message(&["alice@void.test"], &signatures);
                assert_eq!(read(&message), UsersMail::Yes, "{message}");
            }
        }
    }

    #[test]
    fn verifier_064_and_067_see_a_temporary_error() {
        for from in ["alice@void.test", "bob@sender.test"] {
            let listed = message(&[from], &[("void.esp.test", "timeout")]);
            assert_eq!(read(&listed), UsersMail::Unknown);
            let other = message(&[from], &[("other.esp.test", "timeout")]);
            assert_eq!(read(&other), UsersMail::No);
        }
    }

    #[test]
    fn verifier_065_needs_a_single_from_domain() {
        let from = ["alice@void.test", "bob@sender.test"];
        let message = message(&from, &[("void.esp.test", "sel")]);
        assert_eq!(read(&message), UsersMail::No);
    }
}
