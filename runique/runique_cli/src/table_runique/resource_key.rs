//! Resource keys of the framework's tables: the key of their `ModelMeta` and
//! of their rows in `eihwaz_rights`.

/// Accounts (`eihwaz_users`).
pub const USERS: &str = "users";
/// Groups (`eihwaz_groups`).
pub const GROUPS: &str = "groups";
/// Rights (`eihwaz_rights`).
pub const RIGHTS: &str = "rights";
/// Memberships (`eihwaz_users_groups`).
pub const USERS_GROUPS: &str = "users_groups";

/// A group's row never targets one of these: the database refuses it
/// (CHECK). Changing this list on a live base needs a migration.
pub const FRAMEWORK_KEYS: &[&str] = &[USERS, GROUPS, RIGHTS, USERS_GROUPS];
