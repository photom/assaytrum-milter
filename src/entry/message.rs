//! The message of a store entry, in the form that a mail program reads.

use super::StoredPart;

/// The header section of a stored message (ORG-002). It has the bytes that
/// assaytrum hashes for fields from a milter. It doesn't implement `Debug`,
/// because it holds addresses and the subject (PRT-004).
pub struct HeaderSection {
    bytes: Vec<u8>,
    id_field: String,
}

impl HeaderSection {
    /// Starts a header section without fields. `id_field` is the name of the
    /// X-Assaytrum-ID field (CFG-007).
    pub fn new(id_field: &str) -> HeaderSection {
        HeaderSection {
            bytes: Vec::new(),
            id_field: id_field.to_owned(),
        }
    }

    /// Adds the next header field as the MTA gives it: the value has its
    /// leading space, and an LF between folded lines. An X-Assaytrum-ID field
    /// is left out (ORG-006).
    pub fn add(&mut self, name: &[u8], value: &[u8]) {
        if name.eq_ignore_ascii_case(self.id_field.as_bytes()) {
            return;
        }
        self.bytes.extend_from_slice(name);
        self.bytes.push(b':');
        let mut rest = value;
        while let Some((&byte, after)) = rest.split_first() {
            // Only an LF before a space or a tab is between two folded lines.
            // Any other CR or LF is a byte of the value.
            if byte == b'\n' && matches!(after.first(), Some(b' ' | b'\t')) {
                self.bytes.push(b'\r');
            }
            self.bytes.push(byte);
            rest = after;
        }
        self.bytes.extend_from_slice(b"\r\n");
    }

    /// Gives the header fields and the empty line after them.
    pub fn finish(mut self) -> Vec<u8> {
        self.bytes.extend_from_slice(b"\r\n");
        self.bytes
    }
}

/// Decides how much of a message its store entry has, while the body arrives
/// (LIM-001). Whoever keeps the bytes asks it about each part of the body.
#[derive(Debug)]
pub struct StoredMessage {
    header_section: u64,
    limit: u64,
    size: u64,
    part: StoredPart,
}

impl StoredMessage {
    /// Starts with a message whose header section has `header_section` bytes.
    /// `limit` is `store_entry_size`.
    pub fn new(header_section: u64, limit: u64) -> StoredMessage {
        let part = if header_section > limit {
            StoredPart::HeaderFields
        } else {
            StoredPart::Complete
        };
        StoredMessage {
            header_section,
            limit,
            size: header_section,
            part,
        }
    }

    /// Says whether the store entry has the next `length` bytes of the body.
    /// When they bring the message over the limit, the store entry has nothing
    /// of the body, including the parts for which the answer was yes.
    pub fn takes(&mut self, length: u64) -> bool {
        if self.part == StoredPart::HeaderFields {
            return false;
        }
        let size = self.size.saturating_add(length);
        if size > self.limit {
            self.size = self.header_section;
            self.part = StoredPart::HeaderFields;
            return false;
        }
        self.size = size;
        true
    }

    /// What the store entry has of the message so far.
    pub fn part(&self) -> StoredPart {
        self.part
    }

    /// How many bytes of the message, from its start, the store entry has.
    pub fn size(&self) -> u64 {
        self.size
    }
}

#[cfg(test)]
mod tests {
    use super::{HeaderSection, StoredMessage};
    use crate::entry::StoredPart;

    /// The name that the operator set for the X-Assaytrum-ID field (CFG-007).
    const ID_FIELD: &str = "X-Company-Entry";

    /// The message that the verifier milter stores for `fields` and the parts
    /// of `body`, when `store_entry_size` is `limit`.
    fn stored(fields: &[(&str, &str)], body: &[&[u8]], limit: u64) -> (StoredPart, Vec<u8>) {
        let mut section = HeaderSection::new(ID_FIELD);
        for (name, value) in fields {
            section.add(name.as_bytes(), value.as_bytes());
        }
        let mut kept = section.finish();
        let mut message = StoredMessage::new(u64::try_from(kept.len()).unwrap(), limit);
        for part in body {
            if message.takes(u64::try_from(part.len()).unwrap()) {
                kept.extend_from_slice(part);
            }
        }
        kept.truncate(usize::try_from(message.size()).unwrap());
        (message.part(), kept)
    }

    /// The stored message as text, far below the limit.
    fn text(fields: &[(&str, &str)], body: &str) -> String {
        let (part, kept) = stored(fields, &[body.as_bytes()], 1_000_000);
        assert_eq!(part, StoredPart::Complete);
        String::from_utf8(kept).unwrap()
    }

    #[test]
    fn entry_060_writes_the_header_fields_and_the_body() {
        let fields = [("Subject", " Hello"), ("To", "list@void.test")];
        assert_eq!(
            text(&fields, "Hi\r\n"),
            "Subject: Hello\r\nTo:list@void.test\r\n\r\nHi\r\n"
        );
    }

    #[test]
    fn entry_061_writes_crlf_between_folded_lines() {
        assert_eq!(
            text(&[("Subject", " a long\n\tfolded\n subject")], ""),
            "Subject: a long\r\n\tfolded\r\n subject\r\n\r\n"
        );
    }

    #[test]
    fn entry_062_keeps_other_line_breaks() {
        for value in [" a\nb", " a\rb", " a\n"] {
            let expected = format!("Subject:{value}\r\n\r\n");
            assert_eq!(text(&[("Subject", value)], ""), expected);
        }
    }

    #[test]
    fn entry_063_leaves_out_the_fields_with_an_assaytrum_id() {
        let fields = [
            ("X-Company-Entry", " 1"),
            ("From", " ann@void.test"),
            ("x-company-entry", " 2"),
            ("X-Company-Entry-2", " 3"),
            ("X-COMPANY-ENTRY", " 4"),
            ("To", " bob@void.test"),
        ];
        assert_eq!(
            text(&fields, ""),
            "From: ann@void.test\r\nX-Company-Entry-2: 3\r\nTo: bob@void.test\r\n\r\n"
        );
    }

    #[test]
    fn entry_064_ends_the_header_fields_with_an_empty_line() {
        let fields = [("From", " ann@void.test"), ("To", " bob@void.test")];
        assert_eq!(
            text(&fields, ""),
            "From: ann@void.test\r\nTo: bob@void.test\r\n\r\n"
        );
    }

    #[test]
    fn entry_065_keeps_each_byte_of_the_body() {
        let body: [&[u8]; 3] = [b"a\0\rb\n", b"\r", b"\nc\xff\x80 \t"];
        let (part, kept) = stored(&[("To", " bob@void.test")], &body, 1_000_000);
        assert_eq!(part, StoredPart::Complete);
        assert_eq!(kept, b"To: bob@void.test\r\n\r\na\0\rb\n\r\nc\xff\x80 \t");
    }

    #[test]
    fn entry_066_leaves_out_the_body_of_a_large_message() {
        let fields = [("To", " bob@void.test")];
        let header_section = b"To: bob@void.test\r\n\r\n";
        let limit = u64::try_from(header_section.len()).unwrap() + 4;
        let (part, kept) = stored(&fields, &[b"ab", b"cd"], limit);
        assert_eq!(part, StoredPart::Complete);
        assert_eq!(kept, b"To: bob@void.test\r\n\r\nabcd");
        let (part, _) = stored(&fields, &[], limit - 4);
        assert_eq!(part, StoredPart::Complete);
        let cases: [(&[&[u8]], u64); 4] = [
            (&[b"abcde", b"f"], limit),
            (&[b"ab", b"cde", b"f"], limit),
            (&[b"ab", b"cde"], limit),
            (&[], 20),
        ];
        for (body, limit) in cases {
            let (part, kept) = stored(&fields, body, limit);
            assert_eq!(part, StoredPart::HeaderFields, "{body:?}");
            assert_eq!(kept, header_section, "{body:?}");
        }
    }
}
