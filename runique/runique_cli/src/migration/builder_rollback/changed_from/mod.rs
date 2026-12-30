//! The `changed_from` a `migration up` had taken out of the models, put back
//! once a `migration down` took the renames back: without them, the next
//! `makemigrations` would drop what was renamed and create it again, empty.
//!
//! The entity files are the developer's: only the directive is added, and
//! the file is read again before it is kept.
mod edits;
mod put_back;

pub(crate) use put_back::put_back;
