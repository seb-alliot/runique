//! Step 2, what the master makes of what it read, once whatever the
//! command: the features of `runique` that are on in the project, then the
//! type `Pk` stands for there.
//!
//! `Pk` follows a feature of `runique` (`big-pk`, `pk-uuid`, `pk-string`). The command is
//! built once and serves every project: its own features say nothing of the
//! project's, so it asks cargo which ones the project turns on. The same
//! answer names the engine the project is compiled for (`validate`).
mod features;
mod primary_key;
#[cfg(test)]
mod tests;

#[cfg(test)]
pub(in crate::master) use features::features_of;
pub(in crate::master) use features::{EngineData, TreatFeatures};
pub(in crate::master) use primary_key::TreatPrimaryKey;
