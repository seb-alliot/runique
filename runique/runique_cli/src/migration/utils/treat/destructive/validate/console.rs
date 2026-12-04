use std::io::IsTerminal;

use dialoguer::{Select, theme::ColorfulTheme};
use runique_i18n::{t, tf};

use crate::migration::utils::treat::destructive::treat::DestructiveItem;

/// Asks about one table, given its destructive elements: true lets them
/// through.
pub(crate) type Ask = Box<dyn Fn(&str, &[DestructiveItem]) -> bool + Send + Sync>;

/// Who answers the question per table.
pub(crate) enum Console {
    /// No one: a run with destructive elements stops, unless `--force`.
    None,
    /// The developer in the terminal, or the answers a test gives.
    Ask(Ask),
}

impl Console {
    /// The terminal the command runs in; none when its input or its output
    /// is redirected (a CI, a script).
    pub(crate) fn terminal() -> Self {
        if std::io::stdin().is_terminal() && std::io::stderr().is_terminal() {
            Self::Ask(Box::new(ask_in_terminal))
        } else {
            Self::None
        }
    }
}

/// Lists the destructive elements of `table`, then asks. Anything but a
/// "yes", the question left (Esc) included, is a refusal.
fn ask_in_terminal(table: &str, items: &[DestructiveItem]) -> bool {
    use runique_i18n::keys::cli::makemigrations::{info, label};
    eprintln!("\n{}", tf(info::DESTRUCTIVE_TABLE, &[table]));
    for item in items {
        eprintln!("{item}");
    }
    let choices = vec![
        t(label::ANSWER_YES).to_string(),
        t(label::ANSWER_NO).to_string(),
    ];
    matches!(
        Select::with_theme(&ColorfulTheme::default())
            .with_prompt(t(label::DESTRUCTIVE_APPLY))
            .items(&choices)
            .default(1)
            .interact(),
        Ok(0)
    )
}
