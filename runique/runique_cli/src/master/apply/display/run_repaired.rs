use std::path::Path;

use runique_i18n::tf;

/// Says that a run the power cut short was taken back in `dir`.
pub(crate) fn run_repaired(dir: &Path) {
    println!(
        "{}",
        tf(
            runique_i18n::keys::cli::recover::info::RUN_REPAIRED,
            &[dir.display()]
        )
    );
}
