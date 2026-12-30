use runique_i18n::{is_lang_set, with_lang};
use sea_orm::DbErr;

use crate::utils::project_language;

/// Runs `migrations` in the language of the project: the `migration` crate is
/// a program of its own, started without one. A language already chosen, by an
/// application that applies its migrations itself, stays.
pub(crate) async fn in_project_language<T>(
    migrations: impl Future<Output = Result<T, DbErr>>,
) -> Result<T, DbErr> {
    if is_lang_set() {
        return migrations.await;
    }
    match project_language().map_err(DbErr::Custom)? {
        Some(lang) => with_lang(lang, migrations).await,
        None => migrations.await,
    }
}

#[cfg(test)]
mod tests {
    use runique_i18n::{Lang, current_lang, set_lang};

    use super::*;
    use crate::{atomic::tests::TempDir, utils::child_process};

    #[tokio::test]
    async fn child_says_its_language() {
        let Some(case) = child_process::case() else {
            return;
        };
        if case == "chosen" {
            set_lang(Lang::It);
        }
        let said = in_project_language(async { Ok(current_lang().code()) }).await;
        println!("said {said:?}");
    }

    // The `.env` comes before the system's language, the project's own
    // languages are known, and a choice made in the code stays.
    #[test]
    fn the_migrations_speak_the_language_of_the_project() {
        let dir = TempDir::new();
        let said = |case: &str, file: Option<&str>| {
            let path = dir.path().join(".env");
            match file {
                Some(text) => std::fs::write(path, text).unwrap(),
                None => assert!(!path.exists()),
            }
            child_process::run(
                concat!(module_path!(), "::child_says_its_language"),
                case,
                dir.path(),
                &[("LANG", "de_DE.UTF-8")],
            )
            .stdout
        };

        assert!(said("unset", None).contains(r#"said Ok("de")"#));
        assert!(said("unset", Some("LANG=fr\n")).contains(r#"said Ok("fr")"#));
        assert!(said("chosen", Some("LANG=fr\n")).contains(r#"said Ok("it")"#));

        let dutch = dir.path().join("locales/nl");
        std::fs::create_dir_all(&dutch).unwrap();
        std::fs::write(dutch.join("lang.json"), r#"{"name": "Nederlands"}"#).unwrap();
        let said_dutch = said("unset", Some("LANG=nl\n"));
        assert!(said_dutch.contains(r#"said Ok("nl")"#), "{said_dutch}");
    }
}
