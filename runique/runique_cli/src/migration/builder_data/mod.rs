//! The builder of the data: what the orchestrator needs to know before it
//! writes a file. Its reading (`read`) says what the project declares and
//! what it has migrated; it changes nothing.
pub(crate) mod create;
mod delete;
pub(crate) mod diff;
pub(crate) mod read;
mod rename;
mod update;
