//! `migration up | down | status` through the master: what is refused before
//! anything is launched, how the migration crate is launched, and what `up`
//! records once it succeeded. Every refusal is checked by the key of its
//! message, and a refusal leaves the project as it was.
//!
//! The crate launched is a real one, as small as a crate can be: it writes
//! what it was started with (its arguments and `DATABASE_URL`) next to its
//! manifest, and exits with the code a file asks for. Nothing of the
//! project's own migration crate is compiled.
use std::sync::atomic::{AtomicBool, Ordering};

use runique_i18n::keys::cli::migrate::error as key;
use sea_orm::{ActiveModelTrait, Schema, Set};
use sea_orm_migration::{prelude::Table, seaql_migrations};

use super::*;
use crate::atomic::tests::cut_journal;

const FAKE_MANIFEST: &str = r#"[package]
name = "fake_migration"
version = "0.0.0"
edition = "2021"
autolib = false

[[bin]]
name = "fake_migration"
path = "main.rs"

[workspace]
"#;

const FAKE_MAIN: &str = r#"use std::{env, fs, path::Path, process};

fn main() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let args: Vec<String> = env::args().skip(1).collect();
    let url = env::var("DATABASE_URL").unwrap_or_default();
    fs::write(here.join("record.txt"), format!("{}\n{url}\n", args.join(" "))).unwrap();
    if let Ok(code) = fs::read_to_string(here.join("exit_code")) {
        process::exit(code.trim().parse().unwrap());
    }
}
"#;

#[derive(Clone, Copy, Debug)]
enum Command {
    Up,
    Down(u32),
    Status,
}

impl Command {
    const EVERY: [Command; 3] = [Command::Up, Command::Down(2), Command::Status];

    /// The word the crate is started with, and that `FAILED` names.
    fn word(self) -> &'static str {
        match self {
            Command::Up => "up",
            Command::Down(_) => "down",
            Command::Status => "status",
        }
    }

    /// What the crate is started with, as it records it, on a project the
    /// database applied nothing of: `down` has nothing to hand SeaORM, the
    /// crate is not started.
    fn args(self) -> Option<&'static str> {
        match self {
            Command::Up => Some("up"),
            Command::Down(_) => None,
            Command::Status => Some("status"),
        }
    }
}

/// A project: its entities folder and a migration crate under
/// `migration/`, with the `lib.rs` of a project that has none yet. The path
/// of its `src`, which the commands take, comes second.
fn crate_project(dir: &TempDir) -> (String, String) {
    let root = dir.join("migration");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("Cargo.toml"), FAKE_MANIFEST).unwrap();
    fs::write(root.join("main.rs"), FAKE_MAIN).unwrap();
    fs::write(root.join("src/lib.rs"), initial_lib()).unwrap();
    fs::create_dir(dir.join("entities")).unwrap();
    (
        dir.join("entities").to_str().unwrap().to_string(),
        root.join("src").to_str().unwrap().to_string(),
    )
}

/// What the crate recorded of its last start: its arguments and the
/// `DATABASE_URL` it saw. `None` when it never ran.
fn launched(dir: &TempDir) -> Option<(String, String)> {
    let text = fs::read_to_string(dir.join("migration/record.txt")).ok()?;
    let mut lines = text.lines();
    Some((lines.next()?.to_string(), lines.next()?.to_string()))
}

fn forget_launch(dir: &TempDir) {
    let _ = fs::remove_file(dir.join("migration/record.txt"));
}

/// Makes the next start of the crate end on `code`.
fn exit_with(dir: &TempDir, code: i32) {
    fs::write(dir.join("migration/exit_code"), code.to_string()).unwrap();
}

/// What the project holds that a command may change: the entities and the
/// migrations folder, file by file. Not what cargo builds beside them.
fn sources(dir: &TempDir) -> Vec<(String, String)> {
    everything_in(dir, &["entities", "migration/src"])
}

fn everything_in(dir: &TempDir, folders: &[&str]) -> Vec<(String, String)> {
    dir.entries()
        .into_iter()
        .filter(|entry| folders.iter().any(|folder| entry.starts_with(folder)))
        .filter(|entry| dir.join(entry).is_file())
        .map(|entry| {
            let content = fs::read_to_string(dir.join(&entry)).unwrap();
            (entry, content)
        })
        .collect()
}

/// A command through the master, on the environment `env` and for a project
/// cargo describes as `metadata`. `reached` says whether the project was read
/// at all (the environment or cargo asked).
fn execute(
    command: Command,
    entities: &str,
    migrations: &str,
    env: &dyn Fn(&str) -> Option<String>,
    metadata: String,
    reached: &AtomicBool,
) -> Result<()> {
    let master = BuilderMaster::new()
        .env(|name: &str| {
            reached.store(true, Ordering::SeqCst);
            env(name)
        })
        .cargo(|| {
            reached.store(true, Ordering::SeqCst);
            Ok(metadata)
        });
    let asked = match command {
        Command::Up => crate::master::Command::Up,
        Command::Down(count) => crate::master::Command::Down { count },
        Command::Status => crate::master::Command::Status,
    };
    block_on(master.execute(asked, Some(paths(entities, migrations))))
}

/// [`execute`] for a project whose `DATABASE_URL` is `url`, compiled with
/// `features`.
fn command_on(
    command: Command,
    entities: &str,
    migrations: &str,
    url: &str,
    features: &[&str],
    reached: &AtomicBool,
) -> Result<()> {
    let url = url.to_string();
    execute(
        command,
        entities,
        migrations,
        &move |name| (name == "DATABASE_URL").then(|| url.clone()),
        metadata_with(features),
        reached,
    )
}

/// The three commands, one after the other, each refused by `expected`; the
/// project was not changed, and no crate was started. The refusal comes at
/// the master's step 3.2, once `.env` and cargo are read (Sébastien,
/// 2026-12-04: `runique new` writes the folder).
fn assert_every_command_refused(
    dir: &TempDir,
    entities: &str,
    migrations: &str,
    engine: &TestEngine,
    expected: &str,
) {
    let before = dir.entries();
    for command in Command::EVERY {
        let reached = AtomicBool::new(false);
        let error = command_on(
            command,
            entities,
            migrations,
            &engine.url,
            engine.features,
            &reached,
        )
        .unwrap_err();
        assert_eq!(error.to_string(), expected, "{command:?}");
        assert_eq!(dir.entries(), before, "{command:?}");
    }
}

// ── Refused before anything is launched ──────────────────────────────────────

// No `Cargo.toml` behind the path: whatever else is there, the command says
// which crate is missing, before it connects or launches anything.
fn a_path_without_a_crate_is_refused_before_anything_is_launched(engine: &TestEngine) {
    let cases = [
        // Not even the folder.
        ("migration/src", None),
        // The folder, without its manifest.
        ("migration/src", Some("migration/src")),
        // A folder where the manifest should be.
        ("migration/src", Some("migration/Cargo.toml")),
        // The path of the crate itself, without its `src`.
        ("migration", Some("migration")),
    ];
    for (path, made) in cases {
        let dir = TempDir::new();
        if let Some(folder) = made {
            fs::create_dir_all(dir.join(folder)).unwrap();
        }
        let migrations = dir.join(path).to_str().unwrap().to_string();
        let entities = dir.join("entities").to_str().unwrap().to_string();
        let crate_at = migrations.trim_end_matches("/src");

        assert_every_command_refused(
            &dir,
            &entities,
            &migrations,
            engine,
            &tf(
                runique_i18n::keys::cli::master::error::CRATE_MISSING,
                &[crate_at],
            ),
        );
    }
}
on_every_engine!(a_path_without_a_crate_is_refused_before_anything_is_launched);

// A run the power cut short in the migrations folder is taken back by the
// next command before it launches the crate: the journal is gone, the
// project is as it was, and the crate was started (not by `down`, the
// database holding nothing to roll back). No command writes a
// journal in the crate's own folder any more (only `runique new` creates
// the crate, and repairs its own run).
fn a_run_cut_short_is_repaired_before_the_crate_is_launched(engine: &TestEngine) {
    for (in_crate, in_src) in [(false, true)] {
        for command in Command::EVERY {
            let dir = TempDir::new();
            let (entities, migrations) = crate_project(&dir);
            let before = sources(&dir);
            if in_crate {
                cut_journal(&dir.join("migration"), false, &[("main.rs", true)], &[]);
            }
            if in_src {
                cut_journal(Path::new(&migrations), false, &[("lib.rs", true)], &[]);
            }

            command_on(
                command,
                &entities,
                &migrations,
                &engine.url,
                engine.features,
                &AtomicBool::new(false),
            )
            .unwrap();

            let case = format!("{command:?}, crate: {in_crate}, src: {in_src}");
            assert!(
                !crate::atomic::interrupted(&dir.join("migration")),
                "{case}"
            );
            assert!(
                !crate::atomic::interrupted(Path::new(&migrations)),
                "{case}"
            );
            assert_eq!(
                launched(&dir).map(|(args, _)| args).as_deref(),
                command.args(),
                "{case}"
            );
            assert_eq!(sources(&dir), before, "{case}");
        }
    }
}
on_every_engine!(a_run_cut_short_is_repaired_before_the_crate_is_launched);

// A file of the cut run changed since: nothing can be taken back. The
// command stops there and names the folder; the crate is not launched and
// the journal stays for the user to put the files right.
fn a_run_that_cannot_be_repaired_launches_nothing(engine: &TestEngine) {
    // In the migrations folder: no command journals in the crate's own.
    for in_crate in [false] {
        let dir = TempDir::new();
        let (entities, migrations) = crate_project(&dir);
        let folder = if in_crate {
            dir.join("migration")
        } else {
            Path::new(&migrations).to_path_buf()
        };
        cut_journal(&folder, false, &[("new.rs", false)], &[]);
        fs::write(folder.join("new.rs"), "someone's").unwrap();
        let before = dir.entries();

        for command in Command::EVERY {
            let error = command_on(
                command,
                &entities,
                &migrations,
                &engine.url,
                engine.features,
                &AtomicBool::new(false),
            )
            .unwrap_err();
            assert_eq!(
                error.to_string(),
                tf(
                    runique_i18n::keys::cli::recover::error::INTERRUPTED_RUN,
                    &[folder.display()]
                ),
                "{command:?}, crate: {in_crate}"
            );
            assert!(launched(&dir).is_none(), "{command:?}");
            assert!(crate::atomic::interrupted(&folder), "{command:?}");
            assert_eq!(dir.entries(), before, "{command:?}");
        }
    }
}
on_every_engine!(a_run_that_cannot_be_repaired_launches_nothing);

// Both defects at once: the missing crate is the one told.
fn a_missing_crate_is_told_before_a_run_cut_short(engine: &TestEngine) {
    let dir = TempDir::new();
    let migrations = dir.join("migration/src");
    fs::create_dir_all(&migrations).unwrap();
    cut_journal(&migrations, false, &[("lib.rs", true)], &[]);
    let entities = dir.join("entities").to_str().unwrap().to_string();
    let migrations = migrations.to_str().unwrap().to_string();

    assert_every_command_refused(
        &dir,
        &entities,
        &migrations,
        engine,
        &tf(
            runique_i18n::keys::cli::master::error::CRATE_MISSING,
            &[dir.join("migration").to_str().unwrap()],
        ),
    );
}
on_every_engine!(a_missing_crate_is_told_before_a_run_cut_short);

// The `.env` names an engine the project is not compiled for: the crate is
// not launched. The project compiled for it (alone, or with the others)
// goes through to the launch.
fn an_engine_the_project_is_not_compiled_for_launches_nothing(engine: &TestEngine) {
    let (name, other, wanted) = match engine.engine {
        DatabaseEngine::SQLite => ("SQLite", "postgres", "sqlite"),
        DatabaseEngine::PostgreSQL => ("PostgreSQL", "mysql", "postgres"),
        DatabaseEngine::MySQL => ("MySQL", "sqlite", "mysql"),
    };
    let dir = TempDir::new();
    let (entities, migrations) = crate_project(&dir);
    let before = dir.entries();

    for command in Command::EVERY {
        let error = command_on(
            command,
            &entities,
            &migrations,
            &engine.url,
            &["orm", other],
            &AtomicBool::new(false),
        )
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            tf(
                runique_i18n::keys::cli::master::error::ENGINE_NOT_IN_FEATURES,
                &[name, other, name, wanted]
            ),
            "{command:?}"
        );
        assert!(launched(&dir).is_none(), "{command:?}");
        assert_eq!(dir.entries(), before, "{command:?}");
    }

    for features in [
        engine.features.to_vec(),
        vec!["all-databases", "sqlite", "postgres", "mysql"],
    ] {
        command_on(
            Command::Status,
            &entities,
            &migrations,
            &engine.url,
            &features,
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(launched(&dir).is_some(), "{features:?}");
        forget_launch(&dir);
    }
}
on_every_engine!(an_engine_the_project_is_not_compiled_for_launches_nothing);

// The database doesn't answer: the command says so, with the cause and
// without the password, and the crate is not launched. A crate that is
// launched never reaches a database the master could not.
fn an_unreachable_database_launches_nothing(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, migrations) = crate_project(&dir);
    let url = match engine.engine {
        DatabaseEngine::SQLite => format!(
            "sqlite:///{}/no/such/dir/shop.db",
            dir.path().to_str().unwrap().trim_start_matches('/')
        ),
        DatabaseEngine::PostgreSQL => "postgres://app:s3cr3t-Pw@127.0.0.1:1/shop".to_string(),
        DatabaseEngine::MySQL => "mysql://app:s3cr3t-Pw@127.0.0.1:1/shop".to_string(),
    };
    let (prefix, _) = tf(
        runique_i18n::keys::cli::master::error::DATABASE_UNREACHABLE,
        &["@@"],
    )
    .split_once("@@")
    .map(|(before, after)| (before.to_string(), after.to_string()))
    .unwrap();
    let before = dir.entries();

    for command in Command::EVERY {
        let error = command_on(
            command,
            &entities,
            &migrations,
            &url,
            engine.features,
            &AtomicBool::new(false),
        )
        .unwrap_err();
        let message = format!("{error:#}");
        assert!(message.starts_with(&prefix), "{command:?}: {message}");
        assert!(message.len() > prefix.len(), "{command:?}: {message}");
        assert!(!message.contains("s3cr3t-Pw"), "{command:?}: {message}");
        assert!(launched(&dir).is_none(), "{command:?}");
        assert_eq!(dir.entries(), before, "{command:?}");
    }
}
on_every_engine!(an_unreachable_database_launches_nothing);

// ── The launch ───────────────────────────────────────────────────────────────

// Each command starts the crate with its own arguments, and hands it the
// address of the database that answered by `DATABASE_URL`: never among the
// arguments, which anyone on the machine can read. `down` hands SeaORM the
// migrations the database applied among the last `count` of `lib.rs`: one
// here, however many are asked for, never the framework's own.
fn each_command_starts_the_crate_with_its_own_arguments(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, migrations) = crate_project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &migrations, false, engine).unwrap();
    record_in_database(&migrations, engine);

    let commands = [
        (Command::Up, "up"),
        (Command::Status, "status"),
        (Command::Down(1), "down -n 1"),
        (Command::Down(2), "down -n 1"),
        (Command::Down(u32::MAX), "down -n 1"),
    ];
    for (command, expected) in commands {
        forget_launch(&dir);
        command_on(
            command,
            &entities,
            &migrations,
            &engine.url,
            engine.features,
            &AtomicBool::new(false),
        )
        .unwrap();

        let (args, url) = launched(&dir).unwrap_or_else(|| panic!("{command:?} launched nothing"));
        assert_eq!(args, expected);
        assert_eq!(url, engine.url, "{command:?}");
    }
}
on_every_engine!(each_command_starts_the_crate_with_its_own_arguments);

// `down` over migrations the database never applied, or over none: SeaORM
// would have nothing to roll back, the crate is not launched.
fn down_launches_nothing_the_database_did_not_apply(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, migrations) = crate_project(&dir);
    for count in [0, 1, u32::MAX] {
        command_on(
            Command::Down(count),
            &entities,
            &migrations,
            &engine.url,
            engine.features,
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(launched(&dir).is_none(), "empty project, {count}");
    }

    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &migrations, false, engine).unwrap();
    for count in [0, 1, u32::MAX] {
        command_on(
            Command::Down(count),
            &entities,
            &migrations,
            &engine.url,
            engine.features,
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(launched(&dir).is_none(), "never applied, {count}");
    }

    record_in_database(&migrations, engine);
    command_on(
        Command::Down(0),
        &entities,
        &migrations,
        &engine.url,
        engine.features,
        &AtomicBool::new(false),
    )
    .unwrap();
    assert!(launched(&dir).is_none(), "nothing asked");
}
on_every_engine!(down_launches_nothing_the_database_did_not_apply);

// A crate that fails: the command says which one and with what code, and
// `up` finishes nothing. Once the crate succeeds, the same project records.
// The database holds the migration, so that `down` has one to hand SeaORM.
fn a_crate_that_fails_stops_the_command(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, migrations) = crate_project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &migrations, false, engine).unwrap();
    record_in_database(&migrations, engine);
    let waiting = sources(&dir);

    for code in [1, 3, 101] {
        exit_with(&dir, code);
        for command in Command::EVERY {
            let error = command_on(
                command,
                &entities,
                &migrations,
                &engine.url,
                engine.features,
                &AtomicBool::new(false),
            )
            .unwrap_err();
            assert_eq!(
                error.to_string(),
                tf(
                    key::FAILED,
                    &[command.word(), format!("Some({code})").as_str()]
                ),
                "{command:?}"
            );
            assert_eq!(sources(&dir), waiting, "{command:?}: nothing is recorded");
        }
    }

    // The crate answers, still: every command goes through, and `up`
    // finishes what the database applied.
    exit_with(&dir, 0);
    for command in [Command::Status, Command::Down(1), Command::Up] {
        command_on(
            command,
            &entities,
            &migrations,
            &engine.url,
            engine.features,
            &AtomicBool::new(false),
        )
        .unwrap();
    }
    assert_ne!(sources(&dir), waiting);
}
on_every_engine!(a_crate_that_fails_stops_the_command);

// The address that answered is the one the crate gets, not the one of
// `DATABASE_URL` that did not: here the keys, when the address is wrong.
#[cfg(feature = "sqlite")]
#[test]
fn the_crate_gets_the_address_that_answered() {
    let dir = TempDir::new();
    let (entities, migrations) = crate_project(&dir);
    let file = dir.join("base.sqlite");
    let wrong = format!(
        "sqlite:///{}/no/such/dir/shop.db",
        dir.path().to_str().unwrap().trim_start_matches('/')
    );
    let env = |name: &str| match name {
        "DATABASE_URL" => Some(wrong.clone()),
        "DB_ENGINE" => Some("sqlite".to_string()),
        "DB_NAME" => Some(file.to_str().unwrap().to_string()),
        _ => None,
    };

    execute(
        Command::Status,
        &entities,
        &migrations,
        &env,
        metadata_with(&["orm", "sqlite"]),
        &AtomicBool::new(false),
    )
    .unwrap();

    let (args, url) = launched(&dir).unwrap();
    assert_eq!(args, "status");
    assert_eq!(url, sqlite_url(&file));
    assert_ne!(url, wrong);
}

// ── What `up` records once the crate succeeded ───────────────────────────────

// Every migration the database applied loses its tag and each table touched
// gets its snapshot, written from its model; what no migration touched gets
// none. The crate of these tests applies nothing: the database is given
// what a real one records.
fn up_records_what_it_applied(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, migrations) = crate_project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    run_on(&entities, &migrations, false, engine).unwrap();
    let modules = lib_modules(&migrations).unwrap();
    assert!(!modules.is_empty());
    for module in &modules {
        let content = fs::read_to_string(format!("{migrations}/{module}.rs")).unwrap();
        assert!(has_marker(&content, WAIT_MIGRATION), "{module}");
    }
    assert!(!Path::new(&snapshot_file_path(&migrations, "users")).exists());

    record_in_database(&migrations, engine);
    command_on(
        Command::Up,
        &entities,
        &migrations,
        &engine.url,
        engine.features,
        &AtomicBool::new(false),
    )
    .unwrap();

    for module in &modules {
        let content = fs::read_to_string(format!("{migrations}/{module}.rs")).unwrap();
        assert!(!has_marker(&content, WAIT_MIGRATION), "{module}");
    }
    for (table, model) in [("users", USERS), ("posts", POSTS)] {
        let schema = parse_model_from_source(model).unwrap().unwrap().schema;
        assert_eq!(
            fs::read_to_string(snapshot_file_path(&migrations, table)).unwrap(),
            generate_snapshot_file(&schema),
            "{table}"
        );
    }
    assert_eq!(launched(&dir).unwrap().0, "up");
}
on_every_engine!(up_records_what_it_applied);

// The mark leaves a migration once the database applied it, and not before:
// a crate that answered without applying anything finishes none, whatever
// the code it ends on. Not a file moves, and the next `makemigrations` still
// stops on them.
fn up_finishes_nothing_the_database_did_not_apply(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, migrations) = crate_project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    run_on(&entities, &migrations, false, engine).unwrap();
    let waiting = sources(&dir);

    command_on(
        Command::Up,
        &entities,
        &migrations,
        &engine.url,
        engine.features,
        &AtomicBool::new(false),
    )
    .unwrap();

    assert_eq!(launched(&dir).unwrap().0, "up");
    assert_eq!(sources(&dir), waiting);
    assert_eq!(marked(&migrations), lib_modules(&migrations).unwrap());
    assert!(!crate::atomic::interrupted(Path::new(&migrations)));
}
on_every_engine!(up_finishes_nothing_the_database_did_not_apply);

// The database applied the first migration only: it alone is finished, the
// second keeps its mark and its table gets no snapshot.
fn up_finishes_only_the_migrations_the_database_applied(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, migrations) = crate_project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    run_on(&entities, &migrations, false, engine).unwrap();
    let modules = lib_modules(&migrations).unwrap();
    assert_eq!(modules.len(), 2);
    let (first, second) = (&modules[0], &modules[1]);

    block_on(async {
        let db = sea_orm::Database::connect(&engine.url).await.unwrap();
        create_migrations_table(&db).await;
        record(&db, first).await;
        db.close().await.unwrap();
    });
    command_on(
        Command::Up,
        &entities,
        &migrations,
        &engine.url,
        engine.features,
        &AtomicBool::new(false),
    )
    .unwrap();

    assert_eq!(marked(&migrations), std::slice::from_ref(second));
    let table_of = |module: &str| {
        let (_, table) = crate::migration::migration_target(module).unwrap();
        table.to_string()
    };
    assert!(Path::new(&snapshot_file_path(&migrations, &table_of(first))).exists());
    assert!(!Path::new(&snapshot_file_path(&migrations, &table_of(second))).exists());
}
on_every_engine!(up_finishes_only_the_migrations_the_database_applied);

// A migration the database applied that `lib.rs` doesn't name stops `up`
// before the crate is launched, and nothing is touched.
fn up_stops_on_a_migration_lib_does_not_name(engine: &TestEngine) {
    const OTHER: &str = "m20250101_000000_create_tags_table";
    let dir = TempDir::new();
    let (entities, migrations) = crate_project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &migrations, false, engine).unwrap();
    block_on(async {
        let db = sea_orm::Database::connect(&engine.url).await.unwrap();
        create_migrations_table(&db).await;
        record(&db, OTHER).await;
        db.close().await.unwrap();
    });
    let before = sources(&dir);

    let error = command_on(
        Command::Up,
        &entities,
        &migrations,
        &engine.url,
        engine.features,
        &AtomicBool::new(false),
    )
    .unwrap_err();

    assert_eq!(
        error.to_string(),
        tf(
            runique_i18n::keys::cli::makemigrations::error::APPLIED_UNKNOWN,
            &[OTHER]
        )
    );
    assert!(launched(&dir).is_none(), "the crate was launched");
    assert_eq!(sources(&dir), before);
}
on_every_engine!(up_stops_on_a_migration_lib_does_not_name);

// `status` touches no file. `down` on a migration that waits takes it out of
// the project, without launching the crate.
fn status_changes_nothing_and_down_takes_the_migration_out(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, migrations) = crate_project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    let run = |command: Command| {
        command_on(
            command,
            &entities,
            &migrations,
            &engine.url,
            engine.features,
            &AtomicBool::new(false),
        )
        .unwrap();
    };
    run_on(&entities, &migrations, false, engine).unwrap();
    let waiting = sources(&dir);

    run(Command::Status);
    assert_eq!(sources(&dir), waiting);

    forget_launch(&dir);
    run(Command::Down(1));
    assert!(launched(&dir).is_none(), "the crate was launched");
    assert!(lib_modules(&migrations).unwrap().is_empty());
    assert!(generated(&migrations).is_empty());
    assert_eq!(
        fs::read_to_string(format!("{entities}/user.rs")).unwrap(),
        USERS
    );
}
on_every_engine!(status_changes_nothing_and_down_takes_the_migration_out);

// The crate fails and the database still holds the migration: the files
// still have it, and the error of the crate is the one given back.
fn a_down_that_fails_leaves_the_files_of_what_is_still_applied(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, migrations) = crate_project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &migrations, false, engine).unwrap();
    record_in_database(&migrations, engine);
    let before = sources(&dir);
    exit_with(&dir, 3);

    let refused = command_on(
        Command::Down(1),
        &entities,
        &migrations,
        &engine.url,
        engine.features,
        &AtomicBool::new(false),
    )
    .unwrap_err();

    assert_eq!(
        refused.to_string(),
        tf(
            runique_i18n::keys::cli::migrate::error::FAILED,
            &["down", "Some(3)"]
        )
    );
    let _ = fs::remove_file(dir.join("migration/exit_code"));
    assert_eq!(sources(&dir), before);
}
on_every_engine!(a_down_that_fails_leaves_the_files_of_what_is_still_applied);

// Nothing waits: the crate is started, and neither the migrations nor the
// entities are touched, even when the entities folder is gone.
fn up_with_nothing_waiting_changes_nothing(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, migrations) = crate_project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &migrations, false, engine).unwrap();
    record_in_database(&migrations, engine);
    command_on(
        Command::Up,
        &entities,
        &migrations,
        &engine.url,
        engine.features,
        &AtomicBool::new(false),
    )
    .unwrap();
    assert!(marked(&migrations).is_empty());
    let settled = sources(&dir);
    forget_launch(&dir);

    for entities in [entities.clone(), format!("{entities}/missing")] {
        command_on(
            Command::Up,
            &entities,
            &migrations,
            &engine.url,
            engine.features,
            &AtomicBool::new(false),
        )
        .unwrap();
        assert_eq!(launched(&dir).unwrap().0, "up");
        assert_eq!(sources(&dir), settled);
    }
}
on_every_engine!(up_with_nothing_waiting_changes_nothing);

// A snapshot written before column lengths were recorded is written again
// by `up` from its model, even when no migration is to be finished; once
// written, the next `up` leaves it as it is.
fn up_writes_again_a_snapshot_of_a_former_format(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, migrations) = crate_project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &migrations, false, engine).unwrap();
    record_in_database(&migrations, engine);
    let up = || {
        command_on(
            Command::Up,
            &entities,
            &migrations,
            &engine.url,
            engine.features,
            &AtomicBool::new(false),
        )
        .unwrap()
    };
    up();
    let snapshot = snapshot_file_path(&migrations, "users");
    let written = fs::read_to_string(&snapshot).unwrap();
    assert!(written.starts_with(SNAPSHOT_LENGTHS_MARKER), "{written}");

    fs::write(&snapshot, without_marker(&written, SNAPSHOT_LENGTHS_MARKER)).unwrap();
    up();
    assert_eq!(fs::read_to_string(&snapshot).unwrap(), written);
    assert!(marked(&migrations).is_empty());
    assert!(!crate::atomic::interrupted(Path::new(&migrations)));

    let settled = sources(&dir);
    up();
    assert_eq!(sources(&dir), settled);
}
on_every_engine!(up_writes_again_a_snapshot_of_a_former_format);

// `Pk` in a model is the type the project's features give it: the snapshot
// `up` writes holds that type.
fn up_writes_the_snapshot_with_the_key_of_the_project(engine: &TestEngine) {
    use crate::migration::ColumnType;

    for (feature, expected) in [
        (None, ColumnType::Integer),
        (Some("big-pk"), ColumnType::BigInteger),
        (Some("pk-uuid"), ColumnType::Uuid),
    ] {
        nothing_applied(engine);
        let dir = TempDir::new();
        let (entities, migrations) = crate_project(&dir);
        let extra: Vec<&str> = feature.into_iter().collect();
        let features: Vec<&str> = engine.features.iter().chain(&extra).copied().collect();
        fs::write(
            format!("{entities}/user.rs"),
            USERS.replace("id => i32", "id => Pk"),
        )
        .unwrap();
        run_with(&entities, &migrations, false, engine, &extra).unwrap();
        record_in_database(&migrations, engine);

        command_on(
            Command::Up,
            &entities,
            &migrations,
            &engine.url,
            &features,
            &AtomicBool::new(false),
        )
        .unwrap();

        let snapshot = parse_create_file(&snapshot_file_path(&migrations, "users")).unwrap();
        assert_eq!(
            snapshot.primary_key.unwrap().col_type,
            expected,
            "{feature:?}"
        );
    }
}
on_every_engine!(up_writes_the_snapshot_with_the_key_of_the_project);

// ── What the database says it applied ────────────────────────────────────────

/// The database at `url`, without any `seaql_migrations`.
async fn applied_database(url: &str) -> sea_orm::DatabaseConnection {
    let db = sea_orm::Database::connect(url).await.unwrap();
    sea_orm_migration::SchemaManager::new(&db)
        .drop_table(
            Table::drop()
                .table(seaql_migrations::Entity)
                .if_exists()
                .to_owned(),
        )
        .await
        .unwrap();
    db
}

async fn create_migrations_table(db: &sea_orm::DatabaseConnection) {
    use sea_orm::ConnectionTrait;
    let table =
        Schema::new(db.get_database_backend()).create_table_from_entity(seaql_migrations::Entity);
    db.execute(&table).await.unwrap();
}

async fn record(db: &sea_orm::DatabaseConnection, version: &str) {
    seaql_migrations::ActiveModel {
        version: Set(version.to_string()),
        applied_at: Set(0),
    }
    .insert(db)
    .await
    .unwrap();
}

async fn read_applied(db: &sea_orm::DatabaseConnection) -> Vec<String> {
    crate::migration::utils::migration_status::collect_data::applied::read(db)
        .await
        .unwrap()
}

// No table: nothing was ever applied. A table with nothing in it: the same.
fn a_database_that_applied_nothing_has_no_migration(engine: &TestEngine) {
    let url = engine.url.clone();
    block_on(async {
        let db = applied_database(&url).await;
        assert!(read_applied(&db).await.is_empty());

        create_migrations_table(&db).await;
        assert!(read_applied(&db).await.is_empty());
    });
}
on_every_engine!(a_database_that_applied_nothing_has_no_migration);

// One, then several: oldest first, whatever the order they were recorded in.
fn the_applied_migrations_are_read_oldest_first(engine: &TestEngine) {
    let url = engine.url.clone();
    block_on(async {
        let db = applied_database(&url).await;
        create_migrations_table(&db).await;
        record(&db, "m20260102_000000_b").await;
        assert_eq!(read_applied(&db).await, ["m20260102_000000_b"]);

        record(&db, "m20260103_000000_c").await;
        record(&db, "m20260101_000000_a").await;
        assert_eq!(
            read_applied(&db).await,
            [
                "m20260101_000000_a",
                "m20260102_000000_b",
                "m20260103_000000_c"
            ]
        );
    });
}
on_every_engine!(the_applied_migrations_are_read_oldest_first);
