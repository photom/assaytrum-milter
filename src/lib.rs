//! The library part of assaytrum-milter, for its program and its integration
//! tests. It isn't published as a crate, and its API can change at any time.

// No module can allow or expect a lint that the crate forbids, so the
// disallowed methods of clippy.toml have no exceptions (QLT-006).
#![forbid(clippy::disallowed_methods)]

pub mod action;
pub mod entry;
pub mod settings;
pub mod verifier;

#[cfg(test)]
mod checked;
#[cfg(test)]
mod random;
