//! A message on its way through the verifier milter.

use super::from_fields::FromFields;
use super::{CheckStopped, Deletion, Deletions, FIELD_FORM, RunningCheck, users_mail};
use crate::action::{self, Decision, Network, Picked, Results, UsersMail};
use crate::settings::{Domain, Verifier};
use assaytrum::{
    AuthenticationResults, AuthservId, CheckOptions, CheckResults, Envelope, HeaderFieldOut, Level,
    Resolver, VerificationTime,
};
use std::sync::Arc;

/// A message from outside, which the verifier milter checks while it arrives.
///
/// Each step has to run inside a Tokio runtime, as for [`RunningCheck`].
pub struct Message<R> {
    settings: Arc<Verifier>,
    check: RunningCheck<R>,
    network: Network,
    from_fields: FromFields,
    deletions: Deletions,
    /// Whether the transaction has more than one RCPT TO.
    several_recipients: bool,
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
    /// The From domain, or `None` when the From fields give no single one.
    pub from_domain: Option<Domain>,
    /// Whether the message is users' mail (OUT-002).
    pub users_mail: UsersMail,
    /// The changes of its header fields, or `None` when the message is rejected
    /// or deferred.
    pub changes: Option<HeaderChanges>,
}

/// What the verifier milter changes in the header section of a message that it
/// accepts or quarantines.
#[derive(Debug, Clone)]
pub struct HeaderChanges {
    /// The fields to delete, in this order, and before a new field is added.
    pub deletions: Vec<Deletion>,
    /// The new Authentication-Results field, which goes to the top (VFY-003).
    pub authentication_results: HeaderFieldOut,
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
        let network = match envelope.client_ip {
            Some(address) if settings.refused_networks.contain(address) => {
                Network::OtherMailRefused
            }
            Some(_) | None => Network::Other,
        };
        let several_recipients = envelope.rcpt_to.len() > 1;
        let check = RunningCheck::new(options(&settings, time), envelope, resolver)?;
        let from_fields = FromFields::new(&settings.limits);
        let deletions = Deletions::new(&settings.authserv_id, &settings.field_names);
        Ok(Some(Message {
            settings,
            check,
            network,
            from_fields,
            deletions,
            several_recipients,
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
        self.from_fields.add(name, value);
        self.deletions.add(name, value);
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

    /// Ends the message, picks the action for it, and finds the changes of its
    /// header fields.
    pub async fn finish(self) -> Result<CheckedMessage, CheckStopped> {
        let results = self.check.finish().await?;
        // assaytrum sees no header section when only SPF is on.
        let first_line_folded = match (results.first_line_folded, self.first_line_folded) {
            (Some(folded), _) | (None, Some(folded)) => folded,
            (None, None) => false,
        };
        let from_domain = self.from_fields.domain()?;
        let users_mail = match &results.dkim {
            Some(dkim) => users_mail(dkim, from_domain.as_ref(), &self.settings.users_mail),
            None => UsersMail::No,
        };
        let facts = Results::new(&results, users_mail, self.network, first_line_folded);
        let picked = action::pick(&facts, &self.settings.action);
        let changes = match &picked.decision {
            Decision::Accept | Decision::Quarantine => Some(HeaderChanges {
                deletions: self.deletions.finish(users_mail),
                authentication_results: authentication_results(
                    &results,
                    &self.settings.authserv_id,
                    self.several_recipients,
                ),
            }),
            Decision::Reject(_) | Decision::Defer(_) => None,
        };
        Ok(CheckedMessage {
            picked,
            results,
            from_domain,
            users_mail,
            changes,
        })
    }
}

/// The new Authentication-Results field. Its DKIM2 result has no comment when
/// there are several recipients, because the comment can name one of them to
/// the others (VFY-008).
fn authentication_results(
    results: &CheckResults,
    authserv_id: &AuthservId,
    several_recipients: bool,
) -> HeaderFieldOut {
    let mut shown = results.clone();
    if several_recipients && let Some(dkim2) = &mut shown.dkim2 {
        dkim2.text = None;
    }
    AuthenticationResults::generate(&shown, authserv_id, FIELD_FORM)
}

/// The options of a check with the settings of the operator.
fn options(settings: &Verifier, time: VerificationTime) -> CheckOptions {
    let mut options = CheckOptions::new(settings.checks.kinds(), time);
    options.limits = settings.limits.clone();
    options.trace_level = Level::Off;
    if let Some(mode) = settings.checks.dmarc() {
        options.dmarc_mode = mode;
    }
    for arrangement in &settings.action.arrangements {
        let name = arrangement.nd.as_str().to_owned();
        options.dkim2_next_domains.push(name);
    }
    options
}

#[cfg(test)]
mod every_message;
#[cfg(test)]
mod tests {
    use super::{CheckedMessage, Deletion, Message, options};
    use crate::action::{Dmarc, Outcome, Policy, PublishedPolicy, UsersMail};
    use crate::checked::{
        TIME, dns_answer, envelope, key_record, short, sign_dkim, sign_dkim2, split,
    };
    use crate::settings::{
        Action, ActionSettings, Actions, Arrangement, Checks, Domain, Domains, FieldName,
        FieldNames, Network, Networks, UsersMailDomains, Verifier,
    };
    use assaytrum::{
        Answer, AuthservId, DmarcMode, DmarcReason, DocumentLimits, EarlierBody, Envelope,
        FieldForm, Limits, PastedRecords, Question, Resolver, Revision, SnapshotResolver,
        VerificationTime,
    };
    use std::sync::{Arc, Mutex};

    /// The DNS of the tests, apart from the keys.
    const ZONE: &str = "sender.test. TXT \"v=spf1 ip4:192.0.2.1 ip4:198.51.100.1 -all\"\n\
        mail.sender.test. TXT \"v=spf1 ip4:192.0.2.1 ip4:198.51.100.1 -all\"\n\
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
    pub(super) fn operator(actions: Actions) -> Verifier {
        Verifier {
            checks: Checks::new(true, true, true, Some(DmarcMode::Rfc9989)).unwrap(),
            limits: Limits::default(),
            authserv_id: AuthservId::new(b"mx.void.test").unwrap(),
            field_names: FieldNames::default(),
            internal_networks: Networks::default(),
            refused_networks: Networks::default(),
            users_mail: vec![UsersMailDomains {
                dkim_domains: only("void.esp.test"),
                from_domains: only("void.test"),
            }],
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
    pub(super) fn rejecting() -> Actions {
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
        receive_with("", settings, envelope, message).await
    }

    /// The same, with more DNS records.
    async fn receive_with(
        records: &str,
        settings: Verifier,
        envelope: Envelope,
        message: &str,
    ) -> (Option<CheckedMessage>, Vec<String>) {
        let mut zone = format!("{ZONE}{records}");
        for domain in ["sender", "other", "esp", "void", "void.esp"] {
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
        let CheckedMessage {
            picked, changes, ..
        } = checked.unwrap();
        assert_eq!(short(&picked.decision), decision, "{message}");
        assert_eq!(picked.outcomes, outcomes, "{message}");
        let goes_on = matches!(decision, "accept" | "quarantine");
        assert_eq!(changes.is_some(), goes_on, "{message}");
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
            let field = field(&checked);
            let shown = [
                field.contains("; spf="),
                field.contains("; dkim="),
                field.contains("; dkim2="),
                field.contains("; dmarc="),
            ];
            assert_eq!(shown, [spf, dkim, dkim2, dmarc.is_some()], "{field}");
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

    /// Two messages with two signatures: `void.test` signs the first one, and
    /// then `other.test`, which changes its Subject field. The second one has
    /// them the other way round, without a change. DNS has the key of the
    /// signature below at the selector `below`.
    fn signed_twice(below: &str) -> [String; 2] {
        let message = MESSAGE.replace("sender", "void");
        let first = sign_dkim2(&message, "void.test", "list@other.test", None);
        let first = first.replace("sel:", below);
        let edited = first.replace("Subject: Hi", "Subject: [list] Hi");
        let form = FieldForm::default();
        let (original, lines) = (first.as_bytes(), EarlierBody::Lines);
        let revision = Revision::between(original, edited.as_bytes(), lines, form).unwrap();
        let changed = sign_dkim2(&edited, "other.test", "bob@void.test", Some(revision));
        let message = MESSAGE.replace("sender", "other");
        let first = sign_dkim2(&message, "other.test", "list@void.test", None);
        let first = first.replace("sel:", below);
        [
            changed,
            sign_dkim2(&first, "void.test", "bob@void.test", None),
        ]
    }

    #[tokio::test]
    async fn verifier_050_and_051_look_at_the_highest_signature() {
        let [changed, forwarded] = signed_twice("sel:");
        let outcomes = [Outcome::SpfFail];
        let from = "alice@other.test";
        check(rejecting(), from, &changed, "550 5.7.23", &outcomes).await;
        check(rejecting(), "alice@void.test", &forwarded, "accept", &[]).await;
    }

    #[tokio::test]
    async fn verifier_052_defers_only_what_can_still_pass() {
        let [changed, forwarded] = signed_twice("timeout:");
        let outcomes = [Outcome::SpfFail, Outcome::Dkim2Temperror];
        let from = "alice@other.test";
        check(rejecting(), from, &changed, "550 5.7.23", &outcomes).await;
        let outcomes = [Outcome::Dkim2Temperror];
        let from = "alice@void.test";
        check(rejecting(), from, &forwarded, "451 4.7.5", &outcomes).await;
    }

    /// A message that the ESP forwards under the arrangement.
    fn arranged() -> String {
        let first = sign_dkim2(MESSAGE, "sender.test", "alice@esp.test", None);
        sign_dkim2(&first, "esp.test", "void.test", None)
    }

    #[tokio::test]
    async fn verifier_053_accepts_a_message_under_the_arrangement() {
        let arranged = arranged();
        check(rejecting(), "alice@esp.test", &arranged, "accept", &[]).await;
        // Signing refuses a signature that `nd=` doesn't name.
        let other = arranged.replace("nd=void.test", "nd=other.test");
        let above = sign_dkim2(&other, "other.test", "bob@void.test", None);
        let above = above.replace("nd=other.test", "nd=void.test");
        let outcomes = [Outcome::SpfFail, Outcome::Dkim2Fail, Outcome::DmarcFail];
        let from = "alice@other.test";
        check(rejecting(), from, &above, "550 5.7.26", &outcomes).await;
    }

    /// A message from this address with a DKIM signature of `void.esp.test`. DNS
    /// has the key at the selector `sel`.
    fn from_user(from: &str, selector: &str) -> String {
        let message = MESSAGE.replace("alice@sender.test", from);
        sign_dkim(&message, "void.esp.test", selector)
    }

    /// Checks a message that fails SPF. When it isn't users' mail, it also fails
    /// DMARC under `p=reject`, if its From domain is `void.test`.
    async fn check_user(settings: Verifier, message: &str, decision: &str, outcomes: &[Outcome]) {
        let key = key_record("testing._domainkey.void.esp.test");
        let mut records = key.replace("; p=", "; t=y; p=");
        records += "_dmarc.void.test. TXT \"v=DMARC1; p=reject\"\n";
        let mut envelope = envelope();
        envelope.mail_from = Some(b"<alice@other.test>".to_vec());
        let (checked, _) = receive_with(&records, settings, envelope, message).await;
        let picked = checked.unwrap().picked;
        assert_eq!(short(&picked.decision), decision, "{message}");
        assert_eq!(picked.outcomes, outcomes, "{message}");
    }

    #[tokio::test]
    async fn verifier_060_and_061_apply_no_action_to_users_mail() {
        for from in ["alice@void.test", "alice@news.void.test"] {
            let message = from_user(from, "sel");
            check_user(operator(rejecting()), &message, "accept", &[]).await;
        }
        let outcomes = [Outcome::SpfFail, Outcome::DmarcFail];
        let message = from_user("bob@sender.test", "sel");
        check_user(operator(rejecting()), &message, "550 5.7.26", &outcomes).await;
    }

    #[tokio::test]
    async fn verifier_069_reads_the_from_field_with_the_limits_of_the_operator() {
        let from = format!("{}{} alice@void.test", "(".repeat(20), ")".repeat(20));
        let message = from_user(&from, "sel");
        let mut settings = operator(rejecting());
        settings.limits.comment_depth = 20;
        check_user(settings, &message, "accept", &[]).await;
    }

    #[tokio::test]
    async fn verifier_064_defers_what_may_be_users_mail() {
        let message = from_user("alice@void.test", "timeout");
        let outcomes = [Outcome::UsersMailUnknown];
        check_user(operator(rejecting()), &message, "451 4.7.5", &outcomes).await;
    }

    #[tokio::test]
    async fn verifier_065_and_068_need_a_single_from_domain() {
        let (alice, bob) = ("alice@void.test", "bob@sender.test");
        for message in [
            format!("FROM: {bob}\r\n{}", from_user(alice, "sel")),
            format!("From: {alice}\r\n{}", from_user(bob, "sel")),
            from_user("alice@void.test\nX-Other: a", "sel"),
        ] {
            let outcomes = [Outcome::SpfFail, Outcome::DmarcThreat];
            check_user(operator(rejecting()), &message, "550 5.7.26", &outcomes).await;
        }
    }

    #[tokio::test]
    async fn verifier_066_recognizes_users_mail_without_dmarc() {
        let mut settings = operator(rejecting());
        settings.checks = Checks::new(true, true, true, None).unwrap();
        for from in ["alice@void.test", "Alice\r\n <alice@void.test>"] {
            let message = from_user(from, "sel");
            check_user(settings.clone(), &message, "accept", &[]).await;
        }
    }

    /// An operator that refuses other mail of the ESP from this network.
    fn refusing(network: &str) -> Verifier {
        let mut settings = operator(rejecting());
        let network = Network::new(network).unwrap();
        settings.refused_networks.insert(network);
        settings
    }

    #[tokio::test]
    async fn verifier_070_refuses_other_mail_of_the_esp() {
        for (address, decision, outcomes) in [
            ("192.0.2.1", "550 5.7.1", &[Outcome::EspRefused][..]),
            ("198.51.100.1", "accept", &[]),
        ] {
            let mut envelope = envelope();
            envelope.client_ip = Some(address.parse().unwrap());
            let settings = refusing("192.0.2.0/24");
            let (checked, _) = receive(settings, envelope, &signed()).await;
            let picked = checked.unwrap().picked;
            assert_eq!(short(&picked.decision), decision);
            assert_eq!(picked.outcomes, outcomes);
        }
    }

    #[tokio::test]
    async fn verifier_031_and_071_accept_expected_mail_of_the_esp() {
        for message in [
            from_user("alice@void.test", "testing"),
            from_user("alice@void.test", "sel"),
            arranged(),
        ] {
            check_user(refusing("192.0.2.0/24"), &message, "accept", &[]).await;
        }
    }

    #[tokio::test]
    async fn verifier_072_checks_no_mail_from_an_internal_network() {
        let mut settings = refusing("192.0.2.0/24");
        settings
            .internal_networks
            .insert(Network::new("192.0.2.1").unwrap());
        let (checked, _) = receive(settings, envelope(), &signed()).await;
        assert!(checked.is_none());
    }

    /// The new Authentication-Results field of a message, without its folds.
    fn field(checked: &Option<CheckedMessage>) -> String {
        let changes = checked.as_ref().unwrap().changes.as_ref().unwrap();
        let field = &changes.authentication_results;
        assert_eq!(field.name(), "Authentication-Results");
        let value = str::from_utf8(field.value()).unwrap();
        assert!(!value.contains('\r'));
        value.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// The fields to delete from a message, as their names and numbers.
    fn deleted(checked: &Option<CheckedMessage>) -> Vec<String> {
        let changes = checked.as_ref().unwrap().changes.as_ref().unwrap();
        let mut deleted = Vec::new();
        for Deletion { name, number } in &changes.deletions {
            deleted.push(format!("{name} {number}"));
        }
        deleted
    }

    #[tokio::test]
    async fn verifier_040_adds_one_field_with_all_results() {
        let message = sign_dkim(MESSAGE, "sender.test", "sel");
        let message = sign_dkim2(&message, "sender.test", "bob@void.test", None);
        let (checked, _) = receive(operator(rejecting()), envelope(), &message).await;
        let field = field(&checked);
        let mut results = Vec::new();
        for result in field.split("; ") {
            results.push(result.split(' ').next().unwrap());
        }
        let expected = "mx.void.test spf=pass spf=pass dkim=pass dkim2=pass dmarc=pass";
        assert_eq!(results.join(" "), expected);
        assert!(field.contains("smtp.helo=mail.sender.test;"), "{field}");
        assert!(field.contains("smtp.mailfrom=sender.test;"), "{field}");
        assert!(deleted(&checked).is_empty());
    }

    /// The RCPT TO of a transaction with these recipients.
    fn rcpt_to(recipients: &str) -> Vec<Vec<u8>> {
        let mut rcpt_to = Vec::new();
        for recipient in recipients.split(' ') {
            rcpt_to.push(format!("<{recipient}>").into_bytes());
        }
        rcpt_to
    }

    #[tokio::test]
    async fn verifier_001_to_003_hide_the_recipients_from_each_other() {
        let hidden = "(FAIL: DKIM2-Signature i=1 RCPT TO <hidden@void.test> did not match)";
        let valid = sign_dkim2(MESSAGE, "sender.test", "alice@void.test", None);
        let both = "alice@void.test hidden@void.test";
        let changed = sign_dkim2(MESSAGE, "sender.test", both, None).replace("Hi.", "Ho.");
        for (message, recipients, comment) in [
            (&valid, "hidden@void.test", hidden),
            (&valid, both, "reason="),
            (&changed, both, "reason="),
        ] {
            let mut envelope = envelope();
            envelope.rcpt_to = rcpt_to(recipients);
            let settings = operator(Actions::default());
            let (checked, _) = receive(settings, envelope, message).await;
            let field = field(&checked);
            assert!(field.contains(&format!("dkim2=fail {comment}")), "{field}");
            assert_eq!(field.contains("hidden"), comment == hidden);
            // The log has the reason in any case.
            assert!(checked.unwrap().results.dkim2.unwrap().text.is_some());
        }
    }

    #[tokio::test]
    async fn verifier_014_and_016_delete_forged_fields() {
        let added = "Authentication-Results: mx.void.test; dmarc=pass\r\nX-Assaytrum-Sign: yes\r\n";
        let message = sign_dkim(&format!("{added}{MESSAGE}"), "sender.test", "sel");
        assert!(message.contains(":authentication-results;"), "{message}");
        let (checked, _) = receive(operator(rejecting()), envelope(), &message).await;
        assert!(field(&checked).contains("dkim=pass"));
        let forged = ["Authentication-Results 1", "X-Assaytrum-Sign 1"];
        assert_eq!(deleted(&checked), forged);
        let message = format!("{added}{}", from_user("alice@void.test", "sel"));
        let (checked, _) = receive(operator(rejecting()), envelope(), &message).await;
        assert_eq!(deleted(&checked), ["Authentication-Results 1"]);
    }

    #[tokio::test]
    async fn verifier_030_names_the_test_mode_of_a_key() {
        let message = sign_dkim(MESSAGE, "sender.test", "testing");
        let record = key_record("testing._domainkey.sender.test").replace("; p=", "; t=y; p=");
        let mut envelope = envelope();
        envelope.mail_from = Some(b"<alice@other.test>".to_vec());
        let mut actions = rejecting();
        actions.spf_fail = Action::Accept;
        let (checked, _) = receive_with(&record, operator(actions), envelope, &message).await;
        let field = field(&checked);
        for result in [
            "dkim=pass (key in test mode)",
            "(pass rests on testing keys)",
        ] {
            assert!(field.contains(result), "{field}");
        }
    }

    #[tokio::test]
    async fn verifier_102_keeps_what_the_log_needs() {
        let policy = "_dmarc.other.test. TXT \"v=DMARC1; p=reject; t=y\"\n";
        let message = MESSAGE.replace("sender", "other");
        let settings = operator(rejecting());
        let (checked, _) = receive_with(policy, settings, envelope(), &message).await;
        let CheckedMessage {
            picked, results, ..
        } = checked.unwrap();
        assert_eq!(short(&picked.decision), "accept");
        assert_eq!(picked.outcomes, [Outcome::DmarcFail]);
        let (policy, test_mode) = (Policy::Reject, true);
        let published = PublishedPolicy { policy, test_mode };
        assert_eq!(Dmarc::from(&results), Dmarc::Fail(published));
        let reason = results.dmarc.unwrap().reason;
        assert_eq!(reason, DmarcReason::NoAlignedPass);
    }

    #[tokio::test]
    async fn verifier_104_keeps_whose_mail_it_is() {
        let mut settings = operator(rejecting());
        settings.checks = Checks::new(true, true, true, None).unwrap();
        let message = from_user("alice@void.test", "sel");
        let (checked, _) = receive(settings.clone(), envelope(), &message).await;
        let checked = checked.unwrap();
        assert_eq!(checked.from_domain.unwrap().as_str(), "void.test");
        assert_eq!(checked.users_mail, UsersMail::Yes);
        let message = format!("From: bob@sender.test\r\n{message}");
        let (checked, _) = receive(settings, envelope(), &message).await;
        let checked = checked.unwrap();
        assert!(checked.from_domain.is_none());
        assert_eq!(checked.users_mail, UsersMail::No);
    }

    #[tokio::test]
    async fn verifier_085_changes_a_quarantined_message() {
        let mut actions = rejecting();
        actions.spf_fail = Action::Quarantine;
        let message = MESSAGE.replace("sender", "other");
        let outcomes = [Outcome::SpfFail];
        check(
            actions,
            "alice@other.test",
            &message,
            "quarantine",
            &outcomes,
        )
        .await;
    }

    #[tokio::test]
    async fn verifier_091_takes_the_field_names_of_the_operator() {
        let mut settings = operator(rejecting());
        let [id, sign] = ["X-Void-ID", "X-Void-Sign"];
        let (id, sign) = (FieldName::new(id).unwrap(), FieldName::new(sign).unwrap());
        settings.field_names = FieldNames::new(id, sign).unwrap();
        let message = format!("X-Assaytrum-ID: a\r\nX-Void-ID: a\r\nX-Void-Sign: a\r\n{MESSAGE}");
        let (checked, _) = receive(settings, envelope(), &message).await;
        assert_eq!(deleted(&checked), ["X-Void-ID 1", "X-Void-Sign 1"]);
    }
}
