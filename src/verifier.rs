//! The verifier milter: the checks on a message, and what happens to it
//! (ROL-001).

mod deletions;
mod from_fields;
mod message;
mod running_check;
mod users_mail;

pub use deletions::{Deletion, Deletions};
pub use message::{CheckedMessage, HeaderChanges, Message};
pub use running_check::{CheckStopped, RunningCheck};
pub use users_mail::users_mail;

use assaytrum::{FieldForm, LeadingSpace, LineBreak};

/// The form in which an MTA gives the value of a header field: with its leading
/// space, and a bare LF between folded lines.
const FIELD_FORM: FieldForm = FieldForm {
    folds: LineBreak::Lf,
    leading_space: LeadingSpace::Kept,
};
