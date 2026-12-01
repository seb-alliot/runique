use crate::migration::{types::Changes, unmigrated_type_changes};
use runique_i18n::t;

/// Says so loudly, in yellow on a terminal (crossterm: ANSI, or the Windows
/// console API on a terminal without it), plain when piped or with `NO_COLOR`.
pub(crate) fn warn_unmigrated_type_changes(changes: &[Changes]) {
    use crossterm::style::{Attribute, Color, Print, ResetColor, SetAttribute, SetForegroundColor};
    use std::io::IsTerminal;

    let lines = unmigrated_type_changes(changes);
    if lines.is_empty() {
        return;
    }
    let text = format!(
        "\n{}\n{}\n{}\n",
        t(runique_i18n::keys::cli::makemigrations::error::TYPE_CHANGE_NOT_MIGRATED),
        lines.join("\n"),
        t(runique_i18n::keys::cli::makemigrations::error::TYPE_CHANGE_WRITE_BY_HAND)
    );
    let mut err = std::io::stderr();
    let colored = err.is_terminal() && std::env::var_os("NO_COLOR").is_none();
    let printed = colored
        && crossterm::execute!(
            err,
            SetForegroundColor(Color::Yellow),
            SetAttribute(Attribute::Bold),
            Print(&text),
            SetAttribute(Attribute::Reset),
            ResetColor
        )
        .is_ok();
    if !printed {
        eprint!("{text}");
    }
}
