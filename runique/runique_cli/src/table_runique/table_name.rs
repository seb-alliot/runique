//! The names of the framework's tables: written once here, so that a name
//! mistyped elsewhere is a compile error, not a table missing at run time.

/// Accounts.
pub const USERS: &str = "eihwaz_users";
/// Groups.
pub const GROUPES: &str = "eihwaz_groupes";
/// Rights of a group or of an admin account.
pub const GROUPES_DROITS: &str = "eihwaz_groupes_droits";
/// Memberships of an account in a group.
pub const USERS_GROUPES: &str = "eihwaz_users_groupes";
/// Sessions.
pub const SESSIONS: &str = "eihwaz_sessions";
/// History of the changes.
pub const HISTORY: &str = "eihwaz_history";
/// Password-reset tokens.
pub const RESET_TOKENS: &str = "eihwaz_reset_tokens";
/// The `migration up` runs: the migrations each one applied. Written by the
/// command only.
pub const MIGRATION: &str = "eihwaz_migration";
