//! ENTRY-090: the reader of a block, with any 512 bytes. Hardly any input would
//! be a right block. The input therefore says which bits of a right one change:
//! its first 8 bytes stand for the number of bytes after the block, and the
//! others for the block. A zero, or a byte that the input doesn't have, changes
//! nothing.

#![no_main]

use assaytrum_milter::entry::{AssaytrumId, Block, EntryTime, Reason, StoredPart};

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let (after, changes) = match input.split_first_chunk() {
        Some((first, rest)) => (48_213 ^ u64::from_le_bytes(*first), rest),
        None => (48_213, input),
    };
    let id = "mx1-company-test.4dVq2x1Tz9.k7q2m5xw3rbd6taj4yhn7zcv2e";
    let id = AssaytrumId::from_field_value(id.as_bytes()).unwrap();
    let block = Block {
        id: id.clone(),
        time: EntryTime::from_unix_seconds(1_798_640_405).unwrap(),
        reason: Reason::Pass,
        message: StoredPart::Complete,
        size: 48_213,
    };
    let mut bytes = block.to_bytes();
    for (byte, change) in bytes.iter_mut().zip(changes) {
        *byte ^= change;
    }
    if let Ok(block) = Block::read(&bytes, &id, after) {
        assert_eq!(block.to_bytes(), bytes);
    }
});
