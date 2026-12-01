use super::{LibState, position_framework_migrations, render_lib};

/// The `lib.rs` of a migration crate with no model of its own yet: the
/// framework's tables only. `runique new` writes it; `makemigrations` would
/// produce the very same file.
pub(crate) fn initial_lib() -> String {
    let mut state = LibState::default();
    position_framework_migrations(&mut state);
    render_lib(&state)
}
