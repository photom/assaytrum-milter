//! Rules that hold for every message.

use super::tests::{operator, rejecting};
use super::{CheckedMessage, Message};
use crate::action::Decision;
use crate::checked::{TIME, key_record, sign_dkim, sign_dkim2, split};
use crate::random::Random;
use crate::settings::{Action, Verifier};
use assaytrum::{Answer, Envelope, Question, QuestionType, Record, Resolver, VerificationTime};
use std::collections::BTreeSet;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::{Arc, Mutex};

/// A header field from outside, and whether the milter has to delete it.
#[derive(Debug, Clone, PartialEq)]
struct Field {
    name: String,
    value: Vec<u8>,
    goes: bool,
}

/// Fields that the verifier milter looks at, and whether it deletes them.
const FIELDS: [(&str, &str, bool); 17] = [
    ("Authentication-Results", " mx.void.test; spf=pass", true),
    ("authentication-results", "MX.Void.Test 1;\n none", true),
    ("Authentication-Results", " (a) mx.void.test; =", true),
    ("Authentication-Results", " other.test 2; spf=pass", true),
    ("Authentication-Results", " \"mx.void.test; none", true),
    ("Authentication-Results", " other.test; dmarc=pass", false),
    (
        "Authentication-Results",
        " mx.void.test.other.test; =",
        false,
    ),
    ("X-Assaytrum-ID", " mx1.a.b", true),
    ("x-assaytrum-sign", "", true),
    ("From", " alice@sender.test", false),
    ("From", " bob@void.test", false),
    ("From", " a, b <", false),
    ("DKIM-Signature", " v=1; d=sender.test", false),
    ("DKIM2-Signature", " i=1; m=1; d=void.test", false),
    ("Message-Instance", " m=1; h=a", false),
    (" a", " b", false),
    ("a b", "", false),
];

/// DNS records that a check can ask for.
const RECORDS: [&str; 7] = [
    "v=spf1 -all",
    "v=spf1 a mx ptr exists:%{l}.a.test ~all",
    "v=spf1 include:%{h}.test redirect=%{d}",
    "v=spf1 ip4:192.0.2.0/24 all",
    "v=DMARC1; p=reject",
    "v=DMARC1; p=quarantine; t=y; sp=none",
    "v=DMARC1; p=",
];

/// A resolver whose answer to each question is any one of the right type.
struct Anything(Mutex<Random>);

impl Resolver for Anything {
    async fn resolve(&self, question: Question) -> Answer {
        let mut random = self.0.lock().unwrap();
        match random.below(12) {
            0 => Answer::TemporaryFailure(None),
            1 => Answer::NameNotFound,
            2 => Answer::NoRecords,
            _ => Answer::Records(vec![any_record(&mut random, &question)]),
        }
    }
}

/// A record of the type that the question asks for. A key is mostly the right
/// one.
fn any_record(random: &mut Random, question: &Question) -> Record {
    match question.record_type {
        QuestionType::A => Record::A(Ipv4Addr::from(random.bytes::<4>())),
        QuestionType::Aaaa => Record::Aaaa(Ipv6Addr::from(random.bytes::<16>())),
        QuestionType::Mx => Record::Mx {
            preference: 10,
            exchange: any_of(random, &["mail.sender.test"]),
        },
        QuestionType::Ptr => Record::Ptr(any_of(random, &["mail.sender.test"])),
        QuestionType::Txt if question.name.starts_with(b"sel.") && random.below(4) > 0 => {
            let record = key_record("sel");
            let (_, text) = record.split_once('"').unwrap();
            let (text, _) = text.split_once('"').unwrap();
            Record::Txt(vec![text.as_bytes().to_vec()])
        }
        QuestionType::Txt => Record::Txt(vec![any_of(random, &RECORDS)]),
    }
}

/// Up to 15 bytes of any value.
fn any_bytes(random: &mut Random) -> Vec<u8> {
    let mut bytes = random.bytes::<15>().to_vec();
    bytes.truncate(random.below(16));
    bytes
}

/// One of these texts, or any bytes.
fn any_of(random: &mut Random, texts: &[&str]) -> Vec<u8> {
    match texts.get(random.below(texts.len() + 1)) {
        Some(text) => text.as_bytes().to_vec(),
        None => any_bytes(random),
    }
}

fn any_envelope(random: &mut Random) -> Envelope {
    let addresses = ["<alice@sender.test>", "<bob@void.test>", "<>", "<"];
    let mut envelope = Envelope::default();
    envelope.client_ip = Some(match random.below(3) {
        0 => IpAddr::V4(Ipv4Addr::from(random.bytes::<4>())),
        1 => IpAddr::V6(Ipv6Addr::from(random.bytes::<16>())),
        _ => IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)),
    });
    envelope.helo = Some(any_of(random, &["mail.sender.test", "[192.0.2.1]", "a"]));
    envelope.mail_from = Some(any_of(random, &addresses));
    for _ in 0..=random.below(3) {
        envelope.rcpt_to.push(any_of(random, &addresses));
    }
    envelope
}

/// A message without a signature, with one of DKIM, and with one of DKIM2 too.
fn messages() -> [String; 3] {
    let plain = "From: alice@sender.test\r\n\r\nHi.\r\n".to_owned();
    let dkim = sign_dkim(&plain, "sender.test", "sel");
    let both = sign_dkim2(&dkim, "sender.test", "bob@void.test", None);
    [plain, dkim, both]
}

/// The header fields of this message with more of them in between, and its
/// body, which may go on.
fn any_change(random: &mut Random, message: &str) -> (Vec<Field>, Vec<u8>) {
    let (parts, body) = split(message);
    let mut fields = Vec::new();
    for (name, value) in parts {
        let value = value.into_bytes();
        let goes = false;
        fields.push(Field { name, value, goes });
    }
    for _ in 0..random.below(8) {
        let (name, value, goes) = FIELDS[random.below(FIELDS.len())];
        let (name, value) = (name.to_owned(), value.as_bytes().to_vec());
        let place = random.below(fields.len() + 1);
        fields.insert(place, Field { name, value, goes });
    }
    if random.below(4) == 0 {
        let (name, value) = (random.text(b"aB-:\t ~", 5), any_bytes(random));
        let goes = false;
        fields.push(Field { name, value, goes });
    }
    let mut body = body.into_bytes();
    if random.below(4) == 0 {
        body.extend(any_bytes(random));
    }
    (fields, body)
}

/// Runs a message through the verifier milter.
async fn receive(
    settings: Arc<Verifier>,
    envelope: Envelope,
    fields: &[Field],
    body: &[u8],
    seed: u64,
) -> CheckedMessage {
    let time = VerificationTime::from_unix_seconds(TIME).unwrap();
    let dns = Arc::new(Anything(Mutex::new(Random::new(seed))));
    let begun = Message::begin(settings, envelope, time, dns).unwrap();
    let mut message = begun.unwrap();
    for field in fields {
        let name = field.name.as_bytes();
        message.header_field(name, &field.value).unwrap();
    }
    message.end_of_header_fields().unwrap();
    for part in body.chunks(5) {
        message.body_chunk(part).unwrap();
    }
    message.finish().await.unwrap()
}

/// The fields that the milter doesn't have to delete.
fn staying(fields: &[Field]) -> Vec<Field> {
    let mut left = Vec::new();
    for field in fields {
        if !field.goes {
            left.push(field.clone());
        }
    }
    left
}

/// Deletes the field with this name and number, as an MTA does.
fn delete(fields: &mut Vec<Field>, name: &str, number: u32) {
    let mut count = 0;
    for (place, field) in fields.iter().enumerate() {
        count += u32::from(field.name.eq_ignore_ascii_case(name));
        if count == number {
            fields.remove(place);
            return;
        }
    }
    panic!("no field {name} {number}");
}

#[tokio::test]
async fn verifier_110_decides_on_every_message() {
    let mut actions = rejecting();
    actions.spf_fail = Action::Quarantine;
    let mut settings = operator(actions);
    // No message is users' mail, which keeps its marks.
    settings.users_mail.clear();
    let settings = Arc::new(settings);
    let messages = messages();
    let mut random = Random::new(110);
    let mut decisions = BTreeSet::new();
    for seed in 1..=1_000 {
        let envelope = any_envelope(&mut random);
        let message = &messages[random.below(messages.len())];
        let (mut fields, body) = any_change(&mut random, message);
        let checked = receive(Arc::clone(&settings), envelope, &fields, &body, seed).await;
        decisions.insert(match checked.picked.decision {
            Decision::Reject(_) => "reject",
            Decision::Defer(_) => "defer",
            Decision::Quarantine => "quarantine",
            Decision::Accept => "accept",
        });
        let Some(changes) = checked.changes else {
            continue;
        };
        let left = staying(&fields);
        for deletion in &changes.deletions {
            delete(&mut fields, &deletion.name, deletion.number);
        }
        assert_eq!(fields, left);
        let value = changes.authentication_results.value();
        assert!(value.starts_with(b" mx.void.test;"));
    }
    assert_eq!(decisions.len(), 4, "{decisions:?}");
}
