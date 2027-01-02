//! The block, the first 512 bytes of a store entry.

use std::error::Error;
use std::fmt::{self, Display, Formatter};

use super::{AssaytrumId, EntryTime};

/// The bytes of a block.
pub const BLOCK_LENGTH: usize = 512;
/// What the first line has before the version.
const FIRST_LINE: &str = "assaytrum-milter store entry ";
/// The version of the format that this release writes.
const VERSION: &str = "1";

/// The values in the block of a store entry. They describe the message that
/// follows (ORG-002, [Store entry](https://github.com/photom/assaytrum-milter/blob/main/docs/reference/store-entry.md#the-block)).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// The name of the store entry.
    pub id: AssaytrumId,
    /// When the verifier milter wrote the store entry.
    pub time: EntryTime,
    /// Why the message may get the next DKIM2 signature.
    pub reason: Reason,
    /// What the store entry has of the message.
    pub message: StoredPart,
    /// The number of bytes after the block.
    pub size: u64,
}

impl Block {
    /// Writes the block in version 1 of the format.
    pub fn to_bytes(&self) -> [u8; BLOCK_LENGTH] {
        // The lines have at most 306 bytes, with a size of 20 digits.
        let lines = format!(
            "{FIRST_LINE}{VERSION}\n\
             id: {}\n\
             time: {}\n\
             reason: {}\n\
             message: {}\n\
             size: {}\n",
            self.id.text(),
            self.time.text(),
            self.reason.text(),
            self.message.text(),
            self.size
        );
        let mut bytes = [b' '; BLOCK_LENGTH];
        for (place, byte) in bytes.iter_mut().zip(lines.bytes()) {
            *place = byte;
        }
        let [.., last] = &mut bytes;
        *last = b'\n';
        bytes
    }

    /// Reads the first bytes of a store entry, as the signer milter does.
    ///
    /// It gives the values only when the store entry follows each rule of
    /// [What the signer milter accepts](https://github.com/photom/assaytrum-milter/blob/main/docs/reference/store-entry.md#what-the-signer-milter-accepts).
    /// `id` is the Assaytrum ID that the signer milter looked for, and `after`
    /// is the number of bytes after the block.
    pub fn read(bytes: &[u8], id: &AssaytrumId, after: u64) -> Result<Block, InvalidEntry> {
        let lines = Lines::read(bytes)?;
        let block = Block {
            id: id.clone(),
            time: EntryTime::read(lines.time).ok_or(WrongPart::Time)?,
            reason: Reason::read(lines.reason).ok_or(WrongPart::Reason)?,
            message: StoredPart::read(lines.message).ok_or(WrongPart::Message)?,
            size: read_size(lines.size).ok_or(WrongPart::Size)?,
        };
        if lines.id != id.text() {
            return Err(InvalidEntry::Id);
        }
        if block.size != after {
            return Err(InvalidEntry::Size);
        }
        Ok(block)
    }
}

/// The values in the lines of a block as text.
struct Lines<'a> {
    id: &'a str,
    time: &'a str,
    reason: &'a str,
    message: &'a str,
    size: &'a str,
}

impl<'a> Lines<'a> {
    fn read(bytes: &'a [u8]) -> Result<Lines<'a>, WrongPart> {
        let Ok(text) = str::from_utf8(bytes) else {
            return Err(WrongPart::Layout);
        };
        let (version, rest) = take_line(text, FIRST_LINE).ok_or(WrongPart::Layout)?;
        // Another version can have other lines, so this comes before them.
        if version != VERSION {
            return Err(WrongPart::Version);
        }
        let (id, rest) = take_line(rest, "id: ").ok_or(WrongPart::Layout)?;
        let (time, rest) = take_line(rest, "time: ").ok_or(WrongPart::Layout)?;
        let (reason, rest) = take_line(rest, "reason: ").ok_or(WrongPart::Layout)?;
        let (message, rest) = take_line(rest, "message: ").ok_or(WrongPart::Layout)?;
        let (size, rest) = take_line(rest, "size: ").ok_or(WrongPart::Layout)?;
        if bytes.len() != BLOCK_LENGTH || rest.trim_start_matches(' ') != "\n" {
            return Err(WrongPart::Layout);
        }
        Ok(Lines {
            id,
            time,
            reason,
            message,
            size,
        })
    }
}

/// Gives the value of the first line of `text`, which begins with `start`, and
/// the text after the line. White space around the value isn't a part of any
/// line.
fn take_line<'a>(text: &'a str, start: &str) -> Option<(&'a str, &'a str)> {
    let (line, rest) = text.split_once('\n')?;
    let value = line.strip_prefix(start)?;
    if value.trim() != value {
        return None;
    }
    Some((value, rest))
}

/// Reads a whole number in the one form that the block has: without a sign,
/// without leading zeros and without separators.
fn read_size(text: &str) -> Option<u64> {
    let size = text.parse::<u64>().ok()?;
    if size.to_string() != text {
        return None;
    }
    Some(size)
}

/// The first rule of [What the signer milter accepts](https://github.com/photom/assaytrum-milter/blob/main/docs/reference/store-entry.md#what-the-signer-milter-accepts)
/// that a store entry breaks. The log names it (SIG-008).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidEntry {
    /// The block doesn't have the form of a version that the milter knows.
    Block(WrongPart),
    /// `id` is another Assaytrum ID.
    Id,
    /// `size` isn't the number of bytes after the block.
    Size,
}

impl Display for InvalidEntry {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            InvalidEntry::Block(WrongPart::Version) => {
                formatter.write_str("this release doesn't know the version of the block")
            }
            InvalidEntry::Block(part) => write!(formatter, "the block has a wrong {part}"),
            InvalidEntry::Id => formatter.write_str("`id` is another Assaytrum ID"),
            InvalidEntry::Size => {
                formatter.write_str("`size` isn't the number of bytes after the block")
            }
        }
    }
}

impl Error for InvalidEntry {}

impl From<WrongPart> for InvalidEntry {
    fn from(part: WrongPart) -> InvalidEntry {
        InvalidEntry::Block(part)
    }
}

/// What is wrong in a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WrongPart {
    /// Its length, its lines or the spaces after them.
    Layout,
    /// The version, which the milter doesn't know.
    Version,
    /// The value of `time`.
    Time,
    /// The value of `reason`.
    Reason,
    /// The value of `message`.
    Message,
    /// The value of `size`.
    Size,
}

impl Display for WrongPart {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            WrongPart::Layout => "layout",
            WrongPart::Version => "version",
            WrongPart::Time => "`time`",
            WrongPart::Reason => "`reason`",
            WrongPart::Message => "`message`",
            WrongPart::Size => "`size`",
        })
    }
}

/// Why a message may get the next DKIM2 signature (ORG-001).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// DKIM2 gives PASS.
    Pass,
    /// DKIM2 gives LOCALPASS, and all null body recipes come from the
    /// operator's own signing domains.
    NullBodyRecipe,
    /// DKIM2 gives FAIL, only because an arrangement leaves the next signature
    /// to the operator (ACT-011).
    Arrangement,
    /// An arrangement leaves the next signature to the operator, and the
    /// message has null body recipes from the operator's own signing domains.
    ArrangementAndNullBodyRecipe,
}

impl Reason {
    fn text(self) -> &'static str {
        match self {
            Reason::Pass => "pass",
            Reason::NullBodyRecipe => "null_body_recipe",
            Reason::Arrangement => "arrangement",
            Reason::ArrangementAndNullBodyRecipe => "arrangement, null_body_recipe",
        }
    }

    fn read(text: &str) -> Option<Reason> {
        match text {
            "pass" => Some(Reason::Pass),
            "null_body_recipe" => Some(Reason::NullBodyRecipe),
            "arrangement" => Some(Reason::Arrangement),
            "arrangement, null_body_recipe" => Some(Reason::ArrangementAndNullBodyRecipe),
            _ => None,
        }
    }
}

/// What a store entry has of the message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoredPart {
    /// The whole message.
    Complete,
    /// The header fields and the empty line after them, because the message
    /// has more than `store_entry_size` bytes (LIM-001).
    HeaderFields,
}

impl StoredPart {
    fn text(self) -> &'static str {
        match self {
            StoredPart::Complete => "complete",
            StoredPart::HeaderFields => "header_fields",
        }
    }

    fn read(text: &str) -> Option<StoredPart> {
        match text {
            "complete" => Some(StoredPart::Complete),
            "header_fields" => Some(StoredPart::HeaderFields),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BLOCK_LENGTH, Block, InvalidEntry, Reason, StoredPart, WrongPart};
    use crate::entry::{AssaytrumId, EntryTime};

    const EXAMPLE: &str = "mx1-company-test.4dVq2x1Tz9.k7q2m5xw3rbd6taj4yhn7zcv2e";

    /// The block of the example column in docs/reference/store-entry.md.
    fn example() -> Block {
        Block {
            id: AssaytrumId::from_field_value(EXAMPLE.as_bytes()).unwrap(),
            time: EntryTime::from_unix_seconds(1_798_640_405).unwrap(),
            reason: Reason::Pass,
            message: StoredPart::Complete,
            size: 48_213,
        }
    }

    /// The text of a block that begins with `lines`.
    fn filled(lines: &str) -> String {
        lines.to_owned() + &" ".repeat(BLOCK_LENGTH - lines.len() - 1) + "\n"
    }

    /// The text that `block` writes.
    fn written(block: &Block) -> String {
        String::from_utf8(block.to_bytes().to_vec()).unwrap()
    }

    #[test]
    fn entry_040_writes_the_block_of_the_example() {
        let lines = format!(
            "assaytrum-milter store entry 1\nid: {EXAMPLE}\ntime: 2026-12-30T14:20:05Z\n\
             reason: pass\nmessage: complete\nsize: 48213\n"
        );
        assert_eq!(lines.len(), 512 - 352);
        assert_eq!(written(&example()), filled(&lines));
    }

    #[test]
    fn entry_041_has_room_for_the_longest_lines() {
        let id = format!("{}.{}.{}", "m".repeat(63), "q".repeat(64), "a".repeat(26));
        let longest = Block {
            id: AssaytrumId::from_field_value(id.as_bytes()).unwrap(),
            reason: Reason::ArrangementAndNullBodyRecipe,
            message: StoredPart::HeaderFields,
            size: 1_073_741_824,
            ..example()
        };
        let lines = format!(
            "assaytrum-milter store entry 1\nid: {id}\ntime: 2026-12-30T14:20:05Z\n\
             reason: arrangement, null_body_recipe\nmessage: header_fields\nsize: 1073741824\n"
        );
        assert_eq!(lines.len(), 296);
        assert_eq!(written(&longest), filled(&lines));
    }

    #[test]
    fn entry_042_writes_each_reason() {
        let cases = [
            (Reason::Pass, "pass"),
            (Reason::NullBodyRecipe, "null_body_recipe"),
            (Reason::Arrangement, "arrangement"),
            (
                Reason::ArrangementAndNullBodyRecipe,
                "arrangement, null_body_recipe",
            ),
        ];
        for (reason, expected) in cases {
            let text = written(&Block {
                reason,
                ..example()
            });
            assert_eq!(
                text.lines().nth(3),
                Some(format!("reason: {expected}").as_str())
            );
        }
    }

    /// Reads the block `text` of the store entry with the example ID and
    /// 48,213 bytes after the block.
    fn read(text: &str) -> Result<Block, InvalidEntry> {
        Block::read(text.as_bytes(), &example().id, 48_213)
    }

    /// The example with `new` in place of `old`, and 512 bytes again.
    fn changed(old: &str, new: &str) -> String {
        let text = written(&example());
        assert!(text.contains(old), "{old}");
        filled(&(text.trim_end().replacen(old, new, 1) + "\n"))
    }

    #[test]
    fn entry_080_reads_the_values_that_were_written() {
        for reason in [
            Reason::Pass,
            Reason::NullBodyRecipe,
            Reason::Arrangement,
            Reason::ArrangementAndNullBodyRecipe,
        ] {
            for message in [StoredPart::Complete, StoredPart::HeaderFields] {
                let block = Block {
                    reason,
                    message,
                    ..example()
                };
                assert_eq!(read(&written(&block)), Ok(block));
            }
        }
    }

    #[test]
    fn entry_081_refuses_a_store_entry_of_another_size() {
        let bytes = example().to_bytes();
        let layout = InvalidEntry::Block(WrongPart::Layout);
        assert_eq!(layout.to_string(), "the block has a wrong layout");
        for cut in [&bytes[..0], &bytes[..511]] {
            assert_eq!(Block::read(cut, &example().id, 0), Err(layout));
        }
        for after in [0, 48_212, 48_214] {
            let read = Block::read(&bytes, &example().id, after);
            assert_eq!(read, Err(InvalidEntry::Size), "{after}");
        }
        assert_eq!(
            InvalidEntry::Size.to_string(),
            "`size` isn't the number of bytes after the block"
        );
    }

    #[test]
    fn entry_082_refuses_an_unknown_version() {
        assert_eq!(
            InvalidEntry::Block(WrongPart::Version).to_string(),
            "this release doesn't know the version of the block"
        );
        for version in ["2", "0", "01", ""] {
            let text = changed("entry 1", &format!("entry {version}"));
            let error = InvalidEntry::Block(WrongPart::Version);
            assert_eq!(read(&text), Err(error), "{version}");
        }
    }

    #[test]
    fn entry_083_refuses_a_store_entry_with_another_id() {
        let other = EXAMPLE.replace("4dVq", "4dVr");
        let other = AssaytrumId::from_field_value(other.as_bytes()).unwrap();
        let error = Block::read(&example().to_bytes(), &other, 48_213).unwrap_err();
        assert_eq!(error, InvalidEntry::Id);
        assert_eq!(error.to_string(), "`id` is another Assaytrum ID");
    }

    #[test]
    fn entry_084_refuses_another_layout() {
        let text = written(&example());
        let cases = [
            changed(
                "reason: pass\nmessage: complete\n",
                "message: complete\nreason: pass\n",
            ),
            changed("reason: pass\n", ""),
            changed("size: 48213", "size: 48213\nsize: 48213"),
            changed("reason: pass\n", "reason: pass\r\n"),
            changed("reason: pass", "reason:  pass"),
            changed("reason: pass", "Reason: pass"),
            text.replacen("   ", " \t ", 1),
            text.trim_end_matches('\n').to_owned() + " ",
        ];
        for text in &cases {
            assert_eq!(text.len(), BLOCK_LENGTH);
        }
        let other_lengths = [
            text.replacen("   ", "  ", 1),
            text.replacen("   ", "    ", 1),
        ];
        for text in cases.iter().chain(&other_lengths) {
            let error = InvalidEntry::Block(WrongPart::Layout);
            assert_eq!(read(text), Err(error), "{text}");
        }
    }

    #[test]
    fn entry_085_refuses_another_form_of_the_time() {
        for time in [
            "2026-12-30 14:20:05Z",
            "2026-12-30T14:20:05+00:00",
            "2026-12-30T14:20:05.5Z",
            "2026-13-01T00:00:00Z",
            "2027-02-29T00:00:00Z",
            "2026-12-30T24:00:00Z",
            "2026-00-30T14:20:05Z",
            "2026-12-00T14:20:05Z",
            "1969-12-31T23:59:59Z",
            "9999999999999999999-01-01T00:00:00Z",
        ] {
            let text = changed("2026-12-30T14:20:05Z", time);
            let error = InvalidEntry::Block(WrongPart::Time);
            assert_eq!(read(&text), Err(error), "{time}");
        }
    }

    #[test]
    fn entry_086_refuses_another_form_of_the_size() {
        for size in [
            "048213",
            "+48213",
            "48,213",
            "",
            "000000000000000000000000048213",
        ] {
            let text = changed("size: 48213", &format!("size: {size}"));
            let error = InvalidEntry::Block(WrongPart::Size);
            assert_eq!(read(&text), Err(error), "{size}");
        }
    }

    #[test]
    fn entry_087_refuses_an_unknown_reason_and_part() {
        for reason in ["Pass", "null_body_recipe, arrangement", ""] {
            let text = changed("reason: pass", &format!("reason: {reason}"));
            let error = InvalidEntry::Block(WrongPart::Reason);
            assert_eq!(read(&text), Err(error), "{reason}");
        }
        for part in ["body", "Complete", ""] {
            let text = changed("message: complete", &format!("message: {part}"));
            let error = InvalidEntry::Block(WrongPart::Message);
            assert_eq!(read(&text), Err(error), "{part}");
        }
    }

    #[test]
    fn entry_088_names_the_first_broken_rule() {
        let other = EXAMPLE.replace("4dVq", "4dVr");
        let other = AssaytrumId::from_field_value(other.as_bytes()).unwrap();
        let read = Block::read(&example().to_bytes(), &other, 48_214);
        assert_eq!(read, Err(InvalidEntry::Id));
    }
}
