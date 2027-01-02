//! The reply to a message that is rejected or deferred (ACT-017).

use super::Outcome;

/// The reply to a message that is rejected or deferred. Its text names the
/// checks behind it, or says why ACT-016 or OUT-006 refuses the message. It
/// holds nothing from the message or from DNS (ACT-017).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    code: u16,
    enhanced_code: &'static str,
    text: String,
}

impl Reply {
    /// The reply to a message that `outcome` rejects.
    pub(super) fn rejected(outcome: Outcome) -> Reply {
        let (enhanced_code, check) = code_and_check(outcome);
        Reply {
            code: 550,
            enhanced_code,
            text: format!("Message rejected because of {check}"),
        }
    }

    /// Adds the outcome of another check that also rejects the message.
    pub(super) fn add(&mut self, outcome: Outcome) {
        let (_, check) = code_and_check(outcome);
        self.enhanced_code = "5.7.26";
        self.text.push_str(" and ");
        self.text.push_str(check);
    }

    /// The reply to a message that `outcome` defers.
    pub(super) fn deferred(outcome: Outcome) -> Reply {
        let (enhanced_code, check) = code_and_check(outcome);
        Reply {
            code: 451,
            enhanced_code,
            text: format!("Temporary error in the {check} check, please try again later"),
        }
    }

    /// The reply code.
    pub fn code(&self) -> u16 {
        self.code
    }

    /// The enhanced status code (RFC 3463).
    pub fn enhanced_code(&self) -> &'static str {
        self.enhanced_code
    }

    /// The text after the two codes, in one line of printable ASCII.
    pub fn text(&self) -> &str {
        &self.text
    }
}

/// The enhanced status code of a reply for `outcome`, and the check that the
/// text names, or the reason for a refusal without a check (ACT-004, ACT-007,
/// ACT-014, ACT-016, ACT-017, OUT-003).
fn code_and_check(outcome: Outcome) -> (&'static str, &'static str) {
    match outcome {
        Outcome::FirstLineFolded => (
            "5.6.0",
            "its first header line, which begins with a space or a tab",
        ),
        Outcome::EspRefused => (
            "5.7.1",
            "its origin: this server takes only mail of its own users from this service",
        ),
        Outcome::SpfFail => ("5.7.23", "SPF"),
        Outcome::SpfLimit => ("5.7.24", "SPF"),
        Outcome::SpfTemperror => ("4.7.24", "SPF"),
        Outcome::Dkim2Fail | Outcome::Dkim2Permerror => ("5.7.20", "DKIM2"),
        Outcome::Dkim2Untrusted => ("5.7.1", "DKIM2"),
        Outcome::Dkim2Temperror => ("4.7.5", "DKIM2"),
        Outcome::DmarcFail | Outcome::DmarcThreat | Outcome::DmarcPermerror => ("5.7.1", "DMARC"),
        Outcome::DmarcTemperror => ("4.4.3", "DMARC"),
        Outcome::UsersMailUnknown => ("4.7.5", "DKIM"),
    }
}

#[cfg(test)]
mod tests {
    use super::Reply;
    use crate::action::Outcome;

    #[test]
    fn action_110_names_the_checks_and_nothing_else() {
        let origin = "its origin: this server takes only mail of its own users from this service";
        let line = "its first header line, which begins with a space or a tab";
        let rejected: [(&[Outcome], &str); 13] = [
            (&[Outcome::FirstLineFolded], line),
            (&[Outcome::EspRefused], origin),
            (&[Outcome::SpfFail], "SPF"),
            (&[Outcome::SpfLimit], "SPF"),
            (&[Outcome::Dkim2Fail], "DKIM2"),
            (&[Outcome::Dkim2Permerror], "DKIM2"),
            (&[Outcome::Dkim2Untrusted], "DKIM2"),
            (&[Outcome::DmarcFail], "DMARC"),
            (&[Outcome::DmarcThreat], "DMARC"),
            (&[Outcome::DmarcPermerror], "DMARC"),
            (&[Outcome::SpfFail, Outcome::Dkim2Fail], "SPF and DKIM2"),
            (&[Outcome::SpfFail, Outcome::DmarcFail], "SPF and DMARC"),
            (
                &[Outcome::SpfFail, Outcome::Dkim2Fail, Outcome::DmarcFail],
                "SPF and DKIM2 and DMARC",
            ),
        ];
        for (outcomes, checks) in rejected {
            let mut reply = Reply::rejected(outcomes[0]);
            for outcome in &outcomes[1..] {
                reply.add(*outcome);
            }
            let text = format!("Message rejected because of {checks}");
            assert_eq!(reply.text(), text);
        }
        let deferred = [
            (Outcome::SpfTemperror, "SPF"),
            (Outcome::Dkim2Temperror, "DKIM2"),
            (Outcome::DmarcTemperror, "DMARC"),
            (Outcome::UsersMailUnknown, "DKIM"),
        ];
        for (outcome, check) in deferred {
            let text = format!("Temporary error in the {check} check, please try again later");
            assert_eq!(Reply::deferred(outcome).text(), text);
        }
    }
}
