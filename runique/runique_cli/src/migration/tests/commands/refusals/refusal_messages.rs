//! The command run as it is, and its message read back.
use super::super::*;

/// The command through the master, on `url`, for a project cargo describes as
/// `metadata`.
pub(super) fn run_raw(
    url: &str,
    metadata: String,
    entities: &str,
    path: &str,
    force: bool,
) -> Result<()> {
    let url = url.to_string();
    block_on(
        BuilderMaster::new()
            .env(move |name: &str| (name == "DATABASE_URL").then(|| url.clone()))
            .cargo(move || Ok(metadata))
            .execute(
                Command::MakeMigrations { force },
                Some(paths(entities, path)),
            ),
    )
}

/// What a message says before and after its one argument.
pub(super) fn around(key: &str) -> (String, String) {
    let told = tf(key, &["@@"]);
    let (before, after) = told.split_once("@@").expect("a message with an argument");
    (before.to_string(), after.to_string())
}
