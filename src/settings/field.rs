//! The names of the milter's own header fields, which the operator can choose.

use std::error::Error;
use std::fmt::{self, Display, Formatter};

/// The most characters of a field name (ADR 0034).
const NAME_LIMIT: usize = 64;

/// The name of a header field of the milter (CFG-007).
#[derive(Debug, Clone)]
pub struct FieldName(String);

impl FieldName {
    /// Checks a name that the operator has set.
    pub fn new(name: &str) -> Result<FieldName, InvalidFieldName> {
        if !name.starts_with("X-") {
            return Err(InvalidFieldName::Beginning);
        }
        for character in name.chars() {
            // RFC 5322 §2.2
            if !matches!(character, '!'..='9' | ';'..='~') {
                return Err(InvalidFieldName::Character(character));
            }
        }
        if name == "X-" {
            return Err(InvalidFieldName::TooShort);
        }
        if name.len() > NAME_LIMIT {
            return Err(InvalidFieldName::TooLong);
        }
        Ok(FieldName(name.to_owned()))
    }

    /// The name, as the operator wrote it.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether a header field with the name `name` is this one. Small and
    /// capital letters count as equal (RFC 5322 §1.2.2).
    pub fn names(&self, name: &[u8]) -> bool {
        self.0.as_bytes().eq_ignore_ascii_case(name)
    }
}

/// Why a text can't be a [`FieldName`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidFieldName {
    /// It doesn't begin with `X-`.
    Beginning,
    /// It has this character, which isn't allowed.
    Character(char),
    /// Nothing follows the `X-`.
    TooShort,
    /// It has more than 64 characters.
    TooLong,
}

impl Display for InvalidFieldName {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            InvalidFieldName::Beginning => formatter.write_str("it doesn't begin with \"X-\""),
            InvalidFieldName::Character(character) => {
                write!(formatter, "it can't have the character {character:?}")
            }
            InvalidFieldName::TooShort => formatter.write_str("nothing follows the \"X-\""),
            InvalidFieldName::TooLong => {
                write!(formatter, "it has more than {NAME_LIMIT} characters")
            }
        }
    }
}

impl Error for InvalidFieldName {}

/// The names of the two fields that carry something from one milter to the
/// other (CFG-007). They are always different.
#[derive(Debug, Clone)]
pub struct FieldNames {
    assaytrum_id: FieldName,
    assaytrum_sign: FieldName,
}

impl FieldNames {
    /// Takes the two names that the operator has set, or gives `None` when both
    /// name the same field.
    pub fn new(assaytrum_id: FieldName, assaytrum_sign: FieldName) -> Option<FieldNames> {
        if assaytrum_id.names(assaytrum_sign.0.as_bytes()) {
            return None;
        }
        Some(FieldNames {
            assaytrum_id,
            assaytrum_sign,
        })
    }

    /// The name of the field that carries the Assaytrum ID (ORG-005).
    pub fn assaytrum_id(&self) -> &FieldName {
        &self.assaytrum_id
    }

    /// The name of the field that marks a message for signing (SIG-028).
    pub fn assaytrum_sign(&self) -> &FieldName {
        &self.assaytrum_sign
    }
}

impl Default for FieldNames {
    /// The names that the milters use unless the operator sets others
    /// (CFG-007).
    fn default() -> FieldNames {
        FieldNames {
            assaytrum_id: FieldName("X-Assaytrum-ID".to_owned()),
            assaytrum_sign: FieldName("X-Assaytrum-Sign".to_owned()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FieldName, FieldNames, InvalidFieldName};

    #[test]
    fn verifier_095_checks_a_field_name() {
        let longest = format!("X-{}", "a".repeat(62));
        for name in ["X-a", "X-Void-ID", &longest] {
            assert_eq!(FieldName::new(name).unwrap().as_str(), name);
        }
        let too_long = format!("{longest}a");
        for (name, error) in [
            ("X-", InvalidFieldName::TooShort),
            (&too_long, InvalidFieldName::TooLong),
            ("Void-ID", InvalidFieldName::Beginning),
            ("x-Void-ID", InvalidFieldName::Beginning),
            ("X-Void ID", InvalidFieldName::Character(' ')),
            ("X-Void:ID", InvalidFieldName::Character(':')),
            ("X-Vöid", InvalidFieldName::Character('ö')),
        ] {
            assert_eq!(FieldName::new(name).unwrap_err(), error, "{name}");
        }
    }

    #[test]
    fn verifier_095_says_what_is_wrong() {
        for (name, text) in [
            ("Void", "it doesn't begin with \"X-\""),
            ("X-a\n", "it can't have the character '\\n'"),
            ("X-", "nothing follows the \"X-\""),
            (&"X-a".repeat(22), "it has more than 64 characters"),
        ] {
            assert_eq!(FieldName::new(name).unwrap_err().to_string(), text);
        }
    }

    #[test]
    fn verifier_097_takes_no_name_twice() {
        for (sign, different) in [("X-Void", false), ("X-VOID", false), ("X-Void-2", true)] {
            let id = FieldName::new("X-Void").unwrap();
            let names = FieldNames::new(id, FieldName::new(sign).unwrap());
            assert_eq!(names.is_some(), different, "{sign}");
        }
    }
}
