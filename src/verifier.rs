//! The verifier milter: the checks on a message, and what happens to it
//! (ROL-001).

mod deletions;
mod running_check;
mod users_mail;

pub use deletions::{Deletion, Deletions};
pub use running_check::{CheckStopped, RunningCheck};
pub use users_mail::users_mail;
