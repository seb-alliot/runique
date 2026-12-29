//! What concerns an account and its groups: membership, rank, rights, handover.
#[cfg(feature = "admin")]
pub mod group_transfer;
pub mod handover;
#[cfg(feature = "admin")]
pub mod membership;
#[cfg(feature = "admin")]
pub mod rank;
#[cfg(feature = "admin")]
pub mod rights_grid;
