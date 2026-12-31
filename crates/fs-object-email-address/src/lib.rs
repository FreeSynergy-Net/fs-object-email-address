//! Pattern: Value kind of the object contract – the e-mail address as a kind of object (`Email`), with its value type
//! [`EmailAddress`] and its refusal [`EmailProblem`].
//!
//! The kind declares what the contract enforces: an e-mail address is personal contact data, so it is `Sensitive` (a masked
//! `Debug`, plans and errors), seen by the owner only (the person's own choice per field widens it in a composite, never a const
//! here) and closed to an AI seat. A weakening is a breaking change of the kind: the golden row in `tests/declaration.rs`
//! turns red and forces the `VERSION` step in the same head.
//!
//! The crate depends on `fs-object` only: no other kernel crate.

mod email;
mod kind;
mod link;
mod problem;

#[cfg(test)]
mod oracle_tests;

pub use email::EmailAddress;
pub use kind::Email;
pub use problem::EmailProblem;
