//! Orchestrator 3: the batch of the run, worked out on the folder of the
//! migrations as the read found it (`folder`), then a file of a migration
//! the folder already holds refused (`existing`). What can't run with `up`
//! was refused by the organizer, before the build (`builder_order`, its
//! validation).
mod existing;
mod folder;
mod validated_run;

use super::*;
use folder::ValidateFolder;
pub(crate) use validated_run::Validated;
