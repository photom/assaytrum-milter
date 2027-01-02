//! The verifier milter: the checks on a message, and what happens to it
//! (ROL-001).

mod deletions;

pub use deletions::{Deletion, Deletions};
