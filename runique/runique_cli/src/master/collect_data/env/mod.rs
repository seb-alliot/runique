//! Master 1.1: the keys of `.env`, loaded into the process, then read.
mod configuration;
mod of_project;
mod read_env;

pub(in crate::master) use read_env::CollectEnv;
