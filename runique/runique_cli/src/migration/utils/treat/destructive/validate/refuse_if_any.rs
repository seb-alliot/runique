use anyhow::Result;
use runique_i18n::t;

use crate::utils::Refusal;

/// Prints `messages` under the translated `header_key`, then bails with the translated
/// `bail_key` — the shared "list every violation, then stop" shape behind both
/// `check_destructive` (forceable) and `refuse_long_names` (never forceable, always
/// passes `force: false`). An empty `messages` or `force: true` is a silent no-op.
pub(crate) fn refuse_if_any(
    messages: &[String],
    header_key: &str,
    bail_key: &'static str,
    force: bool,
) -> Result<()> {
    if messages.is_empty() || force {
        return Ok(());
    }

    eprintln!("\n{}", t(header_key));
    for msg in messages {
        eprintln!("{}", msg);
    }
    Err(Refusal::bare(bail_key).into())
}
