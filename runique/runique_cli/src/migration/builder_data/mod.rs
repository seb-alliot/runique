//! The builder of the data: what the orchestrator needs to know before it
//! writes a file. Its reading (`read`) says what the project declares and
//! what it has migrated; it changes nothing.
pub(crate) mod create;
pub(crate) mod delete;
pub(crate) mod diff;
pub(crate) mod read;
pub(crate) mod rename;
pub(crate) mod update;
