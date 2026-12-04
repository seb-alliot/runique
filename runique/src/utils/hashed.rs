use crate::translation::{t, tf};

/// `password` hashed by `hash`. An empty password is refused before any
/// hashing; the error of `hash` comes back as the message to show.
pub(crate) fn hashed<E: std::fmt::Display>(
    password: &str,
    hash: impl FnOnce(&str) -> Result<String, E>,
) -> Result<String, String> {
    if password.is_empty() {
        return Err(t(runique_i18n::keys::framework::forms::error::PASSWORD_EMPTY).into_owned());
    }
    hash(password).map_err(|e| {
        tf(
            runique_i18n::keys::framework::forms::error::HASH,
            &[&e.to_string()],
        )
    })
}
