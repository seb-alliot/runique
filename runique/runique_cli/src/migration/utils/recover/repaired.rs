use crate::utils::Refusal;
use anyhow::{Context, Result};
#[cfg(test)]
use runique_i18n::tf;
use std::path::Path;

/// Whether a run the power cut short was taken back in `dir`: `outcome` is
/// what the atomic builder answered. What could not be repaired stops the
/// command, with the folder named and the cause kept. Nothing is shown
/// here: the caller says it.
pub(super) fn repaired(dir: &Path, outcome: std::io::Result<bool>) -> Result<bool> {
    outcome.with_context(|| {
        Refusal::new(
            runique_i18n::keys::cli::recover::error::INTERRUPTED_RUN,
            [dir.display()],
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atomic::tests::{TempDir, cut_journal};
    use crate::migration::utils::recover::{
        repair_interrupted_run, repair_interrupted_run_with_entities,
    };
    use std::fs;

    // Nothing to repair, or repaired: the command goes on. What could not be
    // repaired stops it, with the folder named and the cause kept.
    #[test]
    fn a_repair_that_failed_names_the_folder() {
        let dir = Path::new("some/folder");
        assert!(!repaired(dir, Ok(false)).unwrap());
        assert!(repaired(dir, Ok(true)).unwrap());

        let error = repaired(dir, Err(std::io::Error::other("disk"))).unwrap_err();
        assert_eq!(
            error.to_string(),
            tf(
                runique_i18n::keys::cli::recover::error::INTERRUPTED_RUN,
                &[dir.display()]
            )
        );
        assert_eq!(error.root_cause().to_string(), "disk");
    }

    // A folder with no journal is left as it is; one with the journal of a
    // batch cut before it placed anything is put back, and its journal goes.
    #[test]
    fn a_cut_run_is_repaired_unless_files_changed_since() {
        for with_entities in [false, true] {
            let dir = TempDir::new();
            let (migrations, entities) = (dir.join("migrations"), dir.join("entities"));
            fs::create_dir_all(&migrations).unwrap();
            fs::create_dir_all(&entities).unwrap();
            fs::write(migrations.join("lib.rs"), "kept").unwrap();
            let repair = || {
                if with_entities {
                    repair_interrupted_run_with_entities(&migrations, &entities)
                } else {
                    repair_interrupted_run(&migrations)
                }
            };
            let before = dir.entries();

            repair().unwrap();
            assert_eq!(dir.entries(), before);

            // Cut once its journal was written: nothing was placed yet.
            cut_journal(
                &migrations,
                false,
                &[("lib.rs", true), ("new.rs", false)],
                &[],
            );
            assert!(crate::atomic::interrupted(&migrations));
            repair().unwrap();
            assert!(!crate::atomic::interrupted(&migrations), "{with_entities}");
            assert_eq!(dir.entries(), before, "{with_entities}");
            assert_eq!(
                fs::read_to_string(migrations.join("lib.rs")).unwrap(),
                "kept"
            );

            // A file changed since: nothing is touched, the journal stays, and
            // the folder is named.
            cut_journal(
                &migrations,
                false,
                &[("lib.rs", true), ("new.rs", false)],
                &[],
            );
            fs::write(migrations.join("new.rs"), "someone's").unwrap();
            let error = repair().unwrap_err();
            assert_eq!(
                error.to_string(),
                tf(
                    runique_i18n::keys::cli::recover::error::INTERRUPTED_RUN,
                    &[migrations.display()]
                ),
                "{with_entities}"
            );
            assert!(crate::atomic::interrupted(&migrations));
            assert_eq!(
                fs::read_to_string(migrations.join("new.rs")).unwrap(),
                "someone's"
            );
        }
    }
}
