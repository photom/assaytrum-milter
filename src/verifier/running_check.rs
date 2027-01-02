//! A check whose DNS questions go out while the message still arrives
//! (VFY-005).

use super::FIELD_FORM;
use assaytrum::{
    Answer, Check, CheckError, CheckOptions, CheckOptionsError, CheckResults, Envelope,
    HeaderReadError, Question, QuestionId, Request, Resolver,
};
use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::sync::Arc;
use tokio::task::{JoinError, JoinSet};

/// Why a check has no results. This is an error inside the milter (FAI-001),
/// and not a temporary error of DNS, which is a part of the results.
#[derive(Debug)]
pub enum CheckStopped {
    /// assaytrum refuses the options.
    Options(CheckOptionsError),
    /// assaytrum refuses the envelope, a part of the message or an answer.
    Input(CheckError),
    /// assaytrum refuses to read the header section.
    Header(HeaderReadError),
    /// The task of a lookup ended without an answer.
    Lookup(JoinError),
    /// The check has a request that isn't a DNS question, such as the public
    /// suffix question that DMARC has only under RFC 7489 (VFY-006).
    UnknownRequest,
}

impl Display for CheckStopped {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            CheckStopped::Options(error) => write!(formatter, "the check can't begin: {error}"),
            CheckStopped::Input(error) => write!(formatter, "the check can't go on: {error}"),
            CheckStopped::Header(error) => write!(formatter, "the header can't be read: {error}"),
            CheckStopped::Lookup(error) => write!(formatter, "a lookup has no answer: {error}"),
            CheckStopped::UnknownRequest => formatter.write_str("the check has an unknown request"),
        }
    }
}

impl Error for CheckStopped {}

impl From<CheckOptionsError> for CheckStopped {
    fn from(error: CheckOptionsError) -> CheckStopped {
        CheckStopped::Options(error)
    }
}

impl From<CheckError> for CheckStopped {
    fn from(error: CheckError) -> CheckStopped {
        CheckStopped::Input(error)
    }
}

impl From<HeaderReadError> for CheckStopped {
    fn from(error: HeaderReadError) -> CheckStopped {
        CheckStopped::Header(error)
    }
}

impl From<JoinError> for CheckStopped {
    fn from(error: JoinError) -> CheckStopped {
        CheckStopped::Lookup(error)
    }
}

/// A check of one message. Each step hands the check its input and the answers
/// that have arrived, and starts a lookup for each new question. The lookups
/// are tasks of their own, so they go on between the steps
/// ([ADR 0002](https://github.com/photom/assaytrum-milter/blob/main/docs/adr/0002-the-verifier-milter-drives-each-check-itself-and-runs-the-lookups-in-tasks-of-their-own.md)).
///
/// Each step has to run inside a Tokio runtime, which runs the tasks.
pub struct RunningCheck<R> {
    check: Check,
    /// Whether the check takes the message. SPF alone needs only the envelope.
    takes_message: bool,
    resolver: Arc<R>,
    lookups: JoinSet<(QuestionId, Answer)>,
}

impl<R: Resolver + 'static> RunningCheck<R> {
    /// Begins a check with the envelope of the message. The header fields come
    /// in the form of an MTA, whatever `options` says.
    pub fn new(
        mut options: CheckOptions,
        envelope: Envelope,
        resolver: Arc<R>,
    ) -> Result<RunningCheck<R>, CheckStopped> {
        options.field_form = FIELD_FORM;
        let mut check = Check::new(options)?;
        check.envelope(envelope)?;
        let takes_message = check.waiting().input.is_some();
        let mut running = RunningCheck {
            check,
            takes_message,
            resolver,
            lookups: JoinSet::new(),
        };
        running.go_on()?;
        Ok(running)
    }

    /// Hands over the next header field, with the name and the value that the
    /// MTA gives.
    pub fn header_field(&mut self, name: &[u8], value: &[u8]) -> Result<(), CheckStopped> {
        if self.takes_message {
            self.check.header_field(name, value)?;
        }
        self.go_on()
    }

    /// Ends the header fields.
    pub fn end_of_header_fields(&mut self) -> Result<(), CheckStopped> {
        if self.takes_message {
            self.check.end_of_header_fields()?;
        }
        self.go_on()
    }

    /// Hands over the next part of the body.
    pub fn body_chunk(&mut self, chunk: &[u8]) -> Result<(), CheckStopped> {
        if self.takes_message {
            self.check.body_chunk(chunk)?;
        }
        self.go_on()
    }

    /// Ends the message, waits for the answers that are still missing, and
    /// gives the results.
    pub async fn finish(mut self) -> Result<CheckResults, CheckStopped> {
        if self.takes_message {
            self.check.end_of_message()?;
        }
        self.go_on()?;
        while let Some(done) = self.lookups.join_next().await {
            let (id, answer) = done?;
            self.check.answer(id, answer)?;
            self.go_on()?;
        }
        Ok(self.check.take_results()?)
    }

    /// Hands over the answers that have arrived, and starts a lookup for each
    /// new question.
    fn go_on(&mut self) -> Result<(), CheckStopped> {
        while let Some(done) = self.lookups.try_join_next() {
            let (id, answer) = done?;
            self.check.answer(id, answer)?;
        }
        for request in self.check.take_requests() {
            let Request::Question(question) = request else {
                return Err(CheckStopped::UnknownRequest);
            };
            self.lookups
                .spawn(look_up(Arc::clone(&self.resolver), question));
        }
        Ok(())
    }
}

/// One lookup, with the ID of its question for the check.
async fn look_up<R: Resolver>(resolver: Arc<R>, question: Question) -> (QuestionId, Answer) {
    (question.id, resolver.resolve(question).await)
}

impl<R> Drop for RunningCheck<R> {
    /// Lets the lookups go on when the message ends early, because other
    /// messages can wait for the same ones (RSV-006). `JoinSet` would stop them.
    fn drop(&mut self) {
        self.lookups.detach_all();
    }
}

#[cfg(test)]
mod tests {
    use super::{CheckStopped, RunningCheck};
    use crate::checked::{self, KEY, TIME, envelope, key_record, sign, split};
    use assaytrum::{
        Answer, CanonAlgorithm, Dkim2Signer, Dkim2Signing, DkimSigning, DmarcOutcome,
        DocumentLimits, Kind, MemorySigner, PastedRecords, Question, Resolver, SigningOptions,
        SnapshotResolver, VerificationTime,
    };
    use std::sync::{Arc, Mutex};
    use tokio::sync::Semaphore;
    use tokio::task::yield_now;

    /// The DNS of the tests, apart from the keys.
    const ZONE: &str = "sender.test. TXT \"v=spf1 include:second.test -all\"\n\
        mail.sender.test. TXT \"v=spf1 include:first.test -all\"\n\
        first.test. TXT \"v=spf1 include:third.test -all\"\n\
        second.test. TXT \"v=spf1 include:fourth.test -all\"\n\
        third.test. TXT \"v=spf1 -all\"\n\
        fourth.test. TXT \"v=spf1 -all\"\n\
        _dmarc.sender.test. TXT \"v=DMARC1; p=reject\"\n";

    const SPF: [Kind; 2] = [Kind::SpfHelo, Kind::SpfMailFrom];
    const SPF_NAMES: [&str; 2] = ["mail.sender.test", "sender.test"];
    const ALL: [Kind; 5] = [SPF[0], SPF[1], Kind::Dkim, Kind::Dkim2, Kind::Dmarc];

    /// A resolver that notes each question and holds its answer back.
    struct Held {
        records: SnapshotResolver,
        asked: Mutex<Vec<String>>,
        /// One permit for each answer that may go out. A lookup panics when
        /// this is closed.
        answers: Semaphore,
    }

    impl Resolver for Held {
        async fn resolve(&self, question: Question) -> Answer {
            let name = String::from_utf8(question.name.clone()).unwrap();
            self.asked.lock().unwrap().push(name);
            self.answers.acquire().await.unwrap().forget();
            self.records.answer(&question)
        }
    }

    impl Held {
        /// Lets the lookups run until each one waits or ends. Gives the names
        /// that they have asked since the last call.
        async fn asked(&self) -> Vec<String> {
            for _ in 0..9 {
                yield_now().await;
            }
            let mut names = std::mem::take(&mut *self.asked.lock().unwrap());
            names.sort();
            names
        }
    }

    /// The DNS of the tests, with the keys of [`message`].
    fn zone() -> String {
        let mut zone = ZONE.to_owned();
        for name in ["dkim._domainkey.mail", "dkim2._domainkey"] {
            zone += &key_record(&format!("{name}.sender.test"));
        }
        zone
    }

    /// A resolver that may give this many answers.
    fn resolver(answers: usize) -> Arc<Held> {
        let records = PastedRecords::parse(&zone(), &DocumentLimits::default()).unwrap();
        Arc::new(Held {
            records: SnapshotResolver::new(records),
            asked: Mutex::default(),
            answers: Semaphore::new(answers),
        })
    }

    /// A message with a DKIM signature of `mail.sender.test`, which depends on
    /// each space, and a DKIM2 signature of `sender.test`.
    fn message() -> String {
        let mut keys = MemorySigner::new();
        let statement = keys.add_ed25519_key(&KEY).unwrap();
        let time = VerificationTime::from_unix_seconds(TIME).unwrap();
        let mut options = SigningOptions::new(time);
        let (domain, selector) = ("mail.sender.test".to_owned(), b"dkim".to_vec());
        let mut dkim = DkimSigning::new(domain, selector, statement.clone());
        dkim.canonicalization.header = CanonAlgorithm::Simple;
        options.dkim = vec![dkim];
        let signer = Dkim2Signer::new(b"dkim2".to_vec(), statement);
        let mut dkim2 = Dkim2Signing::new("sender.test".to_owned(), vec![vec![signer]]);
        dkim2.mail_from = Some(b"<alice@sender.test>".to_vec());
        dkim2.rcpt_to = vec![b"<bob@void.test>".to_vec()];
        options.dkim2 = Some(dkim2);
        let message = "From:  alice@news.sender.test\r\n\r\nHi.\r\n";
        sign(&keys, options, message)
    }

    /// Begins a check with these kinds.
    fn begin(kinds: &[Kind], resolver: &Arc<Held>) -> RunningCheck<Held> {
        let options = checked::options(kinds, 512);
        RunningCheck::new(options, envelope(), Arc::clone(resolver)).unwrap()
    }

    /// Hands over the header fields of [`message`] and their end, and gives its
    /// body.
    fn hand_over_header(check: &mut RunningCheck<Held>) -> String {
        let (fields, body) = split(&message());
        for (name, value) in fields {
            let (name, value) = (name.as_bytes(), value.as_bytes());
            check.header_field(name, value).unwrap();
        }
        check.end_of_header_fields().unwrap();
        body
    }

    #[tokio::test]
    async fn verifier_041_checks_spf_alone() {
        let resolver = resolver(99);
        let mut check = begin(&SPF, &resolver);
        let body = hand_over_header(&mut check);
        check.body_chunk(body.as_bytes()).unwrap();
        let expected = checked::check(checked::options(&SPF, 512), "", &zone());
        assert_eq!(check.finish().await.unwrap(), expected);
        assert_eq!(resolver.asked().await.len(), 6);
    }

    #[tokio::test]
    async fn verifier_045_asks_while_the_message_arrives() {
        let resolver = resolver(0);
        let mut check = begin(&ALL, &resolver);
        assert_eq!(resolver.asked().await, SPF_NAMES);
        let body = hand_over_header(&mut check);
        let names = [
            "_dmarc.news.sender.test",
            "dkim._domainkey.mail.sender.test",
            "dkim2._domainkey.sender.test",
        ];
        assert_eq!(resolver.asked().await, names);
        check.body_chunk(body.as_bytes()).unwrap();
        resolver.answers.add_permits(99);
        let expected = checked::check(checked::options(&ALL, 512), &message(), &zone());
        assert_eq!(check.finish().await.unwrap(), expected);
    }

    #[tokio::test]
    async fn verifier_046_asks_what_follows_from_an_answer() {
        let resolver = resolver(0);
        let mut check = begin(&[SPF[0], SPF[1], Kind::Dkim], &resolver);
        check.header_field(b"From", b" alice@sender.test").unwrap();
        assert_eq!(resolver.asked().await, SPF_NAMES);
        resolver.answers.add_permits(2);
        assert!(resolver.asked().await.is_empty());
        check.header_field(b"Subject", b" Hi").unwrap();
        assert_eq!(resolver.asked().await, ["first.test", "second.test"]);
        check.end_of_header_fields().unwrap();
        check.body_chunk(b"Hi.\r\n").unwrap();
        resolver.answers.add_permits(2);
        assert!(resolver.asked().await.is_empty());
        check.body_chunk(b"Bye.\r\n").unwrap();
        assert_eq!(resolver.asked().await, ["fourth.test", "third.test"]);
    }

    #[tokio::test]
    async fn verifier_048_goes_on_with_the_lookups_of_an_ended_message() {
        let resolver = resolver(0);
        let check = begin(&SPF, &resolver);
        assert_eq!(resolver.asked().await, SPF_NAMES);
        drop(check);
        resolver.answers.add_permits(2);
        resolver.asked().await;
        assert_eq!(resolver.answers.available_permits(), 0);
    }

    #[tokio::test]
    async fn verifier_049_asks_at_the_end_of_the_message() {
        let resolver = resolver(99);
        let mut check = begin(&ALL, &resolver);
        let body = hand_over_header(&mut check);
        let mut names = resolver.asked().await;
        while !names.is_empty() {
            assert!(!names.contains(&"_dmarc.mail.sender.test".to_owned()));
            check.body_chunk(b"").unwrap();
            names = resolver.asked().await;
        }
        check.body_chunk(body.as_bytes()).unwrap();
        let dmarc = check.finish().await.unwrap().dmarc.unwrap();
        assert_eq!(dmarc.outcome, DmarcOutcome::Pass);
        assert_eq!(resolver.asked().await, ["_dmarc.mail.sender.test"]);
    }

    #[tokio::test]
    async fn verifier_103_stops_when_a_lookup_panics() {
        let resolver = resolver(0);
        let check = begin(&SPF, &resolver);
        resolver.answers.close();
        let stopped = check.finish().await;
        assert!(matches!(stopped, Err(CheckStopped::Lookup(_))));
    }
}
