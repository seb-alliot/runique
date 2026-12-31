//! A throwaway project: its models, its migration crate, its database, and
//! what is checked after each command.
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};

use runique::{
    prelude::*,
    runique_test::{expect_db_error, runique_test},
};
use sea_orm::{ConnectionTrait, DbErr, QueryResult, Statement, TransactionTrait};

use super::{
    answers::Answers,
    console::{Ran, in_terminal, root, without_terminal},
    database::{Database, ENGINE},
};

pub const READY: &str = "prêt(s) à migrer";
pub const UP_DONE: &str = "Migration terminée.";
pub const DOWN_DONE: &str = "Retour arrière terminé.";
pub const NOTHING: &str = "Aucun changement détecté";
pub const NOTHING_UNDONE: &str = "Rien n'a été annulé";

/// A model file of `src/entities`: its path without `.rs`, and its text.
pub type Model = (&'static str, &'static str);
/// A request, and the first column of its rows (`-` for NULL).
pub type Rows = (&'static str, &'static [&'static str]);
/// The text of files, by their path.
pub type Files = BTreeMap<String, String>;
/// A command that didn't end as expected: what follows would mean nothing.
/// The reason is already in [`Project::failures`].
#[derive(Clone, Copy, Debug)]
pub struct Stopped;
pub type Step = Result<(), Stopped>;

/// Always there, so that the first migration has something to create.
const SEED: Model = table!(
    "seed",
    r#"Seed, table: "seeds", pk: id => i32, { a: text [nullable] }"#
);

const MIGRATION_MAIN: &str = "use sea_orm_migration::prelude::*;

#[tokio::main]
async fn main() {
    cli::run_cli(runique_cli::migration::runtime::RuniqueMigrator(
        migration::Migrator,
    ))
    .await;
}
";

/// One test at a time: they share a compilation folder, and two builds of the
/// framework at once don't fit in memory.
pub async fn alone() -> tokio::sync::MutexGuard<'static, ()> {
    static ALONE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    ALONE.lock().await
}

fn work() -> PathBuf {
    root().join("target/migration_cli")
}

pub struct Project {
    folder: PathBuf,
    compiled: PathBuf,
    log: fs::File,
    pub database: Database,
    pub failures: Vec<String>,
}

impl Project {
    pub async fn create(name: &str) -> Self {
        let engine = ENGINE.name();
        let folder = work().join("projects").join(format!("{engine}_{name}"));
        if folder.exists() {
            fs::remove_dir_all(&folder).expect("the former project is removed");
        }
        fs::create_dir_all(folder.join("src/entities")).expect("the project is created");
        fs::create_dir_all(folder.join("migration/src")).expect("its crate is created");
        let logs = work().join("logs");
        fs::create_dir_all(&logs).expect("the folder of the logs is created");
        let log = fs::File::create(logs.join(format!("{engine}_{name}.log")))
            .expect("the log is created");

        let database = Database::create(name, &folder).await;
        let lock = root().join("Cargo.lock");
        if lock.exists() {
            fs::copy(lock, folder.join("Cargo.lock")).expect("the versions are the repository's");
        }
        let project = Self {
            compiled: work().join(format!("compiled_{engine}")),
            folder,
            log,
            database,
            failures: Vec::new(),
        };
        project.put("Cargo.toml", &app_manifest(name));
        project.put("migration/Cargo.toml", &migration_manifest(name));
        project.put("migration/src/main.rs", MIGRATION_MAIN);
        project.put("src/lib.rs", "pub mod entities;\n");
        project.put("src/entities/mod.rs", "");
        project.put(
            ".env",
            &format!(
                "DB_ENGINE={engine}\nDATABASE_URL=\"{}\"\nLANG=fr\n",
                project.database.url
            ),
        );
        project
    }

    /// Removes the database, unless something failed.
    pub async fn close(self) -> Vec<String> {
        if self.failures.is_empty() {
            self.database.remove().await;
        }
        self.failures
    }

    // What the project holds

    fn put(&self, path: &str, text: &str) {
        let file = self.folder.join(path);
        if let Some(parent) = file.parent() {
            fs::create_dir_all(parent).expect("the folder is created");
        }
        fs::write(&file, text).unwrap_or_else(|error| panic!("{path}: {error}"));
    }

    pub fn put_migration(&self, path: &str, text: &str) {
        self.put(&format!("migration/src/{path}"), text);
    }

    pub fn remove_migration(&self, path: &str) {
        fs::remove_file(self.folder.join("migration/src").join(path))
            .unwrap_or_else(|error| panic!("{path}: {error}"));
    }

    /// The models are `models`, with the seed, and no other.
    pub fn set_models(&self, models: &[Model]) {
        let texts = std::iter::once(&SEED)
            .chain(models)
            .map(|(file, text)| (format!("{file}.rs"), String::from(*text)))
            .collect();
        self.set_model_files(&texts);
    }

    pub fn set_model_files(&self, files: &Files) {
        for path in self.models().keys() {
            fs::remove_file(self.folder.join("src/entities").join(path))
                .unwrap_or_else(|error| panic!("{path}: {error}"));
        }
        for (path, text) in files {
            self.put(&format!("src/entities/{path}"), text);
        }
    }

    /// The models as they are written now.
    pub fn models(&self) -> Files {
        let mut files = files_of(&self.folder.join("src/entities"));
        files.remove("mod.rs");
        files
    }

    /// The migrations, `lib.rs` and the snapshots, without the reasons of
    /// former refusals.
    pub fn migrations(&self) -> Files {
        let mut files = files_of(&self.folder.join("migration/src"));
        files.retain(|path, _| !path.starts_with("errors/"));
        files
    }

    pub fn migration_names(&self) -> Vec<String> {
        self.migrations()
            .keys()
            .filter_map(|path| path.strip_suffix(".rs"))
            .filter(|name| name.starts_with("m2") && !name.contains('/'))
            .map(str::to_string)
            .collect()
    }

    // The commands

    /// Runs `runique args`, which succeeds and says each of `says`.
    pub fn run(&mut self, why: &str, args: &[&str], says: &[&str]) -> Step {
        let ran = without_terminal(&self.folder, &self.compiled, args);
        self.judge(why, args, ran, true, says)
    }

    /// Runs `runique args`, which stops with an error and says each of `says`.
    pub fn refused(&mut self, why: &str, args: &[&str], says: &[&str]) {
        let ran = without_terminal(&self.folder, &self.compiled, args);
        let _ = self.judge(why, args, ran, false, says);
    }

    /// Same as [`Self::run`] in a terminal, `answers` typed in it.
    pub fn answered(
        &mut self,
        why: &str,
        args: &[&str],
        says: &[&str],
        answers: &mut Answers,
    ) -> Step {
        let ran = self.typed(args, |question, shown| answers.reply(question, shown));
        self.judge(why, args, ran, true, says)
    }

    /// Runs `runique args` in a terminal, `reply` choosing the keys.
    pub fn typed(&self, args: &[&str], reply: impl FnMut(&str, &str) -> Option<String>) -> Ran {
        in_terminal(&self.folder, &self.compiled, args, reply)
    }

    /// Notes what `ran` did, and whether it is what was expected.
    pub fn judge(
        &mut self,
        why: &str,
        args: &[&str],
        ran: Ran,
        succeeds: bool,
        says: &[&str],
    ) -> Step {
        let label = format!("{why}, `runique {}`", args.join(" "));
        let mut output = ran.output;
        if ran.code != Some(0) {
            // The whole reason of a refusal is written there.
            for text in files_of(&self.folder.join("migration/src/errors")).values() {
                output.push('\n');
                output.push_str(text);
            }
        }
        self.note(&format!("### {label}\n{output}\n=> {:?}\n", ran.code));
        for text in says {
            self.check(output.contains(text), || {
                format!("{label} should say « {text} »:\n{}", end_of(&output))
            });
        }
        self.check(!output.contains("panicked at"), || {
            format!("{label} panicked:\n{}", end_of(&output))
        });
        // A refusal is exit code 1; anything else is a crash.
        let expected = if succeeds { 0 } else { 1 };
        if ran.code == Some(expected) {
            return Ok(());
        }
        self.fail(format!(
            "{label} ended with {:?} instead of {expected}:\n{}",
            ran.code,
            end_of(&output)
        ));
        Err(Stopped)
    }

    // The checks

    fn note(&mut self, text: &str) {
        let _ = writeln!(self.log, "{text}");
    }

    pub fn fail(&mut self, what: String) {
        self.note(&format!("FAILED {what}"));
        self.failures.push(what);
    }

    pub fn check(&mut self, passed: bool, what: impl FnOnce() -> String) {
        if !passed {
            self.fail(what());
        }
    }

    /// Writes rows for good, outside any test transaction.
    pub async fn write(&mut self, requests: &[&str]) -> Step {
        let db = self.database.connect().await;
        for request in requests {
            if let Err(error) = db.execute_unprepared(request).await {
                self.fail(format!("{request}: {error}"));
                return Err(Stopped);
            }
        }
        Ok(())
    }

    /// In a `runique_test`: the tables hold `rows`, take each request of
    /// `accepted` and refuse each one of `refused`. Nothing of it stays.
    pub async fn holds(&mut self, why: &str, rows: &[Rows], accepted: &[&str], refused: &[&str]) {
        if rows.is_empty() && accepted.is_empty() && refused.is_empty() {
            return;
        }
        let env = self.folder.join(".env").display().to_string();
        let outcome = runique_test::<ADb>(&env, async |db| {
            let mut wrong = Vec::new();
            for (request, wanted) in rows {
                let found = first_column(db, request).await?;
                if found != *wanted {
                    wrong.push(format!("{request} gives {found:?}, not {wanted:?}"));
                }
            }
            for request in accepted {
                let savepoint = db.begin().await?;
                if let Err(error) = savepoint.execute_unprepared(request).await {
                    wrong.push(format!("{request} should be accepted: {error}"));
                }
                savepoint.rollback().await?;
            }
            for request in refused {
                let tried = expect_db_error(db, async |savepoint| {
                    savepoint.execute_unprepared(request).await
                });
                if tried.await.is_err() {
                    wrong.push(format!("{request} should be refused"));
                }
            }
            if wrong.is_empty() {
                Ok(())
            } else {
                Err(DbErr::Custom(wrong.join("\n")))
            }
        })
        .await;
        if let Err(failure) = outcome {
            self.fail(format!("{why}: {}", failure.message));
        }
    }

    pub async fn check_structure(&mut self, why: &str, wanted: &[String]) {
        let found = self.database.structure().await;
        let only = |lines: &[String], others: &[String], sign: &str| -> String {
            lines
                .iter()
                .filter(|line| !others.contains(line))
                .map(|line| format!("\n  {sign} {line}"))
                .collect()
        };
        self.check(found == wanted, || {
            format!(
                "{why}, structure of the database:{}{}",
                only(wanted, &found, "missing"),
                only(&found, wanted, "in excess")
            )
        });
    }

    pub fn check_migrations(&mut self, why: &str, wanted: &Files) {
        let differ = differences(&self.migrations(), wanted, |path, text| {
            if !path.starts_with("snapshots/") {
                return text.lines().map(str::to_string).collect();
            }
            // The order of the columns follows the changes, and the name of
            // an enum comes back as the database writes it.
            let mut lines: Vec<String> = text
                .lines()
                .map(|line| line.trim().to_lowercase())
                .collect();
            lines.sort();
            lines
        });
        self.check(differ.is_empty(), || {
            format!("{why}, files of the migrations: {differ:?}")
        });
    }

    /// The models say the same as `wanted`, whatever their layout.
    pub fn check_models(&mut self, why: &str, wanted: &Files) {
        let differ = differences(&self.models(), wanted, |_, text| {
            let mut words: Vec<String> = text
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .filter(|word| !word.is_empty())
                .map(str::to_string)
                .collect();
            words.sort();
            words
        });
        self.check(differ.is_empty(), || format!("{why}, models: {differ:?}"));
    }

    /// The folder, `lib.rs` and the database name the same migrations.
    pub async fn check_applied(&mut self, why: &str) {
        let names = self.migration_names();
        let library = self.migrations().remove("lib.rs").unwrap_or_default();
        let declared: Vec<String> = {
            let mut found: Vec<String> = library
                .lines()
                .filter_map(|line| line.strip_prefix("mod m2")?.strip_suffix(';'))
                .map(|rest| format!("m2{rest}"))
                .collect();
            found.sort();
            found
        };
        let applied = self
            .database
            .read("SELECT version FROM seaql_migrations WHERE version LIKE 'm2%' ORDER BY version")
            .await;
        self.check(declared == names, || {
            format!("{why}: lib.rs declares {declared:?}, the folder has {names:?}")
        });
        self.check(applied == names, || {
            format!("{why}: the database applied {applied:?}, the folder has {names:?}")
        });
    }
}

/// The value of the first column of each row, as text.
async fn first_column(db: &ADb, request: &str) -> Result<Vec<String>, DbErr> {
    db.query_all_raw(Statement::from_string(db.get_database_backend(), request))
        .await?
        .iter()
        .map(first_value)
        .collect()
}

fn first_value(row: &QueryResult) -> Result<String, DbErr> {
    let value = if let Ok(text) = row.try_get_by_index::<Option<String>>(0) {
        text
    } else if let Ok(number) = row.try_get_by_index::<Option<i64>>(0) {
        number.map(|number| number.to_string())
    } else if let Ok(number) = row.try_get_by_index::<Option<i32>>(0) {
        number.map(|number| number.to_string())
    } else {
        // What MySQL makes of a `concat`.
        let bytes = row.try_get_by_index::<Option<Vec<u8>>>(0)?;
        bytes.map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
    };
    Ok(value.unwrap_or_else(|| "-".to_string()))
}

/// The paths that differ once each text is read by `read`.
fn differences(
    found: &Files,
    wanted: &Files,
    read: impl Fn(&str, &str) -> Vec<String>,
) -> Vec<String> {
    let mut paths: Vec<&String> = found.keys().chain(wanted.keys()).collect();
    paths.sort();
    paths.dedup();
    paths
        .into_iter()
        .filter_map(|path| match (found.get(path), wanted.get(path)) {
            (Some(now), Some(then)) if read(path, now) == read(path, then) => None,
            (Some(_), Some(_)) => Some(format!("{path} differs")),
            (Some(_), None) => Some(format!("{path} is in excess")),
            _ => Some(format!("{path} is missing")),
        })
        .collect()
}

/// Every file under `folder`, by its path from there; none without a folder.
fn files_of(folder: &Path) -> Files {
    fn walk(folder: &Path, from: &Path, files: &mut Files) {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, from, files);
            } else if let Ok(name) = path.strip_prefix(from) {
                let text = fs::read_to_string(&path).unwrap_or_default();
                files.insert(name.display().to_string(), text);
            }
        }
    }
    let mut files = Files::new();
    walk(folder, folder, &mut files);
    files
}

/// The last lines of `output`, without what cargo says.
fn end_of(output: &str) -> String {
    let cargo = ["Compiling", "Finished", "Running", "Blocking", "Locking"];
    let lines: Vec<&str> = output
        .lines()
        .filter(|line| {
            let line = line.trim_start();
            !line.is_empty() && !cargo.iter().any(|word| line.starts_with(word))
        })
        .collect();
    lines[lines.len().saturating_sub(12)..].join("\n")
}

fn app_manifest(name: &str) -> String {
    format!(
        r#"[package]
name = "library_{name}"
version = "0.1.0"
edition = "2024"

[workspace]
members = ["migration"]

[dependencies]
runique = {{ path = "{root}/runique", features = ["{engine}"] }}
sea-orm-migration = "2.0.4"

[profile.dev]
debug = 0
"#,
        root = root().display(),
        engine = ENGINE.name(),
    )
}

fn migration_manifest(name: &str) -> String {
    format!(
        r#"[package]
name = "migration_{name}"
version = "0.1.0"
edition = "2024"

[lib]
name = "migration"
path = "src/lib.rs"

[[bin]]
name = "migration_{name}"
path = "src/main.rs"

[dependencies]
async-trait = "0.1"
runique = {{ path = "{root}/runique", features = ["{engine}"] }}
runique-cli = {{ path = "{root}/runique/runique_cli" }}
sea-orm-migration = {{ version = "2.0.4", features = ["runtime-tokio-rustls", "sqlx-postgres", "sqlx-mysql", "sqlx-sqlite"] }}
tokio = {{ version = "1", features = ["full"] }}
"#,
        root = root().display(),
        engine = ENGINE.name(),
    )
}
