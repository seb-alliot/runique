//! Resource keys of the framework's tables: the key of their `ModelMeta` and
//! of their rows in `eihwaz_groupes_droits`.

/// Accounts (`eihwaz_users`).
pub const USERS: &str = "users";
/// Groups (`eihwaz_groupes`).
pub const GROUPES: &str = "groupes";
/// Rights (`eihwaz_groupes_droits`).
pub const DROITS: &str = "droits";
/// Memberships (`eihwaz_users_groupes`).
pub const USERS_GROUPES: &str = "users_groupes";

/// A group's row never targets one of these: the database refuses it
/// (CHECK). Changing this list on a live base needs a migration.
pub const FRAMEWORK_KEYS: &[&str] = &[USERS, GROUPES, DROITS, USERS_GROUPES];
