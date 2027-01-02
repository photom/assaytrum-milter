//! The Assaytrum ID and the format of a store entry (ORG-002, ORG-003).

mod id;

pub use id::{AssaytrumId, InvalidPart, MtaId, QueueId, RandomFailure, RandomSource};
