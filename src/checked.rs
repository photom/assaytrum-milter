//! Checks and signatures of assaytrum for the tests, with prepared DNS records.

use crate::action::Decision;
use assaytrum::{
    Answer, Check, CheckOptions, CheckResults, Dkim2Signer, Dkim2Signing, DkimSigning,
    DocumentLimits, Envelope, Kind, MemorySigner, PastedRecords, Question, Request, Revision,
    Signing, SigningOptions, SigningOutcome, SnapshotResolver, SuffixAnswer, VerificationTime,
};

/// The time of each signature and each check, in Unix seconds.
pub(crate) const TIME: u64 = 1_800_000_000;

/// The example key of RFC 8463 Appendix A.1.
pub(crate) const KEY: [u8; 32] = [
    0x9d, 0x61, 0xb1, 0x9d, 0xef, 0xfd, 0x5a, 0x60, 0xba, 0x84, 0x4a, 0xf4, 0x92, 0xec, 0x2c, 0xc4,
    0x44, 0x49, 0xc5, 0x69, 0x7b, 0x32, 0x69, 0x19, 0x70, 0x3b, 0xac, 0x03, 0x1c, 0xae, 0x7f, 0x60,
];

/// A DNS record at `name` with the public key of [`KEY`].
pub(crate) fn key_record(name: &str) -> String {
    format!("{name}. TXT \"k=ed25519; p=11qYAYKxCrfVS/7TyWQHOg7hcvPapiMlrwIaaPcHURo=\"\n")
}

/// The message with the signatures of these options above its header fields.
pub(crate) fn sign(keys: &MemorySigner, options: SigningOptions, message: &str) -> String {
    let mut signing = Signing::new(options).unwrap();
    signing.whole_message(message.as_bytes()).unwrap();
    for request in signing.take_requests() {
        let signature = keys.sign_now(&request, None);
        signing.answer(request.id, signature).unwrap();
    }
    let results = signing.take_results().unwrap();
    let mut signed = String::new();
    for outcome in [results.dkim2, results.dkim].into_iter().flatten() {
        let SigningOutcome::Written(fields) = outcome else {
            panic!("{outcome:?}");
        };
        for field in fields {
            let value = str::from_utf8(field.value()).unwrap();
            signed += &format!("{}:{value}\r\n", field.name());
        }
    }
    signed + message
}

/// The message with one more DKIM signature of `domain`, which also covers
/// Authentication-Results fields. A second From field doesn't break it.
pub(crate) fn sign_dkim(message: &str, domain: &str, selector: &str) -> String {
    let mut keys = MemorySigner::new();
    let statement = keys.add_ed25519_key(&KEY).unwrap();
    let selector = selector.as_bytes().to_vec();
    let mut dkim = DkimSigning::new(domain.to_owned(), selector, statement);
    dkim.oversign = Vec::new();
    dkim.headers.push("Authentication-Results".to_owned());
    let time = VerificationTime::from_unix_seconds(TIME).unwrap();
    let mut options = SigningOptions::new(time);
    options.dkim = vec![dkim];
    sign(&keys, options, message)
}

/// The message with one more DKIM2 signature, which is from `alice` at `domain`.
/// It goes to the addresses in `next`, which have spaces between them, or has
/// `nd=` when `next` is a domain.
pub(crate) fn sign_dkim2(
    message: &str,
    domain: &str,
    next: &str,
    revision: Option<Revision>,
) -> String {
    let mut keys = MemorySigner::new();
    let statement = keys.add_ed25519_key(&KEY).unwrap();
    let signer = Dkim2Signer::new(b"sel".to_vec(), statement);
    let mut dkim2 = Dkim2Signing::new(domain.to_owned(), vec![vec![signer]]);
    if next.contains('@') {
        dkim2.mail_from = Some(format!("<alice@{domain}>").into_bytes());
        for address in next.split(' ') {
            dkim2.rcpt_to.push(format!("<{address}>").into_bytes());
        }
    } else {
        dkim2.next_domain = Some(next.to_owned());
    }
    dkim2.revision = revision;
    let time = VerificationTime::from_unix_seconds(TIME).unwrap();
    let mut options = SigningOptions::new(time);
    options.dkim2 = Some(dkim2);
    sign(&keys, options, message)
}

/// The options of a check with these kinds, and with a limit for its DNS
/// questions.
pub(crate) fn options(kinds: &[Kind], questions: u32) -> CheckOptions {
    let time = VerificationTime::from_unix_seconds(TIME).unwrap();
    let mut options = CheckOptions::new(kinds.to_vec(), time);
    options.limits.dns_question_count = questions;
    options
}

/// The envelope of a message from `alice@sender.test` to `bob@void.test` that
/// `mail.sender.test` sends.
pub(crate) fn envelope() -> Envelope {
    let mut envelope = Envelope::default();
    envelope.client_ip = Some("192.0.2.1".parse().unwrap());
    envelope.helo = Some(b"mail.sender.test".to_vec());
    envelope.mail_from = Some(b"<alice@sender.test>".to_vec());
    envelope.rcpt_to = vec![b"<bob@void.test>".to_vec()];
    envelope
}

/// Runs a check of a message with this [`envelope`]. SPF alone takes no
/// `message`. DNS has these `records`.
pub(crate) fn check(options: CheckOptions, message: &str, records: &str) -> CheckResults {
    let records = PastedRecords::parse(records, &DocumentLimits::default()).unwrap();
    let resolver = SnapshotResolver::new(records);
    let mut check = Check::new(options).unwrap();
    check.envelope(envelope()).unwrap();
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

/// The answer of DNS. A name gets none when its first label is `timeout`, or
/// when it is `_dmarc.timeout.test`.
pub(crate) fn dns_answer(resolver: &SnapshotResolver, question: &Question) -> Answer {
    let name = question.name.as_slice();
    if name.starts_with(b"timeout.") || name == b"_dmarc.timeout.test" {
        return Answer::TemporaryFailure(None);
    }
    resolver.answer(question)
}

/// What the verifier milter does, with a reply as its code and its enhanced
/// status code.
pub(crate) fn short(decision: &Decision) -> String {
    match decision {
        Decision::Reject(reply) | Decision::Defer(reply) => {
            format!("{} {}", reply.code(), reply.enhanced_code())
        }
        Decision::Quarantine => "quarantine".to_owned(),
        Decision::Accept => "accept".to_owned(),
    }
}

/// The header fields of a message as an MTA gives them to a milter, and its
/// body. A fold is a bare LF there, and the value keeps the space after the
/// colon.
pub(crate) fn split(message: &str) -> (Vec<(String, String)>, String) {
    let (header, body) = message.split_once("\r\n\r\n").unwrap();
    let header = header.replace("\r\n ", "\n ").replace("\r\n\t", "\n\t");
    let mut fields = Vec::new();
    for field in header.split("\r\n") {
        let (name, value) = field.split_once(':').unwrap();
        fields.push((name.to_owned(), value.to_owned()));
    }
    (fields, body.to_owned())
}
