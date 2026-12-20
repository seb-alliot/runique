//! CLI for creating an admin superuser with a choice of hashing algorithm.
use std::{io::Write, path::Path};

use anyhow::Result;
use dialoguer::{Input, Password, Select, theme::ColorfulTheme};
use runique_dsl::ast::PkType;
use runique_i18n::{t, tf};
use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter, QuerySelect,
    sea_query::{Alias, Expr, ExprTrait, Query},
};

use crate::{
    master::crate_dir,
    table_runique::user::{Column, Entity},
    utils::{
        Locked,
        aliases::ADb,
        lock_project,
        password::{BaseHash, Manual},
    },
};

// ─── Types ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
enum AlgoChoice {
    Argon2,
    Bcrypt,
    Scrypt,
    Custom(String),
}

impl AlgoChoice {
    fn label(&self) -> String {
        match self {
            Self::Argon2 => "Argon2".to_string(),
            Self::Bcrypt => "Bcrypt".to_string(),
            Self::Scrypt => "Scrypt".to_string(),
            Self::Custom(path) => tf(
                runique_i18n::keys::cli::superuser::label::ALGO_CUSTOM_WITH_PATH,
                &[path],
            ),
        }
    }
}

#[derive(Debug, Default)]
struct WizardState {
    algorithm: Option<AlgoChoice>,
    username: Option<String>,
    email: Option<String>,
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

enum ReviewAction {
    Confirm,
    ChangeAlgo,
    Back,
}

// ─── Questions ────────────────────────────────────────────────────────────────

/// Who answers the wizard's questions: the developer in the terminal, or the
/// answers a test gives. `None` is no answer: the question left (Esc), or
/// nothing to read it from (no terminal).
pub(crate) trait Prompter {
    /// One of `items`, by its index.
    fn select(&mut self, prompt: &str, items: &[String], default: usize) -> Option<usize>;
    /// A line of text.
    fn text(&mut self, prompt: &str) -> Option<String>;
    /// A password, not echoed.
    fn password(&mut self, prompt: &str) -> Option<String>;
}

/// The terminal the command runs in.
pub(crate) struct Terminal;

impl Prompter for Terminal {
    fn select(&mut self, prompt: &str, items: &[String], default: usize) -> Option<usize> {
        Select::with_theme(&ColorfulTheme::default())
            .with_prompt(prompt)
            .items(items)
            .default(default)
            .interact_opt()
            .ok()?
    }

    fn text(&mut self, prompt: &str) -> Option<String> {
        Input::with_theme(&ColorfulTheme::default())
            .with_prompt(prompt)
            .interact_text()
            .ok()
    }

    fn password(&mut self, prompt: &str) -> Option<String> {
        Password::with_theme(&ColorfulTheme::default())
            .with_prompt(prompt)
            .interact()
            .ok()
    }
}

// ─── Steps ────────────────────────────────────────────────────────────────────

fn step_algorithm(prompter: &mut dyn Prompter) -> Option<AlgoChoice> {
    let items = vec![
        t(runique_i18n::keys::cli::superuser::label::ALGO_ARGON2).to_string(),
        t(runique_i18n::keys::cli::superuser::label::ALGO_BCRYPT).to_string(),
        t(runique_i18n::keys::cli::superuser::label::ALGO_SCRYPT).to_string(),
        t(runique_i18n::keys::cli::superuser::label::ALGO_CUSTOM).to_string(),
    ];

    let selection = prompter.select(
        &t(runique_i18n::keys::cli::superuser::label::ALGO_PROMPT),
        &items,
        0,
    )?;

    match selection {
        0 => Some(AlgoChoice::Argon2),
        1 => Some(AlgoChoice::Bcrypt),
        2 => Some(AlgoChoice::Scrypt),
        3 => {
            let path =
                prompter.text(&t(runique_i18n::keys::cli::superuser::label::PROVIDER_PATH))?;
            if path.trim().is_empty() {
                println!(
                    "{}",
                    t(runique_i18n::keys::cli::superuser::error::INVALID_PATH)
                );
                None
            } else {
                Some(AlgoChoice::Custom(path))
            }
        }
        _ => None,
    }
}

async fn step_username(db: &ADb, prompter: &mut dyn Prompter) -> Option<String> {
    loop {
        let input = prompter.text(&t(
            runique_i18n::keys::cli::superuser::label::USERNAME_PROMPT,
        ))?;

        let Some(input) = clean_username(&input) else {
            println!(
                "{}",
                t(runique_i18n::keys::cli::superuser::error::USERNAME_EMPTY)
            );
            continue;
        };

        if taken(db, Column::Username, &input).await {
            println!(
                "{}",
                t(runique_i18n::keys::cli::superuser::error::USERNAME_TAKEN)
            );
            continue;
        }
        return Some(input);
    }
}

async fn step_email(db: &ADb, prompter: &mut dyn Prompter) -> Option<String> {
    loop {
        let input = prompter.text(&t(runique_i18n::keys::cli::superuser::label::EMAIL_PROMPT))?;

        let Some(input) = clean_email(&input) else {
            println!(
                "{}",
                t(runique_i18n::keys::cli::superuser::error::EMAIL_INVALID)
            );
            continue;
        };

        if taken(db, Column::Email, &input).await {
            println!(
                "{}",
                t(runique_i18n::keys::cli::superuser::error::EMAIL_TAKEN)
            );
            continue;
        }
        return Some(input);
    }
}

/// The username as stored: trimmed, `None` when nothing is left.
fn clean_username(input: &str) -> Option<String> {
    let input = input.trim();
    (!input.is_empty()).then(|| input.to_string())
}

/// The email as stored: trimmed and lowercased, `None` unless it is an email
/// by the same rule as the forms' `EmailField` (`validator`).
fn clean_email(input: &str) -> Option<String> {
    use validator::ValidateEmail;
    let input = input.trim().to_lowercase();
    input.validate_email().then_some(input)
}

fn step_password(prompter: &mut dyn Prompter) -> Option<String> {
    loop {
        let pass1 = prompter.password(&t(
            runique_i18n::keys::cli::superuser::label::PASSWORD_PROMPT,
        ))?;

        if let Some(key) = superuser_password_weakness(&pass1) {
            println!("{}", t(key));
            continue;
        }

        let pass2 = prompter.password(&t(
            runique_i18n::keys::cli::superuser::label::CONFIRM_PROMPT,
        ))?;

        if pass1 != pass2 {
            println!(
                "{}",
                t(runique_i18n::keys::cli::superuser::error::PASSWORD_MISMATCH)
            );
            continue;
        }

        return Some(pass1);
    }
}

const SUPERUSER_PASSWORD_MIN_CHARS: usize = 12;

/// The translation key of what the superuser's password lacks, `None` when it
/// is strong enough. Length is counted in characters, not bytes: `len()` let
/// four 3-byte characters pass a 12 minimum.
fn superuser_password_weakness(password: &str) -> Option<&'static str> {
    if password.chars().count() < SUPERUSER_PASSWORD_MIN_CHARS {
        return Some(runique_i18n::keys::cli::superuser::error::PASSWORD_TOO_SHORT);
    }
    let has_lower = password.chars().any(char::is_lowercase);
    let has_upper = password.chars().any(char::is_uppercase);
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    let has_special = password
        .chars()
        .any(|c| !c.is_alphanumeric() && !c.is_whitespace());
    if has_lower && has_upper && has_digit && has_special {
        None
    } else {
        Some(runique_i18n::keys::cli::superuser::error::PASSWORD_WEAK)
    }
}

fn step_review(state: &WizardState, prompter: &mut dyn Prompter) -> ReviewAction {
    let algo = state.algorithm.as_ref().unwrap();
    let username = state.username.as_deref().unwrap();
    let email = state.email.as_deref().unwrap();

    println!("\n──────────────────────────────────");
    println!(
        "{}",
        tf(
            runique_i18n::keys::cli::superuser::info::REVIEW_ALGO,
            &[&algo.label()]
        )
    );
    println!(
        "{}",
        tf(
            runique_i18n::keys::cli::superuser::info::REVIEW_USERNAME,
            &[&username]
        )
    );
    println!(
        "{}",
        tf(
            runique_i18n::keys::cli::superuser::info::REVIEW_EMAIL,
            &[&email]
        )
    );
    println!(
        "{}",
        t(runique_i18n::keys::cli::superuser::info::REVIEW_PASSWORD)
    );
    println!("──────────────────────────────────");

    let items = vec![
        t(runique_i18n::keys::cli::superuser::label::CONFIRM_CREATE).to_string(),
        t(runique_i18n::keys::cli::superuser::label::CHANGE_ALGO).to_string(),
        t(runique_i18n::keys::cli::superuser::label::MODIFY_PASSWORD).to_string(),
    ];

    match prompter.select(
        &t(runique_i18n::keys::cli::superuser::info::REVIEW_ACTION),
        &items,
        0,
    ) {
        Some(0) => ReviewAction::Confirm,
        Some(1) => ReviewAction::ChangeAlgo,
        Some(2) => ReviewAction::Back,
        // Left without an answer: back to the password, never a creation.
        _ => ReviewAction::Back,
    }
}

// ─── Hashing ──────────────────────────────────────────────────────────────────

fn hash_password(password: &str, algo: &AlgoChoice) -> Result<String, String> {
    let hasher = BaseHash::new();
    match algo {
        AlgoChoice::Argon2 => hasher.hash(password, &Manual::Argon2),
        AlgoChoice::Bcrypt => hasher.hash(password, &Manual::Bcrypt),
        AlgoChoice::Scrypt => hasher.hash(password, &Manual::Scrypt),
        AlgoChoice::Custom(path) => hash_via_provider(password, path),
    }
}

fn hash_via_provider(password: &str, provider_path: &str) -> Result<String, String> {
    use std::{
        path::Path,
        process::{Command, Stdio},
    };

    // Verify that the path is an existing and executable file — no shell injection
    let path = Path::new(provider_path);
    if !path.exists() {
        return Err(tf(
            runique_i18n::keys::cli::superuser::error::PROVIDER_NOT_FOUND,
            &[provider_path],
        ));
    }
    if !path.is_file() {
        return Err(tf(
            runique_i18n::keys::cli::superuser::error::PROVIDER_NOT_A_FILE,
            &[provider_path],
        ));
    }
    if path.is_symlink() {
        return Err(tf(
            runique_i18n::keys::cli::superuser::error::PROVIDER_SYMLINK,
            &[provider_path],
        ));
    }

    use std::{sync::mpsc, thread};
    const PROVIDER_TIMEOUT_SECS: u64 = 10;

    let mut child = Command::new(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| {
            tf(
                runique_i18n::keys::cli::superuser::error::PROVIDER_LAUNCH_FAILED,
                &[provider_path.to_string(), e.to_string()],
            )
        })?;

    // A provider that exits before reading stdin makes this write fail with
    // BrokenPipe depending on scheduling: its exit status is the real answer,
    // so the write error is only reported once the status is known.
    let write_result = match child.stdin.as_mut() {
        Some(stdin) => stdin.write_all(password.as_bytes()),
        None => Ok(()),
    };
    // Explicitly close stdin to signal EOF to the child process
    drop(child.stdin.take());

    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(child.wait_with_output());
    });

    let output = rx
        .recv_timeout(std::time::Duration::from_secs(PROVIDER_TIMEOUT_SECS))
        .map_err(|_| {
            tf(
                runique_i18n::keys::cli::superuser::error::PROVIDER_TIMEOUT,
                &[provider_path.to_string(), PROVIDER_TIMEOUT_SECS.to_string()],
            )
        })?
        .map_err(|e| {
            tf(
                runique_i18n::keys::cli::superuser::error::PROVIDER_WAIT_FAILED,
                &[e],
            )
        })?;

    if !output.status.success() {
        return Err(tf(
            runique_i18n::keys::cli::superuser::error::PROVIDER_EXIT_CODE,
            &[format!("{:?}", output.status.code())],
        ));
    }
    write_result.map_err(|e| {
        tf(
            runique_i18n::keys::cli::superuser::error::PROVIDER_STDIN_FAILED,
            &[e],
        )
    })?;

    let hashed = String::from_utf8(output.stdout)
        .map(|s| s.trim().to_string())
        .map_err(|e| {
            tf(
                runique_i18n::keys::cli::superuser::error::PROVIDER_OUTPUT_INVALID,
                &[e],
            )
        })?;
    if hashed.is_empty() {
        return Err(
            t(runique_i18n::keys::cli::superuser::error::PROVIDER_OUTPUT_EMPTY).into_owned(),
        );
    }
    Ok(hashed)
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

/// Whether an account already holds `value` in `column`. Only that column is
/// read: the key of the account is never decoded, so the answer doesn't
/// depend on the type it has in this project.
async fn taken(db: &ADb, column: Column, value: &str) -> bool {
    Entity::find()
        .select_only()
        .column(column)
        .filter(column.eq(value))
        .into_tuple::<String>()
        .one(db)
        .await
        .ok()
        .flatten()
        .is_some()
}

/// Hashes the password and inserts the account: active, staff, superuser.
/// Returns its key, as text.
///
/// The row is written column by column, never through the account entity:
/// that one is compiled with the key type of this build, and the command
/// serves projects of the four types. `pk` is the project's.
async fn insert_superuser(
    db: &ADb,
    pk: PkType,
    username: &str,
    email: &str,
    password: &str,
    algo: &AlgoChoice,
) -> Result<String> {
    let hashed = hash_password(password, algo).map_err(|e| {
        anyhow::anyhow!(tf(
            runique_i18n::keys::cli::superuser::error::HASHING_FAILED,
            &[e]
        ))
    })?;
    let now = chrono::Utc::now().naive_utc();

    let mut columns = vec![
        Column::Username,
        Column::Email,
        Column::Password,
        Column::IsActive,
        Column::IsSuperuser,
        Column::CreatedAt,
        Column::UpdatedAt,
        // Created from the command line by whoever runs the server: active
        // straight away, so activated at once.
        Column::ActivatedAt,
    ];
    let mut values: Vec<Expr> = vec![
        username.into(),
        email.into(),
        hashed.into(),
        true.into(),
        true.into(),
        now.into(),
        now.into(),
        now.into(),
    ];
    // A UUID or text key comes from the application, never from the database.
    let key = (!pk.auto_increments()).then(uuid::Uuid::now_v7);
    if let Some(key) = key {
        columns.push(Column::Id);
        values.push(if pk == PkType::String {
            key.to_string().into()
        } else {
            key.into()
        });
    }

    let insert = Query::insert()
        .into_table(Entity)
        .columns(columns)
        .values(values)?
        .to_owned();
    db.execute(&insert).await?;

    match key {
        Some(key) => Ok(key.to_string()),
        None => stored_key(db, username).await,
    }
}

/// The key the database gave the account of `username`, read as text: the
/// same query whether the column is an `integer` or a `bigint`.
async fn stored_key(db: &ADb, username: &str) -> Result<String> {
    let text = Alias::new(crate::db::sql_dialect::text_cast_type(db));
    Entity::find()
        .select_only()
        .column_as(Expr::col((Entity, Column::Id)).cast_as(text), "id")
        .filter(Column::Username.eq(username))
        .into_tuple::<String>()
        .one(db)
        .await?
        .ok_or_else(|| {
            anyhow::anyhow!(t(
                runique_i18n::keys::cli::superuser::error::ACCOUNT_NOT_READ_BACK
            ))
        })
}

/// Written from cargo-mutants survivors (2026-10-02): the hashing half of the
/// wizard, which runs without a terminal.
#[cfg(test)]
mod hashing_tests {
    use super::*;

    #[test]
    fn labels_name_the_algorithm() {
        assert_eq!(AlgoChoice::Argon2.label(), "Argon2");
        assert_eq!(AlgoChoice::Bcrypt.label(), "Bcrypt");
        assert_eq!(AlgoChoice::Scrypt.label(), "Scrypt");
        assert_eq!(
            AlgoChoice::Custom("/bin/h".into()).label(),
            "Custom (/bin/h)"
        );
    }

    #[test]
    fn argon2_gives_a_verifiable_hash() {
        let hash = hash_password("s3cret-pass", &AlgoChoice::Argon2).unwrap();
        assert!(hash.starts_with("$argon2"), "{hash}");
        assert!(BaseHash::new().verify("s3cret-pass", &hash));
    }

    /// Another process writes the file. Opened for writing here, it could be
    /// inherited by a process that another test starts at the same time, and
    /// Linux refuses to run a file still open for writing ("Text file busy").
    #[cfg(unix)]
    fn script(dir: &std::path::Path, name: &str, body: &str) -> String {
        use std::os::unix::fs::PermissionsExt;
        let path = dir.join(name);
        let written = std::process::Command::new("sh")
            .args(["-c", r#"printf '#!/bin/sh\n%s\n' "$1" > "$2""#, "sh", body])
            .arg(&path)
            .status()
            .unwrap();
        assert!(written.success(), "{written}");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path.to_string_lossy().into_owned()
    }

    #[cfg(unix)]
    #[test]
    fn a_provider_gets_the_password_on_stdin_and_its_answer_is_the_hash() {
        let dir = std::env::temp_dir().join(format!("rq_provider_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();

        let echo = script(&dir, "echo.sh", "read pw; printf '  hashed:%s\\n' \"$pw\"");
        assert_eq!(hash_via_provider("pa ss", &echo).unwrap(), "hashed:pa ss");
        let silent = script(&dir, "silent.sh", "read pw; printf '  \\n'");
        assert_eq!(
            hash_via_provider("pa ss", &silent).unwrap_err(),
            t(runique_i18n::keys::cli::superuser::error::PROVIDER_OUTPUT_EMPTY)
        );
        let failing = script(&dir, "fail.sh", "exit 3");
        let error = hash_via_provider("x", &failing).unwrap_err();
        assert!(error.contains("exit code"), "{error}");

        assert!(
            hash_via_provider("x", &dir.join("none").to_string_lossy())
                .unwrap_err()
                .contains("not found")
        );
        assert!(
            hash_via_provider("x", &dir.to_string_lossy())
                .unwrap_err()
                .contains("not a file")
        );
        let link = dir.join("link.sh");
        std::os::unix::fs::symlink(&echo, &link).unwrap();
        assert!(
            hash_via_provider("x", &link.to_string_lossy())
                .unwrap_err()
                .contains("symbolic link")
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// Answers given in advance, in order. A question the script didn't plan, or
/// of another kind than planned, fails the test with its prompt: the wizard
/// never waits on a terminal in a test.
#[cfg(test)]
pub(crate) mod scripted {
    use std::{
        collections::VecDeque,
        sync::{Arc, Mutex},
    };

    use super::Prompter;

    #[derive(Debug)]
    pub(crate) enum Answer {
        Select(usize),
        Text(&'static str),
        Password(&'static str),
        /// No answer (Esc, or no terminal), whatever the question.
        Nothing,
    }

    /// Clones share the script: the test keeps one to see what is left.
    #[derive(Clone)]
    pub(crate) struct Scripted {
        answers: Arc<Mutex<VecDeque<Answer>>>,
        asked: Arc<Mutex<Vec<String>>>,
    }

    impl Scripted {
        pub(crate) fn new(answers: impl IntoIterator<Item = Answer>) -> Self {
            Self {
                answers: Arc::new(Mutex::new(answers.into_iter().collect())),
                asked: Arc::default(),
            }
        }

        /// The answers not used yet.
        pub(crate) fn left(&self) -> usize {
            self.answers.lock().unwrap().len()
        }

        /// The prompts of the questions asked, in order.
        pub(crate) fn asked(&self) -> Vec<String> {
            self.asked.lock().unwrap().clone()
        }

        fn next(&self, kind: &str, prompt: &str) -> Answer {
            self.asked.lock().unwrap().push(prompt.to_string());
            self.answers
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or_else(|| panic!("unplanned {kind} question: {prompt}"))
        }
    }

    impl Prompter for Scripted {
        fn select(&mut self, prompt: &str, items: &[String], _: usize) -> Option<usize> {
            match self.next("select", prompt) {
                Answer::Select(index) => {
                    assert!(index < items.len(), "{prompt}: no choice {index}");
                    Some(index)
                }
                Answer::Nothing => None,
                other => panic!("{prompt}: a choice was asked, the script gives {other:?}"),
            }
        }

        fn text(&mut self, prompt: &str) -> Option<String> {
            match self.next("text", prompt) {
                Answer::Text(text) => Some(text.to_string()),
                Answer::Nothing => None,
                other => panic!("{prompt}: a text was asked, the script gives {other:?}"),
            }
        }

        fn password(&mut self, prompt: &str) -> Option<String> {
            match self.next("password", prompt) {
                Answer::Password(password) => Some(password.to_string()),
                Answer::Nothing => None,
                other => panic!("{prompt}: a password was asked, the script gives {other:?}"),
            }
        }
    }
}

#[cfg(test)]
mod db_config_tests {
    use super::scripted::Scripted;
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

#[cfg(test)]
mod password_rule_tests {
    use super::superuser_password_weakness;

    #[test]
    fn a_long_mixed_password_passes() {
        assert_eq!(superuser_password_weakness("Campanile-2026"), None);
        assert_eq!(
            superuser_password_weakness("Aa1€aaaaaaaa"),
            None,
            "any non-alphanumeric symbol counts"
        );
    }

    #[test]
    fn under_twelve_characters_is_too_short() {
        assert_eq!(
            superuser_password_weakness("Aa1!aaaaaaa"),
            Some(runique_i18n::keys::cli::superuser::error::PASSWORD_TOO_SHORT)
        );
        // 4 characters, 12 bytes: counted in characters
        assert_eq!(
            superuser_password_weakness("日本語!"),
            Some(runique_i18n::keys::cli::superuser::error::PASSWORD_TOO_SHORT)
        );
    }

    #[test]
    fn each_missing_class_is_refused() {
        let weak = Some(runique_i18n::keys::cli::superuser::error::PASSWORD_WEAK);
        assert_eq!(
            superuser_password_weakness("aa1!aaaaaaaa"),
            weak,
            "no uppercase"
        );
        assert_eq!(
            superuser_password_weakness("AA1!AAAAAAAA"),
            weak,
            "no lowercase"
        );
        assert_eq!(
            superuser_password_weakness("Aa!aaaaaaaaa"),
            weak,
            "no digit"
        );
        assert_eq!(
            superuser_password_weakness("Aa1aaaaaaaaa"),
            weak,
            "no special character"
        );
        assert_eq!(
            superuser_password_weakness("Aa1 aaaaaaaa"),
            weak,
            "a space isn't a special character"
        );
    }
}

/// The superuser the wizard writes, on the table the framework migration
/// creates (its `UNIQUE` and `CHECK` included): extracted from the prompts so
/// it runs without a terminal.
#[cfg(all(test, feature = "sqlite"))]
mod superuser_tests {
    use runique::auth::{migrations_table::EihwazUsersMigration, user::BuiltinUserEntity};
    use sea_orm::{ConnectionTrait, EntityTrait, PaginatorTrait};
    use sea_orm_migration::{MigrationTrait, SchemaManager};

    use super::*;

    async fn users_db() -> ADb {
        let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
        EihwazUsersMigration
            .up(&SchemaManager::new(&conn))
            .await
            .unwrap();
        conn
    }

    /// The same connection as the framework's own handle, for its queries.
    fn framework(db: &ADb) -> runique::utils::aliases::ADb {
        runique::utils::aliases::ADb::from_connection(db.clone())
    }

    async fn count(db: &ADb) -> u64 {
        crate::table_runique::user::Entity::find()
            .count(db)
            .await
            .unwrap()
    }

    /// The key type of the table these tests create: the one of this build.
    fn built_pk() -> PkType {
        if cfg!(feature = "pk-uuid") {
            PkType::Uuid
        } else if cfg!(feature = "pk-string") {
            PkType::String
        } else if cfg!(feature = "big-pk") {
            PkType::I64
        } else {
            PkType::I32
        }
    }

    /// `insert_superuser` for the table of this build.
    async fn insert(
        db: &ADb,
        username: &str,
        email: &str,
        password: &str,
        algo: &AlgoChoice,
    ) -> Result<String> {
        insert_superuser(db, built_pk(), username, email, password, algo).await
    }

    #[test]
    fn username_is_trimmed_and_never_empty() {
        assert_eq!(clean_username("  bob  ").as_deref(), Some("bob"));
        assert_eq!(clean_username("b").as_deref(), Some("b"));
        assert_eq!(clean_username("   "), None);
        assert_eq!(clean_username(""), None);
    }

    #[test]
    fn email_is_trimmed_lowercased_and_needs_an_at() {
        assert_eq!(
            clean_email("  Bob@Example.COM ").as_deref(),
            Some("bob@example.com")
        );
        assert_eq!(clean_email("a@b.fr").as_deref(), Some("a@b.fr"));
        assert_eq!(clean_email("bob.example.com"), None);
        assert_eq!(clean_email("   "), None);
        // An `@` alone was enough before: the forms' rule now applies.
        assert_eq!(clean_email("@"), None);
        assert_eq!(clean_email("a@"), None);
        assert_eq!(clean_email("a b@example.com"), None);
    }

    #[tokio::test]
    async fn the_superuser_is_active_staff_superuser_and_activated() {
        let db = users_db().await;
        let key = insert(
            &db,
            "root",
            "root@example.com",
            "Campanile-2026",
            &AlgoChoice::Argon2,
        )
        .await
        .unwrap();

        let stored = BuiltinUserEntity::find_by_username(&framework(&db), "root")
            .await
            .unwrap();
        assert!(stored.is_active && stored.is_superuser);
        assert!(stored.activated_at.is_some(), "the CHECK requires it");
        assert!(stored.created_at.is_some() && stored.updated_at.is_some());
        assert_eq!(
            (stored.username.as_str(), stored.email.as_str()),
            ("root", "root@example.com")
        );
        // The key the command shows is the one the account has.
        assert_eq!(key, stored.id.to_string());
        assert_ne!(
            stored.password, "Campanile-2026",
            "never the plain password"
        );
        assert!(BaseHash::new().verify("Campanile-2026", &stored.password));
        assert!(!BaseHash::new().verify("Campanile-2027", &stored.password));
    }

    #[tokio::test]
    async fn a_taken_username_or_email_is_refused_by_the_database() {
        let db = users_db().await;
        let argon = AlgoChoice::Argon2;
        insert(&db, "root", "root@example.com", "Campanile-2026", &argon)
            .await
            .unwrap();
        assert!(
            insert(&db, "root", "other@example.com", "Campanile-2026", &argon)
                .await
                .is_err()
        );
        assert!(
            insert(&db, "other", "root@example.com", "Campanile-2026", &argon)
                .await
                .is_err()
        );
        assert_eq!(count(&db).await, 1);
        insert(&db, "other", "other@example.com", "Campanile-2026", &argon)
            .await
            .unwrap();
        assert_eq!(count(&db).await, 2);
    }

    /// Username and email go through bound parameters: SQL in them is stored
    /// as text, never run, and a lookup only finds the exact value.
    #[tokio::test]
    async fn sql_in_the_username_or_email_is_only_text() {
        let db = users_db().await;
        let username = "root'); DROP TABLE eihwaz_users; --";
        let email = "x' OR '1'='1@example.com";
        insert(&db, username, email, "Campanile-2026", &AlgoChoice::Argon2)
            .await
            .unwrap();

        db.execute_unprepared("SELECT 1 FROM eihwaz_users")
            .await
            .expect("the table is still there");
        let found = BuiltinUserEntity::find_by_username(&framework(&db), username)
            .await
            .unwrap();
        assert_eq!(
            (found.username.as_str(), found.email.as_str()),
            (username, email)
        );
        assert!(
            BuiltinUserEntity::find_by_username(&framework(&db), "' OR '1'='1")
                .await
                .is_none()
        );
        assert!(
            BuiltinUserEntity::find_by_email(&framework(&db), "' OR '1'='1")
                .await
                .is_none()
        );
        assert!(
            BuiltinUserEntity::find_by_username(&framework(&db), "root")
                .await
                .is_none()
        );
    }

    // A name or an email already there is seen without reading the account's
    // key; one that isn't, or SQL in its place, is not.
    #[tokio::test]
    async fn a_taken_name_or_email_is_seen_and_only_the_exact_one() {
        let db = users_db().await;
        insert(
            &db,
            "root",
            "root@example.com",
            "Campanile-2026",
            &AlgoChoice::Argon2,
        )
        .await
        .unwrap();

        assert!(taken(&db, Column::Username, "root").await);
        assert!(taken(&db, Column::Email, "root@example.com").await);
        assert!(!taken(&db, Column::Username, "roo").await);
        assert!(!taken(&db, Column::Username, "root@example.com").await);
        assert!(!taken(&db, Column::Email, "root").await);
        assert!(!taken(&db, Column::Username, "' OR '1'='1").await);
    }

    // The key read back is the stored one, and nothing is read for a name
    // that has no account.
    #[tokio::test]
    async fn the_key_is_read_back_for_the_right_account() {
        let db = users_db().await;
        let argon = AlgoChoice::Argon2;
        let first = insert(&db, "root", "root@example.com", "Campanile-2026", &argon)
            .await
            .unwrap();
        let second = insert(&db, "other", "other@example.com", "Campanile-2026", &argon)
            .await
            .unwrap();

        assert_ne!(first, second);
        assert_eq!(stored_key(&db, "root").await.unwrap(), first);
        assert_eq!(stored_key(&db, "other").await.unwrap(), second);
        assert!(stored_key(&db, "nobody").await.is_err());
    }

    /// A provider that fails stops everything: no account without a hash.
    #[cfg(unix)]
    #[tokio::test]
    async fn no_account_when_hashing_fails() {
        let db = users_db().await;
        let missing = AlgoChoice::Custom("/nonexistent/runique-provider".into());
        let err = insert(&db, "root", "root@example.com", "Campanile-2026", &missing)
            .await
            .unwrap_err();
        assert!(err.to_string().contains("Hashing error"), "{err}");
        assert!(
            !err.to_string().contains("Campanile-2026"),
            "the password is never shown"
        );
        assert_eq!(count(&db).await, 0);
    }

    // ─── The wizard, answered by a script ────────────────────────────────────

    use super::scripted::{
        Answer::{Nothing, Password as Pw, Select as Choose, Text},
        Scripted,
    };

    /// No migration crate there: the wizard takes no lock.
    const NO_CRATE: &str = "no/such/migration/src";

    async fn run(db: &ADb, script: &Scripted) -> Result<()> {
        wizard(db, built_pk(), NO_CRATE, &mut script.clone()).await
    }

    async fn stored(db: &ADb, username: &str) -> runique::auth::user::Model {
        BuiltinUserEntity::find_by_username(&framework(db), username)
            .await
            .unwrap_or_else(|| panic!("no account {username}"))
    }

    #[tokio::test]
    async fn the_answers_make_the_superuser() {
        let db = users_db().await;
        let script = Scripted::new([
            Choose(0), // Argon2
            Text("  root  "),
            Text(" Root@Example.COM "),
            Pw("Campanile-2026"),
            Pw("Campanile-2026"),
            Choose(0), // confirm
        ]);
        run(&db, &script).await.unwrap();

        assert_eq!(script.left(), 0);
        assert_eq!(count(&db).await, 1);
        let root = stored(&db, "root").await;
        assert_eq!(root.email, "root@example.com", "trimmed and lowercased");
        assert!(root.is_active && root.is_superuser && root.activated_at.is_some());
        assert!(root.password.starts_with("$argon2"), "{}", root.password);
        assert!(BaseHash::new().verify("Campanile-2026", &root.password));
    }

    /// Each refusal asks again, the review goes back where it says, and only
    /// the last answers make the account.
    #[tokio::test]
    async fn refused_answers_are_asked_again_and_the_review_goes_back() {
        let db = users_db().await;
        insert(
            &db,
            "root",
            "root@example.com",
            "Campanile-2026",
            &AlgoChoice::Argon2,
        )
        .await
        .unwrap();
        let script = Scripted::new([
            Choose(0),
            Text("   "),  // empty
            Text("root"), // taken
            Text("admin"),
            Text("not-an-email"),
            Text("ROOT@example.com"), // taken, once lowercased
            Text("admin@example.com"),
            Pw("Short-1"),        // too short
            Pw("campanile-2026"), // no uppercase
            Pw("Campanile-2026"),
            Pw("Campanile-2027"), // mismatch: both asked again
            Pw("Campanile-2026"),
            Pw("Campanile-2026"),
            Choose(2), // modify the password
            Pw("Belvedere-2026"),
            Pw("Belvedere-2026"),
            Choose(1), // change the algorithm, then back to the review
            Choose(1), // Bcrypt
            Choose(0), // confirm
        ]);
        run(&db, &script).await.unwrap();

        assert_eq!(script.left(), 0);
        assert_eq!(count(&db).await, 2);
        let admin = stored(&db, "admin").await;
        assert_eq!(admin.email, "admin@example.com");
        assert!(
            admin.password.starts_with("$2"),
            "bcrypt: {}",
            admin.password
        );
        assert!(BaseHash::new().verify("Belvedere-2026", &admin.password));
        assert!(!BaseHash::new().verify("Campanile-2026", &admin.password));
    }

    /// Nothing to read the answers from (no terminal): the wizard stops with
    /// its error after one question, it never asks again forever.
    #[tokio::test]
    async fn no_answer_stops_the_wizard_without_an_account() {
        let db = users_db().await;
        let script = Scripted::new([Nothing]);
        let error = run(&db, &script).await.unwrap_err();
        assert_eq!(
            error.to_string(),
            t(runique_i18n::keys::cli::superuser::error::NO_ANSWER)
        );
        assert_eq!(script.asked().len(), 1);
        assert_eq!(count(&db).await, 0);
    }

    /// A question left goes back one step, down to the first, which stops.
    #[tokio::test]
    async fn leaving_each_question_goes_back_to_the_first() {
        let db = users_db().await;
        let script = Scripted::new([
            Choose(0),
            Text("admin"),
            Text("admin@example.com"),
            Nothing, // password left: back to the email
            Nothing, // email left: back to the username
            Nothing, // username left: back to the algorithm
            Nothing, // algorithm left: stop
        ]);
        assert!(run(&db, &script).await.is_err());
        assert_eq!(script.left(), 0);
        assert_eq!(count(&db).await, 0);
    }

    /// The review left without an answer is never a creation.
    #[tokio::test]
    async fn a_review_left_goes_back_to_the_password() {
        let db = users_db().await;
        let script = Scripted::new([
            Choose(0),
            Text("admin"),
            Text("admin@example.com"),
            Pw("Campanile-2026"),
            Pw("Campanile-2026"),
            Nothing, // review left: back to the password
            Pw("Belvedere-2026"),
            Pw("Belvedere-2026"),
            Choose(0),
        ]);
        run(&db, &script).await.unwrap();
        assert_eq!(script.left(), 0);
        assert!(BaseHash::new().verify("Belvedere-2026", &stored(&db, "admin").await.password));
    }
}

#[cfg(test)]
mod algorithm_step_tests {
    use super::{
        AlgoChoice,
        scripted::{
            Answer::{Nothing, Select as Choose, Text},
            Scripted,
        },
        step_algorithm,
    };

    fn ask(answers: impl IntoIterator<Item = super::scripted::Answer>) -> Option<AlgoChoice> {
        step_algorithm(&mut Scripted::new(answers))
    }

    #[test]
    fn each_listed_algorithm_is_the_one_chosen() {
        assert!(matches!(ask([Choose(0)]), Some(AlgoChoice::Argon2)));
        assert!(matches!(ask([Choose(1)]), Some(AlgoChoice::Bcrypt)));
        assert!(matches!(ask([Choose(2)]), Some(AlgoChoice::Scrypt)));
    }

    #[test]
    fn a_custom_provider_keeps_its_path_and_a_blank_one_is_refused() {
        match ask([Choose(3), Text("/opt/hash-provider")]) {
            Some(AlgoChoice::Custom(path)) => assert_eq!(path, "/opt/hash-provider"),
            other => panic!("{other:?}"),
        }
        assert!(ask([Choose(3), Text("   ")]).is_none());
        assert!(ask([Choose(3), Text("")]).is_none());
        assert!(ask([Choose(3), Nothing]).is_none());
    }

    #[test]
    fn no_answer_is_no_algorithm() {
        assert!(ask([Nothing]).is_none());
    }
}
