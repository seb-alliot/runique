//! Orchestrator 3.1: the batch of the run, worked out on what the read read
//! of the folder of the migrations, never on the disk.
mod check_folder;
mod planned_entities_mod;
mod planned_lib;

pub(in crate::migration::orchestrator) use check_folder::ValidateFolder;
