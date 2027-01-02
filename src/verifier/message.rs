//! A message on its way through the verifier milter.

use super::{CheckStopped, RunningCheck};
use crate::action::{self, Network, Picked, Results, UsersMail};
use crate::settings::Verifier;
use assaytrum::{CheckOptions, CheckResults, Envelope, Level, Resolver, VerificationTime};
use std::sync::Arc;

/// A message from outside, which the verifier milter checks while it arrives.
///
/// Each step has to run inside a Tokio runtime, as for [`RunningCheck`].
pub struct Message<R> {
    settings: Arc<Verifier>,
    check: RunningCheck<R>,
    /// Whether the first line of the header section begins with a space or a
    /// tab. `None` before the first header field.
    first_line_folded: Option<bool>,
}

/// What the verifier milter does with a message, and the results of its checks.
#[derive(Debug, Clone)]
pub struct CheckedMessage {
    /// The action, with the outcomes that led to it.
    pub picked: Picked,
    /// The results of assaytrum.
    pub results: CheckResults,
}

impl<R: Resolver + 'static> Message<R> {
    /// Begins a message with its envelope and the time at which it arrives.
    /// Gives `None` for mail from an internal network, which the verifier
    /// milter neither checks nor changes (VFY-002).
    pub fn begin(
        settings: Arc<Verifier>,
        envelope: Envelope,
        time: VerificationTime,
        resolver: Arc<R>,
    ) -> Result<Option<Message<R>>, CheckStopped> {
        if let Some(address) = envelope.client_ip
            && settings.internal_networks.contain(address)
        {
            return Ok(None);
        }
        let check = RunningCheck::new(options(&settings, time), envelope, resolver)?;
        Ok(Some(Message {
            settings,
            check,
            first_line_folded: None,
        }))
    }

    /// Hands over the next header field, with the name and the value that the
    /// MTA gives.
    pub fn header_field(&mut self, name: &[u8], value: &[u8]) -> Result<(), CheckStopped> {
        if self.first_line_folded.is_none() {
            let folded = matches!(name.first(), Some(b' ' | b'\t'));
            self.first_line_folded = Some(folded);
        }
        self.check.header_field(name, value)
    }

    /// Ends the header fields.
    pub fn end_of_header_fields(&mut self) -> Result<(), CheckStopped> {
        self.check.end_of_header_fields()
    }

    /// Hands over the next part of the body.
    pub fn body_chunk(&mut self, chunk: &[u8]) -> Result<(), CheckStopped> {
        self.check.body_chunk(chunk)
    }

    /// Ends the message, and picks the action for it.
    pub async fn finish(self) -> Result<CheckedMessage, CheckStopped> {
        let results = self.check.finish().await?;
        // assaytrum sees no header section when only SPF is on.
        let first_line_folded = match (results.first_line_folded, self.first_line_folded) {
            (Some(folded), _) | (None, Some(folded)) => folded,
            (None, None) => false,
        };
        let (users_mail, network) = (UsersMail::No, Network::Other);
        let facts = Results::new(&results, users_mail, network, first_line_folded);
        let picked = action::pick(&facts, &self.settings.action);
        Ok(CheckedMessage { picked, results })
    }
}

/// The options of a check with the settings of the operator.
fn options(settings: &Verifier, time: VerificationTime) -> CheckOptions {
    let mut options = CheckOptions::new(settings.checks.kinds(), time);
    options.limits = settings.limits.clone();
    options.trace_level = Level::Off;
    if let Some(mode) = settings.checks.dmarc() {
        options.dmarc_mode = mode;
    }
    options
}

#[cfg(test)]
mod tests {
    use super::{CheckedMessage, Message, options};
    use crate::action::Outcome;
    use crate::checked::{TIME, dns_answer, envelope, key_record, short, sign_dkim2, split};
    use crate::settings::{
        Action, ActionSettings, Actions, Arrangement, Checks, Domain, Domains, Network, Networks,
        Verifier,
    };
    use assaytrum::{
        Answer, DmarcMode, DocumentLimits, Envelope, Limits, PastedRecords, Question, Resolver,
        SnapshotResolver, VerificationTime,
    };
    use std::sync::{Arc, Mutex};

    /// The DNS of the tests, apart from the keys.
    const ZONE: &str = "sender.test. TXT \"v=spf1 ip4:192.0.2.1 -all\"\n\
        mail.sender.test. TXT \"v=spf1 ip4:192.0.2.1 -all\"\n\
        other.test. TXT \"v=spf1 -all\"\n\
        esp.test. TXT \"v=spf1 -all\"\n\
        void.test. TXT \"v=spf1 -all\"\n\
        _dmarc.sender.test. TXT \"v=DMARC1; p=reject; pct=0\"\n";

    const MESSAGE: &str = "From: alice@sender.test\r\nSubject: Hi\r\n\r\nHi.\r\n";

    /// A resolver that notes the name in each question.
    struct Dns {
        records: SnapshotResolver,
        asked: Mutex<Vec<String>>,
    }

    impl Resolver for Dns {
        async fn resolve(&self, question: Question) -> Answer {
            let name = String::from_utf8(question.name.clone()).unwrap();
            self.asked.lock().unwrap().push(name);
            dns_answer(&self.records, &question)
        }
    }

    /// A list with one domain.
    fn only(name: &str) -> Domains {
        let mut domains = Domains::default();
        domains.insert(Domain::new(name).unwrap());
        domains
    }

    /// The operator of the scenarios, with these actions.
    fn operator(actions: Actions) -> Verifier {
        Verifier {
            checks: Checks::new(true, true, true, Some(DmarcMode::Rfc9989)).unwrap(),
            limits: Limits::default(),
            internal_networks: Networks::default(),
            action: ActionSettings {
                actions,
                signing_domains: only("void.test"),
                trusted_signing_domains: only("trusted.test"),
                arrangements: vec![Arrangement {
                    signing_domains: only("esp.test"),
                    nd: Domain::new("void.test").unwrap(),
                }],
            },
        }
    }

    /// The operator rejects on SPF `fail`, on DKIM2 FAIL, and on DMARC `fail`
    /// under `p=reject`.
    fn rejecting() -> Actions {
        Actions {
            spf_fail: Action::Reject,
            dkim2_fail: Action::Reject,
            dmarc_reject: Action::Reject,
            ..Actions::default()
        }
    }

    /// Hands the message over as an MTA does, and waits for its results. Gives
    /// the names that the milter has asked DNS for, too.
    async fn receive(
        settings: Verifier,
        envelope: Envelope,
        message: &str,
    ) -> (Option<CheckedMessage>, Vec<String>) {
        let mut zone = ZONE.to_owned();
        for domain in ["sender", "other", "esp", "void"] {
            zone += &key_record(&format!("sel._domainkey.{domain}.test"));
        }
        let records = PastedRecords::parse(&zone, &DocumentLimits::default()).unwrap();
        let dns = Arc::new(Dns {
            records: SnapshotResolver::new(records),
            asked: Mutex::default(),
        });
        let time = VerificationTime::from_unix_seconds(TIME).unwrap();
        let settings = Arc::new(settings);
        let begun = Message::begin(settings, envelope, time, Arc::clone(&dns));
        let mut checked = None;
        if let Some(mut receiving) = begun.unwrap() {
            let (fields, body) = split(message);
            for (name, value) in fields {
                let (name, value) = (name.as_bytes(), value.as_bytes());
                receiving.header_field(name, value).unwrap();
            }
            receiving.end_of_header_fields().unwrap();
            receiving.body_chunk(body.as_bytes()).unwrap();
            checked = Some(receiving.finish().await.unwrap());
        }
        let asked = std::mem::take(&mut *dns.asked.lock().unwrap());
        (checked, asked)
    }

    /// Checks the decision for a message, and its outcomes.
    async fn check(
        actions: Actions,
        from: &str,
        message: &str,
        decision: &str,
        outcomes: &[Outcome],
    ) {
        let mut envelope = envelope();
        envelope.mail_from = Some(format!("<{from}>").into_bytes());
        let (checked, _) = receive(operator(actions), envelope, message).await;
        let picked = checked.unwrap().picked;
        assert_eq!(short(&picked.decision), decision, "{message}");
        assert_eq!(picked.outcomes, outcomes, "{message}");
    }

    /// The message with a DKIM2 signature of `sender.test`, for `bob@void.test`.
    fn signed() -> String {
        sign_dkim2(MESSAGE, "sender.test", "bob@void.test", None)
    }

    #[tokio::test]
    async fn verifier_020_and_022_refuse_a_folded_first_line() {
        let unknown = signed().replace("sel:", "timeout:");
        let (line, temperror) = (Outcome::FirstLineFolded, Outcome::Dkim2Temperror);
        for (first, message, outcomes) in [
            (" ; dmarc=pass; a: b", &signed(), &[line][..]),
            ("\tx: y", &signed(), &[line]),
            (" ; dmarc=pass; a: b", &unknown, &[line, temperror]),
        ] {
            let message = format!("{first}\r\n{message}");
            let from = "alice@sender.test";
            check(Actions::default(), from, &message, "550 5.6.0", outcomes).await;
        }
    }

    #[tokio::test]
    async fn verifier_021_refuses_a_folded_first_line_with_spf_alone() {
        let mut settings = operator(Actions::default());
        settings.checks = Checks::new(true, false, false, None).unwrap();
        for (first, decision) in [
            (" a: b\r\n", "550 5.6.0"),
            ("\ta: b\r\n", "550 5.6.0"),
            ("a: b\r\n", "accept"),
        ] {
            let message = format!("{first}{MESSAGE}");
            let (checked, _) = receive(settings.clone(), envelope(), &message).await;
            assert_eq!(short(&checked.unwrap().picked.decision), decision);
        }
    }

    #[tokio::test]
    async fn verifier_042_leaves_mail_from_an_internal_network_alone() {
        let mut settings = operator(rejecting());
        settings
            .internal_networks
            .insert(Network::new("192.0.2.0/24").unwrap());
        // VERIFIER-023
        for message in [MESSAGE, " a: b\r\n\r\n"] {
            let (checked, asked) = receive(settings.clone(), envelope(), message).await;
            assert!(checked.is_none());
            assert!(asked.is_empty(), "{asked:?}");
        }
    }

    #[tokio::test]
    async fn verifier_038_checks_with_the_limits_of_the_operator() {
        let reached = [Outcome::Dkim2Permerror, Outcome::DmarcThreat];
        for (limit, outcomes) in [(4, &[][..]), (3, &reached)] {
            let mut settings = operator(Actions::default());
            settings.limits.header_field_count = limit;
            let (checked, _) = receive(settings, envelope(), &signed()).await;
            assert_eq!(checked.unwrap().picked.outcomes, outcomes);
        }
    }

    #[tokio::test]
    async fn verifier_041_runs_only_the_checks_that_are_on() {
        let dmarc = Some(DmarcMode::Rfc9989);
        for (spf, dkim, dkim2, dmarc) in [
            (true, true, true, dmarc),
            (true, true, true, None),
            (false, true, true, None),
            (true, false, true, None),
            (true, true, false, dmarc),
        ] {
            let mut settings = operator(Actions::default());
            settings.checks = Checks::new(spf, dkim, dkim2, dmarc).unwrap();
            let (checked, asked) = receive(settings, envelope(), &signed()).await;
            let results = checked.unwrap().results;
            assert_eq!(results.spf_helo.is_some(), spf);
            assert_eq!(results.spf_mail_from.is_some(), spf);
            assert_eq!(results.dkim.is_some(), dkim);
            assert_eq!(results.dkim2.is_some(), dkim2);
            assert_eq!(results.dmarc.is_some(), dmarc.is_some());
            let asked = [
                asked.contains(&"sender.test".to_owned()),
                asked.contains(&"sel._domainkey.sender.test".to_owned()),
                asked.contains(&"_dmarc.sender.test".to_owned()),
            ];
            assert_eq!(asked, [spf, dkim2, dmarc.is_some()]);
        }
    }

    #[tokio::test]
    async fn verifier_043_applies_the_chosen_rfc_to_dmarc() {
        let mut settings = operator(rejecting());
        settings.action.actions.spf_fail = Action::Accept;
        let mut envelope = envelope();
        envelope.mail_from = Some(b"<alice@other.test>".to_vec());
        let (checked, _) = receive(settings.clone(), envelope, MESSAGE).await;
        assert_eq!(short(&checked.unwrap().picked.decision), "550 5.7.1");
        // The rest of VERIFIER-043 needs the Public Suffix List.
        let mode = DmarcMode::Rfc7489;
        settings.checks = Checks::new(true, true, true, Some(mode)).unwrap();
        let time = VerificationTime::from_unix_seconds(TIME).unwrap();
        assert_eq!(options(&settings, time).dmarc_mode, mode);
    }

    #[tokio::test]
    async fn verifier_047_takes_the_helo_name_when_mail_from_is_empty() {
        let mut envelope = envelope();
        envelope.mail_from = Some(b"<>".to_vec());
        envelope.helo = Some(b"other.test".to_vec());
        let message = MESSAGE.replace("sender", "void");
        let (checked, _) = receive(operator(rejecting()), envelope, &message).await;
        let picked = checked.unwrap().picked;
        assert_eq!(short(&picked.decision), "550 5.7.23");
        assert_eq!(picked.outcomes, [Outcome::SpfFail]);
    }
}
