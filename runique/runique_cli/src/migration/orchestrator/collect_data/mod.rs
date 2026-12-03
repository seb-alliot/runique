//! Orchestrator 1: what it takes from the master, hands to the data
//! builder, takes back, and the way it then goes.
use super::*;

mod answers;

pub use answers::Diff;
pub(in crate::migration::orchestrator) use answers::answers_of;

mod from_master;
mod recover;
mod route;
mod transmit;

pub(crate) use recover::Recover;
pub(crate) use route::CollectRoute;
pub(crate) use transmit::Transmit;
