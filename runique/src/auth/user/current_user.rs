//! The signed-in account as one request sees it: who it is, and what it may
//! do (`rights_on`). Built by the auth middleware, read by the admin's gate,
//! Prisme and the developer's views.
use serde::{Deserialize, Serialize};

use crate::{
    auth::permissions::{Group, Permission, rank::Rank, rights::Crud},
    schema::pk_type::Pk,
};

/// Authenticated user injected into request extensions.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CurrentUser {
    pub id: Pk,
    pub username: String,
    pub rank: Rank,
    /// User groups (each group contains its permissions)
    pub groups: Vec<Group>,
    /// An admin's own rights, set by the director on this account. Empty for
    /// every other rank: the director and the superuser have them all,
    /// member's come from this groups.
    #[serde(default)]
    pub rights: Vec<Permission>,
}

impl CurrentUser {
    /// Whether the user may read `resource_key`, whatever his rank.
    #[must_use]
    pub fn can_access_resource(&self, resource_key: &str) -> bool {
        self.rights_on(resource_key).crud.has(Crud::Read)
    }

    /// Member of at least one group that opens the admin panel.
    #[must_use]
    pub fn is_staff(&self) -> bool {
        self.groups.iter().any(|g| g.is_staff)
    }

    /// Checks if the user can access the admin panel.
    #[must_use]
    pub fn can_access_admin(&self) -> bool {
        self.rank > Rank::Member || self.is_staff()
    }
}
