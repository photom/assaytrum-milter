//! Checks of assaytrum for the tests, with prepared DNS records.

use assaytrum::{
    Answer, Check, CheckOptions, CheckResults, DocumentLimits, Envelope, Kind, PastedRecords,
    Question, Request, SnapshotResolver, SuffixAnswer, VerificationTime,
};

/// The time of each signature and each check, in Unix seconds.
pub(super) const TIME: u64 = 1_800_000_000;

/// The options of a check with these kinds, and with a limit for its DNS
/// questions.
pub(super) fn options(kinds: &[Kind], questions: u32) -> CheckOptions {
    let time = VerificationTime::from_unix_seconds(TIME).unwrap();
    let mut options = CheckOptions::new(kinds.to_vec(), time);
    options.limits.dns_question_count = questions;
    options
}

/// Runs a check of a message from `alice@sender.test` to `bob@void.test` that
/// `mail.sender.test` sends. SPF alone takes no `message`. DNS has these `records`.
pub(super) fn check(options: CheckOptions, message: &str, records: &str) -> CheckResults {
    let records = PastedRecords::parse(records, &DocumentLimits::default()).unwrap();
    let resolver = SnapshotResolver::new(records);
    let mut envelope = Envelope::default();
    envelope.client_ip = Some("192.0.2.1".parse().unwrap());
    envelope.helo = Some(b"mail.sender.test".to_vec());
    envelope.mail_from = Some(b"<alice@sender.test>".to_vec());
    envelope.rcpt_to = vec![b"<bob@void.test>".to_vec()];
    let mut check = Check::new(options).unwrap();
    check.envelope(envelope).unwrap();
    if !message.is_empty() {
        check.whole_message(message.as_bytes()).unwrap();
    }
    loop {
        let requests = check.take_requests();
        if requests.is_empty() {
            return check.take_results().unwrap();
        }
        for request in requests {
            match request {
                Request::Question(question) => {
                    let answer = dns_answer(&resolver, &question);
                    check.answer(question.id, answer).unwrap();
                }
                Request::Suffix(question) => {
                    let (labels, list) = (1, None);
                    let answer = SuffixAnswer::Suffix { labels, list };
                    check.answer_suffix(question.id, answer).unwrap();
                }
                _ => panic!("{request:?}"),
            }
        }
    }
}

/// The answer of DNS. Some names with the label `timeout` get none.
fn dns_answer(resolver: &SnapshotResolver, question: &Question) -> Answer {
    match question.name.as_slice() {
        b"timeout.test"
        | b"_dmarc.timeout.test"
        | b"timeout.sender.test"
        | b"timeout._domainkey.sender.test" => Answer::TemporaryFailure(None),
        _ => resolver.answer(question),
    }
}
