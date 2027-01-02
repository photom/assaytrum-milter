//! The Assaytrum ID, the name of a store entry, and its three parts.

use std::error::Error;
use std::fmt::{self, Debug, Display, Formatter};

/// The most characters of an MTA-ID (LIM-020).
const MTA_ID_LIMIT: usize = 63;
/// The most characters of a queue ID (LIM-021).
const QUEUE_ID_LIMIT: usize = 64;
/// The characters of a random part (LIM-022).
const RANDOM_PART_LENGTH: usize = 26;

/// The part of an Assaytrum ID that names the MTA (ORG-004, LIM-020).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MtaId(String);

impl MtaId {
    /// Checks an MTA-ID that the operator has set.
    pub fn new(value: &str) -> Result<MtaId, InvalidPart> {
        check(value, MTA_ID_LIMIT, &['-'])?;
        Ok(MtaId(value.to_owned()))
    }

    /// Makes an MTA-ID from the host name that the MTA sends in the macro `j`.
    /// Each dot becomes a hyphen, and only the first 63 characters count.
    pub fn from_host_name(name: &str) -> Result<MtaId, InvalidPart> {
        let mut value = String::new();
        for character in name.chars().take(MTA_ID_LIMIT) {
            match character {
                '.' => value.push('-'),
                _ => value.push(character),
            }
        }
        MtaId::new(&value)
    }
}

/// The ID that the MTA gives a message in its queue (ORG-003, LIM-021).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueId(String);

impl QueueId {
    /// Checks a queue ID. The case of its letters stays.
    pub fn new(value: &str) -> Result<QueueId, InvalidPart> {
        check(value, QUEUE_ID_LIMIT, &[])?;
        Ok(QueueId(value.to_owned()))
    }
}

/// Why a text can't be an [`MtaId`] or a [`QueueId`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidPart {
    /// The text is empty.
    Empty,
    /// The text has more characters than `limit`.
    TooLong {
        /// The most characters that it can have.
        limit: usize,
    },
    /// The text has this character, which isn't allowed.
    Character(char),
}

impl Display for InvalidPart {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            InvalidPart::Empty => formatter.write_str("it is empty"),
            InvalidPart::TooLong { limit } => {
                write!(formatter, "it has more than {limit} characters")
            }
            InvalidPart::Character(character) => {
                write!(formatter, "it can't have the character {character:?}")
            }
        }
    }
}

impl Error for InvalidPart {}

/// Checks that `value` has 1 to `limit` characters, and only ASCII letters,
/// digits and the characters in `others`.
fn check(value: &str, limit: usize, others: &[char]) -> Result<(), InvalidPart> {
    if value.is_empty() {
        return Err(InvalidPart::Empty);
    }
    for character in value.chars() {
        if !character.is_ascii_alphanumeric() && !others.contains(&character) {
            return Err(InvalidPart::Character(character));
        }
    }
    if value.len() > limit {
        return Err(InvalidPart::TooLong { limit });
    }
    Ok(())
}

/// 128 random bits as base32 (RFC 4648 §6) with small letters and without
/// padding (LIM-022). Its debug output hides them (PRT-004).
#[derive(Clone, PartialEq, Eq)]
struct RandomPart(String);

impl RandomPart {
    fn from_bytes(bytes: [u8; 16]) -> RandomPart {
        let mut bits = u128::from_be_bytes(bytes);
        let mut text = String::with_capacity(RANDOM_PART_LENGTH);
        for _ in 0..RANDOM_PART_LENGTH {
            // The first five bits. Zeros follow the last bit, as §6 asks.
            let [first, ..] = bits.to_be_bytes();
            let value = first >> 3;
            let character = match value {
                0..26 => b'a' + value,
                _ => b'2' + value - 26,
            };
            text.push(char::from(character));
            bits <<= 5;
        }
        RandomPart(text)
    }

    fn read(text: &str) -> Option<RandomPart> {
        if text.len() != RANDOM_PART_LENGTH {
            return None;
        }
        for character in text.chars() {
            if !matches!(character, 'a'..='z' | '2'..='7') {
                return None;
            }
        }
        Some(RandomPart(text.to_owned()))
    }
}

impl Debug for RandomPart {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("RandomPart(..)")
    }
}

/// A source of random bytes, which the operating system gives in the program
/// (ORG-003).
pub trait RandomSource {
    /// Gives 16 bytes that nobody can guess.
    fn random_bytes(&self) -> Result<[u8; 16], RandomFailure>;
}

/// Why a [`RandomSource`] gave no bytes. The message is then deferred
/// (FAI-001).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RandomFailure {
    reason: String,
}

impl RandomFailure {
    /// Makes a failure with the reason that the source gives.
    pub fn new(reason: String) -> RandomFailure {
        RandomFailure { reason }
    }
}

impl Display for RandomFailure {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "no random bytes: {}", self.reason)
    }
}

impl Error for RandomFailure {}

/// The name of a store entry (ORG-003). Each part is checked, so the whole
/// name is safe in a file name, an S3 key and a header field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssaytrumId {
    mta_id: MtaId,
    queue_id: QueueId,
    random_part: RandomPart,
}

impl AssaytrumId {
    /// Makes the Assaytrum ID of a message, with a random part from `source`.
    pub fn new(
        mta_id: MtaId,
        queue_id: QueueId,
        source: &dyn RandomSource,
    ) -> Result<AssaytrumId, RandomFailure> {
        let random_part = RandomPart::from_bytes(source.random_bytes()?);
        Ok(AssaytrumId {
            mta_id,
            queue_id,
            random_part,
        })
    }

    /// Reads the value of an X-Assaytrum-ID field. Spaces, tabs and line
    /// breaks around the Assaytrum ID don't count. Anything else that isn't
    /// an Assaytrum ID counts as none (ORG-007).
    pub fn from_field_value(value: &[u8]) -> Option<AssaytrumId> {
        let text = str::from_utf8(value).ok()?;
        let mut parts = text.trim_matches([' ', '\t', '\r', '\n']).split('.');
        let id = AssaytrumId {
            mta_id: MtaId::new(parts.next()?).ok()?,
            queue_id: QueueId::new(parts.next()?).ok()?,
            random_part: RandomPart::read(parts.next()?)?,
        };
        match parts.next() {
            None => Some(id),
            Some(_) => None,
        }
    }

    /// Gives the Assaytrum ID as text. It contains the random part, so it
    /// never goes into the log (PRT-004).
    pub fn text(&self) -> String {
        format!(
            "{}.{}.{}",
            self.mta_id.0, self.queue_id.0, self.random_part.0
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AssaytrumId, InvalidPart, MtaId, QueueId, RandomFailure, RandomPart, RandomSource,
    };

    const RANDOM_PART: &str = "k7q2m5xw3rbd6taj4yhn7zcv2e";
    const EXAMPLE: &str = "mx1-company-test.4dVq2x1Tz9.k7q2m5xw3rbd6taj4yhn7zcv2e";
    const EXAMPLE_BITS: u128 = 0x57e1_a676_f6dc_423f_4c09_e60e_dfe4_55d1;

    /// A random source that gives the same 16 bytes each time, or fails.
    struct Fixed(Result<[u8; 16], RandomFailure>);

    impl RandomSource for Fixed {
        fn random_bytes(&self) -> Result<[u8; 16], RandomFailure> {
            self.0.clone()
        }
    }

    /// The Assaytrum ID that `source` gives for the example's MTA-ID and queue ID.
    fn made_from(source: &Fixed) -> Result<AssaytrumId, RandomFailure> {
        let mta_id = MtaId::new("mx1-company-test").unwrap();
        let queue_id = QueueId::new("4dVq2x1Tz9").unwrap();
        AssaytrumId::new(mta_id, queue_id, source)
    }

    /// The text of the Assaytrum ID that a field with `value` has.
    fn read(value: &str) -> Option<String> {
        Some(AssaytrumId::from_field_value(value.as_bytes())?.text())
    }

    /// Checks that none of `values` has an Assaytrum ID.
    fn assert_none_reads(values: &[String]) {
        for value in values {
            assert_eq!(read(value), None, "{value:?}");
        }
    }

    /// A generator (xorshift64) that gives the same numbers in each run.
    struct Random(u64);

    impl Random {
        /// The next value below `end`.
        fn below(&mut self, end: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            usize::try_from(self.0 >> 32).unwrap() % end
        }

        /// A text of 1 to `limit` characters from `characters`.
        fn text(&mut self, characters: &[u8], limit: usize) -> String {
            let mut text = String::new();
            for _ in 0..=self.below(limit) {
                text.push(char::from(characters[self.below(characters.len())]));
            }
            text
        }
    }

    #[test]
    fn entry_001_joins_the_three_parts() {
        let id = made_from(&Fixed(Ok(EXAMPLE_BITS.to_be_bytes()))).unwrap();
        assert_eq!(id.text(), EXAMPLE);
    }

    #[test]
    fn entry_002_writes_the_random_bytes_as_base32_in_small_letters() {
        let cases = [
            (0, "aaaaaaaaaaaaaaaaaaaaaaaaaa"),
            (u128::MAX, "77777777777777777777777774"),
            (
                0x0001_0203_0405_0607_0809_0a0b_0c0d_0e0f,
                "aaaqeayeaudaocajbifqydiob4",
            ),
        ];
        for (bits, expected) in cases {
            let id = made_from(&Fixed(Ok(bits.to_be_bytes()))).unwrap();
            assert_eq!(id.text(), format!("mx1-company-test.4dVq2x1Tz9.{expected}"));
        }
    }

    #[test]
    fn entry_003_gives_no_id_without_random_bytes() {
        let failure = RandomFailure::new("no such device".to_owned());
        let made = made_from(&Fixed(Err(failure.clone())));
        assert_eq!(made.unwrap_err(), failure);
        assert_eq!(failure.to_string(), "no random bytes: no such device");
    }

    #[test]
    fn entry_004_makes_an_mta_id_from_a_host_name() {
        let cases = [
            ("mx1.company.test", "mx1-company-test"),
            ("mx1", "mx1"),
            ("MX-1.company.test", "MX-1-company-test"),
        ];
        for (name, expected) in cases {
            assert_eq!(MtaId::from_host_name(name), Ok(MtaId(expected.to_owned())));
        }
    }

    #[test]
    fn entry_005_uses_the_first_63_characters_of_a_host_name() {
        let longest = "m".repeat(63);
        for name in [longest.clone(), "m".repeat(70), longest.clone() + "é.test"] {
            assert_eq!(
                MtaId::from_host_name(&name),
                Ok(MtaId(longest.clone())),
                "{name}"
            );
        }
    }

    #[test]
    fn entry_006_says_why_a_host_name_gives_no_mta_id() {
        let cases = [
            ("", InvalidPart::Empty, "it is empty"),
            (
                "mx_1.company.test",
                InvalidPart::Character('_'),
                "it can't have the character '_'",
            ),
            (
                "mx1/company",
                InvalidPart::Character('/'),
                "it can't have the character '/'",
            ),
            (
                "mx1 company",
                InvalidPart::Character(' '),
                "it can't have the character ' '",
            ),
            (
                "mx1.société.test",
                InvalidPart::Character('é'),
                "it can't have the character 'é'",
            ),
        ];
        for (name, expected, text) in cases {
            assert_eq!(MtaId::from_host_name(name), Err(expected), "{name}");
            assert_eq!(expected.to_string(), text);
        }
        assert_eq!(
            InvalidPart::TooLong { limit: 63 }.to_string(),
            "it has more than 63 characters"
        );
    }

    #[test]
    fn entry_007_checks_the_mta_id_of_the_operator() {
        let longest = "m".repeat(63);
        for value in ["mx1", &longest] {
            assert_eq!(MtaId::new(value), Ok(MtaId(value.to_owned())));
        }
        let too_long = "m".repeat(64);
        let cases = [
            (too_long.as_str(), InvalidPart::TooLong { limit: 63 }),
            ("mx1.company.test", InvalidPart::Character('.')),
            ("", InvalidPart::Empty),
        ];
        for (value, expected) in cases {
            assert_eq!(MtaId::new(value), Err(expected), "{value}");
        }
    }

    #[test]
    fn entry_008_checks_the_queue_id() {
        let longest = "q".repeat(64);
        for value in ["4", &longest] {
            assert_eq!(QueueId::new(value), Ok(QueueId(value.to_owned())));
        }
        let too_long = "q".repeat(65);
        let cases = [
            (too_long.as_str(), InvalidPart::TooLong { limit: 64 }),
            ("", InvalidPart::Empty),
            ("4dVq-2x1", InvalidPart::Character('-')),
            ("4dVq.2x1", InvalidPart::Character('.')),
            ("../etc", InvalidPart::Character('.')),
        ];
        for (value, expected) in cases {
            assert_eq!(QueueId::new(value), Err(expected), "{value}");
        }
    }

    #[test]
    fn entry_009_hides_the_random_part_from_debug_output() {
        let id = made_from(&Fixed(Ok(EXAMPLE_BITS.to_be_bytes()))).unwrap();
        let text = format!("{id:?}");
        assert!(text.contains("mx1-company-test"), "{text}");
        assert!(text.contains("4dVq2x1Tz9"), "{text}");
        assert!(!text.contains("k7q2m5"), "{text}");
    }

    #[test]
    fn entry_020_reads_the_three_parts() {
        let id = AssaytrumId::from_field_value(EXAMPLE.as_bytes()).unwrap();
        assert_eq!(id.mta_id, MtaId("mx1-company-test".to_owned()));
        assert_eq!(id.queue_id, QueueId("4dVq2x1Tz9".to_owned()));
        assert_eq!(id.random_part, RandomPart(RANDOM_PART.to_owned()));
    }

    #[test]
    fn entry_021_reads_the_longest_id() {
        let value = format!("{}.{}.{RANDOM_PART}", "m".repeat(63), "q".repeat(64));
        assert_eq!(value.len(), 155);
        assert_eq!(read(&value), Some(value));
    }

    #[test]
    fn entry_022_refuses_a_wrong_part() {
        assert_none_reads(&[
            format!(".4dVq2x1Tz9.{RANDOM_PART}"),
            format!("mx1-company-test..{RANDOM_PART}"),
            "mx1-company-test.4dVq2x1Tz9.".to_owned(),
            "mx1-company-test.4dVq2x1Tz9".to_owned(),
            format!("{EXAMPLE}.a"),
            format!("{EXAMPLE}."),
            format!("mx1/company-test.4dVq2x1Tz9.{RANDOM_PART}"),
            format!("mx1-company-test.4dVq/x1Tz9.{RANDOM_PART}"),
            "mx1-company-test.4dVq2x1Tz9.k7q2m5xw3rbd6/aj4yhn7zcv2e".to_owned(),
            format!("{}.4dVq2x1Tz9.{RANDOM_PART}", "m".repeat(64)),
            format!("mx1-company-test.{}.{RANDOM_PART}", "q".repeat(65)),
        ]);
    }

    #[test]
    fn entry_023_refuses_another_random_part() {
        let mut values = vec![
            format!("mx1-company-test.4dVq2x1Tz9.{}", "a".repeat(25)),
            format!("mx1-company-test.4dVq2x1Tz9.{}", "a".repeat(27)),
        ];
        for wrong in ["K", "0", "1", "8", "9", "="] {
            values.push(format!(
                "mx1-company-test.4dVq2x1Tz9.{}{wrong}",
                "a".repeat(25)
            ));
        }
        assert_none_reads(&values);
    }

    #[test]
    fn entry_024_refuses_a_path_and_other_texts() {
        assert_none_reads(&[
            "../../etc/passwd".to_owned(),
            "..".to_owned(),
            String::new(),
            format!("{EXAMPLE}\0"),
            EXAMPLE.replacen('.', "/", 1),
            EXAMPLE.replacen('.', "%2f", 1),
        ]);
        let mut value = EXAMPLE.as_bytes().to_vec();
        value.push(0xff);
        assert!(AssaytrumId::from_field_value(&value).is_none());
    }

    #[test]
    fn entry_025_reads_each_id_that_it_makes() {
        let characters = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-";
        // A queue ID has no hyphen.
        let (_, letters_and_digits) = characters.split_last().unwrap();
        let mut random = Random(25);
        let mut longest = 0;
        for _ in 0..10_000 {
            let mta_id = MtaId::new(&random.text(characters, 63)).unwrap();
            let queue_id = QueueId::new(&random.text(letters_and_digits, 64)).unwrap();
            let mut bytes = [0; 16];
            for byte in &mut bytes {
                *byte = u8::try_from(random.below(256)).unwrap();
            }
            let made = AssaytrumId::new(mta_id, queue_id, &Fixed(Ok(bytes))).unwrap();
            let text = made.text();
            assert_eq!(AssaytrumId::from_field_value(text.as_bytes()), Some(made));
            assert!(text.len() <= 155, "{text}");
            assert_eq!(text.matches('.').count(), 2, "{text}");
            for character in text.bytes() {
                assert!(
                    characters.contains(&character) || character == b'.',
                    "{text}"
                );
            }
            longest = longest.max(text.len());
        }
        assert!(longest > 150, "{longest}");
    }

    #[test]
    fn entry_026_ignores_the_spaces_around_the_id() {
        for value in [
            format!(" {EXAMPLE}"),
            format!("\t{EXAMPLE}"),
            format!("\n {EXAMPLE}"),
            format!("\r\n\t{EXAMPLE}"),
            format!("{EXAMPLE} \t \n"),
        ] {
            assert_eq!(read(&value), Some(EXAMPLE.to_owned()), "{value:?}");
        }
    }

    #[test]
    fn entry_028_refuses_other_white_space() {
        assert_none_reads(&[
            String::new(),
            " \n".to_owned(),
            EXAMPLE.replacen('.', ". ", 1),
            EXAMPLE.replacen('.', ".\n", 1),
            format!("{EXAMPLE} {EXAMPLE}"),
            format!("\u{c}{EXAMPLE}"),
            format!("\u{a0}{EXAMPLE}"),
        ]);
    }
}
