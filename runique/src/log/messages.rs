//! `messages!`: the functions that write the log lines of a theme.
//!
//! ```rust,ignore
//! messages! {
//!     fn list(%resource, page, rows) [admin.list] => keys::admin::log::LIST;
//! }
//! ```
//!
//! declares `list(resource, page, rows)`. Its line has the target of the theme
//! (`runique::log::admin`) and an `at` field: the file and line of the caller.
//!
//! A parameter is a field of the line, written as `tracing` does: `%name` with
//! `Display`, `?name` with `Debug`, `name` as the number, boolean or text it
//! is. `{name}` fills a `{}` of the message instead. `%&name` and `{&name}` take
//! a reference: a primary key is written so, since it is a `String` with
//! `pk-string`, which a call by value would move.
//!
//! In brackets, when the line is written:
//! - `[admin.list]`: when that channel is on, at its level;
//! - `[errors.render or WARN]`: always, at the level of the channel or `WARN`;
//! - `[templates.load, builder.templates]`: at the level of the first one on;
//! - `[ERROR]`: always, at that level.

/// Writes one line of the theme: `TARGET` is the constant of its file.
macro_rules! write_line {
    ($level:expr, [$($field:tt)*], $format:literal, $text:expr) => {
        $crate::runique_log!(
            $level,
            target: TARGET,
            $($field)*
            at = %::std::panic::Location::caller(),
            $format,
            $text
        )
    };
}

/// The level a line is written at, `None` when it isn't.
macro_rules! line_level {
    ($domain:ident . $channel:ident) => {
        $crate::log::log_level!($domain.$channel)
    };
    ($domain:ident . $channel:ident or $level:ident) => {
        Some($crate::log::log_level!($domain.$channel).unwrap_or(::tracing::Level::$level))
    };
    ($domain:ident . $channel:ident, $other_domain:ident . $other:ident) => {
        $crate::log::log_level!($domain.$channel).or($crate::log::log_level!($other_domain.$other))
    };
    ($level:ident) => {
        Some(::tracing::Level::$level)
    };
}

macro_rules! messages {
    ($(
        $(#[$attribute:meta])*
        fn $name:ident($($parameters:tt)*) [$($level:tt)*] => $key:expr $(, $format:literal)?;
    )*) => {$(
        $crate::log::messages::message! {
            ($(#[$attribute])* $name) ($($level)*) ($key $(, $format)?) () () () $($parameters)*
        }
    )*};
}

/// One function of `messages!`: its parameters are read one by one into the
/// three groups `(parameters) (fields) (values of the message)`.
macro_rules! message {
    ($head:tt $level:tt $key:tt ($($p:tt)*) ($($f:tt)*) $v:tt % & $name:ident $(, $($rest:tt)*)?) => {
        $crate::log::messages::message! {
            $head $level $key
            ($($p)* $name: &impl ::std::fmt::Display,) ($($f)* $name = %$name,) $v $($($rest)*)?
        }
    };
    ($head:tt $level:tt $key:tt ($($p:tt)*) ($($f:tt)*) $v:tt % $name:ident $(, $($rest:tt)*)?) => {
        $crate::log::messages::message! {
            $head $level $key
            ($($p)* $name: impl ::std::fmt::Display,) ($($f)* $name = %$name,) $v $($($rest)*)?
        }
    };
    ($head:tt $level:tt $key:tt ($($p:tt)*) ($($f:tt)*) $v:tt ? $name:ident $(, $($rest:tt)*)?) => {
        $crate::log::messages::message! {
            $head $level $key
            ($($p)* $name: impl ::std::fmt::Debug,) ($($f)* $name = ?$name,) $v $($($rest)*)?
        }
    };
    ($head:tt $level:tt $key:tt ($($p:tt)*) ($($f:tt)*) $v:tt $name:ident $(, $($rest:tt)*)?) => {
        $crate::log::messages::message! {
            $head $level $key
            ($($p)* $name: impl ::tracing::Value,) ($($f)* $name = $name,) $v $($($rest)*)?
        }
    };
    ($head:tt $level:tt $key:tt ($($p:tt)*) $f:tt ($($v:tt)*) {& $name:ident} $(, $($rest:tt)*)?) => {
        $crate::log::messages::message! {
            $head $level $key
            ($($p)* $name: &impl ::std::fmt::Display,) $f ($($v)* $name,) $($($rest)*)?
        }
    };
    ($head:tt $level:tt $key:tt ($($p:tt)*) $f:tt ($($v:tt)*) {$name:ident} $(, $($rest:tt)*)?) => {
        $crate::log::messages::message! {
            $head $level $key
            ($($p)* $name: impl ::std::fmt::Display,) $f ($($v)* &$name,) $($($rest)*)?
        }
    };
    ($head:tt $level:tt ($key:expr) $p:tt $f:tt $v:tt) => {
        $crate::log::messages::message! { $head $level ($key, "{}") $p $f $v }
    };
    (
        ($(#[$attribute:meta])* $name:ident) ($($level:tt)*) ($key:expr, $format:literal)
        ($($p:tt)*) ($($f:tt)*) ()
    ) => {
        $(#[$attribute])*
        #[track_caller]
        pub(crate) fn $name($($p)*) {
            if let Some(level) = $crate::log::messages::line_level!($($level)*) {
                $crate::log::messages::write_line!(
                    level, [$($f)*], $format, $crate::translation::t($key)
                );
            }
        }
    };
    (
        ($(#[$attribute:meta])* $name:ident) ($($level:tt)*) ($key:expr, $format:literal)
        ($($p:tt)*) ($($f:tt)*) ($($v:tt)+)
    ) => {
        $(#[$attribute])*
        #[track_caller]
        pub(crate) fn $name($($p)*) {
            if let Some(level) = $crate::log::messages::line_level!($($level)*) {
                let values: &[&dyn ::std::fmt::Display] = &[$($v)*];
                $crate::log::messages::write_line!(
                    level, [$($f)*], $format, $crate::translation::tf($key, values)
                );
            }
        }
    };
}

pub(in crate::log) use {line_level, message, messages, write_line};
