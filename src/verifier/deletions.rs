//! The header fields that the verifier milter deletes from a message.

use crate::action::UsersMail;
use crate::settings::{FieldNames, lowercase};
use assaytrum::{AuthenticationResults, AuthservId, FieldForm, LeadingSpace, Limits, LineBreak};

const AUTHENTICATION_RESULTS: &str = "Authentication-Results";

/// A header field to delete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deletion {
    /// The name of the field.
    pub name: String,
    /// Its number among the fields with this name, counted from 1 at the top.
    pub number: u32,
}

/// Finds the header fields to delete, while the fields of a message arrive.
/// Mail from internal networks keeps all of its fields and needs none of this
/// (VFY-002).
#[derive(Debug, Clone)]
pub struct Deletions {
    authserv_id: AuthservId,
    names: FieldNames,
    results: Fields,
    ids: Fields,
    marks: Fields,
}

/// The fields of a message with the same name.
#[derive(Debug, Clone, Default)]
struct Fields {
    count: u32,
    /// The numbers of those to delete, from the lowest one up.
    deleted: Vec<u32>,
}

impl Deletions {
    /// Starts a message. `authserv_id` is the operator's own one (VFY-003).
    pub fn new(authserv_id: &AuthservId, names: &FieldNames) -> Deletions {
        Deletions {
            authserv_id: authserv_id.clone(),
            names: names.clone(),
            results: Fields::default(),
            ids: Fields::default(),
            marks: Fields::default(),
        }
    }

    /// Takes the next header field as the MTA gives it: the value has its
    /// leading space, and an LF between folded lines.
    pub fn add(&mut self, name: &[u8], value: &[u8]) {
        if name.eq_ignore_ascii_case(AUTHENTICATION_RESULTS.as_bytes()) {
            let goes = is_untrusted(value, &self.authserv_id);
            self.results.add(goes);
        } else if self.names.assaytrum_id().names(name) {
            self.ids.add(true);
        } else if self.names.assaytrum_sign().names(name) {
            self.marks.add(true);
        }
    }

    /// Gives the fields to delete, in the order in which the MTA has to get
    /// them: the highest number of a name first. Users' mail keeps its marks
    /// (SIG-030).
    pub fn finish(self, users_mail: UsersMail) -> Vec<Deletion> {
        let mut deletions = Vec::new();
        self.results.give(AUTHENTICATION_RESULTS, &mut deletions);
        let id = self.names.assaytrum_id().as_str();
        self.ids.give(id, &mut deletions);
        match users_mail {
            UsersMail::Yes => {}
            UsersMail::No | UsersMail::Unknown => {
                let sign = self.names.assaytrum_sign().as_str();
                self.marks.give(sign, &mut deletions);
            }
        }
        deletions
    }
}

impl Fields {
    fn add(&mut self, goes: bool) {
        self.count = self.count.saturating_add(1);
        if goes {
            self.deleted.push(self.count);
        }
    }

    fn give(&self, name: &str, deletions: &mut Vec<Deletion>) {
        for number in self.deleted.iter().rev() {
            deletions.push(Deletion {
                name: name.to_owned(),
                number: *number,
            });
        }
    }
}

/// Whether an Authentication-Results field from outside has to go: it has the
/// operator's authserv-id or an unknown version, or nobody can tell (VFY-009).
fn is_untrusted(value: &[u8], authserv_id: &AuthservId) -> bool {
    let form = FieldForm {
        folds: LineBreak::Lf,
        leading_space: LeadingSpace::Kept,
    };
    let limits = highest_limits();
    match AuthenticationResults::parse_version(value, form, &limits) {
        // Without a version, it is version 1 (RFC 8601 §2.2).
        Ok(None) => {}
        Ok(Some(version)) if version == "1" => {}
        Ok(Some(_)) | Err(_) => return true,
    }
    // assaytrum takes only the ASCII letters without regard to case.
    let value = lowercase(&String::from_utf8_lossy(value));
    let is_own =
        AuthenticationResults::carries_authserv_id(value.as_bytes(), form, authserv_id, &limits);
    !matches!(is_own, Ok(false))
}

/// The highest limits that assaytrum takes for a field. The text after the
/// version makes no difference (VFY-009), so a long one may not make the field
/// unreadable.
fn highest_limits() -> Limits {
    let mut limits = Limits::default();
    limits.header_field_size = 16_777_216;
    limits.header_section_size = 16_777_216;
    limits.comment_depth = 256;
    limits
}

#[cfg(test)]
mod tests {
    use super::Deletions;
    use crate::action::UsersMail;
    use crate::settings::{FieldName, FieldNames};
    use assaytrum::AuthservId;

    /// Checks which fields of a message go, as their names with their numbers,
    /// for an operator with this authserv-id.
    #[track_caller]
    fn check(authserv_id: &str, users_mail: UsersMail, fields: &[(&str, &str)], expected: &[&str]) {
        let names = FieldNames::default();
        assert_eq!(deleted(authserv_id, &names, users_mail, fields), expected);
    }

    fn deleted(
        authserv_id: &str,
        names: &FieldNames,
        users_mail: UsersMail,
        fields: &[(&str, &str)],
    ) -> Vec<String> {
        let authserv_id = AuthservId::new(authserv_id.as_bytes()).unwrap();
        let mut deletions = Deletions::new(&authserv_id, names);
        for (name, value) in fields {
            deletions.add(name.as_bytes(), format!(" {value}").as_bytes());
        }
        let mut deleted = Vec::new();
        for deletion in deletions.finish(users_mail) {
            deleted.push(format!("{} {}", deletion.name, deletion.number));
        }
        deleted
    }

    /// Checks whether an Authentication-Results field with each value goes, for
    /// the operator of the scenarios.
    #[track_caller]
    fn check_values(values: &[&str], goes: bool) {
        let expected: &[&str] = match goes {
            true => &["Authentication-Results 1"],
            false => &[],
        };
        for value in values {
            let fields = [("Authentication-Results", *value)];
            check("mx.void.test", UsersMail::No, &fields, expected);
        }
    }

    #[test]
    fn verifier_010_deletes_the_fields_with_the_own_authserv_id() {
        let fields = [
            ("Authentication-Results", "mx.void.test; dmarc=pass"),
            ("Authentication-Results", "other.test; spf=pass"),
            ("Authentication-Results", "MX.Void.TEST 1; dkim=pass"),
            ("Subject", "mx.void.test; none"),
            (
                "Authentication-Results",
                "(a comment)\n\tmx.void.test; none",
            ),
        ];
        let expected = [
            "Authentication-Results 4",
            "Authentication-Results 3",
            "Authentication-Results 1",
        ];
        check("mx.void.test", UsersMail::No, &fields, &expected);
    }

    #[test]
    fn verifier_011_compares_an_a_label_with_its_u_label() {
        let fields = [("Authentication-Results", "\"mx.例え.test\"; dmarc=pass")];
        let expected = ["Authentication-Results 1"];
        check("mx.xn--r8jz45g.test", UsersMail::No, &fields, &expected);
    }

    #[test]
    fn verifier_098_compares_capital_letters_outside_ascii() {
        let names = [
            ("mx.xn--bcher-kva.test", "\"mx.BÜCHER.test\"; dmarc=pass"),
            ("mx.xn--mxa8ab.test", "\"mx.ΣΑΣ.test\"; dmarc=pass"),
        ];
        for (authserv_id, value) in names {
            let fields = [("Authentication-Results", value)];
            let expected = ["Authentication-Results 1"];
            check(authserv_id, UsersMail::No, &fields, &expected);
        }
    }

    #[test]
    fn verifier_012_deletes_own_fields_that_break_the_grammar() {
        check_values(&["mx.void.test; ===", "mx.void.test; dkim="], true);
    }

    #[test]
    fn verifier_013_keeps_other_authserv_ids() {
        let values = [
            "mx.void.test.other.test; dmarc=pass",
            "amx.void.test; dmarc=pass",
            "void.test; dmarc=pass",
            "(a comment)\n\tother.test; dmarc=pass",
        ];
        check_values(&values, false);
    }

    #[test]
    fn verifier_014_keeps_the_mark_of_users_mail() {
        let fields = [
            ("Authentication-Results", "mx.void.test; dmarc=pass"),
            ("X-Assaytrum-Sign", "yes"),
        ];
        let expected = ["Authentication-Results 1"];
        check("mx.void.test", UsersMail::Yes, &fields, &expected);
    }

    #[test]
    fn verifier_017_deletes_fields_of_another_version() {
        let values = [
            "other.test 2; spf=pass",
            "other.test (a comment) 2; ===",
            "other.test 01; spf=pass",
        ];
        check_values(&values, true);
        check_values(&["other.test 1; spf=pass", "other.test; spf=pass"], false);
    }

    #[test]
    fn verifier_018_deletes_fields_that_nobody_can_read() {
        let values = [
            "\"mx.void.test; dmarc=pass",
            "=mx.void.test; dmarc=pass",
            "; dmarc=pass",
            "other.test (a comment 2; spf=pass",
            "other.test \r2; spf=pass",
        ];
        check_values(&values, true);
    }

    #[test]
    fn verifier_019_keeps_fields_with_an_error_after_the_version() {
        check_values(&["spf=pass smtp.mailfrom=a.test", "other.test; ==="], false);
    }

    #[test]
    fn verifier_083_deletes_each_assaytrum_id() {
        let fields = [("X-Assaytrum-ID", "mx1.a.b"), ("X-Assaytrum-ID", "")];
        let expected = ["X-Assaytrum-ID 2", "X-Assaytrum-ID 1"];
        for users_mail in [UsersMail::No, UsersMail::Yes, UsersMail::Unknown] {
            check("mx.void.test", users_mail, &fields, &expected);
        }
    }

    #[test]
    fn verifier_090_deletes_each_mark() {
        let fields = [("X-Assaytrum-Sign", "yes"), ("X-Assaytrum-Sign", "no")];
        let expected = ["X-Assaytrum-Sign 2", "X-Assaytrum-Sign 1"];
        for users_mail in [UsersMail::No, UsersMail::Unknown] {
            check("mx.void.test", users_mail, &fields, &expected);
        }
    }

    #[test]
    fn verifier_091_takes_the_names_of_the_operator() {
        let id = FieldName::new("X-Void-ID").unwrap();
        let sign = FieldName::new("X-Void-Sign").unwrap();
        let names = FieldNames::new(id, sign).unwrap();
        let fields = [
            ("X-Void-ID", "a"),
            ("X-Void-Sign", "yes"),
            ("X-Assaytrum-ID", "a"),
            ("X-Assaytrum-Sign", "yes"),
        ];
        let result = deleted("mx.void.test", &names, UsersMail::No, &fields);
        assert_eq!(result, ["X-Void-ID 1", "X-Void-Sign 1"]);
    }

    #[test]
    fn verifier_092_deletes_the_highest_number_first() {
        let (own, other) = ("mx.void.test; none", "other.test; none");
        let mut fields = Vec::new();
        for value in [own, own, other, own, other] {
            fields.push(("Authentication-Results", value));
        }
        let expected = [
            "Authentication-Results 4",
            "Authentication-Results 2",
            "Authentication-Results 1",
        ];
        check("mx.void.test", UsersMail::No, &fields, &expected);
    }

    #[test]
    fn verifier_093_compares_names_without_regard_to_case() {
        let fields = [
            ("authentication-results", "mx.void.test; none"),
            ("X-ASSAYTRUM-ID", "a"),
            ("x-assaytrum-sign", "yes"),
            ("X-Assaytrum-ID-2", "a"),
        ];
        let expected = [
            "Authentication-Results 1",
            "X-Assaytrum-ID 1",
            "X-Assaytrum-Sign 1",
        ];
        check("mx.void.test", UsersMail::No, &fields, &expected);
    }

    #[test]
    fn verifier_094_reads_the_beginning_of_a_long_field() {
        let rest = "a".repeat(70_000);
        check_values(&[&format!("mx.void.test; {rest}")], true);
        check_values(&[&format!("other.test; {rest}")], false);
    }

    #[test]
    fn verifier_096_reads_comments_to_a_depth_of_256() {
        let nested = [(256, false), (257, true)];
        for (levels, goes) in nested {
            let comment = format!("{}{}", "(".repeat(levels), ")".repeat(levels));
            check_values(&[&format!("{comment} other.test; none")], goes);
        }
    }
}
