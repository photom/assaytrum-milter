//! The block, the first 512 bytes of a store entry.

use super::{AssaytrumId, EntryTime};

/// The bytes of a block.
pub const BLOCK_LENGTH: usize = 512;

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
            "assaytrum-milter store entry 1\n\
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
}

#[cfg(test)]
mod tests {
    use super::{BLOCK_LENGTH, Block, Reason, StoredPart};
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
}
