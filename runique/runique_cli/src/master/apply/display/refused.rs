use std::path::Path;

use super::errors_link;
use crate::{
    atomic::interrupted,
    migration::utils::{MAKEMIGRATIONS, error_files, errors_dir, journal, write_files},
    utils::Refusal,
};

/// What the developer is shown of a command that was refused: `command` is
/// its folder in `errors/` (`MAKEMIGRATIONS`, `UP`, `DOWN`). A refusal about
/// tables, enums or files leaves its reason in `errors/<command>/`, one file
/// each, and the console only gives a generic message with the link of the
/// folder; any other is shown as it is. Either way the files of the run
/// before are taken away: the folder tells the last run only.
///
/// Nothing is written in a folder of migrations that is not there, nor in
/// one where a cut run still waits to be taken back: the refusal is then
/// shown as it is.
pub(in crate::master) fn refused(
    error: anyhow::Error,
    migrations_path: &str,
    command: &str,
) -> anyhow::Error {
    let folder = Path::new(migrations_path);
    if !folder.is_dir() || interrupted(folder) {
        return error;
    }
    let about = Refusal::about_of(&error);
    let reason: Vec<String> = error.chain().map(|cause| cause.to_string()).collect();
    let dir = errors_dir(migrations_path, command);
    let written = journal(
        migrations_path,
        None,
        error_files(&dir, &about, &reason.join("\n")),
    )
    .and_then(write_files);
    match written {
        Ok(()) if !about.is_empty() && command == MAKEMIGRATIONS => Refusal::new(
            runique_i18n::keys::cli::makemigrations::error::SEE_ERRORS,
            [errors_link(&dir)],
        )
        .into(),
        Ok(()) if !about.is_empty() => Refusal::new(
            runique_i18n::keys::cli::migrate::error::SEE_ERRORS,
            [command.to_string(), errors_link(&dir)],
        )
        .into(),
        Ok(()) | Err(_) => error,
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use anyhow::Context;
    use runique_i18n::{
        keys::cli::makemigrations::error::{
            CANNOT_PARSE, DUPLICATE_TABLE, PARSE_ERROR, SEE_ERRORS, TABLES_DIFFER_BY_CASE,
        },
        tf,
    };

    use super::*;
    use crate::{
        atomic::tests::{TempDir, cut_journal},
        migration::utils::{DOWN, UP},
    };

    fn project() -> (TempDir, String) {
        let dir = TempDir::new();
        let migrations = dir.join("migration/src");
        fs::create_dir_all(&migrations).unwrap();
        let path = migrations.to_string_lossy().into_owned();
        (dir, path)
    }

    // One file per table, each holding the reason; the console is told
    // where, and no longer why.
    #[test]
    fn a_refusal_about_tables_is_written_one_file_each() {
        let (dir, migrations) = project();
        let refusal = Refusal::new(TABLES_DIFFER_BY_CASE, ["Post", "page"])
            .about_table("Post")
            .about_table("page");
        let reason = refusal.to_string();
        let shown = refused(refusal.into(), &migrations, MAKEMIGRATIONS);

        let errors = dir.join("migration/src/errors/makemigrations");
        assert_eq!(
            shown.downcast_ref::<Refusal>(),
            Some(&Refusal::new(SEE_ERRORS, [errors_link(&errors)]))
        );
        assert_eq!(shown.to_string(), tf(SEE_ERRORS, &[errors_link(&errors)]));
        let expected = format!("// runique: {reason}\n");
        for name in ["Post.rs", "page.rs"] {
            assert_eq!(fs::read_to_string(errors.join(name)).unwrap(), expected);
        }
        assert_eq!(fs::read_dir(&errors).unwrap().count(), 2);
        assert!(!interrupted(Path::new(&migrations)));
    }

    // The reason is the whole chain, one cause after the other, and the
    // refusal read is the outermost one.
    #[test]
    fn the_file_holds_every_cause_of_the_refusal() {
        let (dir, migrations) = project();
        let cause: anyhow::Result<()> = Err(Refusal::new(PARSE_ERROR, ["line 3"]).into());
        let error = cause
            .with_context(|| Refusal::new(CANNOT_PARSE, ["tag.rs"]).about_file("snapshots/tag.rs"))
            .unwrap_err();
        refused(error, &migrations, MAKEMIGRATIONS);
        assert_eq!(
            fs::read_to_string(dir.join("migration/src/errors/makemigrations/tag.rs")).unwrap(),
            format!(
                "// runique: {}\n// runique: {}\n",
                tf(CANNOT_PARSE, &["tag.rs"]),
                tf(PARSE_ERROR, &["line 3"])
            )
        );
    }

    // `migration up` and `migration down` write in their own folder, and
    // the console gives the generic message of `migration`, which names the
    // command, with the link of that folder.
    #[test]
    fn up_and_down_write_in_their_folder_and_give_its_link() {
        for command in [UP, DOWN] {
            let (dir, migrations) = project();
            let refusal = Refusal::new(DUPLICATE_TABLE, ["post"]).about_file("m1_create_post.rs");
            let shown = refused(refusal.into(), &migrations, command);

            let errors = dir.join(&format!("migration/src/errors/{command}"));
            let see = runique_i18n::keys::cli::migrate::error::SEE_ERRORS;
            assert_eq!(
                shown.downcast_ref::<Refusal>(),
                Some(&Refusal::new(
                    see,
                    [command.to_string(), errors_link(&errors)]
                ))
            );
            assert_eq!(fs::read_dir(&errors).unwrap().count(), 1, "{command}");
            assert!(!dir.join("migration/src/errors/makemigrations").exists());
        }
    }

    // A refusal about nothing, or an error that is no refusal, is shown as
    // it is; the files of the run before go all the same.
    #[test]
    fn a_refusal_about_nothing_is_shown_as_it_is_and_empties_the_folder() {
        let (dir, migrations) = project();
        refused(
            Refusal::new(DUPLICATE_TABLE, ["post"])
                .about_table("post")
                .into(),
            &migrations,
            MAKEMIGRATIONS,
        );
        let errors = dir.join("migration/src/errors/makemigrations");
        assert!(errors.join("post.rs").is_file());

        let bare = Refusal::new(DUPLICATE_TABLE, ["tag"]);
        let shown = refused(bare.clone().into(), &migrations, MAKEMIGRATIONS);
        assert_eq!(shown.downcast_ref::<Refusal>(), Some(&bare));
        assert_eq!(fs::read_dir(&errors).unwrap().count(), 0);

        let shown = refused(anyhow::anyhow!("disk"), &migrations, MAKEMIGRATIONS);
        assert_eq!(shown.to_string(), "disk");
        assert_eq!(fs::read_dir(&errors).unwrap().count(), 0);
    }

    // A name from the sources never writes out of the folder.
    #[test]
    fn a_name_from_the_sources_stays_in_the_folder() {
        let (dir, migrations) = project();
        fs::write(dir.join("migration/src/lib.rs"), "kept").unwrap();
        refused(
            Refusal::new(DUPLICATE_TABLE, ["../lib"])
                .about_table("../../lib")
                .about_enum("/etc/passwd")
                .into(),
            &migrations,
            MAKEMIGRATIONS,
        );
        let errors = dir.join("migration/src/errors/makemigrations");
        let mut names: Vec<String> = fs::read_dir(&errors)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(names, ["______lib.rs", "_etc_passwd.rs"]);
        assert_eq!(
            fs::read_to_string(dir.join("migration/src/lib.rs")).unwrap(),
            "kept"
        );
    }

    // No folder of migrations, or a cut run still to take back: nothing is
    // written, the refusal is shown as it is.
    #[test]
    fn nothing_is_written_without_a_folder_or_over_a_cut_run() {
        let dir = TempDir::new();
        let absent = dir.join("absent").to_string_lossy().into_owned();
        let refusal = Refusal::new(DUPLICATE_TABLE, ["post"]).about_table("post");
        let shown = refused(refusal.clone().into(), &absent, MAKEMIGRATIONS);
        assert_eq!(shown.downcast_ref::<Refusal>(), Some(&refusal));
        assert!(!dir.join("absent").exists());

        let (dir, migrations) = project();
        cut_journal(Path::new(&migrations), false, &[("new.rs", false)], &[]);
        let shown = refused(refusal.clone().into(), &migrations, MAKEMIGRATIONS);
        assert_eq!(shown.downcast_ref::<Refusal>(), Some(&refusal));
        assert!(!dir.join("migration/src/errors").exists());
        assert!(interrupted(Path::new(&migrations)));
    }
}
