//! The questions of `create-superuser`, in order, until the account is written.
use std::path::Path;

use anyhow::Result;
use runique_dsl::ast::PkType;
use runique_i18n::{t, tf};

use super::{
    prompter::Prompter,
    superuser_row::insert_superuser,
    wizard_steps::{
        AlgoChoice, ReviewAction, step_algorithm, step_email, step_password, step_review,
        step_username,
    },
};
use crate::{
    master::crate_dir,
    utils::{Locked, aliases::ADb, lock_project},
};

#[derive(Debug, Default)]
pub(super) struct WizardState {
    pub(super) algorithm: Option<AlgoChoice>,
    pub(super) username: Option<String>,
    pub(super) email: Option<String>,
    password: Option<String>,
}

#[derive(Debug, PartialEq)]
enum Step {
    Algorithm,
    Username,
    Email,
    Password,
    Review,
    Done,
}

/// The questions, then the account. `db` is the project's database, `pk`
/// the type of the key of its accounts table, `migrations_path` the `src`
/// of its migration crate: all come from the master, which read the
/// project. The lock is taken once the questions are answered.
pub(crate) async fn wizard(
    db: &ADb,
    pk: PkType,
    migrations_path: &str,
    prompter: &mut dyn Prompter,
) -> Result<()> {
    println!("{}", t(runique_i18n::keys::cli::superuser::label::TITLE));

    let mut state = WizardState::default();
    let mut step = Step::Algorithm;
    let mut from_review = false;

    loop {
        match step {
            Step::Algorithm => match step_algorithm(prompter) {
                None => {
                    if !from_review {
                        // Every step without an answer goes back one, down
                        // to this one: without a terminal, staying here
                        // would ask again forever.
                        anyhow::bail!(t(runique_i18n::keys::cli::superuser::error::NO_ANSWER));
                    }
                    from_review = false;
                    step = Step::Review;
                }
                Some(algo) => {
                    state.algorithm = Some(algo);
                    if from_review {
                        from_review = false;
                        step = Step::Review;
                    } else {
                        step = Step::Username;
                    }
                }
            },

            Step::Username => match step_username(db, prompter).await {
                None => step = Step::Algorithm,
                Some(u) => {
                    state.username = Some(u);
                    step = Step::Email;
                }
            },

            Step::Email => match step_email(db, prompter).await {
                None => step = Step::Username,
                Some(e) => {
                    state.email = Some(e);
                    step = Step::Password;
                }
            },

            Step::Password => match step_password(prompter) {
                None => step = Step::Email,
                Some(p) => {
                    state.password = Some(p);
                    step = Step::Review;
                }
            },

            Step::Review => match step_review(&state, prompter) {
                ReviewAction::Confirm => step = Step::Done,
                ReviewAction::ChangeAlgo => {
                    from_review = true;
                    step = Step::Algorithm;
                }
                ReviewAction::Back => step = Step::Password,
            },

            Step::Done => break,
        }
    }

    // ─── Create superuser ─────────────────────────────────────────────────────
    let algo = state.algorithm.as_ref().unwrap();
    let password = state.password.as_ref().unwrap();
    let username = state.username.unwrap();
    let email = state.email.unwrap();

    let _lock = lock_project(
        Path::new(crate_dir(migrations_path)),
        Locked::CreateSuperuser,
    )?;
    let id = insert_superuser(db, pk, &username, &email, password, algo).await?;

    println!("\n{}", t(runique_i18n::keys::cli::superuser::info::SUCCESS));
    println!(
        "{}",
        tf(runique_i18n::keys::cli::superuser::info::ID_LINE, &[&id])
    );
    println!(
        "{}",
        tf(
            runique_i18n::keys::cli::superuser::info::USERNAME_LINE,
            &[&username]
        )
    );
    println!(
        "{}",
        tf(
            runique_i18n::keys::cli::superuser::info::EMAIL_LINE,
            &[&email]
        )
    );

    Ok(())
}

#[cfg(test)]
mod db_config_tests {
    use crate::create_superuser::prompter::scripted::Scripted;
    use crate::utils::env_lookup;

    // `.env` asks for SQLite, the project is compiled for PostgreSQL: the
    // command stops before it connects, and before any question (an empty
    // script fails on the first one, where the terminal would wait).
    #[tokio::test]
    async fn an_engine_the_project_is_not_compiled_for_stops_the_wizard() {
        let script = Scripted::new([]);
        let error = crate::master::BuilderMaster::new()
            .prompter(script.clone())
            .env(env_lookup(&[("DATABASE_URL", "sqlite::memory:")]))
            .cargo(|| {
                Ok(serde_json::json!({
                    "packages": [{ "name": "runique", "id": "runique 4.1.0" }],
                    "resolve": { "nodes": [{ "id": "runique 4.1.0", "features": ["postgres"] }] },
                })
                .to_string())
            })
            .execute(crate::master::Command::CreateSuperuser, None)
            .await
            .unwrap_err();

        assert_eq!(
            error.to_string(),
            runique_i18n::tf(
                runique_i18n::keys::cli::master::error::ENGINE_NOT_IN_FEATURES,
                &["SQLite", "postgres", "SQLite", "sqlite"]
            )
        );
        assert!(script.asked().is_empty(), "asked: {:?}", script.asked());
    }
}
