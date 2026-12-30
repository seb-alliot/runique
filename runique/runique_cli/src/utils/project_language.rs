use runique_i18n::{Lang, load_project, project_dir, tf};

/// The language of the project in the current folder: the one of its `.env`,
/// else the one of the environment. Its own translations are read first:
/// `LANG=nl` names a language only once its folder is. An error is the
/// message to show.
pub fn project_language() -> Result<Option<Lang>, String> {
    load_project(&project_dir()).map_err(|error| {
        tf(
            runique_i18n::keys::framework::build::error::LOCALES_INVALID,
            &[error],
        )
    })?;
    Ok(Lang::from_dotenv().or_else(Lang::from_env))
}
