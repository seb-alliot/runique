//! Password reset tokens: DB-backed, single-use, hashed token store
//! (table `eihwaz_reset_tokens`).
//!
//! The raw token lives only in the email link. The DB stores its **hash**, so a
//! DB read leak cannot be replayed. The reset target is the `user_id` carried by
//! the token row (server-derived), never a URL/form field (IDOR-safe). The
//! typed email on the reset form is checked against that account in the
//! database; it is never carried in the link.
mod token;
pub use token::{consume, consume_in_transaction, generate, peek, resolve};

mod entity;
