//! The From domain of a message, which users' mail needs also when DMARC is off
//! (OUT-002).

use crate::settings::Domain;
use assaytrum::{HeaderReadError, Limits, author_domain};

/// The From fields of a message, as a header section with nothing else.
#[derive(Debug, Clone)]
pub struct FromFields {
    section: Vec<u8>,
    /// How many more bytes `section` takes.
    free: u32,
    limits: Limits,
}

impl FromFields {
    /// Starts a message with the limits of the operator. One byte more than
    /// `header_section_size` is enough for assaytrum to see that the fields are
    /// too long, so a sender can't make the milter keep more.
    pub fn new(limits: &Limits) -> FromFields {
        FromFields {
            section: Vec::new(),
            free: limits.header_section_size.saturating_add(1),
            limits: limits.clone(),
        }
    }

    /// Takes the next header field of the message as the MTA gives it, and
    /// keeps it when it is a From field.
    pub fn add(&mut self, name: &[u8], value: &[u8]) {
        if !name.eq_ignore_ascii_case(b"From") {
            return;
        }
        self.keep(b"From:");
        let mut following = value.iter().skip(1);
        for byte in value {
            let folds = matches!(following.next(), Some(b' ' | b'\t'));
            if *byte == b'\n' && folds {
                self.keep(b"\r");
            }
            self.keep(&[*byte]);
        }
        self.keep(b"\r\n");
    }

    fn keep(&mut self, bytes: &[u8]) {
        for byte in bytes {
            let Some(free) = self.free.checked_sub(1) else {
                return;
            };
            self.free = free;
            self.section.push(*byte);
        }
    }

    /// The domain that DMARC would take from these fields. Gives `None` when
    /// they name no single domain that can be compared.
    pub fn domain(&self) -> Result<Option<Domain>, HeaderReadError> {
        match author_domain(&self.section, &self.limits)? {
            Some(domain) => Ok(Domain::from_result(&domain)),
            None => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::FromFields;
    use assaytrum::Limits;

    #[test]
    fn verifier_069_keeps_no_more_than_the_limit_of_the_header_section() {
        let mut limits = Limits::default();
        limits.header_field_size = 1_000;
        limits.header_section_size = 1_000;
        let address = " alice@void.test";
        // "From:" and the CRLF take the other bytes.
        let value = format!("{}{address}", " ".repeat(1_000 - 7 - address.len()));
        let mut fields = FromFields::new(&limits);
        fields.add(b"From", value.as_bytes());
        let domain = fields.domain().unwrap().unwrap();
        assert_eq!(domain.as_str(), "void.test");
        for _ in 1..20 {
            fields.add(b"From", value.as_bytes());
        }
        assert!(fields.domain().unwrap().is_none());
        assert!(fields.section.len() <= 1_001);
    }
}
