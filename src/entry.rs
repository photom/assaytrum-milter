//! The Assaytrum ID and the format of a store entry (ORG-002, ORG-003).

mod block;
mod id;
mod message;
mod time;

pub use block::{BLOCK_LENGTH, Block, InvalidEntry, Reason, StoredPart, WrongPart};
pub use id::{AssaytrumId, InvalidPart, MtaId, QueueId, RandomFailure, RandomSource};
pub use message::{HeaderSection, StoredMessage};
pub use time::EntryTime;

#[cfg(test)]
mod tests {
    use super::{
        AssaytrumId, BLOCK_LENGTH, Block, EntryTime, HeaderSection, MtaId, QueueId, RandomFailure,
        RandomSource, Reason, StoredMessage, StoredPart,
    };
    use crate::random::Random;

    /// A random source for one Assaytrum ID.
    struct Given([u8; 16]);

    impl RandomSource for Given {
        fn random_bytes(&self) -> Result<[u8; 16], RandomFailure> {
            Ok(self.0)
        }
    }

    fn any_id(random: &mut Random) -> AssaytrumId {
        let mta_id = MtaId::new(&random.text(b"aZ0-", 63)).unwrap();
        let queue_id = QueueId::new(&random.text(b"aZ0", 64)).unwrap();
        AssaytrumId::new(mta_id, queue_id, &Given(random.bytes())).unwrap()
    }

    /// A time of any day from 1970 to 9999.
    fn any_time(random: &mut Random) -> EntryTime {
        let seconds = random.below(2_932_897) * 86_400 + random.below(86_400);
        EntryTime::from_unix_seconds(u64::try_from(seconds).unwrap()).unwrap()
    }

    /// A message with up to three header fields and up to three parts of a
    /// body, as its store entry has it when `store_entry_size` is 100.
    fn any_message(random: &mut Random) -> (StoredMessage, Vec<u8>) {
        let mut section = HeaderSection::new("X-Assaytrum-ID");
        for _ in 0..random.below(4) {
            let name = random.text(b"aZ-", 9);
            section.add(name.as_bytes(), random.text(b"a \t\r\n\xff", 20).as_bytes());
        }
        let mut bytes = section.finish();
        let mut message = StoredMessage::new(u64::try_from(bytes.len()).unwrap(), 100);
        for _ in 0..random.below(4) {
            let part = random.text(b"a \0\r\n\xff", 50);
            if message.takes(u64::try_from(part.len()).unwrap()) {
                bytes.extend_from_slice(part.as_bytes());
            }
        }
        bytes.truncate(usize::try_from(message.size()).unwrap());
        (message, bytes)
    }

    #[test]
    fn entry_089_reads_each_store_entry_that_it_writes() {
        let reasons = [
            Reason::Pass,
            Reason::NullBodyRecipe,
            Reason::Arrangement,
            Reason::ArrangementAndNullBodyRecipe,
        ];
        let mut random = Random::new(89);
        let mut complete = 0;
        for _ in 0..2_000 {
            let (message, bytes) = any_message(&mut random);
            let block = Block {
                id: any_id(&mut random),
                time: any_time(&mut random),
                reason: reasons[random.below(4)],
                message: message.part(),
                size: message.size(),
            };
            let store_entry = [block.to_bytes().as_slice(), &bytes].concat();

            let (first, rest) = store_entry.split_at(BLOCK_LENGTH);
            let after = u64::try_from(rest.len()).unwrap();
            assert_eq!(Block::read(first, &block.id, after).as_ref(), Ok(&block));
            assert_eq!(rest, bytes);
            if block.message == StoredPart::Complete {
                complete += 1;
            }
        }
        // Both kinds of store entries came up often enough.
        assert!((500..1_500).contains(&complete), "{complete}");
    }
}
