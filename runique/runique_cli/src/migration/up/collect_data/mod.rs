//! `migration up` 1: what the master hands over. The rest is not written
//! yet.
mod from_master;
mod recover;
mod status;

pub(super) use from_master::from_master;
