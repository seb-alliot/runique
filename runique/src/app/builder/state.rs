//! Which once-only settings the builder already holds, carried in its type:
//! calling one of them a second time doesn't compile, rather than silently
//! replacing the first call.
//!
//! The state is a tuple with one slot per setting (public URL, routes, logs,
//! password reset, database, session duration), each [`No`] until
//! set, [`Yes`] after. Settings that compose (`core`, `middleware`,
//! `static_files`, `with_admin`, `with_custom_db`, `statics`) take no slot.
//!
//! [`No`]: state::No
//! [`Yes`]: state::Yes

/// The setting isn't set yet.
pub struct No;
/// The setting is set: it can't be set again.
pub struct Yes;

/// A builder that holds none of the once-only settings yet.
pub type Fresh = (No, No, No, No, No, No);

mod sealed {
    pub trait Sealed {}
    impl Sealed for super::No {}
}

macro_rules! once_only {
    ($(#[$doc:meta])* $name:ident, $message:literal, $label:literal, $note:literal) => {
        $(#[$doc])*
        #[diagnostic::on_unimplemented(message = $message, label = $label, note = $note)]
        pub trait $name: sealed::Sealed {}
        impl $name for No {}
    };
}

once_only!(
    /// `with_public_url()` not called yet.
    PublicUrlUnset,
    "`with_public_url()` has already been called on this builder",
    "a second `with_public_url()` would silently replace the first",
    "keep a single `.with_public_url(...)` with the production address; `RUNIQUE_ENV=dev` uses the local server instead"
);
once_only!(
    /// `routes()` not called yet.
    RoutesUnset,
    "`routes()` has already been called on this builder",
    "a second `routes()` would replace every route of the first",
    "build a single `Router` (merge or nest the others into it) and pass it once"
);
once_only!(
    /// `with_log()` not called yet.
    LogUnset,
    "`with_log()` has already been called on this builder",
    "a second `with_log()` would start again from an empty log configuration",
    "set every category in a single `.with_log(|l| ...)`"
);
once_only!(
    /// `with_password_reset()` not called yet.
    PasswordResetUnset,
    "`with_password_reset()` has already been called on this builder",
    "a second `with_password_reset()` would start again from the default configuration",
    "configure everything in a single `.with_password_reset(|pr| ...)`"
);
once_only!(
    /// Neither `with_database()` nor `with_database_config()` called yet.
    DatabaseUnset,
    "the database has already been set on this builder",
    "`with_database()` and `with_database_config()` set the same database: a second call would replace the first",
    "pass a single connection or a single configuration"
);
once_only!(
    /// `with_session_duration()` not called yet.
    SessionDurationUnset,
    "`with_session_duration()` has already been called on this builder",
    "a second `with_session_duration()` would silently replace the first",
    "keep a single `.with_session_duration(...)`"
);
