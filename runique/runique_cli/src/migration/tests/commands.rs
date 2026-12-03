//! Written from cargo-mutants survivors (2026-10-08): the private steps of
//! `run` — snapshot upgrades, lib.rs editing, ordering, guards.
use super::*;
use crate::{
    master::{BuilderMaster, Command, Paths},
    migration::{
        builder_data::read::apply::compared::compared_extensions,
        builder_data::read::collect_data::snapshots::*,
        builder_data::read::treat::{adopt_extension_lengths, adopt_lengths},
        tests::{alter_file, compare, compare_renamed, created_of, deleted_of, updated_of},
        types::{ParsedColumn, ParsedFk},
        up::apply::prepare::extend_snapshot_content,
        utils::lib_file::*,
    },
};
use sea_orm::ConnectionTrait;
use std::{
    collections::HashMap,
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    path::Path,
    sync::{LazyLock, Mutex},
};

/// An engine a test of the command runs on, and the database it connects to.
struct TestEngine {
    engine: DatabaseEngine,
    url: String,
    features: &'static [&'static str],
}

impl TestEngine {
    fn sqlite() -> Self {
        Self {
            engine: DatabaseEngine::SQLite,
            url: "sqlite::memory:".to_string(),
            features: &["orm", "sqlite"],
        }
    }

    fn postgres() -> Option<Self> {
        Some(Self {
            engine: DatabaseEngine::PostgreSQL,
            url: own_database("DATABASE_URL_PG")?,
            features: &["orm", "postgres"],
        })
    }

    fn mysql() -> Option<Self> {
        Some(Self {
            engine: DatabaseEngine::MySQL,
            url: own_database("DATABASE_URL_MYSQL")?,
            features: &["orm", "mysql"],
        })
    }
}

/// The address of the SQLite base `file`, as the connection rule writes it:
/// a Windows path is encoded there, and SeaORM reads no other form of it.
fn sqlite_url(file: &Path) -> String {
    crate::db::DatabaseConfig::from_url(format!("sqlite://{}?mode=rwc", file.display()))
        .unwrap()
        .build()
        .url
}

/// `name` in `folder`, as the command shows a file it found there: the folder
/// as it was given, then the separator of the system (`\` on Windows).
fn shown_in(folder: &str, name: &str) -> String {
    Path::new(folder).join(name).display().to_string()
}

/// The snapshot `name` (its path under `snapshots/`), as the command shows it.
fn shown_snapshot(path: &str, name: &str) -> String {
    match name.rsplit_once('/') {
        Some((folder, file)) => shown_in(&format!("{path}/snapshots/{folder}"), file),
        None => shown_in(&snapshot_dir(path), name),
    }
}

fn block_on<T>(work: impl Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(work)
}

// No migration is ever applied in this database: `seaql_migrations` never
// names one the project of a test lacks, which the master would refuse.
fn own_database(key: &str) -> Option<String> {
    database_named(key, "cli_run")
}

/// A database of its own beside the one `key` names, under `suffix`: for the
/// tests that write what the others must not find there. Named after where
/// this crate is built too: cargo-mutants tests several copies of the
/// workspace at once, which would write in each other's.
fn database_named(key: &str, suffix: &str) -> Option<String> {
    static READY: LazyLock<Mutex<HashMap<(String, String), String>>> =
        LazyLock::new(Default::default);
    let _ = dotenvy::from_filename("../.env.test");
    let base = std::env::var(key).ok()?;
    let mut ready = READY.lock().unwrap();
    let known = (key.to_string(), suffix.to_string());
    if let Some(url) = ready.get(&known) {
        return Some(url.clone());
    }
    let (server, rest) = base.rsplit_once('/')?;
    let (name, query) = rest.split_once('?').unwrap_or((rest, ""));
    let mut copy = DefaultHasher::new();
    env!("CARGO_MANIFEST_DIR").hash(&mut copy);
    let own = format!("{name}_{suffix}_{:08x}", copy.finish() as u32);
    let url = if query.is_empty() {
        format!("{server}/{own}")
    } else {
        format!("{server}/{own}?{query}")
    };
    block_on(async {
        let admin = sea_orm::Database::connect(&base)
            .await
            .unwrap_or_else(|e| panic!("{key} is set but its database is unreachable: {e}"));
        // Created by an earlier run: the error is the answer wanted.
        let _ = admin
            .execute_unprepared(&format!("CREATE DATABASE {own}"))
            .await;
    });
    ready.insert(known, url.clone());
    Some(url)
}

/// `makemigrations` as the command runs it: through the master, connected to
/// the database of `engine`.
fn run_on(
    entities_path: &str,
    migrations_path: &str,
    force: bool,
    engine: &TestEngine,
) -> Result<()> {
    run_with(entities_path, migrations_path, force, engine, &[])
}

/// [`run_on`], in a project whose `runique` also has `features`.
fn run_with(
    entities_path: &str,
    migrations_path: &str,
    force: bool,
    engine: &TestEngine,
    features: &[&str],
) -> Result<()> {
    let url = engine.url.clone();
    let features: Vec<&str> = engine.features.iter().chain(features).copied().collect();
    let metadata = metadata_with(&features);
    block_on(
        BuilderMaster::new()
            .env(move |key: &str| (key == "DATABASE_URL").then(|| url.clone()))
            .cargo(move || Ok(metadata))
            .execute(
                Command::MakeMigrations { force },
                Some(paths(entities_path, migrations_path)),
            ),
    )
}

/// The two folders a command is given.
fn paths(entities: &str, migrations: &str) -> Paths {
    Paths {
        entities: entities.to_string(),
        migrations: migrations.to_string(),
    }
}

/// Runs the test on the three engines. PostgreSQL and MySQL need the
/// databases of `docker compose`: without their address, the test says so.
macro_rules! on_every_engine {
    ($test:ident) => {
        mod $test {
            #[cfg(feature = "sqlite")]
            #[test]
            fn sqlite() {
                super::$test(&super::TestEngine::sqlite());
            }

            #[cfg(feature = "postgres")]
            #[test]
            fn postgres() {
                match super::TestEngine::postgres() {
                    Some(engine) => super::$test(&engine),
                    None => eprintln!("skipped: DATABASE_URL_PG is not set"),
                }
            }

            #[cfg(feature = "mysql")]
            #[test]
            fn mysql() {
                match super::TestEngine::mysql() {
                    Some(engine) => super::$test(&engine),
                    None => eprintln!("skipped: DATABASE_URL_MYSQL is not set"),
                }
            }
        }
    };
}

mod apply;
mod generation;
mod refusals;
mod run;

/// Only a plain type change is listed: a change to or from an enum is
/// migrated, and a column whose other attributes changed isn't concerned.
#[test]
fn only_plain_type_changes_are_reported_as_unmigrated() {
    let col = |col_type: &str, enum_values: &[&str], nullable: bool| ParsedColumn {
        name: "c".into(),
        col_type: crate::migration::ColumnType::from_name(col_type)
            .expect("the name of a column type"),
        nullable,
        enum_string_values: enum_values.iter().map(|v| v.to_string()).collect(),
        ..ParsedColumn::default()
    };
    // What the validation of `update` notes of one column redefined.
    let noted = |from: ParsedColumn, to: ParsedColumn| {
        UpdateFound(vec![Update::Column(UpdateColumn {
            table: "t".into(),
            name: "c".into(),
            from,
            to,
        })])
        .treat()
        .validate()
        .unmigrated_types
    };

    assert_eq!(
        noted(col("Integer", &[], false), col("BigInteger", &[], false)),
        vec!["  t.c: Integer -> BigInteger".to_string()]
    );
    assert!(noted(col("String", &[], false), col("Enum", &["a"], false)).is_empty());
    assert!(noted(col("String", &[], true), col("String", &[], false)).is_empty());
}

fn temp(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("rq_mk_{tag}_{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn schema(table: &str, fks: &[&str]) -> ParsedSchema {
    ParsedSchema {
        table_name: table.to_string(),
        primary_key: Some(ParsedColumn {
            name: "id".into(),
            col_type: crate::migration::ColumnType::Integer,
            ..ParsedColumn::default()
        }),
        columns: vec![ParsedColumn {
            name: "title".into(),
            col_type: crate::migration::ColumnType::String,
            max_length: Some(50),
            ..ParsedColumn::default()
        }],
        foreign_keys: fks
            .iter()
            .map(|to| ParsedFk {
                from_column: format!("{to}_id"),
                to_table: (*to).to_string(),
                to_column: "id".into(),
                on_delete: crate::migration::FkAction::Cascade,
                on_update: crate::migration::FkAction::NoAction,
            })
            .collect(),
        indexes: vec![],
    }
}

fn new_table(s: &ParsedSchema) -> Changes {
    Changes {
        table_name: s.table_name.clone(),
        added_columns: s.columns.clone(),
        added_fks: s.foreign_keys.clone(),
        table: crate::migration::TableChange::Created,
        ..Default::default()
    }
}

/// What the variants answer when every column of `tables` is new to them.
fn columns_added(tables: &[&ParsedSchema]) -> Diff {
    let found = tables
        .iter()
        .flat_map(|schema| {
            schema.columns.iter().map(move |column| {
                Create::Column(CreateColumn {
                    table: schema.table_name.clone(),
                    column: column.clone(),
                })
            })
        })
        .collect();
    Diff {
        create: CreateAnswer(CreateFound(found).treat().0),
        ..Diff::default()
    }
}

#[test]
fn an_extend_snapshot_is_marked_as_recording_lengths() {
    let content = extend_snapshot_content(&schema("eihwaz_users", &[]));
    assert!(content.starts_with(SNAPSHOT_LENGTHS_MARKER), "{content}");
    assert!(content.contains("create_table"), "{content}");
}

// A marker is a whole line, wherever it is; a line that only quotes it is not.
#[test]
fn a_marker_is_a_line_of_its_own_wherever_it_is() {
    let m = WAIT_MIGRATION;
    for content in [
        format!("{m}\nfn up() {{}}\n"),
        format!("fn up() {{}}\n{m}\n"),
        format!("fn up() {{}}\n{m}"),
        format!("fn up() {{}}\n \t{m}  \r\nfn down() {{}}\n"),
    ] {
        assert!(has_marker(&content, m), "{content:?}");
    }
    for content in [
        String::new(),
        "fn up() {}\n".to_string(),
        format!("{m}, as the doc says\n"),
        format!("// see {m}\n"),
        format!("{m}{m}\n"),
    ] {
        assert!(!has_marker(&content, m), "{content:?}");
        assert_eq!(without_marker(&content, m), content, "{content:?}");
    }
}

// Every line that is the marker goes, and only those: the other lines keep
// their own line endings.
#[test]
fn removing_a_marker_leaves_the_rest_byte_for_byte() {
    let m = WAIT_MIGRATION;
    let content = format!("a\r\n{m}\r\n  b\n// see {m}\n{m}\nc");
    assert_eq!(
        without_marker(&content, m),
        format!("a\r\n  b\n// see {m}\nc")
    );
    assert_eq!(without_marker(&content, SNAPSHOT_LENGTHS_MARKER), content);
}

// The lengths marker moved below a header still says the snapshot records
// lengths: its own are kept. Without the marker they are the model's.
#[test]
fn a_moved_lengths_marker_still_marks_the_snapshot() {
    let dir = TempDir::new();
    let recorded = generate_snapshot_file(&schema("menus", &[]));
    let mut longer = schema("menus", &[]);
    longer.columns[0].max_length = Some(80);
    let length_read_from = |content: String| {
        let path = dir.join("menus.rs");
        fs::write(&path, content).unwrap();
        let read = read_snapshot(path.to_str().unwrap()).unwrap();
        let mut previous = read.schema;
        if !read.records_lengths {
            adopt_lengths(&mut previous, &longer);
        }
        previous.columns[0].max_length
    };

    assert_eq!(length_read_from(recorded.clone()), Some(50));
    assert_eq!(
        length_read_from(format!("// header\n\n{recorded}")),
        Some(50)
    );
    assert_eq!(
        length_read_from(without_marker(&recorded, SNAPSHOT_LENGTHS_MARKER)),
        Some(80)
    );
}

/// Only an old-format snapshot of a table this run doesn't touch is rewritten.
#[test]
fn only_untouched_old_snapshots_are_upgraded() {
    let (entities, migrations) = (temp("ent"), temp("mig"));
    let (e, m) = (entities.to_str().unwrap(), migrations.to_str().unwrap());
    fs::create_dir_all(snapshot_dir(m)).unwrap();
    let tables = [
        schema("old_untouched", &[]),
        schema("old_changed", &[]),
        schema("recorded", &[]),
    ];
    fs::write(snapshot_file_path(m, "old_untouched"), "// old").unwrap();
    fs::write(snapshot_file_path(m, "old_changed"), "// old").unwrap();
    fs::write(
        snapshot_file_path(m, "recorded"),
        generate_snapshot_file(&tables[2]),
    )
    .unwrap();
    // `extend!{}` side: an old snapshot of an extension nobody re-planned.
    fs::write(
        entities.join("ext.rs"),
        r#"extend! { table: "eihwaz_users", fields: { bio: text } }"#,
    )
    .unwrap();
    fs::create_dir_all(extend_snapshot_dir(m)).unwrap();
    fs::write(extend_snapshot_file_path(m, "eihwaz_users"), "// old").unwrap();

    let changed = [new_table(&tables[1])];
    let blocks = merge_extend_schemas(scan_extend_blocks(e).unwrap());
    // What the read says of these snapshots: the two written "// old" and
    // the one of the extension carry no lengths marker.
    let old_tables = ["old_untouched".to_string(), "old_changed".to_string()];
    let old_extensions = ["eihwaz_users".to_string()];
    let upgrades = snapshot_upgrades(
        &blocks,
        &tables,
        &changed,
        &[],
        m,
        &old_tables,
        &old_extensions,
    );
    let paths: Vec<&str> = upgrades.iter().map(|(p, _)| p.as_str()).collect();
    assert_eq!(
        paths,
        [
            snapshot_file_path(m, "old_untouched").as_str(),
            extend_snapshot_file_path(m, "eihwaz_users").as_str()
        ]
    );
    assert!(upgrades[1].1.starts_with(SNAPSHOT_LENGTHS_MARKER));

    // Re-planned extension: left to its own migration.
    let ext = merge_extend_schemas(scan_extend_blocks(e).unwrap()).remove(0);
    let planned = [(ext.clone(), new_table(&ext))];
    let upgrades = snapshot_upgrades(
        &blocks,
        &tables,
        &changed,
        &planned,
        m,
        &old_tables,
        &old_extensions,
    );
    assert_eq!(upgrades.len(), 1);
    let _ = (
        fs::remove_dir_all(&entities),
        fs::remove_dir_all(&migrations),
    );
}

/// The `vec![...]` of lib.rs is found by bracket depth and read entry by
/// entry, whatever the layout.
#[test]
fn lib_entries_are_read_whatever_the_layout() {
    let content = "fn m() -> Vec<X> { vec![Box::new(a::Migration), Box::new(b::Migration)] }";
    let (s, e) = find_vec_span(content).unwrap();
    assert_eq!(
        &content[s..e],
        "[Box::new(a::Migration), Box::new(b::Migration)]"
    );
    assert_eq!(
        extract_box_entries(&content[s..e]),
        ["Box::new(a::Migration)", "Box::new(b::Migration)"]
    );
    assert_eq!(find_vec_span("no list here"), None);
}

/// No model of the project's own yet: the framework's migrations still
/// land in the `lib.rs` that `sea-orm-cli migrate init` wrote, its
/// placeholder gone — otherwise `migrate up` doesn't even compile.
fn without_any_model_the_framework_migrations_are_wired_in(engine: &TestEngine) {
    let (entities, migrations) = (temp("ent_none"), temp("mig_none"));
    let (e, m) = (entities.to_str().unwrap(), migrations.to_str().unwrap());
    fs::write(
        migrations.join("lib.rs"),
        "pub use sea_orm_migration::prelude::*;\n\nmod m20220101_000001_create_table;\n\n\
         pub struct Migrator;\n\n#[async_trait::async_trait]\nimpl MigratorTrait for Migrator {\n    \
         fn migrations() -> Vec<Box<dyn MigrationTrait>> {\n        \
         vec![Box::new(m20220101_000001_create_table::Migration)]\n    }\n}\n",
    )
    .unwrap();
    fs::write(
        migrations.join("m20220101_000001_create_table.rs"),
        "// placeholder",
    )
    .unwrap();

    run_on(e, m, false, engine).unwrap();
    let lib = fs::read_to_string(migrations.join("lib.rs")).unwrap();
    let placeholder_file = migrations.join("m20220101_000001_create_table.rs").exists();
    let _ = (
        fs::remove_dir_all(&entities),
        fs::remove_dir_all(&migrations),
    );

    assert!(
        lib.contains("migrations_table::EihwazUsersMigration"),
        "{lib}"
    );
    // `AdminTableMigration` no longer creates the history: its own
    // migration must be there, or a new database has no history table.
    assert!(
        lib.contains("migrations_table::EihwazHistoryMigration"),
        "{lib}"
    );
    assert!(!lib.contains("m20220101_000001_create_table"), "{lib}");
    assert!(!placeholder_file);
}
on_every_engine!(without_any_model_the_framework_migrations_are_wired_in);

#[test]
fn the_sea_orm_cli_placeholder_is_removed() {
    let dir = temp("placeholder");
    let m = dir.to_str().unwrap();
    let file = format!("{m}/{SEA_ORM_CLI_PLACEHOLDER_MODULE}.rs");
    fs::write(&file, "// placeholder").unwrap();
    fs::write(dir.join("keep.rs"), "// mine").unwrap();
    strip_sea_orm_cli_placeholder_file(m);
    let (gone, kept) = (!Path::new(&file).exists(), dir.join("keep.rs").exists());
    let _ = fs::remove_dir_all(&dir);
    assert!(gone && kept);
}

/// A key to an existing table never holds a new table back.
#[test]
fn existing_targets_do_not_change_the_creation_order() {
    let zeta = schema("zeta", &["users"]);
    let alpha = schema("alpha", &["zeta"]);
    let sorted = creation_order(
        vec![CreateTable { table: alpha }, CreateTable { table: zeta }],
        |created| &created.table,
    );
    let names: Vec<&str> = sorted
        .iter()
        .map(|created| created.table.table_name.as_str())
        .collect();
    assert_eq!(names, ["zeta", "alpha"]);
}

#[test]
fn length_shrinks_at_their_boundaries() {
    assert!(length_may_shrink(Some(100), Some(50)));
    assert!(!length_may_shrink(Some(50), Some(50)), "same length");
    assert!(!length_may_shrink(Some(50), Some(100)));
    assert!(length_may_shrink(Some(300), None), "MySQL's VARCHAR(255)");
    assert!(!length_may_shrink(Some(255), None));
    assert!(!length_may_shrink(Some(100), None));
    assert!(length_may_shrink(None, Some(255)), "a first limit");
    assert!(length_may_shrink(None, Some(1000)));
    assert!(!length_may_shrink(None, None), "still no limit");
}

#[test]
fn decimal_shrinks_at_their_boundaries() {
    assert!(
        !decimal_may_shrink(Some((10, 2)), Some((10, 2))),
        "same precision"
    );
    assert!(
        !decimal_may_shrink(Some((10, 2)), Some((12, 4))),
        "both sides grow"
    );
    assert!(
        decimal_may_shrink(Some((10, 2)), Some((10, 1))),
        "fewer places"
    );
    assert!(
        decimal_may_shrink(Some((10, 2)), Some((10, 3))),
        "fewer integer digits"
    );
    assert!(decimal_may_shrink(None, Some((10, 2))), "first precision");
    assert!(!decimal_may_shrink(Some((10, 2)), None));
    assert!(!decimal_may_shrink(None, None), "still no precision");
}

/// 63 characters is the Postgres limit: 63 passes, 64 is refused.
#[test]
fn identifier_lengths_at_the_postgres_limit() {
    use crate::migration::builder_data::create::validate::name_too_long::long_names;
    let fk_to = |len: usize| ParsedFk {
        // "{table}_{from}_{to}_fkey" with table "t", from "c".
        to_table: "x".repeat(len - "t_c__fkey".len()),
        from_column: "c".into(),
        to_column: "id".into(),
        on_delete: crate::migration::FkAction::Cascade,
        on_update: crate::migration::FkAction::NoAction,
    };
    let index = |len: usize| crate::migration::types::ParsedIndex {
        name: "i".repeat(len),
        columns: vec!["title".into()],
        unique: false,
    };
    // A table that is created, with one key and one index of `len`
    // characters.
    let created = |len: usize| {
        CreateFound(vec![Create::Table(CreateTable {
            table: ParsedSchema {
                foreign_keys: vec![fk_to(len)],
                indexes: vec![index(len)],
                ..schema("t", &[])
            },
        })])
    };
    assert!(long_names(created(63).0.iter()).is_empty());
    assert!(created(63).treat().validate().is_ok());
    assert_eq!(long_names(created(64).0.iter()).len(), 2);
    assert!(created(64).treat().validate().is_err());
}

/// In a cycle of new tables, the key to a table created later waits for
/// it; a self key or a key to an earlier table doesn't.
#[test]
fn only_keys_to_later_new_tables_wait() {
    let schemas = [schema("a", &["b", "a"]), schema("b", &["a"])];
    let keys = cycle_keys(&[&schemas[0], &schemas[1]]);
    let forward: Vec<&str> = keys["a"]
        .forward
        .iter()
        .map(|f| f.to_table.as_str())
        .collect();
    assert_eq!(forward, ["b"], "self key and earlier table excluded");
    assert!(
        keys.get("b").is_none_or(|k| k.forward.is_empty()),
        "a is created before b"
    );
    assert_eq!(keys["b"].closing.len(), 1);
}

#[test]
fn extend_blocks_are_planned_until_their_snapshot_matches() {
    let (entities, migrations) = (temp("ext_ent"), temp("ext_mig"));
    let (e, m) = (entities.to_str().unwrap(), migrations.to_str().unwrap());
    fs::write(
        entities.join("ext.rs"),
        r#"extend! { table: "eihwaz_users", fields: { bio: text } }"#,
    )
    .unwrap();
    let (tables, diff) = extend_diff(e, m);
    assert_eq!(tables, ["eihwaz_users"]);
    assert_eq!(diff.create.columns()[0].column.name, "bio");
    let _ = (
        fs::remove_dir_all(&entities),
        fs::remove_dir_all(&migrations),
    );
}

#[test]
fn an_extend_change_enters_the_plan_with_its_module_and_no_snapshot() {
    let (entities, migrations) = (temp("ext_plan_ent"), temp("ext_plan_mig"));
    let (e, m) = (entities.to_str().unwrap(), migrations.to_str().unwrap());
    fs::write(
        entities.join("ext.rs"),
        r#"extend! { table: "eihwaz_users", fields: { bio: text } }"#,
    )
    .unwrap();
    let (tables, diff) = extend_diff(e, m);
    let _ = (
        fs::remove_dir_all(&entities),
        fs::remove_dir_all(&migrations),
    );

    let mut plan = Plan::default();
    build_extend_plan(&mut plan, &tables, &diff, m, "20260101_000000");

    let paths: Vec<&str> = plan.files.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(
        paths,
        [seaorm_extend_file_path(
            m,
            "20260101_000000",
            "eihwaz_users"
        )]
    );
    assert!(plan.files[0].1.contains("bio"), "{}", plan.files[0].1);
    assert!(
        plan.files[0]
            .1
            .contains(r#".table(Alias::new("eihwaz_users"))"#),
        "{}",
        plan.files[0].1
    );
    assert_eq!(
        plan.lib_modules,
        ["m20260101_000000_extend_eihwaz_users_table"]
    );

    // Nothing to extend: the plan is left as it was.
    let mut empty = Plan::default();
    build_extend_plan(&mut empty, &[], &diff, m, "20260101_000000");
    assert!(empty.files.is_empty() && empty.lib_modules.is_empty());
}

/// `files` as a run writes them: tagged as waiting, each starting from the
/// last migration of `starting_points` about the same thing.
fn as_written(files: Plan, starting_points: &[String]) -> Plan {
    let mut stages = Stages::default();
    *stages.files_of(Stage::Tables) = files;
    stages.in_order(starting_points)
}

// ── The tag of a migration nothing applied yet ───────────────────────────────

// Created, altered or extended: the migration starts with the tag, on a line
// of its own. The plan holds no snapshot: `migration up` writes it.
#[test]
fn every_generated_migration_starts_with_the_waiting_tag() {
    let (menus, plats, users) = (
        schema("menus", &[]),
        schema("plats", &[]),
        schema("eihwaz_users", &[]),
    );
    let tag = format!("{WAIT_MIGRATION}\n");

    let mut plan = Plan::default();
    let diff = columns_added(&[&plats, &users]);
    build_main_plan(
        &mut plan,
        &[],
        &[CreateTable {
            table: menus.clone(),
        }],
        &["plats".to_string()],
        &diff,
        "m",
        "20260101_000000",
    );
    build_extend_plan(
        &mut plan,
        &["eihwaz_users".to_string()],
        &diff,
        "m",
        "20260101_000000",
    );

    let plan = as_written(plan, &[]);

    assert_eq!(
        plan.lib_modules,
        [
            "m20260101_000000_create_menus_table",
            "m20260101_000000_alter_plats_table",
            "m20260101_000000_extend_eihwaz_users_table",
        ]
    );
    assert_eq!(plan.files.len(), 3);
    for (path, migration) in &plan.files {
        assert!(!path.contains("/snapshots/"), "{path}");
        assert!(migration.starts_with(&tag), "{path}: {migration}");
        assert_eq!(migration.matches(WAIT_MIGRATION).count(), 1, "{path}");
    }
}

// The tag is a comment: a tagged migration is read back as before.
#[test]
fn a_tagged_migration_is_still_read_back() {
    let menus = schema("menus", &[]);
    let mut plan = Plan::default();
    build_main_plan(
        &mut plan,
        &[],
        &[CreateTable {
            table: menus.clone(),
        }],
        &[],
        &Diff::default(),
        "m",
        "20260101_000000",
    );

    let plan = as_written(plan, &[]);

    let read = parse_seaorm_source(&plan.files[0].1).unwrap();
    assert_eq!(read.table_name, "menus");
    assert!(read.columns.iter().any(|c| c.name == "title"));
}

// ── `commit_plan`: the plan written as one batch ─────────────────────────────

use crate::atomic::tests::TempDir;

/// A `migration/src` folder holding `lib`, when given; its path.
fn migrations_src(dir: &TempDir, lib: Option<&str>) -> String {
    let src = dir.join("src");
    fs::create_dir_all(&src).unwrap();
    let path = src.to_str().unwrap().to_string();
    if let Some(content) = lib {
        fs::write(lib_path(&path), content).unwrap();
    }
    path
}

fn file(path: &str, name: &str, content: &str) -> (String, String) {
    (format!("{path}/{name}"), content.to_string())
}

#[test]
fn a_plan_writes_its_files_and_registers_its_modules() {
    let dir = TempDir::new();
    let path = migrations_src(&dir, Some(&initial_lib()));
    let plan = Plan {
        files: vec![
            file(&path, "m1_create_shop_table.rs", "// shop"),
            file(&path, "snapshots/shop.rs", "// snapshot"),
        ],
        lib_modules: vec!["m1_create_shop_table".to_string()],
        ..Plan::default()
    };

    commit_plan(&plan, &path).unwrap();

    let lib = fs::read_to_string(lib_path(&path)).unwrap();
    assert!(lib.contains("mod m1_create_shop_table;"), "{lib}");
    assert!(
        lib.contains("Box::new(m1_create_shop_table::Migration)"),
        "{lib}"
    );
    assert!(
        lib.contains("migrations_table::EihwazUsersMigration"),
        "{lib}"
    );
    assert_eq!(
        fs::read_to_string(format!("{path}/snapshots/shop.rs")).unwrap(),
        "// snapshot"
    );
    assert_eq!(
        dir.entries(),
        [
            "src",
            "src/lib.rs",
            "src/m1_create_shop_table.rs",
            "src/snapshots",
            "src/snapshots/shop.rs"
        ]
    );
}

// A directory sits where the last file of the plan goes: by then the snapshot
// has been replaced and the migration file placed. Everything comes back.
#[cfg(unix)]
#[test]
fn a_plan_that_fails_leaves_the_project_as_it_was() {
    let dir = TempDir::new();
    let before = initial_lib();
    let path = migrations_src(&dir, Some(&before));
    fs::create_dir(format!("{path}/snapshots")).unwrap();
    fs::write(format!("{path}/snapshots/shop.rs"), "// old snapshot").unwrap();
    fs::create_dir(format!("{path}/blocked.rs")).unwrap();
    let plan = Plan {
        files: vec![
            file(&path, "snapshots/shop.rs", "// new snapshot"),
            file(&path, "m1_create_shop_table.rs", "// shop"),
            file(&path, "blocked.rs", "// never written"),
        ],
        lib_modules: vec!["m1_create_shop_table".to_string()],
        ..Plan::default()
    };

    let error = commit_plan(&plan, &path).unwrap_err();

    assert!(format!("{error:#}").contains("blocked.rs"), "{error:#}");
    assert_eq!(fs::read_to_string(lib_path(&path)).unwrap(), before);
    assert_eq!(
        fs::read_to_string(format!("{path}/snapshots/shop.rs")).unwrap(),
        "// old snapshot"
    );
    assert_eq!(
        dir.entries(),
        [
            "src",
            "src/blocked.rs",
            "src/lib.rs",
            "src/snapshots",
            "src/snapshots/shop.rs"
        ]
    );
}

#[test]
fn a_plan_naming_one_file_twice_is_refused_and_writes_nothing() {
    let dir = TempDir::new();
    let before = initial_lib();
    let path = migrations_src(&dir, Some(&before));
    let plan = Plan {
        files: vec![
            file(&path, "m1_create_shop_table.rs", "// first"),
            file(&path, "m1_create_shop_table.rs", "// second"),
        ],
        lib_modules: vec!["m1_create_shop_table".to_string()],
        ..Plan::default()
    };

    assert!(commit_plan(&plan, &path).is_err());

    assert_eq!(fs::read_to_string(lib_path(&path)).unwrap(), before);
    assert_eq!(dir.entries(), ["src", "src/lib.rs"]);
}

#[test]
fn a_plan_without_a_module_creates_no_lib() {
    let dir = TempDir::new();
    let path = migrations_src(&dir, None);
    let plan = Plan {
        files: vec![file(&path, "snapshots/shop.rs", "// snapshot")],
        lib_modules: vec![],
        ..Plan::default()
    };

    commit_plan(&plan, &path).unwrap();

    assert_eq!(
        dir.entries(),
        ["src", "src/snapshots", "src/snapshots/shop.rs"]
    );
}

// What `run` does when no model changed: the framework's migrations are still
// wired into a `lib.rs` that lacks them, and a `lib.rs` already right is not rewritten.
#[test]
fn an_empty_plan_only_puts_the_framework_migrations_first() {
    let dir = TempDir::new();
    let path = migrations_src(&dir, Some("use sea_orm_migration::prelude::*;\n"));

    commit_plan(&Plan::default(), &path).unwrap();
    let wired = fs::read_to_string(lib_path(&path)).unwrap();
    assert_eq!(wired, initial_lib());

    let written = fs::metadata(lib_path(&path)).unwrap().modified().unwrap();
    commit_plan(&Plan::default(), &path).unwrap();
    assert_eq!(
        fs::metadata(lib_path(&path)).unwrap().modified().unwrap(),
        written
    );
    assert_eq!(dir.entries(), ["src", "src/lib.rs"]);
}

// The `sea-orm-cli migrate init` placeholder goes once the plan is written,
// and stays when it is not: a failed run changes nothing at all.
#[test]
fn the_placeholder_file_goes_only_with_a_plan_that_is_written() {
    let dir = TempDir::new();
    let path = migrations_src(&dir, Some(&initial_lib()));
    let placeholder = format!("{path}/{SEA_ORM_CLI_PLACEHOLDER_MODULE}.rs");
    fs::write(&placeholder, "// todo!()").unwrap();
    let twice = Plan {
        files: vec![
            file(&path, "m1_create_shop_table.rs", "// first"),
            file(&path, "m1_create_shop_table.rs", "// second"),
        ],
        lib_modules: vec![],
        ..Plan::default()
    };

    assert!(commit_plan(&twice, &path).is_err());
    assert!(Path::new(&placeholder).exists());

    commit_plan(&Plan::default(), &path).unwrap();
    assert!(!Path::new(&placeholder).exists());
}

// The whole command, on a project whose `lib.rs` can't be read (a directory
// by that name): it fails before writing a single file.
fn a_run_that_cannot_read_lib_writes_no_file(engine: &TestEngine) {
    let dir = TempDir::new();
    let entities = dir.join("entities");
    fs::create_dir(&entities).unwrap();
    let path = migrations_src(&dir, None);
    fs::create_dir(lib_path(&path)).unwrap();

    assert!(run_on(entities.to_str().unwrap(), &path, false, engine).is_err());

    let files: Vec<String> = dir
        .entries()
        .into_iter()
        .filter(|entry| dir.join(entry).is_file())
        .collect();
    assert!(files.is_empty(), "{files:?}");
}
on_every_engine!(a_run_that_cannot_read_lib_writes_no_file);

// The power went in the middle of a run: `lib.rs` taken away, its content in
// the backup, one migration file placed. The next run takes all of it back
// before it reads anything, then finds nothing to do.
fn an_interrupted_run_is_repaired_before_the_next_one(engine: &TestEngine) {
    let dir = TempDir::new();
    let entities = dir.join("entities");
    fs::create_dir(&entities).unwrap();
    let before = initial_lib();
    let path = migrations_src(&dir, None);
    fs::write(format!("{path}/lib.rs.runique-bak"), &before).unwrap();
    fs::write(format!("{path}/lib.rs.runique-tmp"), "// half done").unwrap();
    fs::write(format!("{path}/m1_create_shop_table.rs"), "// shop").unwrap();
    fs::write(
        format!("{path}/m1_create_shop_table.rs.runique-tmp"),
        "// shop",
    )
    .unwrap();
    crate::atomic::tests::cut_journal(
        Path::new(&path),
        false,
        &[("m1_create_shop_table.rs", false), ("lib.rs", true)],
        &[],
    );

    run_on(entities.to_str().unwrap(), &path, false, engine).unwrap();

    assert_eq!(fs::read_to_string(lib_path(&path)).unwrap(), before);
    assert!(!Path::new(&format!("{path}/m1_create_shop_table.rs")).exists());
    let leftovers: Vec<String> = dir
        .entries()
        .into_iter()
        .filter(|entry| entry.contains(".runique-"))
        .collect();
    assert!(leftovers.is_empty(), "{leftovers:?}");
}
on_every_engine!(an_interrupted_run_is_repaired_before_the_next_one);

// ── A run cut short, and a developer who came by before the next one ─────────

/// A run interrupted once `lib.rs` was replaced and one migration placed.
/// Returns the entities folder, the migrations path and the original `lib.rs`.
fn cut_run(dir: &TempDir) -> (String, String, String) {
    let entities = dir.join("entities");
    fs::create_dir(&entities).unwrap();
    let before = initial_lib();
    let path = migrations_src(dir, Some("// lib.rs with the new migration"));
    fs::write(
        format!("{path}/lib.rs.runique-tmp"),
        "// lib.rs with the new migration",
    )
    .unwrap();
    fs::write(format!("{path}/lib.rs.runique-bak"), &before).unwrap();
    fs::write(format!("{path}/m1_create_shop_table.rs"), "// shop").unwrap();
    fs::write(
        format!("{path}/m1_create_shop_table.rs.runique-tmp"),
        "// shop",
    )
    .unwrap();
    crate::atomic::tests::cut_journal(
        Path::new(&path),
        false,
        &[("m1_create_shop_table.rs", false), ("lib.rs", true)],
        &[],
    );
    (entities.to_str().unwrap().to_string(), path, before)
}

fn leftovers(dir: &TempDir) -> Vec<String> {
    dir.entries()
        .into_iter()
        .filter(|entry| entry.contains(".runique-"))
        .collect()
}

// Before the next run, the developer wrote a migration of their own, under a
// name the journal does not know: the run is taken back around it.
fn a_migration_written_by_hand_before_the_repair_is_left_alone(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path, before) = cut_run(&dir);
    fs::write(format!("{path}/m0_by_hand.rs"), "// the developer's").unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(fs::read_to_string(lib_path(&path)).unwrap(), before);
    assert_eq!(
        fs::read_to_string(format!("{path}/m0_by_hand.rs")).unwrap(),
        "// the developer's"
    );
    assert!(!Path::new(&format!("{path}/m1_create_shop_table.rs")).exists());
    assert!(leftovers(&dir).is_empty());
}
on_every_engine!(a_migration_written_by_hand_before_the_repair_is_left_alone);

// The developer edited `lib.rs` after the cut: it is neither what the run was
// writing nor what the backup holds. The command stops, names it, and has
// changed nothing: choosing between the two is the developer's call.
fn a_lib_edited_by_hand_after_the_cut_stops_the_command(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path, before) = cut_run(&dir);
    fs::write(lib_path(&path), "// edited by hand").unwrap();
    let on_disk = dir.entries();

    let error = run_on(&entities, &path, false, engine).unwrap_err();

    assert_interrupted(&error, &path);
    assert!(format!("{error:#}").contains("lib.rs"), "{error:#}");
    assert_eq!(
        fs::read_to_string(lib_path(&path)).unwrap(),
        "// edited by hand"
    );
    assert_eq!(
        fs::read_to_string(format!("{path}/lib.rs.runique-bak")).unwrap(),
        before
    );
    assert!(Path::new(&format!("{path}/m1_create_shop_table.rs")).exists());
    assert_eq!(dir.entries(), on_disk);
}
on_every_engine!(a_lib_edited_by_hand_after_the_cut_stops_the_command);

// A first repair stopped on the edited `lib.rs`; the journal is still there.
// The developer drops their edit and writes a migration by hand, then runs the
// command again: the repair starts over, and goes around the new file.
fn a_file_added_between_two_repairs_is_left_alone(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path, before) = cut_run(&dir);
    fs::write(lib_path(&path), "// edited by hand").unwrap();
    let error = run_on(&entities, &path, false, engine).unwrap_err();
    assert_interrupted(&error, &path);
    assert!(Path::new(&format!("{path}/.runique-journal")).exists());

    fs::remove_file(lib_path(&path)).unwrap();
    fs::write(format!("{path}/m0_by_hand.rs"), "// the developer's").unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(fs::read_to_string(lib_path(&path)).unwrap(), before);
    assert_eq!(
        fs::read_to_string(format!("{path}/m0_by_hand.rs")).unwrap(),
        "// the developer's"
    );
    assert!(!Path::new(&format!("{path}/m1_create_shop_table.rs")).exists());
    assert!(leftovers(&dir).is_empty());
}
on_every_engine!(a_file_added_between_two_repairs_is_left_alone);

// The developer put a file in the snapshots folder the cut run had created:
// that folder can't be taken away with the rest, so nothing is.
fn a_file_added_in_a_folder_the_run_created_stops_the_command(engine: &TestEngine) {
    let dir = TempDir::new();
    let entities = dir.join("entities");
    fs::create_dir(&entities).unwrap();
    let path = migrations_src(&dir, Some(&initial_lib()));
    fs::create_dir(format!("{path}/snapshots")).unwrap();
    fs::write(
        format!("{path}/snapshots/shop.rs.runique-tmp"),
        "// snapshot",
    )
    .unwrap();
    fs::write(format!("{path}/snapshots/notes.md"), "the developer's").unwrap();
    crate::atomic::tests::cut_journal(
        Path::new(&path),
        false,
        &[("snapshots/shop.rs", false)],
        &["snapshots"],
    );
    let on_disk = dir.entries();

    let error = run_on(entities.to_str().unwrap(), &path, false, engine).unwrap_err();

    assert_interrupted(&error, &path);
    assert!(format!("{error:#}").contains("notes.md"), "{error:#}");
    assert_eq!(dir.entries(), on_disk);
}
on_every_engine!(a_file_added_in_a_folder_the_run_created_stops_the_command);

// ── The stages of a run ──────────────────────────────────────────────────────

const STAGES: [(Stage, &str); 5] = [
    (Stage::CreateEnums, "create_enums"),
    (Stage::RenameEnums, "rename_enums"),
    (Stage::Tables, "tables"),
    (Stage::EnumValues, "enum_values"),
    (Stage::DropTables, "drop_tables"),
];

// The plan comes out in the order of the run, each file beside its module,
// whatever the order the stages were filled in.
#[test]
fn the_stages_of_a_run_come_out_in_their_order() {
    let mut stages = Stages::default();
    for (stage, name) in STAGES.iter().rev() {
        let files = stages.files_of(*stage);
        files.files.push((format!("{name}.rs"), name.to_string()));
        files.lib_modules.push(name.to_string());
    }

    let plan = stages.in_order(&[]);

    let order = STAGES.map(|(_, name)| name);
    assert_eq!(plan.lib_modules, order);
    let files: Vec<&str> = plan
        .files
        .iter()
        .map(|(_, content)| content.lines().last().unwrap())
        .collect();
    assert_eq!(files, order);
    assert!(plan.dropped_modules.is_empty());
}

// Each stage has a place of its own: two that shared one would be mixed.
#[test]
fn every_stage_has_its_own_place() {
    let places: std::collections::BTreeSet<Order> =
        STAGES.iter().map(|(stage, _)| Order::of(*stage)).collect();

    assert_eq!(places.len(), STAGES.len());
}

// A stage given several files keeps them as they were given.
#[test]
fn the_files_of_a_stage_keep_the_order_they_were_given_in() {
    let mut stages = Stages::default();
    let tables = stages.files_of(Stage::Tables);
    for name in ["shop", "book", "author"] {
        tables.files.push((format!("{name}.rs"), String::new()));
        tables.lib_modules.push(name.to_string());
    }

    assert_eq!(stages.in_order(&[]).lib_modules, ["shop", "book", "author"]);
}

// A file starts from the last migration about the same thing, and one the
// run puts before it counts like a starting point: an enum renamed then given a
// value has two migrations, the second starting from the first.
#[test]
fn a_file_starts_from_what_the_run_puts_before_it() {
    let mut stages = Stages::default();
    for (stage, module) in [
        (Stage::EnumValues, "m20260101_000000_alter_genre_enum"),
        (Stage::RenameEnums, "m20260101_000000_rename_genre_enum"),
        (Stage::Tables, "m20260101_000000_alter_books_table"),
    ] {
        let files = stages.files_of(stage);
        files.files.push((format!("{module}.rs"), String::new()));
        files.lib_modules.push(module.to_string());
    }
    let starting_points = [
        "m20250101_000000_create_genre_enum".to_string(),
        "m20250101_000000_create_books_table".to_string(),
    ];

    let plan = stages.in_order(&starting_points);

    assert_eq!(
        plan.lib_modules,
        [
            "m20260101_000000_rename_genre_enum",
            "m20260101_000000_alter_books_table",
            "m20260101_000000_alter_genre_enum",
        ]
    );
    let from: Vec<Option<&str>> = plan.files.iter().map(|(_, c)| started_from(c)).collect();
    assert_eq!(
        from,
        [
            Some("m20250101_000000_create_genre_enum"),
            Some("m20250101_000000_create_books_table"),
            Some("m20260101_000000_rename_genre_enum"),
        ]
    );
}

// ── `makemigrations`: the database first ─────────────────────────────────────

/// Cargo's description of a project whose `runique` has `features`, as the
/// command would get it from `cargo metadata`.
fn project_with(features: &'static [&'static str]) -> impl FnOnce() -> Result<String> {
    move || Ok(metadata_with(features))
}

fn metadata_with(features: &[&str]) -> String {
    serde_json::json!({
        "packages": [{ "name": "runique", "id": "runique 4.1.0" }],
        "resolve": { "nodes": [{ "id": "runique 4.1.0", "features": features }] },
    })
    .to_string()
}

#[cfg(feature = "sqlite")]
#[tokio::test]
async fn with_a_reachable_database_the_command_runs() {
    let (entities, migrations) = (temp("ent_db_ok"), temp("mig_db_ok"));
    let get = |key: &str| (key == "DATABASE_URL").then(|| "sqlite::memory:".to_string());

    let result = BuilderMaster::new()
        .env(get)
        .cargo(project_with(&["orm", "sqlite"]))
        .execute(
            Command::MakeMigrations { force: false },
            Some(paths(
                entities.to_str().unwrap(),
                migrations.to_str().unwrap(),
            )),
        )
        .await;
    // `run` creates the snapshot folder first: proof the command went on.
    let reached = Path::new(&snapshot_dir(migrations.to_str().unwrap())).exists();
    let _ = (
        fs::remove_dir_all(&entities),
        fs::remove_dir_all(&migrations),
    );

    result.unwrap();
    assert!(reached);
}

/// Nothing listens on port 1, and no folder holds the SQLite file: on each
/// engine the command stops before `run`, writes nothing, says the database
/// is unreachable, and its message never carries the password.
#[tokio::test]
async fn with_an_unreachable_database_nothing_is_written() {
    let missing_file = format!(
        "sqlite:///{}/no/such/dir/shop.db",
        temp("sqlite_ko").display()
    );
    let cases: [(String, &[&str]); 3] = [
        (
            "postgres://app:s3cr3t-Pw@127.0.0.1:1/shop?password=0ther-Pw".to_string(),
            &["orm", "postgres"],
        ),
        (
            "mysql://app:s3cr3t-Pw@127.0.0.1:1/shop?password=0ther-Pw".to_string(),
            &["orm", "mysql"],
        ),
        (missing_file, &["orm", "sqlite"]),
    ];
    let prefix = tf(
        runique_i18n::keys::cli::master::error::DATABASE_UNREACHABLE,
        &["@@"],
    )
    .split("@@")
    .next()
    .unwrap()
    .to_string();
    for (url, features) in cases {
        let (entities, migrations) = (temp("ent_db_ko"), temp("mig_db_ko"));
        let metadata = metadata_with(features);
        let shown = url.clone();
        let get = move |key: &str| (key == "DATABASE_URL").then(|| shown.clone());

        let error = BuilderMaster::new()
            .env(get)
            .cargo(move || Ok(metadata))
            .execute(
                Command::MakeMigrations { force: false },
                Some(paths(
                    entities.to_str().unwrap(),
                    migrations.to_str().unwrap(),
                )),
            )
            .await
            .unwrap_err();
        let written = fs::read_dir(&migrations).unwrap().count();
        let _ = (
            fs::remove_dir_all(&entities),
            fs::remove_dir_all(&migrations),
        );

        let message = format!("{error:#}");
        assert!(message.starts_with(&prefix), "{url}: {message}");
        assert!(message.len() > prefix.len(), "{url}: the cause is told");
        assert_eq!(written, 0, "{url}: {message}");
        assert!(!message.contains("s3cr3t-Pw"), "{url}: {message}");
        assert!(!message.contains("0ther-Pw"), "{url}: {message}");
    }
}

/// `.env` asks for SQLite, the project is compiled for PostgreSQL: the command
/// stops before it connects, and writes nothing.
#[tokio::test]
async fn an_engine_the_project_is_not_compiled_for_stops_the_command() {
    let (entities, migrations) = (temp("ent_engine_ko"), temp("mig_engine_ko"));
    let get = |key: &str| (key == "DATABASE_URL").then(|| "sqlite::memory:".to_string());

    let error = BuilderMaster::new()
        .env(get)
        .cargo(project_with(&["orm", "postgres"]))
        .execute(
            Command::MakeMigrations { force: false },
            Some(paths(
                entities.to_str().unwrap(),
                migrations.to_str().unwrap(),
            )),
        )
        .await
        .unwrap_err()
        .to_string();
    let written = fs::read_dir(&migrations).unwrap().count();
    let _ = (
        fs::remove_dir_all(&entities),
        fs::remove_dir_all(&migrations),
    );

    assert_eq!(
        error,
        tf(
            runique_i18n::keys::cli::master::error::ENGINE_NOT_IN_FEATURES,
            &["SQLite", "postgres", "SQLite", "sqlite"]
        )
    );
    assert_eq!(written, 0);
}

/// Cargo can't describe the project: the command stops there, with cargo's
/// reason, and writes nothing.
#[tokio::test]
async fn without_cargo_s_answer_the_command_stops() {
    let (entities, migrations) = (temp("ent_cargo_ko"), temp("mig_cargo_ko"));
    let get = |key: &str| (key == "DATABASE_URL").then(|| "sqlite::memory:".to_string());

    let error = BuilderMaster::new()
        .env(get)
        .cargo(|| anyhow::bail!("no Cargo.toml here"))
        .execute(
            Command::MakeMigrations { force: false },
            Some(paths(
                entities.to_str().unwrap(),
                migrations.to_str().unwrap(),
            )),
        )
        .await
        .unwrap_err()
        .to_string();
    let written = fs::read_dir(&migrations).unwrap().count();
    let _ = (
        fs::remove_dir_all(&entities),
        fs::remove_dir_all(&migrations),
    );

    assert_eq!(error, "no Cargo.toml here");
    assert_eq!(written, 0);
}

// ── `snapshots/`: every snapshot is read before anything is computed ─────────

/// A `migration/src` whose `snapshots/` holds `files` (path under it, content).
fn with_snapshots(dir: &TempDir, files: &[(&str, &str)]) -> String {
    let path = migrations_src(dir, None);
    for (name, content) in files {
        let file = dir.join("src/snapshots").join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, content).unwrap();
    }
    path
}

#[test]
fn both_folders_are_read_and_the_model_tables_returned() {
    let dir = TempDir::new();
    let (menus, users) = (schema("menus", &[]), schema("eihwaz_users", &[]));
    let path = with_snapshots(
        &dir,
        &[
            ("menus.rs", &generate_snapshot_file(&menus)),
            ("runique/eihwaz_users.rs", &extend_snapshot_content(&users)),
        ],
    );

    let mut tables: Vec<String> = read_all(&path)
        .unwrap()
        .into_iter()
        .map(|s| s.table_name)
        .collect();
    tables.sort();
    // The extension is checked like the rest (see the refusals below), but
    // only the tables Runique migrated for a model come back.
    assert_eq!(tables, ["menus"]);
}

#[test]
fn without_a_snapshot_folder_nothing_is_read() {
    let dir = TempDir::new();
    assert!(read_all(&migrations_src(&dir, None)).unwrap().is_empty());
}

#[test]
fn a_file_that_is_not_rust_is_ignored() {
    let dir = TempDir::new();
    let path = with_snapshots(&dir, &[("notes.md", "not a snapshot"), ("menus.txt", "{")]);
    assert!(read_all(&path).unwrap().is_empty());
}

// Not Rust at all, or Rust that describes no table: the same refusal, in
// either folder, naming the file.
#[test]
fn an_unreadable_snapshot_is_refused_by_its_path() {
    for (name, content) in [
        ("menus.rs", "fn broken( {"),
        ("menus.rs", "fn main() {}"),
        ("runique/eihwaz_users.rs", "fn main() {}"),
    ] {
        let dir = TempDir::new();
        let path = with_snapshots(&dir, &[(name, content)]);
        let shown = shown_snapshot(&path, name);

        assert_eq!(
            read_all(&path).unwrap_err().to_string(),
            tf(
                runique_i18n::keys::cli::makemigrations::error::SNAPSHOT_UNREADABLE,
                &[shown]
            ),
            "{name}: {content}"
        );
    }
}

#[test]
fn a_snapshot_named_after_another_table_is_refused() {
    let dir = TempDir::new();
    let path = with_snapshots(
        &dir,
        &[("menus.rs", &generate_snapshot_file(&schema("plats", &[])))],
    );
    let shown = shown_snapshot(&path, "menus.rs");

    assert_eq!(
        read_all(&path).unwrap_err().to_string(),
        tf(
            runique_i18n::keys::cli::makemigrations::error::SNAPSHOT_MISNAMED,
            &[shown.as_str(), "plats"]
        )
    );
}

// The whole command: a bad snapshot of a table no model describes stops it
// before anything is written.
fn the_command_stops_on_a_bad_snapshot_and_writes_nothing(engine: &TestEngine) {
    let dir = TempDir::new();
    let path = with_snapshots(&dir, &[("gone.rs", "fn main() {}")]);
    let entities = dir.join("entities");
    fs::create_dir_all(&entities).unwrap();
    let on_disk = dir.entries();

    let error = run_on(entities.to_str().unwrap(), &path, false, engine).unwrap_err();
    let shown = shown_snapshot(&path, "gone.rs");
    assert_eq!(
        error.to_string(),
        tf(
            runique_i18n::keys::cli::makemigrations::error::SNAPSHOT_UNREADABLE,
            &[shown]
        )
    );
    assert_eq!(dir.entries(), on_disk);
}
on_every_engine!(the_command_stops_on_a_bad_snapshot_and_writes_nothing);

// ── Run again before anything is applied: the waiting migrations are replaced ─

const USERS: &str = r#"model! { User, table: "users", pk: id => i32, { username: text [required], email: text [required], } }"#;
const USERS_BIO: &str = r#"model! { User, table: "users", pk: id => i32, { username: text [required], email: text [required], bio: text [nullable], } }"#;
const USERS_NO_EMAIL: &str = r#"model! { User, table: "users", pk: id => i32, { username: text [required], bio: text [nullable], } }"#;
const POSTS: &str =
    r#"model! { Post, table: "posts", pk: id => i32, { title: text [required], } }"#;

/// A project: its entities folder and its `migration/src`, both empty.
fn project(dir: &TempDir) -> (String, String) {
    let entities = dir.join("entities");
    fs::create_dir(&entities).unwrap();
    (
        entities.to_str().unwrap().to_string(),
        migrations_src(dir, None),
    )
}

/// The generated migrations under `path`: file name, content.
fn generated(path: &str) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = fs::read_dir(path)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|file| {
            let name = file.file_name().unwrap().to_string_lossy().to_string();
            name.starts_with('m') && name.ends_with("_table.rs")
        })
        .map(|file| {
            (
                file.file_name().unwrap().to_string_lossy().to_string(),
                fs::read_to_string(&file).unwrap(),
            )
        })
        .collect();
    found.sort();
    found
}

/// Every file of `dir`, with its content: what a refusal must leave as it is.
fn everything(dir: &TempDir) -> Vec<(String, String)> {
    dir.entries()
        .into_iter()
        .filter(|entry| dir.join(entry).is_file())
        .map(|entry| {
            let content = fs::read_to_string(dir.join(&entry)).unwrap();
            (entry, content)
        })
        .collect()
}

/// A run that changes destructive elements, without `--force`.
fn assert_needs_force(error: &anyhow::Error) {
    assert_eq!(
        error.to_string(),
        t(runique_i18n::keys::cli::makemigrations::error::DESTRUCTIVE_REQUIRE_FORCE)
    );
}

/// A run the power cut short, that a developer's edit stops the repair of.
fn assert_interrupted(error: &anyhow::Error, migrations_path: &str) {
    assert_eq!(
        error.to_string(),
        tf(
            runique_i18n::keys::cli::recover::error::INTERRUPTED_RUN,
            &[migrations_path]
        )
    );
}

/// What `migration up` does once the database took the migrations.
fn applied(entities: &str, path: &str) {
    crate::migration::up::apply::record_applied(entities, path).unwrap();
}

// A migration that was applied is never written again. Two changes of one
// table in the same second, the first one applied in between, would give
// both files the same name: the second run takes the next second, and
// starts from the first.
fn an_applied_migration_is_never_written_again(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);
    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);
    let before = lib_modules(&path).unwrap();
    let first = before.last().unwrap().clone();
    assert!(first.ends_with("_alter_users_table"), "{first}");
    let first_content = fs::read_to_string(format!("{path}/{first}.rs")).unwrap();

    fs::write(
        format!("{entities}/user.rs"),
        USERS_BIO.replace(
            "bio: text [nullable],",
            "bio: text [nullable], age: int [nullable],",
        ),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    let after = lib_modules(&path).unwrap();
    assert_eq!(after.len(), before.len() + 1, "{after:?}");
    let second = after.last().unwrap();
    assert!(second.ends_with("_alter_users_table"), "{second}");
    assert_ne!(second, &first);
    assert_eq!(
        fs::read_to_string(format!("{path}/{first}.rs")).unwrap(),
        first_content
    );
    let second_content = fs::read_to_string(format!("{path}/{second}.rs")).unwrap();
    assert_eq!(started_from(&second_content), Some(first.as_str()));
    assert!(second_content.contains("age"), "{second_content}");
}
on_every_engine!(an_applied_migration_is_never_written_again);

// The command writes the migration and registers it; the snapshot waits for
// `migration up`.
fn a_run_writes_no_snapshot(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    let files = generated(&path);
    assert_eq!(files.len(), 1, "{files:?}");
    assert!(files[0].0.ends_with("_create_users_table.rs"));
    assert!(has_marker(&files[0].1, WAIT_MIGRATION));
    assert!(!Path::new(&snapshot_file_path(&path, "users")).exists());

    applied(&entities, &path);
    assert!(Path::new(&snapshot_file_path(&path, "users")).exists());
}
on_every_engine!(a_run_writes_no_snapshot);

// Nothing changed since the last run: not a single file is rewritten.
fn a_run_again_without_a_change_rewrites_nothing(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    let before = everything(&dir);

    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(everything(&dir), before);
    assert_eq!(generated(&path).len(), 2);
}
on_every_engine!(a_run_again_without_a_change_rewrites_nothing);

// The model changed before the first migration was applied: the creation is
// computed again from nothing, whole. No alteration is piled on it.
fn a_change_before_applying_replaces_the_waiting_creation(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    let files = generated(&path);
    assert_eq!(files.len(), 1, "{files:?}");
    assert!(files[0].0.ends_with("_create_users_table.rs"), "{files:?}");
    assert!(files[0].1.contains("bio"), "{}", files[0].1);
    let lib = fs::read_to_string(lib_path(&path)).unwrap();
    assert_eq!(lib.matches("_create_users_table").count(), 2, "{lib}");
    assert!(!lib.contains("_alter_"), "{lib}");
}
on_every_engine!(a_change_before_applying_replaces_the_waiting_creation);

// The model the waiting creation was for is gone, another one came: the
// waiting file is removed with its line in `lib.rs`, the new one registered.
fn a_waiting_migration_of_a_model_that_left_is_removed(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    fs::remove_file(format!("{entities}/user.rs")).unwrap();
    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    let files = generated(&path);
    assert_eq!(files.len(), 1, "{files:?}");
    assert!(files[0].0.ends_with("_create_posts_table.rs"), "{files:?}");
    let lib = fs::read_to_string(lib_path(&path)).unwrap();
    assert!(!lib.contains("users_table"), "{lib}");
    assert_eq!(lib.matches("_create_posts_table").count(), 2, "{lib}");
    assert!(!crate::atomic::interrupted(Path::new(&path)));
}
on_every_engine!(a_waiting_migration_of_a_model_that_left_is_removed);

// The change is taken back before it was applied: nothing is left to
// migrate, and the waiting migration goes. `lib.rs` is as at the start.
fn a_change_undone_removes_the_waiting_migration(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);
    let lib_applied = fs::read_to_string(lib_path(&path)).unwrap();
    let create = generated(&path);

    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(generated(&path).len(), 2);

    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    // Only the applied creation is left, untouched.
    assert_eq!(generated(&path), create);
    assert_eq!(fs::read_to_string(lib_path(&path)).unwrap(), lib_applied);
}
on_every_engine!(a_change_undone_removes_the_waiting_migration);

// Once applied, a migration is never replaced: the next change is an
// alteration next to it, and changing again replaces that alteration only.
fn an_applied_migration_is_never_replaced(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);
    let create = generated(&path).remove(0);

    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    fs::write(format!("{entities}/user.rs"), USERS_NO_EMAIL).unwrap();
    run_on(&entities, &path, true, engine).unwrap();

    let files = generated(&path);
    assert_eq!(files.len(), 2, "{files:?}");
    assert!(files.contains(&create), "{files:?}");
    let alter = files
        .iter()
        .find(|(name, _)| name.ends_with("_alter_users_table.rs"))
        .unwrap();
    // One alteration, from the applied state to the model: both changes.
    assert!(
        alter.1.contains("bio") && alter.1.contains("drop_column"),
        "{}",
        alter.1
    );
}
on_every_engine!(an_applied_migration_is_never_replaced);

// A run that is refused writes nothing: the migration waiting since the run
// before stays exactly as it was.
fn a_refused_run_leaves_the_waiting_migration_as_it_was(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);
    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    let before = everything(&dir);

    fs::write(format!("{entities}/user.rs"), USERS_NO_EMAIL).unwrap();
    assert_needs_force(&run_on(&entities, &path, false, engine).unwrap_err());

    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    assert_eq!(everything(&dir), before);
}
on_every_engine!(a_refused_run_leaves_the_waiting_migration_as_it_was);

// A waiting migration edited by hand is computed again and overwritten.
fn a_waiting_migration_edited_by_hand_is_overwritten(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    let (name, content) = generated(&path).remove(0);

    fs::write(format!("{path}/{name}"), format!("{content}// by hand\n")).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    let files = generated(&path);
    assert_eq!(files.len(), 1, "{files:?}");
    assert_eq!(files[0].1, content);
}
on_every_engine!(a_waiting_migration_edited_by_hand_is_overwritten);

// The plan takes the place of what waits: same tables and contents, nothing
// is rewritten; otherwise every waiting module is dropped, except one the
// plan writes again under the same name.
#[test]
fn a_plan_replaces_what_waits_unless_it_says_the_same() {
    let waiting = |entries: &[(&str, &str)]| -> Vec<(String, String)> {
        entries
            .iter()
            .map(|(m, c)| (m.to_string(), c.to_string()))
            .collect()
    };
    let plan = |entries: &[(&str, &str)]| Plan {
        files: entries
            .iter()
            .map(|(m, c)| (format!("src/{m}.rs"), c.to_string()))
            .collect(),
        lib_modules: entries.iter().map(|(m, _)| m.to_string()).collect(),
        ..Plan::default()
    };
    let (old_a, new_a) = (
        "m20260101_000000_create_a_table",
        "m20260202_000000_create_a_table",
    );
    let (old_b, new_b) = (
        "m20260101_000000_alter_b_table",
        "m20260202_000000_alter_b_table",
    );

    // The same, whatever the order and the timestamps.
    let mut same = plan(&[(new_b, "b"), (new_a, "a")]);
    assert!(!replace_waiting(
        &mut same,
        &waiting(&[(old_a, "a"), (old_b, "b")])
    ));
    assert!(same.files.is_empty() && same.lib_modules.is_empty());
    assert!(same.dropped_modules.is_empty());

    // Each of these differs: a content, a table, one more, one less, a pair.
    for (planned, waits) in [
        (
            vec![(new_a, "a2"), (new_b, "b")],
            vec![(old_a, "a"), (old_b, "b")],
        ),
        (vec![(new_a, "a")], vec![(old_b, "a")]),
        (vec![(new_a, "a"), (new_b, "b")], vec![(old_a, "a")]),
        (vec![(new_a, "a")], vec![(old_a, "a"), (old_b, "b")]),
        (
            vec![(new_a, "a"), (new_b, "b")],
            vec![(old_a, "a"), (old_a, "a")],
        ),
    ] {
        let mut changed = plan(&planned);
        let waits = waiting(&waits);
        assert!(
            replace_waiting(&mut changed, &waits),
            "{planned:?} / {waits:?}"
        );
        assert_eq!(changed.files.len(), planned.len());
        // None of these plans reuses a waiting name: every one is dropped.
        let every: Vec<String> = waits.iter().map(|(m, _)| m.clone()).collect();
        assert_eq!(changed.dropped_modules, every);
    }

    // Nothing waits: the plan is written as it is.
    let mut first = plan(&[(new_a, "a")]);
    assert!(replace_waiting(&mut first, &[]));
    assert_eq!(first.files.len(), 1);
    assert!(first.dropped_modules.is_empty());

    // Written again under the very same name: overwritten, not removed.
    let mut again = plan(&[(old_a, "a2")]);
    assert!(replace_waiting(
        &mut again,
        &waiting(&[(old_a, "a"), (old_b, "b")])
    ));
    assert_eq!(again.dropped_modules, [old_b]);
}

// The plan's dropped modules leave the folder and `lib.rs` in the same batch.
#[test]
fn a_plan_removes_the_modules_it_drops() {
    let dir = TempDir::new();
    let path = migrations_src(&dir, Some(&initial_lib()));
    let first = Plan {
        files: vec![
            file(&path, "m1_create_shop_table.rs", "// shop"),
            file(&path, "m1_create_menu_table.rs", "// menu"),
        ],
        lib_modules: vec![
            "m1_create_shop_table".to_string(),
            "m1_create_menu_table".to_string(),
        ],
        ..Plan::default()
    };
    commit_plan(&first, &path).unwrap();

    let second = Plan {
        files: vec![file(&path, "m2_create_shop_table.rs", "// shop, again")],
        lib_modules: vec!["m2_create_shop_table".to_string()],
        dropped_modules: vec!["m1_create_shop_table".to_string()],
    };
    commit_plan(&second, &path).unwrap();

    assert_eq!(
        dir.entries(),
        [
            "src",
            "src/lib.rs",
            "src/m1_create_menu_table.rs",
            "src/m2_create_shop_table.rs",
        ]
    );
    let lib = fs::read_to_string(lib_path(&path)).unwrap();
    assert!(!lib.contains("m1_create_shop_table"), "{lib}");
    assert_eq!(lib.matches("m2_create_shop_table").count(), 2, "{lib}");
    assert_eq!(lib.matches("m1_create_menu_table").count(), 2, "{lib}");
}

// ── Each migration says where it starts from; two from the same point clash ──

#[test]
fn a_migration_says_what_it_starts_from() {
    assert_eq!(
        started_from("// runique: from none\nfn up() {}"),
        Some("none")
    );
    assert_eq!(
        started_from("// tag\n  // runique: from m1_create_a_table \r\nfn up() {}"),
        Some("m1_create_a_table")
    );
    assert_eq!(started_from("fn up() {}\n"), None);
    assert_eq!(started_from("// see runique: from m1\n"), None);
}

// The line sits under the tag: `none` for a table no starting point is about,
// otherwise the last starting point of that very table and kind.
#[test]
fn a_planned_migration_starts_from_the_last_starting_point_of_its_table() {
    let (menus, plats, users) = (
        schema("menus", &[]),
        schema("plats", &[]),
        schema("eihwaz_users", &[]),
    );
    let starting_points: Vec<String> = [
        "m20250101_000000_create_plats_table",
        "m20250102_000000_alter_plats_table",
        "m20250103_000000_create_other_table",
        // A model's table of that name is not the extension of it.
        "m20250104_000000_create_eihwaz_users_table",
    ]
    .map(String::from)
    .to_vec();

    let mut plan = Plan::default();
    let diff = columns_added(&[&plats, &users]);
    build_main_plan(
        &mut plan,
        &[],
        &[CreateTable {
            table: menus.clone(),
        }],
        &["plats".to_string()],
        &diff,
        "m",
        "20260101_000000",
    );
    build_extend_plan(
        &mut plan,
        &["eihwaz_users".to_string()],
        &diff,
        "m",
        "20260101_000000",
    );

    let plan = as_written(plan, &starting_points);

    let from: Vec<Option<&str>> = plan.files.iter().map(|(_, c)| started_from(c)).collect();
    assert_eq!(
        from,
        [
            Some("none"),
            Some("m20250102_000000_alter_plats_table"),
            Some("none"),
        ]
    );
    for (path, content) in &plan.files {
        let second = content.lines().nth(1).unwrap();
        assert!(second.starts_with(FROM_MIGRATION), "{path}: {second}");
    }
}

/// A `migration/src` whose `lib.rs` declares `files` (module, started from).
fn with_migrations(dir: &TempDir, files: &[(&str, Option<&str>)]) -> String {
    let mods: String = files.iter().map(|(m, _)| format!("mod {m};\n")).collect();
    let path = migrations_src(dir, Some(&mods));
    for (module, from) in files {
        let line = from.map_or(String::new(), |f| format!("{FROM_MIGRATION}{f}\n"));
        fs::write(format!("{path}/{module}.rs"), format!("{line}// body\n")).unwrap();
    }
    path
}

// Two migrations of a table from the same point: refused, naming the table
// and both. That includes two creations of the same table.
#[test]
fn two_migrations_of_a_table_from_the_same_point_are_refused() {
    let (create, a, b) = (
        "m20260101_000000_create_menus_table",
        "m20260102_000000_alter_menus_table",
        "m20260103_000000_alter_menus_table",
    );
    let dir = TempDir::new();
    let path = with_migrations(
        &dir,
        &[(create, Some("none")), (a, Some(create)), (b, Some(create))],
    );
    assert_eq!(
        check_parallel(&path).unwrap_err().to_string(),
        tf(
            runique_i18n::keys::cli::makemigrations::error::PARALLEL_CHANGES,
            &[format!("menus: {a}, {b}")]
        )
    );

    let other = "m20260105_000000_create_menus_table";
    let dir = TempDir::new();
    let path = with_migrations(&dir, &[(create, Some("none")), (other, Some("none"))]);
    let error = check_parallel(&path).unwrap_err().to_string();
    assert!(error.contains(create) && error.contains(other), "{error}");
}

// A chain, two tables from `none`, a model's table and the extension of the
// same name, migrations that say nothing, a module without a file: all pass.
#[test]
fn migrations_that_follow_each_other_pass() {
    let dir = TempDir::new();
    let path = with_migrations(
        &dir,
        &[
            ("m20260101_000000_create_menus_table", Some("none")),
            ("m20260101_000000_create_plats_table", Some("none")),
            (
                "m20260102_000000_alter_menus_table",
                Some("m20260101_000000_create_menus_table"),
            ),
            (
                "m20260103_000000_alter_menus_table",
                Some("m20260102_000000_alter_menus_table"),
            ),
            ("m20260104_000000_create_eihwaz_users_table", Some("none")),
            ("m20260104_000000_extend_eihwaz_users_table", Some("none")),
            ("m20250101_000000_alter_menus_table", None),
            ("m20250102_000000_alter_menus_table", None),
            ("m0_by_hand", Some("none")),
            ("m0_by_hand_too", Some("none")),
        ],
    );
    fs::write(
        lib_path(&path),
        format!(
            "{}mod m20260109_000000_alter_menus_table;\n",
            fs::read_to_string(lib_path(&path)).unwrap()
        ),
    )
    .unwrap();

    check_parallel(&path).unwrap();
}

// The whole command: an alteration starts from the applied creation, running
// again keeps that line, and the next one starts from the applied alteration.
fn the_command_chains_the_migrations_of_a_table(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    let create = generated(&path).remove(0);
    assert_eq!(started_from(&create.1), Some("none"));
    applied(&entities, &path);

    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    let files = generated(&path);
    let alter = files
        .iter()
        .find(|(name, _)| name.ends_with("_alter_users_table.rs"))
        .unwrap();
    assert_eq!(
        started_from(&alter.1),
        Some(create.0.trim_end_matches(".rs"))
    );
    // Applied: the tag goes, the line stays for the next check.
    applied(&entities, &path);
    let alter = generated(&path)
        .into_iter()
        .find(|(name, _)| name.ends_with("_alter_users_table.rs"))
        .unwrap();
    assert!(!has_marker(&alter.1, WAIT_MIGRATION));
    assert_eq!(
        started_from(&alter.1),
        Some(create.0.trim_end_matches(".rs"))
    );
}
on_every_engine!(the_command_chains_the_migrations_of_a_table);

// The whole command on a project holding two parallel alterations: it stops
// before anything is computed, and writes nothing.
fn the_command_refuses_parallel_migrations_and_writes_nothing(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);
    let create = generated(&path)
        .remove(0)
        .0
        .trim_end_matches(".rs")
        .to_string();
    for module in [
        "m20990101_000000_alter_users_table",
        "m20990102_000000_alter_users_table",
    ] {
        fs::write(
            format!("{path}/{module}.rs"),
            format!("{FROM_MIGRATION}{create}\n// body\n"),
        )
        .unwrap();
        let lib = fs::read_to_string(lib_path(&path)).unwrap();
        fs::write(lib_path(&path), format!("{lib}mod {module};\n")).unwrap();
    }
    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    let before = everything(&dir);

    let error = run_on(&entities, &path, false, engine)
        .unwrap_err()
        .to_string();

    assert!(
        error.contains(
            "users: m20990101_000000_alter_users_table, m20990102_000000_alter_users_table"
        ),
        "{error}"
    );
    assert_eq!(everything(&dir), before);
}
on_every_engine!(the_command_refuses_parallel_migrations_and_writes_nothing);

// ── A table Runique migrated and that no model produces any more ─────────────

const CATEGORIES: &str =
    r#"model! { Categorie, table: "categories", pk: id => i32, { nom: text [required], } }"#;
const MENUS_IN_CATEGORY: &str = r#"model! { Menu, table: "menus", pk: id => i32, { titre: text [required], categorie_id: int [nullable] },
    relations: { belongs_to: categorie via categorie_id [set_null] } }"#;
// The same table once the relation is given up: the column stays, the key goes.
const MENUS_ALONE: &str = r#"model! { Menu, table: "menus", pk: id => i32, { titre: text [required], categorie_id: int [nullable] } }"#;

/// The names of the generated migrations under `path`, in the order `lib.rs`
/// runs them.
fn run_order(path: &str) -> Vec<String> {
    let lib = fs::read_to_string(lib_path(path)).unwrap();
    let mut modules: Vec<(usize, String)> = generated(path)
        .into_iter()
        .map(|(name, _)| name.trim_end_matches(".rs").to_string())
        .filter_map(|module| {
            lib.find(&format!("Box::new({module}::Migration)"))
                .map(|at| (at, module))
        })
        .collect();
    modules.sort();
    modules.into_iter().map(|(_, module)| module).collect()
}

fn kind_of(module: &str) -> &str {
    // `m{date}_{time}_{kind}_{table}_table`
    module.splitn(3, '_').nth(2).unwrap_or_default()
}

// The snapshots of `snapshots/` without a model are the tables to drop, by
// name; a table of the framework never is, and a table with a model neither.
#[test]
fn a_migrated_table_without_a_model_is_to_drop() {
    let snapshots = || {
        vec![
            schema("plats", &[]),
            schema("menus", &[]),
            schema("eihwaz_users", &[]),
            schema("eihwaz_custom", &[]),
            schema("categories", &[]),
        ]
    };
    let names = |dropped: Vec<DeleteTable>| -> Vec<String> {
        dropped.into_iter().map(|d| d.table.table_name).collect()
    };

    assert_eq!(
        names(dropped_tables(snapshots(), &[schema("menus", &[])], &[])),
        ["categories", "plats"]
    );
    assert_eq!(
        names(dropped_tables(snapshots(), &[], &[])),
        ["categories", "menus", "plats"]
    );
    assert!(dropped_tables(vec![], &[schema("menus", &[])], &[]).is_empty());
}

// One line per table, the wording the guard shows.
#[test]
fn a_dropped_table_is_announced_as_a_loss_of_data() {
    assert_eq!(
        dropped_table_messages(&["menus".to_string(), "plats".to_string()]),
        [
            "  menus: DROP TABLE (data loss)",
            "  plats: DROP TABLE (data loss)"
        ]
    );
    assert!(dropped_table_messages(&[]).is_empty());
}

// What the guard is given for a dropped table: its name, and the drop.
#[test]
fn a_dropped_table_reaches_the_guard_under_its_name() {
    let changes = dropped_as_changes(&[schema("menus", &[]), schema("plats", &[])]);

    assert_eq!(
        collect_destructive_messages(&changes),
        dropped_table_messages(&["menus".to_string(), "plats".to_string()])
    );
    assert!(dropped_as_changes(&[]).is_empty());
}

// The table that references goes before the one it references, whatever
// their names; a table on its own keeps its place by name.
#[test]
fn tables_are_dropped_from_the_one_that_references() {
    let order = |tables: Vec<ParsedSchema>| -> Vec<String> {
        let tables: Vec<DeleteTable> = tables
            .into_iter()
            .map(|table| DeleteTable { table })
            .collect();
        let mut plan = Plan::default();
        build_drop_plan(&mut plan, &drop_order(tables), &[], "m", "20260101_000000");
        plan.lib_modules
            .iter()
            .map(|m| migration_target(m).unwrap().1.to_string())
            .collect()
    };

    assert_eq!(
        order(vec![
            schema("a_parent", &[]),
            schema("z_child", &["a_parent"])
        ]),
        ["z_child", "a_parent"]
    );
    assert_eq!(
        order(vec![
            schema("z_parent", &[]),
            schema("a_child", &["z_parent"])
        ]),
        ["a_child", "z_parent"]
    );
    // A chain: the furthest from the root first.
    assert_eq!(
        order(vec![
            schema("b", &["a"]),
            schema("a", &[]),
            schema("c", &["b"]),
        ]),
        ["c", "b", "a"]
    );
    // A key to a table that stays, or to itself, asks for no order.
    assert_eq!(
        order(vec![schema("b", &["kept"]), schema("a", &["a"])]),
        ["b", "a"]
    );
}

// The file that drops a table: `IF EXISTS` in `up`, the table created again
// in `down`, the tag and the starting point on top like any migration.
#[test]
fn a_drop_migration_is_the_creation_reversed() {
    let menus = schema("menus", &["categories"]);
    let mut plan = Plan::default();
    build_drop_plan(
        &mut plan,
        &[DeleteTable {
            table: menus.clone(),
        }],
        &[],
        "m",
        "20260101_000000",
    );
    let plan = as_written(plan, &["m20250101_000000_create_menus_table".to_string()]);

    assert_eq!(plan.lib_modules, ["m20260101_000000_drop_menus_table"]);
    let (path, content) = &plan.files[0];
    assert_eq!(path, "m/m20260101_000000_drop_menus_table.rs");
    assert!(
        content.starts_with(&format!("{WAIT_MIGRATION}\n")),
        "{content}"
    );
    assert_eq!(
        started_from(content),
        Some("m20250101_000000_create_menus_table")
    );
    let (up, down) = content.split_once("async fn down").unwrap();
    assert!(up.contains(".drop_table(Table::drop()"), "{up}");
    assert!(up.contains(".if_exists()"), "{up}");
    assert!(!up.contains("create_table"), "{up}");
    assert!(down.contains("Table::create()"), "{down}");
    assert!(
        down.contains("menus_categories_id_categories_fkey"),
        "{down}"
    );
    assert!(!down.contains("drop_table"), "{down}");
    // The creation it mirrors drops without `IF EXISTS`, as before.
    assert!(!generate_create_file(&menus).contains(".if_exists()"));
}

// A cycle of keys between two dropped tables: no order works, so the key
// still pointing to the first table to go is removed before it, off SQLite.
#[test]
fn a_cycle_of_dropped_tables_loses_its_closing_key_first() {
    let mut plan = Plan::default();
    build_drop_plan(
        &mut plan,
        &drop_order(vec![
            DeleteTable {
                table: schema("a", &["b"]),
            },
            DeleteTable {
                table: schema("b", &["a"]),
            },
        ]),
        &[],
        "m",
        "20260101_000000",
    );

    // Created `a` then `b`: dropped `b` first, which `a` still points to.
    assert_eq!(
        plan.lib_modules,
        [
            "m20260101_000000_drop_b_table",
            "m20260101_000000_drop_a_table"
        ]
    );
    let (up_b, _) = plan.files[0].1.split_once("async fn down").unwrap();
    let key = up_b.find("a_b_id_b_fkey").expect("the closing key");
    let table = up_b.find(".drop_table(").expect("the drop");
    assert!(key < table, "{up_b}");
    assert!(up_b.contains("DbBackend::Sqlite"), "{up_b}");
    let (up_a, _) = plan.files[1].1.split_once("async fn down").unwrap();
    assert!(!up_a.contains("drop_foreign_key"), "{up_a}");
}

// The whole command: refused without `--force`, naming the table, and
// nothing is written, not even the harmless change of the same run.
fn a_table_to_drop_is_refused_without_force(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);

    fs::remove_file(format!("{entities}/post.rs")).unwrap();
    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    let before = everything(&dir);

    assert_needs_force(&run_on(&entities, &path, false, engine).unwrap_err());
    assert_eq!(everything(&dir), before);
}
on_every_engine!(a_table_to_drop_is_refused_without_force);

// With `--force`: the migration is written, the snapshot stays until the
// drop is applied, then goes. Running again in between rewrites nothing.
fn a_forced_drop_keeps_the_snapshot_until_it_is_applied(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);
    fs::remove_file(format!("{entities}/post.rs")).unwrap();

    run_on(&entities, &path, true, engine).unwrap();
    let files = generated(&path);
    let drop = files
        .iter()
        .find(|(name, _)| name.ends_with("_drop_posts_table.rs"))
        .expect("the drop migration");
    assert!(has_marker(&drop.1, WAIT_MIGRATION));
    assert!(Path::new(&snapshot_file_path(&path, "posts")).exists());

    // Case 13: the same drop is computed again, not a file moves.
    let waiting = everything(&dir);
    run_on(&entities, &path, true, engine).unwrap();
    assert_eq!(everything(&dir), waiting);

    applied(&entities, &path);
    assert!(!Path::new(&snapshot_file_path(&path, "posts")).exists());
    assert!(Path::new(&snapshot_file_path(&path, "users")).exists());
    assert!(!crate::atomic::interrupted(Path::new(&path)));

    // Applied and gone: nothing more to do, with or without `--force`.
    let settled = everything(&dir);
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(everything(&dir), settled);
}
on_every_engine!(a_forced_drop_keeps_the_snapshot_until_it_is_applied);

// The table a `down` brings back has its columns in the order the model
// declared them, not in the order the snapshot reader returns them.
fn a_dropped_table_comes_back_with_its_columns_in_order(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);
    let created = generated(&path).remove(0).1;
    fs::remove_file(format!("{entities}/user.rs")).unwrap();

    run_on(&entities, &path, true, engine).unwrap();

    let drop = generated(&path)
        .into_iter()
        .find(|(name, _)| name.ends_with("_drop_users_table.rs"))
        .unwrap()
        .1;
    let (_, down) = drop.split_once("async fn down").unwrap();
    let order = |text: &str| -> Vec<usize> {
        ["\"username\"", "\"email\"", "\"bio\""]
            .iter()
            .map(|column| text.find(column).expect("the column"))
            .collect()
    };
    let (recreated, original) = (order(down), order(&created));
    assert!(original.is_sorted(), "{created}");
    assert!(recreated.is_sorted(), "{down}");
}
on_every_engine!(a_dropped_table_comes_back_with_its_columns_in_order);

// Case 44: the model comes back before the drop is applied. The gap is nil,
// the waiting drop goes with its line in `lib.rs`.
fn a_waiting_drop_goes_when_the_model_comes_back(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);
    let settled = everything(&dir);

    fs::remove_file(format!("{entities}/post.rs")).unwrap();
    run_on(&entities, &path, true, engine).unwrap();
    assert_eq!(generated(&path).len(), 2);

    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(everything(&dir), settled);
}
on_every_engine!(a_waiting_drop_goes_when_the_model_comes_back);

// Case 10: the last model of the project is removed. Same treatment, and
// `migration up` then records it without a single model left to read.
fn the_last_table_of_a_project_is_dropped_like_any_other(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);
    fs::remove_file(format!("{entities}/post.rs")).unwrap();

    assert_needs_force(&run_on(&entities, &path, false, engine).unwrap_err());
    run_on(&entities, &path, true, engine).unwrap();
    fs::remove_dir(&entities).unwrap();
    crate::migration::up::apply::record_applied(&entities, &path).unwrap();

    assert!(!Path::new(&snapshot_file_path(&path, "posts")).exists());
}
on_every_engine!(the_last_table_of_a_project_is_dropped_like_any_other);

// Case 27: a table that stays gave up its key to the dropped one. Its own
// migration removes the key first, the drop comes after it in `lib.rs`.
fn the_key_of_a_table_that_stays_is_removed_before_the_drop(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/categorie.rs"), CATEGORIES).unwrap();
    fs::write(format!("{entities}/menu.rs"), MENUS_IN_CATEGORY).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);

    fs::remove_file(format!("{entities}/categorie.rs")).unwrap();
    fs::write(format!("{entities}/menu.rs"), MENUS_ALONE).unwrap();
    run_on(&entities, &path, true, engine).unwrap();

    let order = run_order(&path);
    let waiting: Vec<&str> = order
        .iter()
        .map(String::as_str)
        .filter(|m| !kind_of(m).starts_with("create_"))
        .collect();
    assert_eq!(waiting.len(), 2, "{order:?}");
    assert!(waiting[0].ends_with("_alter_menus_table"), "{order:?}");
    assert!(waiting[1].ends_with("_drop_categories_table"), "{order:?}");
    let alter = generated(&path)
        .into_iter()
        .find(|(name, _)| name.ends_with("_alter_menus_table.rs"))
        .unwrap()
        .1;
    assert!(
        alter.contains("runtime::drop_foreign_key(manager, \"menus\""),
        "{alter}"
    );
}
on_every_engine!(the_key_of_a_table_that_stays_is_removed_before_the_drop);

// Case 26: the model that stays still points to the removed one. Making the
// models agree is the developer's job: the command stops, `--force` or not.
fn a_model_still_pointing_to_a_removed_one_stops_the_command(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/categorie.rs"), CATEGORIES).unwrap();
    fs::write(format!("{entities}/menu.rs"), MENUS_IN_CATEGORY).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);
    fs::remove_file(format!("{entities}/categorie.rs")).unwrap();
    let before = everything(&dir);

    for force in [false, true] {
        let error = run_on(&entities, &path, force, engine)
            .unwrap_err()
            .to_string();
        assert_eq!(
            error,
            tf(
                runique_i18n::keys::cli::makemigrations::error::BELONGS_TO_UNKNOWN,
                &[
                    "menus",
                    "categorie",
                    "categorie_id",
                    "categorie",
                    entities.as_str(),
                    "categorie"
                ]
            ),
            "force: {force}"
        );
        assert_eq!(everything(&dir), before);
    }
}
on_every_engine!(a_model_still_pointing_to_a_removed_one_stops_the_command);

// ── `managed: false` ─────────────────────────────────────────────────────────

const USERS_PAUSED: &str = r#"model! { User, table: "users", pk: id => i32, { username: text [required], email: text [required], }, meta: { managed: false } }"#;
const USERS_BIO_PAUSED: &str = r#"model! { User, table: "users", pk: id => i32, { username: text [required], email: text [required], bio: text [nullable], }, meta: { managed: false } }"#;

// A model is managed unless its `meta` says `managed: false`: no `meta`, a
// `meta` without the key and `managed: true` all leave it managed.
#[test]
fn a_model_is_managed_unless_its_meta_says_otherwise() {
    let managed = |source: &str| {
        crate::migration::parse_model_from_source(source)
            .unwrap()
            .unwrap()
            .managed
    };
    assert!(managed(USERS));
    assert!(managed(
        r#"model! { User, table: "users", pk: id => i32, { username: text [required] }, meta: { ordering: [username] } }"#
    ));
    assert!(managed(
        r#"model! { User, table: "users", pk: id => i32, { username: text [required] }, meta: { managed: true } }"#
    ));
    assert!(!managed(USERS_PAUSED));
}

// A paused table is the only one a snapshot without a schema keeps: it is
// not dropped, the other tables without a model still are.
#[test]
fn a_paused_table_is_not_to_drop() {
    let snapshots = || vec![schema("plats", &[]), schema("menus", &[])];
    let names = |dropped: Vec<DeleteTable>| -> Vec<String> {
        dropped.into_iter().map(|d| d.table.table_name).collect()
    };

    assert_eq!(
        names(dropped_tables(snapshots(), &[], &["menus".to_string()])),
        ["plats"]
    );
    assert_eq!(
        names(dropped_tables(snapshots(), &[], &["other".to_string()])),
        ["menus", "plats"]
    );
}

// The scan sets a paused model aside by its table; the others are returned
// as before.
#[test]
fn the_scan_sets_a_paused_model_aside() {
    let dir = TempDir::new();
    let (entities, _) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS_PAUSED).unwrap();
    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();

    let ScannedEntities {
        schemas, paused, ..
    } = scan_models(&entities).unwrap();

    let tables: Vec<&str> = schemas.iter().map(|s| s.table_name.as_str()).collect();
    assert_eq!(tables, ["posts"]);
    assert_eq!(paused, ["users"]);
    let scanned = scan_entities(&entities).unwrap();
    assert_eq!(scanned.len(), 1);
    assert_eq!(scanned[0].table_name, "posts");
}

// Without a paused model the list is empty.
#[test]
fn the_scan_of_managed_models_pauses_nothing() {
    let dir = TempDir::new();
    let (entities, _) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();

    let ScannedEntities {
        schemas, paused, ..
    } = scan_models(&entities).unwrap();

    assert_eq!(schemas.len(), 1);
    assert!(paused.is_empty());
}

// A key to a paused model still finds its real table and primary key.
#[test]
fn a_key_to_a_paused_model_is_still_resolved() {
    let dir = TempDir::new();
    let (entities, _) = project(&dir);
    fs::write(
        format!("{entities}/shelf.rs"),
        r#"model! { Shelf, table: "library_shelves", pk: code => i32, { label: text [required] }, meta: { managed: false } }"#,
    )
    .unwrap();
    fs::write(
        format!("{entities}/book.rs"),
        r#"model! { Book, table: "library_books", pk: id => i32, { shelf_code: int [required] },
            relations: { belongs_to: shelf via shelf_code [cascade] } }"#,
    )
    .unwrap();

    let ScannedEntities {
        schemas, paused, ..
    } = scan_models(&entities).unwrap();

    assert_eq!(paused, ["library_shelves"]);
    assert_eq!(schemas.len(), 1);
    let fk = &schemas[0].foreign_keys[0];
    assert_eq!(
        (fk.to_table.as_str(), fk.to_column.as_str()),
        ("library_shelves", "code")
    );
}

// The tables of a paused model's list fields are paused with it.
#[test]
fn the_list_tables_of_a_paused_model_are_paused_with_it() {
    let dir = TempDir::new();
    let (entities, _) = project(&dir);
    fs::write(
        format!("{entities}/book.rs"),
        r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Policier] },
            { title: text [required], genres: checkbox [enum(Genre)] }, meta: { managed: false } }"#,
    )
    .unwrap();

    let ScannedEntities {
        schemas, paused, ..
    } = scan_models(&entities).unwrap();

    assert!(schemas.is_empty(), "{schemas:?}");
    assert_eq!(paused, ["books", "books_genres"]);
}

// One model, one table: a second model for the same table is refused, whether
// the paused one is read first, read last, or both are paused.
fn two_models_for_one_table_are_refused_even_when_one_is_paused(engine: &TestEngine) {
    const OTHER: &str =
        r#"model! { Member, table: "users", pk: id => i32, { name: text [required] } }"#;
    const OTHER_PAUSED: &str = r#"model! { Member, table: "users", pk: id => i32, { name: text [required] }, meta: { managed: false } }"#;

    for (user, member) in [
        (USERS_PAUSED, OTHER),
        (USERS, OTHER_PAUSED),
        (USERS_PAUSED, OTHER_PAUSED),
    ] {
        let dir = TempDir::new();
        let (entities, path) = project(&dir);
        fs::write(format!("{entities}/user.rs"), user).unwrap();
        fs::write(format!("{entities}/member.rs"), member).unwrap();

        let duplicate = tf(
            runique_i18n::keys::cli::makemigrations::error::DUPLICATE_TABLE,
            &["users"],
        );
        let err = scan_models(&entities).err().expect("two `users`");
        assert_eq!(err.to_string(), duplicate);
        let error = run_on(&entities, &path, true, engine).unwrap_err();
        assert_eq!(error.to_string(), duplicate);
        assert!(generated(&path).is_empty());
    }
}
on_every_engine!(two_models_for_one_table_are_refused_even_when_one_is_paused);

// A new model that is paused: no migration, with or without `--force`, and
// the managed model next to it is migrated as usual.
fn nothing_is_generated_for_a_paused_model(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS_PAUSED).unwrap();

    run_on(&entities, &path, false, engine).unwrap();
    assert!(generated(&path).is_empty());
    run_on(&entities, &path, true, engine).unwrap();
    assert!(generated(&path).is_empty());

    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    let files = generated(&path);
    assert_eq!(files.len(), 1, "{files:?}");
    assert!(files[0].0.ends_with("_create_posts_table.rs"), "{files:?}");
}
on_every_engine!(nothing_is_generated_for_a_paused_model);

// A migrated table whose model is paused: not dropped, even with `--force`,
// and a change to the model generates nothing. Its snapshot stays as it was.
fn a_migrated_table_put_on_pause_is_neither_dropped_nor_altered(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);
    // Everything but the models, which the test rewrites itself.
    let migration_side = || -> Vec<(String, String)> {
        everything(&dir)
            .into_iter()
            .filter(|(file, _)| !file.starts_with("entities"))
            .collect()
    };
    let before = migration_side();
    assert!(before.iter().any(|(file, _)| file.contains("snapshots")));

    fs::write(format!("{entities}/user.rs"), USERS_PAUSED).unwrap();
    run_on(&entities, &path, true, engine).unwrap();
    assert_eq!(migration_side(), before);

    fs::write(format!("{entities}/user.rs"), USERS_BIO_PAUSED).unwrap();
    run_on(&entities, &path, true, engine).unwrap();
    assert_eq!(migration_side(), before);
}
on_every_engine!(a_migrated_table_put_on_pause_is_neither_dropped_nor_altered);

// The pause is lifted: the difference between the snapshot and the model
// comes out as an alteration, as for any table.
fn a_table_taken_off_pause_is_migrated_from_its_snapshot(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);
    fs::write(format!("{entities}/user.rs"), USERS_BIO_PAUSED).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(generated(&path).len(), 1);

    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    let files = generated(&path);
    assert_eq!(files.len(), 2, "{files:?}");
    let alter = files
        .iter()
        .find(|(name, _)| name.ends_with("_alter_users_table.rs"))
        .expect("an alteration");
    assert!(alter.1.contains("bio"), "{}", alter.1);
}
on_every_engine!(a_table_taken_off_pause_is_migrated_from_its_snapshot);

// A migration still waiting for a table that is then paused goes at the next
// run: nothing is generated for a paused table.
fn a_waiting_migration_of_a_table_put_on_pause_is_removed(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(generated(&path).len(), 1);

    fs::write(format!("{entities}/user.rs"), USERS_PAUSED).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    assert!(generated(&path).is_empty());
    let lib = fs::read_to_string(lib_path(&path)).unwrap();
    assert!(!lib.contains("users_table"), "{lib}");
}
on_every_engine!(a_waiting_migration_of_a_table_put_on_pause_is_removed);

// ── A table renamed with `renamed_from` ──────────────────────────────────────

const OWNER: &str =
    r#"model! { Owner, table: "owner", pk: id => i32, { name: text [required], } }"#;
const SHOP: &str = r#"model! { Shop, table: "shop", pk: id => i32, { name: text [required], city: text [required], owner_id: int [required] },
    relations: { belongs_to: owner via owner_id [cascade] }, meta: { indexes: [(city)] } }"#;
// The same model once its table is called `bakery`.
const BAKERY: &str = r#"model! { Shop, table: "bakery", renamed_from: "shop", pk: id => i32, { name: text [required], city: text [required], owner_id: int [required] },
    relations: { belongs_to: owner via owner_id [cascade] }, meta: { indexes: [(city)] } }"#;
// The new table name without saying where it comes from.
const BAKERY_UNDECLARED: &str = r#"model! { Shop, table: "bakery", pk: id => i32, { name: text [required], city: text [required], owner_id: int [required] },
    relations: { belongs_to: owner via owner_id [cascade] }, meta: { indexes: [(city)] } }"#;
const PRODUCT: &str = r#"model! { Product, table: "product", pk: id => i32, { label: text [required], shop_id: int [required] },
    relations: { belongs_to: shop via shop_id [cascade] } }"#;

/// A project whose `owner`, `shop` and `product` tables are applied.
fn shop_project(dir: &TempDir, engine: &TestEngine) -> (String, String) {
    let (entities, path) = project(dir);
    fs::write(format!("{entities}/owner.rs"), OWNER).unwrap();
    fs::write(format!("{entities}/shop.rs"), SHOP).unwrap();
    fs::write(format!("{entities}/product.rs"), PRODUCT).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);
    (entities, path)
}

/// The generated migration of `path` whose file name ends with `suffix`.
fn generated_file(path: &str, suffix: &str) -> String {
    generated(path)
        .into_iter()
        .find(|(name, _)| name.ends_with(suffix))
        .unwrap_or_else(|| panic!("no `{suffix}` in {:?}", generated(path)))
        .1
}

fn up_and_down(content: &str) -> (&str, &str) {
    content.split_once("async fn down").expect("a `down`")
}

// The rename is one alteration of the table under its new name, without
// `--force`: the table is renamed, nothing is dropped, nothing is created.
fn a_renamed_table_is_one_alteration_and_loses_nothing(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = shop_project(&dir, engine);
    let before = generated(&path).len();

    fs::write(format!("{entities}/shop.rs"), BAKERY).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    let files = generated(&path);
    // `bakery` itself, and `product`, whose key points to it.
    assert_eq!(files.len(), before + 2, "{files:?}");
    assert!(
        !files
            .iter()
            .any(|(name, _)| name.contains("_drop_") || name.ends_with("_create_bakery_table.rs")),
        "{files:?}"
    );
    let alter = generated_file(&path, "_alter_bakery_table.rs");
    assert!(has_marker(&alter, WAIT_MIGRATION));
    assert_eq!(renamed_table(&alter), Some("shop"));
    let (up, down) = up_and_down(&alter);
    assert!(
        up.contains(r#".table(Alias::new("shop"), Alias::new("bakery"))"#),
        "{up}"
    );
    assert!(
        down.contains(r#".table(Alias::new("bakery"), Alias::new("shop"))"#),
        "{down}"
    );
    assert!(!alter.contains("drop_table") && !alter.contains("create_table"));
    assert!(!alter.contains("drop_column") && !alter.contains("add_column"));
}
on_every_engine!(a_renamed_table_is_one_alteration_and_loses_nothing);

// The indexes and keys named after the former table take the new name, in
// `up`, and their former one back in `down`. Nothing asks the engine whether
// it can change keys: SQLite renames a table with its keys.
fn the_indexes_and_keys_of_a_renamed_table_take_its_name(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = shop_project(&dir, engine);

    fs::write(format!("{entities}/shop.rs"), BAKERY).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    let alter = generated_file(&path, "_alter_bakery_table.rs");
    let (up, down) = up_and_down(&alter);
    // The index of the model, and the one of its key.
    for index in ["city", "owner_id"] {
        let (old, new) = (format!("idx_shop_{index}"), format!("idx_bakery_{index}"));
        let created = up
            .find(&format!(r#".name("{new}")"#))
            .expect("created in up");
        let dropped = up
            .find(&format!(r#".name("{old}")"#))
            .expect("dropped in up");
        assert!(created < dropped, "the new index before the old one goes");
        assert!(down.contains(&format!(r#".name("{old}")"#)), "{down}");
        assert!(down.contains(&format!(r#".name("{new}")"#)), "{down}");
    }
    // Every index statement runs on the table as it is called at that moment.
    assert!(!up.contains(r#".table(Alias::new("shop"))"#), "{up}");
    assert!(!down.contains(r#".table(Alias::new("shop"))"#), "{down}");

    let renamed_key = |body: &str, from: &str, to: &str| {
        body.contains(&format!(
            "rename_foreign_key(\n            manager,\n            \"bakery\",\n            \"{from}\",\n            ForeignKey::create()\n                .name(\"{to}\")"
        ))
    };
    assert!(
        renamed_key(up, "shop_owner_id_owner_fkey", "bakery_owner_id_owner_fkey"),
        "{up}"
    );
    assert!(
        renamed_key(
            down,
            "bakery_owner_id_owner_fkey",
            "shop_owner_id_owner_fkey"
        ),
        "{down}"
    );
    for refused_on_sqlite in [
        "key_changes_supported",
        "drop_foreign_key",
        "add_foreign_key",
    ] {
        assert!(!alter.contains(refused_on_sqlite), "{alter}");
    }

    // In `up` the table is renamed first, in `down` last.
    let rename_up = up.find("rename_table").unwrap();
    assert!(rename_up < up.find("create_index").unwrap());
    assert!(rename_up < up.find("rename_foreign_key").unwrap());
    let rename_down = down.find("rename_table").unwrap();
    assert!(rename_down > down.rfind("drop_index").unwrap());
    assert!(rename_down > down.rfind("rename_foreign_key").unwrap());
}
on_every_engine!(the_indexes_and_keys_of_a_renamed_table_take_its_name);

// A table that points to the renamed one: its key is renamed too, by its own
// migration, which runs after the rename and names the table as it is then.
fn the_key_of_a_table_pointing_to_a_renamed_one_follows(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = shop_project(&dir, engine);

    fs::write(format!("{entities}/shop.rs"), BAKERY).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    let product = generated_file(&path, "_alter_product_table.rs");
    assert_eq!(renamed_table(&product), None);
    let (up, down) = up_and_down(&product);
    assert!(up.contains(r#""product_shop_id_shop_fkey","#), "{up}");
    assert!(
        up.contains(r#".name("product_shop_id_bakery_fkey")"#),
        "{up}"
    );
    assert!(
        up.contains(r#".to(Alias::new("bakery"), Alias::new("id"))"#),
        "{up}"
    );
    assert!(down.contains(r#""product_shop_id_bakery_fkey","#), "{down}");
    assert!(
        down.contains(r#".name("product_shop_id_shop_fkey")"#),
        "{down}"
    );
    // Undone before the table takes its former name back.
    assert!(
        down.contains(r#".to(Alias::new("bakery"), Alias::new("id"))"#),
        "{down}"
    );
    assert!(!product.contains("rename_table"), "{product}");
    assert!(!product.contains("key_changes_supported"), "{product}");
    // Its own index doesn't hold the renamed table's name: left alone.
    assert!(!product.contains("create_index") && !product.contains("drop_index"));

    let order = run_order(&path);
    let at = |kind: &str| order.iter().position(|m| m.ends_with(kind)).unwrap();
    assert!(
        at("_alter_bakery_table") < at("_alter_product_table"),
        "{order:?}"
    );
}
on_every_engine!(the_key_of_a_table_pointing_to_a_renamed_one_follows);

// Applied: the snapshot is under the new name, none is left under the former
// one, and the declaration left in the model does nothing any more.
fn an_applied_rename_moves_the_snapshot_and_is_not_generated_again(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = shop_project(&dir, engine);
    fs::write(format!("{entities}/shop.rs"), BAKERY).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    // Run again before applying: the same rename, nothing rewritten.
    let waiting = everything(&dir);
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(everything(&dir), waiting);
    assert!(Path::new(&snapshot_file_path(&path, "shop")).exists());

    applied(&entities, &path);
    assert!(!Path::new(&snapshot_file_path(&path, "shop")).exists());
    assert!(Path::new(&snapshot_file_path(&path, "bakery")).exists());
    let product = fs::read_to_string(snapshot_file_path(&path, "product")).unwrap();
    assert!(product.contains(r#"Alias::new("bakery")"#), "{product}");
    assert!(!product.contains(r#"Alias::new("shop")"#), "{product}");

    let settled = everything(&dir);
    run_on(&entities, &path, true, engine).unwrap();
    assert_eq!(everything(&dir), settled);
}
on_every_engine!(an_applied_rename_moves_the_snapshot_and_is_not_generated_again);

// Without the declaration the same change is a table dropped and another
// created: blocked without `--force`, and nothing is written.
fn a_table_name_changed_without_saying_so_is_a_drop_and_a_creation(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = shop_project(&dir, engine);
    let before = everything(&dir);

    fs::write(format!("{entities}/shop.rs"), BAKERY_UNDECLARED).unwrap();
    // The list (`shop: DROP TABLE`) goes to the console.
    assert_needs_force(&run_on(&entities, &path, false, engine).unwrap_err());

    let after: Vec<_> = everything(&dir)
        .into_iter()
        .filter(|(file, _)| !file.ends_with("shop.rs"))
        .collect();
    let before: Vec<_> = before
        .into_iter()
        .filter(|(file, _)| !file.ends_with("shop.rs"))
        .collect();
    assert_eq!(after, before);
}
on_every_engine!(a_table_name_changed_without_saying_so_is_a_drop_and_a_creation);

// A rename and a real change in the same run: both are in the one file, the
// change under the table's new name.
fn a_rename_and_a_change_share_the_file_of_the_table(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = shop_project(&dir, engine);

    fs::write(
        format!("{entities}/shop.rs"),
        BAKERY.replace(
            "city: text [required],",
            "city: text [required], phone: text [nullable],",
        ),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    let alter = generated_file(&path, "_alter_bakery_table.rs");
    let (up, _) = up_and_down(&alter);
    assert!(up.find("rename_table").unwrap() < up.find("add_column").unwrap());
    assert!(up.contains(r#"Alias::new("phone")"#), "{up}");
    assert!(
        !generated(&path)
            .iter()
            .any(|(name, _)| name.ends_with("_alter_shop_table.rs"))
    );
}
on_every_engine!(a_rename_and_a_change_share_the_file_of_the_table);

const BOOK_GENRES: &str = r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Policier] },
    { title: text [required], genres: checkbox [enum(Genre)] } }"#;

/// A project whose `books` and `books_genres` tables are applied, then the
/// model replaced by `model` and the command run again.
fn renamed_list(dir: &TempDir, model: &str, engine: &TestEngine) -> String {
    let (entities, path) = project(dir);
    fs::write(format!("{entities}/book.rs"), BOOK_GENRES).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);
    fs::write(format!("{entities}/book.rs"), model).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    path
}

// The table of a list field is named after its model's table and after the
// field: it follows the rename of either, and of both at once.
fn a_list_table_follows_its_model_and_its_field(engine: &TestEngine) {
    for (model, table) in [
        (
            BOOK_GENRES.replace(
                r#"table: "books""#,
                r#"table: "library", renamed_from: "books""#,
            ),
            "library_genres",
        ),
        (
            BOOK_GENRES.replace(
                "genres: checkbox [enum(Genre)]",
                r#"styles: checkbox [enum(Genre), renamed_from: "genres"]"#,
            ),
            "books_styles",
        ),
        (
            BOOK_GENRES
                .replace(
                    r#"table: "books""#,
                    r#"table: "library", renamed_from: "books""#,
                )
                .replace(
                    "genres: checkbox [enum(Genre)]",
                    r#"styles: checkbox [enum(Genre), renamed_from: "genres"]"#,
                ),
            "library_styles",
        ),
    ] {
        let dir = TempDir::new();
        let path = renamed_list(&dir, &model, engine);

        let list = generated_file(&path, &format!("_alter_{table}_table.rs"));
        assert_eq!(renamed_table(&list), Some("books_genres"), "{table}");
        let (up, _) = up_and_down(&list);
        assert!(
            up.contains(&format!(
                r#".table(Alias::new("books_genres"), Alias::new("{table}"))"#
            )),
            "{up}"
        );
        assert!(
            up.contains(&format!(r#".name("{table}_owner_id_value_uniq")"#)),
            "{up}"
        );
        assert!(
            up.contains(r#".name("books_genres_owner_id_value_uniq")"#),
            "{up}"
        );
        assert!(!list.contains("drop_table") && !list.contains("create_table"));
        let files = generated(&path);
        assert!(
            !files.iter().any(|(name, _)| name.contains("_drop_")),
            "{files:?}"
        );
    }
}
on_every_engine!(a_list_table_follows_its_model_and_its_field);

// A list field renamed without saying so: its table is dropped and another
// created, blocked without `--force`.
fn a_list_field_renamed_without_saying_so_is_a_drop(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/book.rs"), BOOK_GENRES).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);

    fs::write(
        format!("{entities}/book.rs"),
        BOOK_GENRES.replace("genres: checkbox", "styles: checkbox"),
    )
    .unwrap();
    let before = generated(&path);

    // The list (`books_genres: DROP TABLE`) goes to the console.
    assert_needs_force(&run_on(&entities, &path, false, engine).unwrap_err());
    assert_eq!(generated(&path), before);

    // Forced: the former table is dropped, the new one created.
    run_on(&entities, &path, true, engine).unwrap();
    let files = generated(&path);
    assert!(
        files
            .iter()
            .any(|(name, _)| name.ends_with("_drop_books_genres_table.rs")),
        "{files:?}"
    );
    assert!(
        files
            .iter()
            .any(|(name, _)| name.ends_with("_create_books_styles_table.rs")),
        "{files:?}"
    );
}
on_every_engine!(a_list_field_renamed_without_saying_so_is_a_drop);

// A declared rename holds only while the former name has a snapshot and no
// model, and the new name has no snapshot.
#[test]
fn a_declared_rename_holds_against_the_snapshots() {
    let declared = [NameChange {
        from: "shop".to_string(),
        to: "bakery".to_string(),
    }];
    let held = [RenameTable {
        from: "shop".to_string(),
        to: "bakery".to_string(),
    }];
    let holds = |snapshots: &[&str], schemas: &[ParsedSchema], paused: &[String]| {
        let snapshots: Vec<ParsedSchema> = snapshots.iter().map(|t| schema(t, &[])).collect();
        RenameFound::collect_tables(&declared, schemas, paused, &snapshots).tables()
    };

    assert_eq!(holds(&["shop"], &[schema("bakery", &[])], &[]), held);
    // Applied already: the snapshot is under the new name.
    assert!(holds(&["bakery"], &[schema("bakery", &[])], &[]).is_empty());
    assert!(holds(&["shop", "bakery"], &[schema("bakery", &[])], &[]).is_empty());
    // Never migrated under the former name.
    assert!(holds(&[], &[schema("bakery", &[])], &[]).is_empty());
    // The former name still has a model, managed or paused.
    assert!(
        holds(
            &["shop"],
            &[schema("bakery", &[]), schema("shop", &[])],
            &[]
        )
        .is_empty()
    );
    assert!(holds(&["shop"], &[schema("bakery", &[])], &["shop".to_string()]).is_empty());
}

// Two tables can't both come from one: the error names the three.
#[test]
fn two_tables_renamed_from_one_are_refused() {
    let declared = [
        NameChange {
            from: "shop".to_string(),
            to: "bakery".to_string(),
        },
        NameChange {
            from: "shop".to_string(),
            to: "pastry".to_string(),
        },
    ];

    let error = RenameFound::collect_tables(
        &declared,
        &[schema("bakery", &[]), schema("pastry", &[])],
        &[],
        &[schema("shop", &[])],
    )
    .treat()
    .validate()
    .unwrap_err()
    .to_string();

    assert_eq!(
        error,
        tf(
            runique_i18n::keys::cli::makemigrations::error::RENAMED_TWICE,
            &["shop", "bakery", "pastry"]
        )
    );
}

fn named_index(name: &str, columns: &[&str], unique: bool) -> crate::migration::types::ParsedIndex {
    crate::migration::types::ParsedIndex {
        name: name.to_string(),
        columns: columns.iter().map(|c| (*c).to_string()).collect(),
        unique,
    }
}

// What a rename explains leaves the diff: the snapshot of the former name,
// brought in line, shows no change.
#[test]
fn a_rename_alone_leaves_the_diff_empty() {
    let previous = ParsedSchema {
        indexes: vec![
            named_index("idx_shop_title", &["title"], false),
            named_index("shop_title_uniq", &["title"], true),
        ],
        ..schema("shop", &["owner", "shop"])
    };
    let current = ParsedSchema {
        indexes: vec![
            named_index("idx_bakery_title", &["title"], false),
            named_index("bakery_title_uniq", &["title"], true),
        ],
        ..schema("bakery", &["owner"])
    };
    // The key a table has to itself points to its new name.
    let current = ParsedSchema {
        foreign_keys: vec![
            current.foreign_keys[0].clone(),
            ParsedFk {
                from_column: "shop_id".into(),
                to_table: "bakery".into(),
                ..current.foreign_keys[0].clone()
            },
        ],
        ..current
    };
    let renames = [RenameTable {
        from: "shop".to_string(),
        to: "bakery".to_string(),
    }];

    let diff = compare_renamed(&previous, &current, &renames);

    assert_eq!(diff.rename.tables(), renames);
    let renamed_keys = diff.rename.keys();
    let keys: Vec<(&str, &str, &str, &str)> = renamed_keys
        .iter()
        .map(|k| {
            (
                k.key.old_table.as_str(),
                k.key.old_target.as_str(),
                k.key.key.to_table.as_str(),
                k.key.target_at_run.as_str(),
            )
        })
        .collect();
    assert_eq!(
        keys,
        [
            ("shop", "owner", "owner", "owner"),
            ("shop", "shop", "bakery", "bakery")
        ]
    );
    let renamed_indexes = diff.rename.indexes();
    let indexes: Vec<(&str, &str)> = renamed_indexes
        .iter()
        .map(|renamed| (renamed.from.name.as_str(), renamed.to.name.as_str()))
        .collect();
    assert_eq!(
        indexes,
        [
            ("idx_shop_title", "idx_bakery_title"),
            ("shop_title_uniq", "bakery_title_uniq")
        ]
    );
    assert!(diff.create.0.is_empty() && diff.update.0.is_empty() && diff.delete.0.is_empty());
    // Not empty as a whole: the rename is a change.
    assert!(!diff.is_empty());
}

// A table that isn't renamed: only its keys to a renamed table follow, its
// indexes and its other keys are left to the diff.
#[test]
fn a_table_that_keeps_its_name_only_renames_its_keys_to_a_renamed_one() {
    let previous = ParsedSchema {
        indexes: vec![named_index("idx_product_old", &["title"], false)],
        ..schema("product", &["shop", "owner"])
    };
    let current = ParsedSchema {
        indexes: vec![named_index("idx_product_new", &["title"], false)],
        foreign_keys: vec![
            ParsedFk {
                from_column: "shop_id".into(),
                to_table: "bakery".into(),
                to_column: "id".into(),
                on_delete: crate::migration::FkAction::Cascade,
                on_update: crate::migration::FkAction::NoAction,
            },
            schema("product", &["owner"]).foreign_keys[0].clone(),
        ],
        ..schema("product", &[])
    };
    let renames = [RenameTable {
        from: "shop".to_string(),
        to: "bakery".to_string(),
    }];

    let diff = compare_renamed(&previous, &current, &renames);

    assert!(diff.rename.tables().is_empty());
    let renamed_keys = diff.rename.keys();
    assert_eq!(renamed_keys.len(), 1);
    assert_eq!(
        (
            renamed_keys[0].key.old_table.as_str(),
            renamed_keys[0].key.old_target.as_str(),
            renamed_keys[0].key.key.from_column.as_str()
        ),
        ("product", "shop", "shop_id")
    );
    assert!(diff.rename.indexes().is_empty());
    assert!(diff.create.keys().is_empty() && diff.delete.keys().is_empty());
    assert_eq!(diff.delete.indexes().len(), 1);
    assert_eq!(diff.create.indexes().len(), 1);

    // Without any rename nothing follows.
    let untouched = schema("product", &["owner"]);
    let same = schema("product", &["owner"]);
    assert!(compare_renamed(&untouched, &same, &[]).is_empty());
    assert!(compare_renamed(&untouched, &same, &renames).is_empty());
}

// A key that changed otherwise is not a renamed key: the diff removes it
// under its old name and adds it under the new one. An index whose columns
// or uniqueness changed is not a renamed index either.
#[test]
fn a_key_or_an_index_that_really_changed_is_left_to_the_diff() {
    let previous = ParsedSchema {
        indexes: vec![
            named_index("idx_shop_title", &["title"], false),
            named_index("idx_shop_owner_id", &["owner_id"], false),
        ],
        ..schema("shop", &["owner"])
    };
    let mut current = ParsedSchema {
        indexes: vec![
            named_index("idx_bakery_title", &["title"], true),
            named_index("idx_bakery_owner_id", &["owner_id", "title"], false),
        ],
        ..schema("bakery", &["owner"])
    };
    current.foreign_keys[0].on_delete = crate::migration::FkAction::SetNull;
    let renames = [RenameTable {
        from: "shop".to_string(),
        to: "bakery".to_string(),
    }];

    let diff = compare_renamed(&previous, &current, &renames);

    assert_eq!(diff.rename.tables(), renames);
    assert!(diff.rename.keys().is_empty());
    assert!(diff.rename.indexes().is_empty());
    assert_eq!((diff.delete.keys().len(), diff.create.keys().len()), (1, 1));
    assert_eq!(
        (diff.delete.indexes().len(), diff.create.indexes().len()),
        (2, 2)
    );

    // In the file, the key that goes still has the name of the former table.
    let alter = alter_file("bakery", &diff);
    let (up, down) = up_and_down(&alter);
    assert!(
        up.contains(r#""bakery", "shop_owner_id_owner_fkey")"#),
        "{up}"
    );
    assert!(
        up.contains(r#".name("bakery_owner_id_owner_fkey")"#),
        "{up}"
    );
    assert!(
        down.contains(r#".name("shop_owner_id_owner_fkey")"#),
        "{down}"
    );
    assert!(
        down.contains(r#""bakery", "bakery_owner_id_owner_fkey")"#),
        "{down}"
    );
    // Keys are added and removed: the engine is asked first.
    assert!(alter.contains("key_changes_supported"), "{alter}");
}

/// The keys of the table `table` to `targets`, renamed: `from` is the name
/// the table had, when it is renamed itself.
fn renamed_keys(table: &str, from: Option<&str>, targets: &[&str]) -> Vec<RenameKey> {
    schema(table, targets)
        .foreign_keys
        .into_iter()
        .map(|key| RenameKey {
            table: table.to_string(),
            key: crate::migration::types::RenamedKey {
                old_table: from.unwrap_or(table).to_string(),
                old_target: key.to_table.clone(),
                target_at_run: key.to_table.clone(),
                key,
            },
        })
        .collect()
}

fn rename_of(from: &str, to: &str) -> RenameTable {
    RenameTable {
        from: from.to_string(),
        to: to.to_string(),
    }
}

// A renamed key names its target as it is called when the migration runs:
// by its former name while the target isn't renamed yet.
#[test]
fn a_renamed_key_names_its_target_as_it_is_at_that_moment() {
    // `a` runs first: `b` still has its former name, `a` already its new one.
    let renamed = [rename_of("a_old", "a"), rename_of("b_old", "b")];
    let mut keys = [
        renamed_keys("a", Some("a_old"), &["b", "a", "c"]),
        renamed_keys("b", Some("b_old"), &["a"]),
        renamed_keys("z", None, &["a", "b"]),
    ]
    .concat();

    resolve_renamed_keys(&renamed, keys.iter_mut());

    let targets: Vec<&str> = keys
        .iter()
        .map(|renamed| renamed.key.target_at_run.as_str())
        .collect();
    assert_eq!(targets, ["b_old", "a", "c", "a", "a", "b"]);
}

// A key that is new to a renamed table would be named for a target that
// isn't there yet: refused when the target is created or renamed later in
// the run, accepted otherwise.
#[test]
fn a_new_key_of_a_renamed_table_can_not_wait_for_its_target() {
    let new_key = |table: &str, to: &str| CreateKey {
        table: table.to_string(),
        key: schema(table, &[to]).foreign_keys.remove(0),
    };
    let created = |table: &str| CreateTable {
        table: schema(table, &[]),
    };
    let refused = |renamed: &[RenameTable], created: &[CreateTable], new_keys: &[CreateKey]| {
        new_key_to_later_table(renamed, created, new_keys).map_err(|e| e.to_string())
    };
    let (a, b) = (rename_of("a_old", "a"), rename_of("b_old", "b"));

    // To a table this run creates.
    let error = refused(
        std::slice::from_ref(&a),
        &[created("n")],
        &[new_key("a", "n")],
    )
    .unwrap_err();
    assert_eq!(
        error,
        tf(
            runique_i18n::keys::cli::makemigrations::error::RENAME_WITH_NEW_KEY,
            &["a", "n"]
        )
    );
    // To a table renamed later in the run.
    assert!(refused(&[a.clone(), b.clone()], &[], &[new_key("a", "b")]).is_err());
    // To a table renamed before, to itself, or to a table that doesn't move.
    assert!(refused(&[a.clone(), b.clone()], &[], &[new_key("b", "a")]).is_ok());
    assert!(refused(std::slice::from_ref(&a), &[], &[new_key("a", "a")]).is_ok());
    assert!(refused(std::slice::from_ref(&a), &[], &[new_key("a", "c")]).is_ok());
    // A table that keeps its name takes any new key: it runs after them all.
    assert!(
        refused(
            std::slice::from_ref(&b),
            &[created("n")],
            &[new_key("z", "n"), new_key("y", "b")],
        )
        .is_ok()
    );
}

// Renamed tables run before the tables created and the other alterations.
#[test]
fn renamed_tables_run_first() {
    let mut plan = Plan::default();
    build_main_plan(
        &mut plan,
        &[rename_of("r_old", "r"), rename_of("z_old", "z")],
        &[CreateTable {
            table: schema("a", &[]),
        }],
        &["m".to_string()],
        &Diff::default(),
        "m",
        "20260101_000000",
    );
    let order: Vec<&str> = plan
        .lib_modules
        .iter()
        .map(|module| migration_target(module).unwrap().1)
        .collect();
    assert_eq!(order, ["r", "z", "a", "m"]);
    // The file of a renamed table says the name it had.
    assert!(
        plan.files[0]
            .1
            .starts_with(&format!("{RENAMED_TABLE}r_old\n")),
        "{}",
        plan.files[0].1
    );
}

// The marker of a renamed table: read wherever it is, and only when what
// follows is a plain table name, which becomes a file path.
#[test]
fn the_former_name_of_a_renamed_table_is_read_from_its_migration() {
    assert_eq!(
        renamed_table("// runique: waiting migrate up\n// runique: renamed table shop\nuse x;"),
        Some("shop")
    );
    assert_eq!(
        renamed_table("  // runique: renamed table shop_2  \n"),
        Some("shop_2")
    );
    assert_eq!(renamed_table("use x;\n// runique: from none\n"), None);
    for bad in ["../shop", "shop/x", "shop.rs", "", "a b"] {
        assert_eq!(
            renamed_table(&format!("{RENAMED_TABLE}{bad}\n")),
            None,
            "{bad:?}"
        );
    }
}

// The names a rename gives are checked like the others.
#[test]
fn a_rename_giving_a_name_too_long_is_reported() {
    use crate::migration::builder_data::rename::validate::name_too_long::long_names;
    let long = "t".repeat(40);
    let short = RenameFound(vec![renamed_key("bakery", "shop", "owner")]);
    assert!(long_names(short.0.iter()).is_empty());
    assert!(short.treat().validate().is_ok());

    let key_too_long = RenameFound(vec![renamed_key(&long, "shop", &long)]);
    assert_eq!(long_names(key_too_long.0.iter()).len(), 1);
    assert_eq!(
        key_too_long.treat().validate().unwrap_err().to_string(),
        t(runique_i18n::keys::cli::makemigrations::error::LONG_IDENTIFIER_RENAME_REQUIRED)
    );

    let index_too_long = RenameFound(vec![Rename::Index(RenameIndex {
        table: "bakery".into(),
        from: named_index("idx_shop_title", &["title"], false),
        to: named_index(&"i".repeat(64), &["title"], false),
        named_for: "shop".into(),
    })]);
    assert_eq!(long_names(index_too_long.0.iter()).len(), 1);
    assert!(index_too_long.treat().validate().is_err());
}

/// The key of `table` to `target` that changes its name: `table` was named
/// `from`.
fn renamed_key(table: &str, from: &str, target: &str) -> Rename {
    let key = schema(table, &[target]).foreign_keys.remove(0);
    Rename::Key(RenameKey {
        table: table.to_string(),
        key: crate::migration::types::RenamedKey {
            old_table: from.to_string(),
            old_target: key.to_table.clone(),
            target_at_run: key.to_table.clone(),
            key,
        },
    })
}

// 63 characters is the last length accepted for the name of a renamed key.
#[test]
fn a_renamed_key_name_is_accepted_up_to_63_characters() {
    use crate::migration::builder_data::rename::validate::name_too_long::long_names;
    // `{table}_{from}_{to}_fkey`, the key being `owner_id` to `owner`.
    let around = "owner_id".len() + "owner".len() + "__".len() + "_fkey".len();

    let at_limit = renamed_key(&"t".repeat(63 - around), "shop", "owner");
    assert!(long_names([at_limit].iter()).is_empty());

    let one_over = renamed_key(&"t".repeat(64 - around), "shop", "owner");
    assert_eq!(long_names([one_over].iter()).len(), 1);
}

// ── A primary key that changed since its snapshot ────────────────────────────

fn keyed(table: &str, key: Option<(&str, &str)>) -> ParsedSchema {
    ParsedSchema {
        primary_key: key.map(|(name, col_type)| ParsedColumn {
            name: name.into(),
            col_type: crate::migration::ColumnType::from_name(col_type)
                .expect("the name of a column type"),
            ..ParsedColumn::default()
        }),
        ..schema(table, &[])
    }
}

// Name, type, or both: one line naming the table and both keys. The same
// key, or a side without one, says nothing.
#[test]
fn a_primary_key_is_compared_by_its_name_and_its_type() {
    let was = keyed("users", Some(("id", "Integer")));
    let change = |now: Option<(&str, &str)>| primary_key_change(&was, &keyed("users", now));

    assert_eq!(change(Some(("id", "Integer"))), None);
    assert_eq!(
        change(Some(("id", "Uuid"))).as_deref(),
        Some("  users: id (Integer) -> id (Uuid)")
    );
    assert_eq!(
        change(Some(("uid", "Integer"))).as_deref(),
        Some("  users: id (Integer) -> uid (Integer)")
    );
    assert_eq!(
        change(Some(("uid", "BigInteger"))).as_deref(),
        Some("  users: id (Integer) -> uid (BigInteger)")
    );
    assert_eq!(change(None), None, "a model without a key");
    assert_eq!(
        primary_key_change(&keyed("users", None), &was),
        None,
        "a snapshot without a key"
    );
}

// The line names the table as the model calls it now.
#[test]
fn a_changed_key_is_reported_under_the_name_of_the_model() {
    let was = keyed("shop", Some(("id", "Integer")));
    let now = keyed("bakery", Some(("id", "Uuid")));
    assert_eq!(
        primary_key_change(&was, &now).as_deref(),
        Some("  bakery: id (Integer) -> id (Uuid)")
    );
}

/// `users` applied with an `i32` key, then its model rewritten by `change`.
fn users_with_another_key(
    dir: &TempDir,
    change: (&str, &str),
    engine: &TestEngine,
) -> (String, String) {
    let (entities, path) = project(dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);
    let model = USERS.replace(change.0, change.1);
    assert_ne!(model, USERS);
    fs::write(format!("{entities}/user.rs"), model).unwrap();
    (entities, path)
}

// The whole command: a key whose type changed is refused, `--force` or not,
// and nothing is written.
fn a_key_that_changed_type_is_refused_with_or_without_force(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = users_with_another_key(&dir, ("id => i32", "id => uuid"), engine);
    let before = everything(&dir);

    for force in [false, true] {
        let error = run_on(&entities, &path, force, engine)
            .unwrap_err()
            .to_string();
        assert_eq!(
            error,
            tf(
                runique_i18n::keys::cli::makemigrations::error::PRIMARY_KEY_CHANGED,
                &["  users: id (Integer) -> id (Uuid)"]
            ),
            "force: {force}"
        );
        assert_eq!(everything(&dir), before, "force: {force}");
    }
}
on_every_engine!(a_key_that_changed_type_is_refused_with_or_without_force);

fn a_key_that_changed_name_is_refused(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = users_with_another_key(&dir, ("id => i32", "uid => i32"), engine);
    let before = everything(&dir);

    let error = run_on(&entities, &path, true, engine)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("  users: id (Integer) -> uid (Integer)"),
        "{error}"
    );
    assert_eq!(everything(&dir), before);
}
on_every_engine!(a_key_that_changed_name_is_refused);

// The key put back as it was: the command runs again, and the other change
// of the model is migrated.
fn the_former_key_added_again_lets_the_command_run(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = users_with_another_key(&dir, ("id => i32", "id => i64"), engine);
    let error = run_on(&entities, &path, false, engine).unwrap_err();
    assert_eq!(
        error.to_string(),
        tf(
            runique_i18n::keys::cli::makemigrations::error::PRIMARY_KEY_CHANGED,
            &["  users: id (Integer) -> id (BigInteger)"]
        )
    );

    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(generated(&path).len(), 2);
}
on_every_engine!(the_former_key_added_again_lets_the_command_run);

// Every table is named in one refusal, not one per run; a table whose key
// didn't move is not.
fn every_table_with_a_changed_key_is_named_at_once(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::write(format!("{entities}/post.rs"), POSTS).unwrap();
    fs::write(format!("{entities}/owner.rs"), OWNER).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);
    fs::write(
        format!("{entities}/user.rs"),
        USERS.replace("id => i32", "id => i64"),
    )
    .unwrap();
    fs::write(
        format!("{entities}/post.rs"),
        POSTS.replace("id => i32", "id => uuid"),
    )
    .unwrap();
    let before = everything(&dir);

    let error = run_on(&entities, &path, true, engine)
        .unwrap_err()
        .to_string();

    assert!(
        error.contains("  users: id (Integer) -> id (BigInteger)"),
        "{error}"
    );
    assert!(
        error.contains("  posts: id (Integer) -> id (Uuid)"),
        "{error}"
    );
    assert!(!error.contains("owner"), "{error}");
    assert_eq!(everything(&dir), before);
}
on_every_engine!(every_table_with_a_changed_key_is_named_at_once);

// The refusal comes before the destructive guard: a column dropped in the
// same run is not what the dev is told about.
fn a_changed_key_is_refused_before_the_destructive_changes_are_listed(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS_BIO).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);
    let model = USERS_NO_EMAIL.replace("id => i32", "id => i64");
    fs::write(format!("{entities}/user.rs"), model).unwrap();

    let error = run_on(&entities, &path, false, engine)
        .unwrap_err()
        .to_string();

    assert!(
        error.contains("  users: id (Integer) -> id (BigInteger)"),
        "{error}"
    );
    assert!(!error.contains("DROP COLUMN"), "{error}");
}
on_every_engine!(a_changed_key_is_refused_before_the_destructive_changes_are_listed);

// A table renamed in the same run is compared to the snapshot of its former
// name, and named as the model calls it now.
fn a_renamed_table_keeps_the_key_of_its_former_snapshot(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = shop_project(&dir, engine);
    fs::write(
        format!("{entities}/shop.rs"),
        BAKERY.replace("id => i32", "id => i64"),
    )
    .unwrap();
    let before = everything(&dir);

    let error = run_on(&entities, &path, false, engine)
        .unwrap_err()
        .to_string();

    assert!(
        error.contains("  bakery: id (Integer) -> id (BigInteger)"),
        "{error}"
    );
    assert_eq!(everything(&dir), before);
}
on_every_engine!(a_renamed_table_keeps_the_key_of_its_former_snapshot);

// `Pk` follows the project's feature: the day the project changes it, every
// key written `Pk` changes type, and the command says so instead of running.
fn a_project_changing_its_key_feature_is_refused(engine: &TestEngine) {
    use runique_dsl::{ast::PkType, with_project_pk};

    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    let model = USERS.replace("id => i32", "id => Pk");
    fs::write(format!("{entities}/user.rs"), model).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    // The snapshot is written from the model: read with the same feature.
    with_project_pk(PkType::I32, || applied(&entities, &path));
    let settled = everything(&dir);

    // The same feature: nothing changed.
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(everything(&dir), settled);

    for (feature, line) in [
        ("big-pk", "  users: id (Integer) -> id (BigInteger)"),
        ("pk-uuid", "  users: id (Integer) -> id (Uuid)"),
    ] {
        let error = run_with(&entities, &path, true, engine, &[feature])
            .unwrap_err()
            .to_string();
        assert!(error.contains(line), "{error}");
        assert_eq!(everything(&dir), settled);
    }
}
on_every_engine!(a_project_changing_its_key_feature_is_refused);

// ── An `extend!{}` block removed since its columns were applied ──────────────

const PROFILE: &str = r#"extend! { table: "eihwaz_users", fields: { bio: text, website: url } }"#;
const PROFILE_BIO: &str = r#"extend! { table: "eihwaz_users", fields: { bio: text } }"#;
const PROFILE_EMPTY: &str = r#"extend! { table: "eihwaz_users", fields: { } }"#;
const TEAM: &str = r#"extend! { table: "eihwaz_groupes", fields: { motto: text } }"#;

/// A project whose `blocks` (file name, content) are applied: their
/// snapshots are there, as `migration up` writes them, and nothing waits.
/// Written directly: a second migration of the same table in the same second
/// would take the name of the first.
fn extended_project(
    dir: &TempDir,
    blocks: &[(&str, &str)],
    engine: &TestEngine,
) -> (String, String) {
    let (entities, path) = project(dir);
    for (name, content) in blocks {
        fs::write(format!("{entities}/{name}"), content).unwrap();
    }
    fs::create_dir_all(extend_snapshot_dir(&path)).unwrap();
    for schema in merge_extend_schemas(scan_extend_blocks(&entities).unwrap()) {
        fs::write(
            extend_snapshot_file_path(&path, &schema.table_name),
            extend_snapshot_content(&schema),
        )
        .unwrap();
    }
    run_on(&entities, &path, false, engine).unwrap();
    assert!(generated(&path).is_empty(), "nothing to migrate");
    (entities, path)
}

/// The extended framework tables that change, and what the variants answer
/// about the `extend!{}` blocks of `entities`, from what the read hands
/// them: the blocks merged, their snapshots as read.
fn extend_diff(entities: &str, path: &str) -> (Vec<String>, Diff) {
    let blocks = merge_extend_schemas(scan_extend_blocks(entities).unwrap());
    let mut unreadable = Vec::new();
    let snapshots = adopt_extension_lengths(read_extend_snapshots(path, &mut unreadable), &blocks);
    assert!(unreadable.is_empty(), "{unreadable:?}");
    let state = ReadState {
        extensions: blocks,
        extension_snapshots: snapshots,
        ..ReadState::default()
    };
    let renamed = RenameFound::collect(&state);
    let diff = Diff {
        create: created_of(CreateFound::collect(&state, &renamed).0),
        update: updated_of(UpdateFound::collect(&state, &renamed).0),
        delete: deleted_of(DeleteFound::collect(&state, &renamed).0),
        rename: RenameAnswer(renamed.treat().0),
    };
    let tables = compared_extensions(&state)
        .into_iter()
        .map(|(_, block)| block.table_name)
        .filter(|table| diff.touches(table))
        .collect();
    (tables, diff)
}

/// The names of the columns a run would drop, per table.
fn dropped_by_extensions(entities: &str, path: &str) -> Vec<(String, Vec<String>)> {
    let (tables, diff) = extend_diff(entities, path);
    tables
        .into_iter()
        .map(|table| {
            let mut columns: Vec<String> = diff
                .delete
                .columns()
                .into_iter()
                .filter(|deleted| deleted.table == table)
                .map(|deleted| deleted.column.name)
                .collect();
            columns.sort();
            assert!(
                !diff
                    .create
                    .columns()
                    .iter()
                    .any(|created| created.table == table),
                "{table}"
            );
            (table, columns)
        })
        .collect()
}

// The tables of `snapshots/runique/`: the `.rs` files, by their name, sorted.
// No folder, no table.
#[test]
fn the_extended_tables_are_the_snapshots_of_their_folder() {
    let dir = TempDir::new();
    let path = migrations_src(&dir, None);
    assert!(extended_tables(&path).is_empty(), "no folder yet");

    let folder = extend_snapshot_dir(&path);
    fs::create_dir_all(format!("{folder}/a_folder")).unwrap();
    for name in ["eihwaz_users.rs", "eihwaz_groupes.rs", "notes.txt", "bare"] {
        fs::write(format!("{folder}/{name}"), "").unwrap();
    }
    // A snapshot of a model, one folder up, is not an extension.
    fs::write(snapshot_file_path(&path, "posts"), "").unwrap();

    assert_eq!(extended_tables(&path), ["eihwaz_groupes", "eihwaz_users"]);
}

// ── A folder named like a `.rs` file, where Runique reads files ──────────────

// Among the entities: the command stops by the folder's name, with or
// without `--force`, and writes nothing, the models around it included.
fn a_folder_named_like_a_model_file_stops_the_command(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::create_dir(format!("{entities}/archive.rs")).unwrap();
    let before = everything(&dir);

    for force in [false, true] {
        let error = run_on(&entities, &path, force, engine)
            .unwrap_err()
            .to_string();
        assert_eq!(
            error,
            tf(
                runique_i18n::keys::cli::makemigrations::error::FOLDER_NAMED_RS,
                &[shown_in(&entities, "archive.rs")]
            ),
            "force: {force}"
        );
        assert_eq!(everything(&dir), before, "force: {force}");
    }

    // Renamed: the model beside it is migrated.
    fs::rename(
        format!("{entities}/archive.rs"),
        format!("{entities}/archive"),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(generated(&path).len(), 1);
}
on_every_engine!(a_folder_named_like_a_model_file_stops_the_command);

// Among the snapshots, of the models or of the extensions: refused the same.
#[test]
fn a_folder_named_like_a_snapshot_stops_the_reading() {
    for extension in [false, true] {
        let dir = TempDir::new();
        let path = migrations_src(&dir, None);
        let folder = if extension {
            extend_snapshot_dir(&path)
        } else {
            snapshot_dir(&path)
        };
        fs::create_dir_all(format!("{folder}/gone.rs")).unwrap();

        let error = read_all(&path).unwrap_err().to_string();

        assert!(error.contains("gone.rs"), "{error}");
    }
}

// No snapshot folder yet is a new project, not an error.
#[test]
fn a_project_without_snapshots_reads_none() {
    let dir = TempDir::new();
    let path = migrations_src(&dir, None);
    assert!(read_all(&path).unwrap().is_empty());
}

// Blocks on one table, in several files: their columns come in the order of
// the file names, the same on every machine.
#[test]
fn the_blocks_of_a_table_are_read_in_the_order_of_their_files() {
    let dir = TempDir::new();
    let (entities, _) = project(&dir);
    for (file, field) in [
        ("zebra.rs", "last"),
        ("alpha.rs", "first"),
        ("mango.rs", "middle"),
    ] {
        fs::write(
            format!("{entities}/{file}"),
            format!(r#"extend! {{ table: "eihwaz_users", fields: {{ {field}: text }} }}"#),
        )
        .unwrap();
    }

    let merged = merge_extend_schemas(scan_extend_blocks(&entities).unwrap());

    assert_eq!(merged.len(), 1);
    let columns: Vec<&str> = merged[0].columns.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(columns, ["first", "middle", "last"]);
}

// The block is the only one of the project and it is gone: every column it
// added is to drop. Refused without `--force`, nothing written.
fn a_removed_block_drops_its_columns_and_is_refused_without_force(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = extended_project(&dir, &[("profile.rs", PROFILE)], engine);
    assert!(
        dropped_by_extensions(&entities, &path).is_empty(),
        "applied"
    );

    fs::remove_file(format!("{entities}/profile.rs")).unwrap();
    let before = everything(&dir);

    assert_eq!(
        dropped_by_extensions(&entities, &path),
        [(
            "eihwaz_users".to_string(),
            vec!["bio".to_string(), "website".to_string()]
        )]
    );
    assert_needs_force(&run_on(&entities, &path, false, engine).unwrap_err());
    assert_eq!(everything(&dir), before);
}
on_every_engine!(a_removed_block_drops_its_columns_and_is_refused_without_force);

// With `--force`: one migration, the snapshot stays until it is applied,
// then goes; after that the project has nothing left to migrate.
fn a_forced_block_removal_takes_its_snapshot_away_once_applied(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = extended_project(&dir, &[("profile.rs", PROFILE)], engine);
    let snapshot = extend_snapshot_file_path(&path, "eihwaz_users");
    assert!(Path::new(&snapshot).exists());
    fs::remove_file(format!("{entities}/profile.rs")).unwrap();

    run_on(&entities, &path, true, engine).unwrap();

    let files = generated(&path);
    assert_eq!(files.len(), 1, "{files:?}");
    let removal = &files[0];
    assert!(removal.0.ends_with("_extend_eihwaz_users_table.rs"));
    assert!(has_marker(&removal.1, WAIT_MIGRATION));
    assert!(removal.1.contains("bio") && removal.1.contains("website"));
    assert!(Path::new(&snapshot).exists(), "not applied yet");

    // Run again before applying: the same removal, not a file moves.
    let waiting = everything(&dir);
    run_on(&entities, &path, true, engine).unwrap();
    assert_eq!(everything(&dir), waiting);

    applied(&entities, &path);
    assert!(!Path::new(&snapshot).exists());
    assert!(!crate::atomic::interrupted(Path::new(&path)));

    let settled = everything(&dir);
    for force in [false, true] {
        run_on(&entities, &path, force, engine).unwrap();
        assert_eq!(everything(&dir), settled, "force: {force}");
    }
}
on_every_engine!(a_forced_block_removal_takes_its_snapshot_away_once_applied);

// A block kept without a field is a block removed: same columns to drop,
// and no snapshot describing nothing once applied.
fn a_block_left_without_a_field_is_treated_as_removed(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = extended_project(&dir, &[("profile.rs", PROFILE)], engine);
    fs::write(format!("{entities}/profile.rs"), PROFILE_EMPTY).unwrap();

    assert_eq!(
        dropped_by_extensions(&entities, &path),
        [(
            "eihwaz_users".to_string(),
            vec!["bio".to_string(), "website".to_string()]
        )]
    );
    assert_needs_force(&run_on(&entities, &path, false, engine).unwrap_err());
    run_on(&entities, &path, true, engine).unwrap();
    applied(&entities, &path);

    assert!(!Path::new(&extend_snapshot_file_path(&path, "eihwaz_users")).exists());
    let settled = everything(&dir);
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(everything(&dir), settled);
}
on_every_engine!(a_block_left_without_a_field_is_treated_as_removed);

// The other side: a block that keeps a field keeps its snapshot, rewritten
// with what is left.
fn a_block_that_keeps_a_field_keeps_its_snapshot(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = extended_project(&dir, &[("profile.rs", PROFILE)], engine);
    fs::write(format!("{entities}/profile.rs"), PROFILE_BIO).unwrap();

    assert_eq!(
        dropped_by_extensions(&entities, &path),
        [("eihwaz_users".to_string(), vec!["website".to_string()])]
    );
    run_on(&entities, &path, true, engine).unwrap();
    applied(&entities, &path);

    let snapshot = fs::read_to_string(extend_snapshot_file_path(&path, "eihwaz_users")).unwrap();
    assert!(
        snapshot.contains("bio") && !snapshot.contains("website"),
        "{snapshot}"
    );
    assert!(dropped_by_extensions(&entities, &path).is_empty());
}
on_every_engine!(a_block_that_keeps_a_field_keeps_its_snapshot);

// Two tables extended, one block removed: only its columns go, and the
// other table keeps its block, its columns and its snapshot.
fn only_the_removed_block_loses_its_columns(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) =
        extended_project(&dir, &[("profile.rs", PROFILE), ("team.rs", TEAM)], engine);
    let team = fs::read_to_string(extend_snapshot_file_path(&path, "eihwaz_groupes")).unwrap();
    fs::remove_file(format!("{entities}/profile.rs")).unwrap();

    assert_eq!(
        dropped_by_extensions(&entities, &path),
        [(
            "eihwaz_users".to_string(),
            vec!["bio".to_string(), "website".to_string()]
        )]
    );
    run_on(&entities, &path, true, engine).unwrap();
    applied(&entities, &path);

    assert!(!Path::new(&extend_snapshot_file_path(&path, "eihwaz_users")).exists());
    assert_eq!(
        fs::read_to_string(extend_snapshot_file_path(&path, "eihwaz_groupes")).unwrap(),
        team
    );
}
on_every_engine!(only_the_removed_block_loses_its_columns);

// The block put back before the removal is applied: the waiting migration
// goes, file and `lib.rs` entry, and the block and its snapshot are as they
// were. The `lib.rs` the removal created stays, without the migration.
fn a_block_added_again_before_applying_cancels_its_removal(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = extended_project(&dir, &[("profile.rs", PROFILE)], engine);
    let settled = everything(&dir);
    fs::remove_file(format!("{entities}/profile.rs")).unwrap();
    run_on(&entities, &path, true, engine).unwrap();
    assert_eq!(generated(&path).len(), 1);
    assert!(
        fs::read_to_string(lib_path(&path))
            .unwrap()
            .contains("_extend_eihwaz_users_table")
    );

    fs::write(format!("{entities}/profile.rs"), PROFILE).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    assert!(generated(&path).is_empty());
    assert!(
        !fs::read_to_string(lib_path(&path))
            .unwrap()
            .contains("_extend_")
    );
    let left: Vec<(String, String)> = everything(&dir)
        .into_iter()
        .filter(|(file, _)| file != "src/lib.rs")
        .collect();
    assert_eq!(left, settled);
}
on_every_engine!(a_block_added_again_before_applying_cancels_its_removal);

// ── An enum name declared by more than one model ─────────────────────────────

const ORDERS: &str = r#"model! { Order, table: "commandes", pk: id => i32, enums: { Statut: [Attente, Payee] },
    { reference: text [required], statut: choice [enum(Statut), required] } }"#;
const INVOICES: &str = r#"model! { Invoice, table: "factures", pk: id => i32, enums: { Statut: [Brouillon, Emise] },
    { numero: text [required], statut: choice [enum(Statut), required] } }"#;

/// What reading the models of `files` (file name, content) answers.
fn scanned(files: &[(&str, &str)]) -> Result<Vec<String>, String> {
    let dir = TempDir::new();
    let (entities, _) = project(&dir);
    for (name, content) in files {
        fs::write(format!("{entities}/{name}"), content).unwrap();
    }
    scan_models(&entities)
        .map(|found| found.schemas.into_iter().map(|s| s.table_name).collect())
        .map_err(|e| e.to_string())
}

// Two models, one enum name: refused, naming the enum and both tables,
// whether the values differ or not.
#[test]
fn an_enum_declared_by_two_models_is_refused() {
    let error = scanned(&[("order.rs", ORDERS), ("invoice.rs", INVOICES)]).unwrap_err();
    assert!(error.contains("  Statut: commandes, factures"), "{error}");

    let same_values = INVOICES.replace("[Brouillon, Emise]", "[Attente, Payee]");
    let error = scanned(&[("order.rs", ORDERS), ("invoice.rs", &same_values)]).unwrap_err();
    assert!(error.contains("  Statut: commandes, factures"), "{error}");
}

// The other side: each model its own name, and both are read.
#[test]
fn two_models_with_their_own_enum_names_are_read() {
    let renamed = INVOICES.replace("Statut", "StatutFacture");
    assert_eq!(
        scanned(&[("order.rs", ORDERS), ("invoice.rs", &renamed)]).unwrap(),
        ["factures", "commandes"]
    );
}

// One declaration used by several fields of its model, a list field
// included, is still one declaration.
#[test]
fn several_fields_of_a_model_share_its_enum() {
    let model = r#"model! { Order, table: "commandes", pk: id => i32, enums: { Statut: [Attente, Payee] },
        { statut: choice [enum(Statut), required], ancien: choice [enum(Statut), nullable],
          etapes: checkbox [enum(Statut)] } }"#;
    assert_eq!(
        scanned(&[("order.rs", model)]).unwrap(),
        ["commandes", "commandes_etapes"]
    );
}

// Every name declared twice is listed at once, sorted; a name declared once
// is not.
#[test]
fn every_enum_declared_twice_is_named_at_once() {
    let orders = r#"model! { Order, table: "commandes", pk: id => i32,
        enums: { Statut: [Attente, Payee], Canal: [Web, Boutique], Devise: [Eur, Usd] },
        { statut: choice [enum(Statut), required], canal: choice [enum(Canal), required],
          devise: choice [enum(Devise), required] } }"#;
    let invoices = r#"model! { Invoice, table: "factures", pk: id => i32,
        enums: { Statut: [Brouillon, Emise], Canal: [Web, Courrier] },
        { statut: choice [enum(Statut), required], canal: choice [enum(Canal), required] } }"#;

    let error = scanned(&[("order.rs", orders), ("invoice.rs", invoices)]).unwrap_err();

    let canal = error.find("  Canal: commandes, factures").expect(&error);
    let statut = error.find("  Statut: commandes, factures").expect(&error);
    assert!(canal < statut, "{error}");
    assert!(!error.contains("Devise"), "{error}");
}

// An enum stored as an integer is no type of the database: two models may
// each have one of the same name.
#[test]
fn an_integer_enum_is_not_a_database_type_and_may_be_declared_twice() {
    let orders = r#"model! { Order, table: "commandes", pk: id => i32, enums: { Priorite: i16 [Basse = 0, Haute = 1] },
        { priorite: choice [enum(Priorite), required] } }"#;
    let invoices = orders
        .replace("Order", "Invoice")
        .replace("commandes", "factures");
    assert_eq!(
        scanned(&[("order.rs", orders), ("invoice.rs", &invoices)]).unwrap(),
        ["factures", "commandes"]
    );
}

// A block extending a framework table declares its enums like a model.
#[test]
fn an_enum_of_an_extend_block_counts_as_a_declaration() {
    const BLOCK: &str = r#"extend! { table: "eihwaz_users", enums: { Statut: [Actif, Inactif] },
        fields: { statut: choice [enum(Statut), nullable] } }"#;

    let error = scanned(&[("order.rs", ORDERS), ("profile.rs", BLOCK)]).unwrap_err();
    assert!(
        error.contains("  Statut: commandes, extend!{} eihwaz_users"),
        "{error}"
    );

    let renamed = BLOCK.replace("Statut", "StatutCompte");
    assert_eq!(
        scanned(&[("order.rs", ORDERS), ("profile.rs", &renamed)]).unwrap(),
        ["commandes"]
    );
}

// A paused model is out of everything the command does, this check included.
#[test]
fn a_paused_model_is_out_of_the_enum_check() {
    let paused = INVOICES.replace(
        "statut: choice [enum(Statut), required] }",
        "statut: choice [enum(Statut), required] }, meta: { managed: false }",
    );
    assert_ne!(paused, INVOICES);
    assert_eq!(
        scanned(&[("order.rs", ORDERS), ("invoice.rs", &paused)]).unwrap(),
        ["commandes"]
    );
}

// The whole command: refused with or without `--force`, nothing written,
// not even the table of the model that is right.
fn the_command_writes_nothing_when_an_enum_is_declared_twice(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::write(format!("{entities}/order.rs"), ORDERS).unwrap();
    fs::write(format!("{entities}/invoice.rs"), INVOICES).unwrap();
    let before = everything(&dir);

    for force in [false, true] {
        let error = run_on(&entities, &path, force, engine)
            .unwrap_err()
            .to_string();
        assert_eq!(
            error,
            tf(
                runique_i18n::keys::cli::makemigrations::error::ENUM_DECLARED_TWICE,
                &["  Statut: commandes, factures"]
            ),
            "force: {force}"
        );
        assert_eq!(everything(&dir), before, "force: {force}");
    }

    // One of the two renamed: the three tables are migrated.
    fs::write(
        format!("{entities}/invoice.rs"),
        INVOICES.replace("Statut", "StatutFacture"),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(generated(&path).len(), 3);
}
on_every_engine!(the_command_writes_nothing_when_an_enum_is_declared_twice);

// ── An enum through the whole command: its own migrations, its snapshot ──────

const BOOKS: &str = r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Policier] },
    { title: text [required], genre: choice [enum(Genre), required], genres: checkbox [enum(Genre)] } }"#;

/// The migrations of `lib.rs` in the order they run, each without its date:
/// `create_books_table`, `alter_genre_enum`.
fn migration_names(path: &str) -> Vec<String> {
    lib_modules(path)
        .unwrap()
        .iter()
        .filter_map(|module| module.strip_prefix('m')?.splitn(3, '_').nth(2))
        .map(str::to_string)
        .collect()
}

/// The content of the migration of `lib.rs` whose name ends on `ending`.
fn migration(path: &str, ending: &str) -> String {
    let module = lib_modules(path)
        .unwrap()
        .into_iter()
        .find(|module| module.ends_with(ending))
        .unwrap_or_else(|| panic!("no migration ends on {ending}"));
    fs::read_to_string(format!("{path}/{module}.rs")).unwrap()
}

/// The values the snapshot of the enum `genre` holds, when there is one.
fn genre_recorded(path: &str) -> Option<Vec<String>> {
    read_enum_snapshots(path)
        .unwrap()
        .into_iter()
        .find(|recorded| recorded.name == "genre")
        .map(|recorded| recorded.values)
}

/// A project whose `books` model is migrated and applied on `engine`.
fn books_applied(dir: &TempDir, engine: &TestEngine) -> (String, String) {
    let (entities, path) = project(dir);
    fs::write(format!("{entities}/book.rs"), BOOKS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);
    (entities, path)
}

// A new enum has its own migration, before the tables that use it: under
// PostgreSQL it creates the type, which the files of the tables don't; under
// MySQL and SQLite the column is text, and there is no type to create.
fn a_new_enum_is_created_by_its_own_migration_before_its_tables(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/book.rs"), BOOKS).unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(
        migration_names(&path),
        [
            "create_genre_enum",
            "create_books_table",
            "create_books_genres_table"
        ]
    );
    let of_enum = migration(&path, "create_genre_enum");
    assert!(has_marker(&of_enum, WAIT_MIGRATION));
    let created = r#"runtime::create_enum_type(manager, "genre", &["Roman", "Policier"]).await?;"#;
    match engine.engine {
        DatabaseEngine::PostgreSQL => assert!(of_enum.contains(created), "{of_enum}"),
        DatabaseEngine::MySQL | DatabaseEngine::SQLite => {
            assert!(!of_enum.contains("create_enum_type"), "{of_enum}")
        }
    }
    for table in ["create_books_table", "create_books_genres_table"] {
        let of_table = migration(&path, table);
        assert!(!of_table.contains("create_enum_type"), "{of_table}");
        assert!(!of_table.contains("Type::create()"), "{of_table}");
    }
    // Not applied yet: the enum has no snapshot.
    assert_eq!(genre_recorded(&path), None);
}
on_every_engine!(a_new_enum_is_created_by_its_own_migration_before_its_tables);

// Applied, the enum is recorded; run again, the command has nothing to write.
fn an_applied_enum_is_recorded_and_not_migrated_again(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);

    assert_eq!(
        genre_recorded(&path),
        Some(vec!["Roman".to_string(), "Policier".to_string()])
    );
    assert!(!has_marker(
        &migration(&path, "create_genre_enum"),
        WAIT_MIGRATION
    ));

    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(
        migration_names(&path).len(),
        3,
        "{:?}",
        migration_names(&path)
    );
}
on_every_engine!(an_applied_enum_is_recorded_and_not_migrated_again);

// A value renamed in an enum two columns use: one migration, the enum's,
// after the tables, with one rename that names both columns. No table has a
// migration of its own.
fn a_renamed_value_is_one_migration_of_the_enum_with_every_place(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(
        format!("{entities}/book.rs"),
        BOOKS.replace("[Roman, Policier]", "[Novel, Policier]"),
    )
    .unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(
        migration_names(&path),
        [
            "create_genre_enum",
            "create_books_table",
            "create_books_genres_table",
            "alter_genre_enum"
        ]
    );
    let of_enum = migration(&path, "alter_genre_enum");
    let up = of_enum.split("async fn down").next().unwrap();
    assert_eq!(up.matches("rename_enum_value").count(), 1, "{of_enum}");
    assert!(
        up.contains(
            r#"runtime::rename_enum_value(manager, "genre", "Roman", "Novel", &[("books", "genre"), ("books_genres", "value")]).await?;"#
        ),
        "{of_enum}"
    );
    // Waiting: the snapshot still holds what the database has.
    assert_eq!(
        genre_recorded(&path),
        Some(vec!["Roman".to_string(), "Policier".to_string()])
    );

    applied(&entities, &path);
    assert_eq!(
        genre_recorded(&path),
        Some(vec!["Novel".to_string(), "Policier".to_string()])
    );
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(
        migration_names(&path).len(),
        4,
        "{:?}",
        migration_names(&path)
    );
}
on_every_engine!(a_renamed_value_is_one_migration_of_the_enum_with_every_place);

// The enum is recorded by its migration on every engine. Where the column is
// text (MySQL, SQLite), that migration has nothing to run when the enum is
// created or given a value, and says so: without it the snapshot would keep
// the former values, and the next rename would be taken for an addition.
fn where_the_column_is_text_the_enum_is_still_recorded(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);

    let created = migration(&path, "create_genre_enum");
    match engine.engine {
        DatabaseEngine::PostgreSQL => {
            assert!(created.contains("create_enum_type"), "{created}")
        }
        DatabaseEngine::MySQL | DatabaseEngine::SQLite => {
            assert!(
                created.contains("Nothing to run on this engine"),
                "{created}"
            );
            assert!(!created.contains("create_enum_type"), "{created}");
        }
    }
    assert_eq!(
        genre_recorded(&path),
        Some(vec!["Roman".to_string(), "Policier".to_string()])
    );

    fs::write(
        format!("{entities}/book.rs"),
        BOOKS.replace("[Roman, Policier]", "[Roman, Policier, Essai]"),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    let added = migration(&path, "alter_genre_enum");
    match engine.engine {
        DatabaseEngine::PostgreSQL => assert!(added.contains("add_enum_value"), "{added}"),
        DatabaseEngine::MySQL | DatabaseEngine::SQLite => {
            assert!(added.contains("Nothing to run on this engine"), "{added}");
            assert!(!added.contains("add_enum_value"), "{added}");
        }
    }

    applied(&entities, &path);
    assert_eq!(
        genre_recorded(&path).unwrap(),
        ["Roman", "Policier", "Essai"]
    );
    // Recorded: nothing left to migrate.
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(
        migration_names(&path).len(),
        4,
        "{:?}",
        migration_names(&path)
    );
}
on_every_engine!(where_the_column_is_text_the_enum_is_still_recorded);

// A project migrated before enums had snapshots: its enums are known from the
// snapshots of its tables. They are not created again, and each gets its
// snapshot with the values the database has, with no migration.
fn a_project_without_enum_snapshots_gets_them_with_no_migration(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::remove_dir_all(enum_snapshot_dir(&path)).unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(
        migration_names(&path).len(),
        3,
        "{:?}",
        migration_names(&path)
    );
    assert_eq!(
        genre_recorded(&path),
        Some(vec!["Roman".to_string(), "Policier".to_string()])
    );
}
on_every_engine!(a_project_without_enum_snapshots_gets_them_with_no_migration);

// The same project, with a value renamed since: the snapshot written holds
// the former value, the one the database has, and the rename is migrated.
fn a_project_without_enum_snapshots_still_has_its_rename_found(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::remove_dir_all(enum_snapshot_dir(&path)).unwrap();
    fs::write(
        format!("{entities}/book.rs"),
        BOOKS.replace("[Roman, Policier]", "[Novel, Policier]"),
    )
    .unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(migration_names(&path).last().unwrap(), "alter_genre_enum");
    assert_eq!(
        migration_names(&path).len(),
        4,
        "{:?}",
        migration_names(&path)
    );
    let of_enum = migration(&path, "alter_genre_enum");
    assert!(
        of_enum.contains(r#"rename_enum_value(manager, "genre", "Roman", "Novel","#),
        "{of_enum}"
    );
    assert!(!of_enum.contains("create_enum_type"), "{of_enum}");
    assert_eq!(
        genre_recorded(&path),
        Some(vec!["Roman".to_string(), "Policier".to_string()])
    );
}
on_every_engine!(a_project_without_enum_snapshots_still_has_its_rename_found);

// An enum that is new and one whose values change, in one run: the first
// before the tables, the second after them.
fn a_created_enum_runs_before_the_tables_and_a_changed_one_after(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(
        format!("{entities}/book.rs"),
        BOOKS.replace("[Roman, Policier]", "[Roman, Policier, Essai]"),
    )
    .unwrap();
    fs::write(
        format!("{entities}/shop.rs"),
        r#"model! { Shop, table: "shops", pk: id => i32, enums: { Size: [Small, Large] },
            { name: text [required], size: choice [enum(Size), required] } }"#,
    )
    .unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(
        migration_names(&path)[3..],
        ["create_size_enum", "create_shops_table", "alter_genre_enum"]
    );
    let of_enum = migration(&path, "alter_genre_enum");
    match engine.engine {
        DatabaseEngine::PostgreSQL => assert!(
            of_enum.contains(r#"runtime::add_enum_value(manager, "genre", "Essai").await?;"#),
            "{of_enum}"
        ),
        DatabaseEngine::MySQL | DatabaseEngine::SQLite => {
            assert!(
                of_enum.contains("Nothing to run on this engine"),
                "{of_enum}"
            )
        }
    }
}
on_every_engine!(a_created_enum_runs_before_the_tables_and_a_changed_one_after);

// The enum goes with the last table that used it: once the drop is applied,
// its snapshot is taken away, and the same enum declared again is a new one.
fn an_enum_no_table_uses_any_more_loses_its_snapshot(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::remove_file(format!("{entities}/book.rs")).unwrap();

    run_on(&entities, &path, true, engine).unwrap();
    // Waiting: the tables are still there, and so is the enum.
    assert!(genre_recorded(&path).is_some());

    applied(&entities, &path);
    assert_eq!(genre_recorded(&path), None);
    assert!(!Path::new(&enum_snapshot_file_path(&path, "genre")).exists());
}
on_every_engine!(an_enum_no_table_uses_any_more_loses_its_snapshot);

// The other side: an enum still used by a table keeps its snapshot when
// another table is dropped.
fn an_enum_still_used_keeps_its_snapshot(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);
    fs::remove_file(format!("{entities}/user.rs")).unwrap();

    run_on(&entities, &path, true, engine).unwrap();
    applied(&entities, &path);

    assert_eq!(
        genre_recorded(&path),
        Some(vec!["Roman".to_string(), "Policier".to_string()])
    );
}
on_every_engine!(an_enum_still_used_keeps_its_snapshot);

// ── An enum renamed, through the whole command ───────────────────────────────

/// `BOOKS` with its enum under the name `Category`.
fn books_as_category() -> String {
    BOOKS.replace("Genre", "Category")
}

/// The enum the snapshot of `table` names for `column`.
fn enum_in_snapshot(path: &str, table: &str, column: &str) -> Option<String> {
    parse_create_file(&snapshot_file_path(path, table))
        .unwrap()
        .columns
        .into_iter()
        .find(|found| found.name == column)
        .and_then(|found| found.enum_name)
}

/// The names of the enums that have a snapshot.
fn enums_recorded(path: &str) -> Vec<String> {
    read_enum_snapshots(path)
        .unwrap()
        .into_iter()
        .map(|recorded| recorded.name)
        .collect()
}

// The enum of two columns takes another name in the model: one migration,
// the enum's, before any table, that renames it. Nothing is created, and no
// table has a migration of its own. Where the column is text (MySQL, SQLite)
// the rename has nothing to run, and is still what makes the snapshots follow.
fn a_renamed_enum_is_one_migration_that_renames_it(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(format!("{entities}/book.rs"), books_as_category()).unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(migration_names(&path)[3..], ["rename_category_enum"]);
    let of_enum = migration(&path, "rename_category_enum");
    let up = of_enum.split("async fn down").next().unwrap();
    match engine.engine {
        DatabaseEngine::PostgreSQL => assert!(
            up.contains(r#"runtime::rename_enum_type(manager, "genre", "category").await?;"#),
            "{of_enum}"
        ),
        DatabaseEngine::MySQL | DatabaseEngine::SQLite => {
            assert!(
                of_enum.contains("Nothing to run on this engine"),
                "{of_enum}"
            );
            assert!(!of_enum.contains("rename_enum_type"), "{of_enum}");
        }
    }
    assert!(!of_enum.contains("create_enum_type"), "{of_enum}");
    // Waiting: the snapshots still tell what the database has.
    assert_eq!(enums_recorded(&path), ["genre"]);
}
on_every_engine!(a_renamed_enum_is_one_migration_that_renames_it);

// Applied: the enum is recorded under its new name and no longer under the
// former one, the snapshots of its tables name it as it is, and the command
// has nothing left to write.
fn an_applied_rename_is_followed_by_every_snapshot(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    let books_before = fs::read_to_string(snapshot_file_path(&path, "books")).unwrap();
    fs::write(format!("{entities}/book.rs"), books_as_category()).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    applied(&entities, &path);

    assert_eq!(enums_recorded(&path), ["category"]);
    assert_eq!(
        enum_in_snapshot(&path, "books", "genre").as_deref(),
        Some("Category")
    );
    assert_eq!(
        enum_in_snapshot(&path, "books_genres", "value").as_deref(),
        Some("Category")
    );
    // Nothing but the name of the enum changed in the table's snapshot.
    assert_eq!(
        fs::read_to_string(snapshot_file_path(&path, "books")).unwrap(),
        books_before.replace("\"Genre\"", "\"Category\"")
    );

    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(
        migration_names(&path).len(),
        4,
        "{:?}",
        migration_names(&path)
    );
}
on_every_engine!(an_applied_rename_is_followed_by_every_snapshot);

// Renamed, and a value renamed too: the enum takes its name before the
// tables, its value after them, under the new name of the enum.
fn a_renamed_enum_with_a_renamed_value_is_two_migrations(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(
        format!("{entities}/book.rs"),
        books_as_category().replace("[Roman, Policier]", "[Novel, Policier]"),
    )
    .unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(
        migration_names(&path)[3..],
        ["rename_category_enum", "alter_category_enum"]
    );
    let values = migration(&path, "alter_category_enum");
    // The second starts from the first: two migrations of one enum that
    // started from the same point would be taken for a parallel change.
    let renaming = lib_modules(&path).unwrap()[3].clone();
    assert_eq!(started_from(&values), Some(renaming.as_str()));
    assert_ne!(
        started_from(&migration(&path, "rename_category_enum")),
        started_from(&values)
    );
    assert!(
        values.contains(
            r#"runtime::rename_enum_value(manager, "category", "Roman", "Novel", &[("books", "genre"), ("books_genres", "value")]).await?;"#
        ),
        "{values}"
    );

    applied(&entities, &path);
    assert_eq!(enums_recorded(&path), ["category"]);
    assert_eq!(
        read_enum_snapshots(&path).unwrap()[0].values,
        ["Novel", "Policier"]
    );
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(
        migration_names(&path).len(),
        5,
        "{:?}",
        migration_names(&path)
    );
}
on_every_engine!(a_renamed_enum_with_a_renamed_value_is_two_migrations);

// A value renamed with nothing else: the snapshots of the tables take the
// new value too, though no table has a migration of its own.
fn the_snapshots_of_the_tables_follow_the_values_of_their_enum(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(
        format!("{entities}/book.rs"),
        BOOKS.replace("[Roman, Policier]", "[Novel, Policier]"),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);

    for (table, column) in [("books", "genre"), ("books_genres", "value")] {
        let values = parse_create_file(&snapshot_file_path(&path, table))
            .unwrap()
            .columns
            .into_iter()
            .find(|found| found.name == column)
            .unwrap()
            .enum_string_values;
        assert_eq!(values, ["Novel", "Policier"], "{table}.{column}");
    }
}
on_every_engine!(the_snapshots_of_the_tables_follow_the_values_of_their_enum);

// ── An enum beside what else changes in the same run ─────────────────────────

// Two enums created by the same run: applied, each has its snapshot.
fn two_enums_applied_together_are_both_recorded(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    let books = r#"model! { Book, table: "books", pk: id => i32,
    enums: { Genre: [Roman, Policier], Size: [Small, Large] },
    { title: text [required], genre: choice [enum(Genre), required], size: choice [enum(Size), required] } }"#;
    fs::write(format!("{entities}/book.rs"), books).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    applied(&entities, &path);

    let mut recorded = enums_recorded(&path);
    recorded.sort();
    assert_eq!(recorded, ["genre", "size"]);
}
on_every_engine!(two_enums_applied_together_are_both_recorded);

// An enum renamed while its table gets a column: the table has a migration
// of its own, so its snapshot is written from the model, new column
// included, and not from the former snapshot with the enum corrected.
fn a_table_changed_with_its_renamed_enum_keeps_its_own_snapshot(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    let books = books_as_category().replace(
        "title: text [required],",
        "title: text [required], pages: int [nullable],",
    );
    assert_ne!(books, books_as_category());
    fs::write(format!("{entities}/book.rs"), books).unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    applied(&entities, &path);

    let columns = parse_create_file(&snapshot_file_path(&path, "books"))
        .unwrap()
        .columns;
    assert!(columns.iter().any(|column| column.name == "pages"));
    assert_eq!(
        enum_in_snapshot(&path, "books", "genre").as_deref(),
        Some("Category")
    );
}
on_every_engine!(a_table_changed_with_its_renamed_enum_keeps_its_own_snapshot);

const NOVEL: (&str, &str) = ("[Roman, Policier]", "[Novel, Policier]");

// A value renamed, and its column renamed too: the enum's migration runs
// after the table's, and names the column as it is by then.
fn a_value_renamed_with_its_column_names_the_column_as_it_is_by_then(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(
        format!("{entities}/book.rs"),
        BOOKS
            .replace(
                "genre: choice [enum(Genre), required]",
                r#"style: choice [enum(Genre), required, renamed_from: "genre"]"#,
            )
            .replace(NOVEL.0, NOVEL.1),
    )
    .unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(
        migration_names(&path)[3..],
        ["alter_books_table", "alter_genre_enum"]
    );
    let of_enum = migration(&path, "alter_genre_enum");
    assert!(
        of_enum.contains(r#"&[("books", "style"), ("books_genres", "value")]"#),
        "{of_enum}"
    );
    assert!(!of_enum.contains(r#"("books", "genre")"#), "{of_enum}");
}
on_every_engine!(a_value_renamed_with_its_column_names_the_column_as_it_is_by_then);

// The same with its table renamed: the list table follows, and both are
// named as they are once the tables' migrations ran.
fn a_value_renamed_with_its_table_names_the_table_as_it_is_by_then(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(
        format!("{entities}/book.rs"),
        BOOKS
            .replace(
                r#"table: "books""#,
                r#"table: "library", renamed_from: "books""#,
            )
            .replace(NOVEL.0, NOVEL.1),
    )
    .unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    let written = migration_names(&path);
    assert_eq!(written.last().unwrap(), "alter_genre_enum");
    assert!(
        written[3..written.len() - 1]
            .iter()
            .all(|name| name.ends_with("_table")),
        "{written:?}"
    );
    let of_enum = migration(&path, "alter_genre_enum");
    assert!(
        of_enum.contains(r#"&[("library", "genre"), ("library_genres", "value")]"#),
        "{of_enum}"
    );
    assert!(!of_enum.contains(r#"("books"#), "{of_enum}");
}
on_every_engine!(a_value_renamed_with_its_table_names_the_table_as_it_is_by_then);

// ── The enum of an `extend!{}` block ─────────────────────────────────────────

const USERS_STATUT: &str = r#"extend! { table: "eihwaz_users", enums: { Statut: [Actif, Inactif] },
    fields: { statut: choice [enum(Statut), nullable] } }"#;

/// The values the snapshot of the extension of `eihwaz_users` holds for
/// `statut`.
fn statut_in_extension(path: &str) -> Vec<String> {
    parse_create_file(&extend_snapshot_file_path(path, "eihwaz_users"))
        .unwrap()
        .columns
        .into_iter()
        .find(|found| found.name == "statut")
        .unwrap()
        .enum_string_values
}

// It is an enum like one of a model: created by its own migration before the
// extension that uses it, recorded once applied, and its values migrated
// once, with the framework's table as its place.
fn the_enum_of_an_extension_has_its_own_migrations(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/users_ext.rs"), USERS_STATUT).unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    let written = migration_names(&path);
    let position = |name: &str| {
        written
            .iter()
            .position(|found| found == name)
            .unwrap_or_else(|| panic!("{name} in {written:?}"))
    };
    assert!(position("create_statut_enum") < position("extend_eihwaz_users_table"));
    assert!(
        !migration(&path, "extend_eihwaz_users_table").contains("create_enum_type"),
        "the extension finds its enum there"
    );
    applied(&entities, &path);
    assert_eq!(enums_recorded(&path), ["statut"]);

    fs::write(
        format!("{entities}/users_ext.rs"),
        USERS_STATUT.replace("[Actif, Inactif]", "[Active, Inactif]"),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(migration_names(&path).last().unwrap(), "alter_statut_enum");
    let of_enum = migration(&path, "alter_statut_enum");
    assert!(
        of_enum.contains(
            r#"runtime::rename_enum_value(manager, "statut", "Actif", "Active", &[("eihwaz_users", "statut")]).await?;"#
        ),
        "{of_enum}"
    );

    // Applied: the snapshot of the extension follows its enum, though the
    // extension has no migration of its own.
    let before = migration_names(&path).len();
    applied(&entities, &path);
    assert_eq!(statut_in_extension(&path), ["Active", "Inactif"]);
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(
        migration_names(&path).len(),
        before,
        "{:?}",
        migration_names(&path)
    );
}
on_every_engine!(the_enum_of_an_extension_has_its_own_migrations);

// ── An enum's migration still waiting ────────────────────────────────────────

// Run again before `migration up`: the waiting migration of the enum is
// kept as it is, not written a second time; with the model changed again,
// it is replaced by one that goes from what the database has to the model.
fn a_waiting_migration_of_an_enum_is_replaced_not_added_on_top(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(
        format!("{entities}/book.rs"),
        BOOKS.replace(NOVEL.0, NOVEL.1),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    let first = migration(&path, "alter_genre_enum");

    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(
        migration_names(&path).len(),
        4,
        "{:?}",
        migration_names(&path)
    );
    assert_eq!(migration(&path, "alter_genre_enum"), first);

    fs::write(
        format!("{entities}/book.rs"),
        BOOKS.replace(NOVEL.0, "[Story, Policier]"),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(
        migration_names(&path).len(),
        4,
        "{:?}",
        migration_names(&path)
    );
    let replaced = migration(&path, "alter_genre_enum");
    assert!(
        replaced.contains(r#"rename_enum_value(manager, "genre", "Roman", "Story","#),
        "{replaced}"
    );
    assert!(!replaced.contains("Novel"), "{replaced}");
    // The change taken back before it was applied: nothing is left waiting.
    fs::write(format!("{entities}/book.rs"), BOOKS).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(
        migration_names(&path).len(),
        3,
        "{:?}",
        migration_names(&path)
    );
}
on_every_engine!(a_waiting_migration_of_an_enum_is_replaced_not_added_on_top);

// Two migrations of an enum from the same point were written in parallel:
// refused, naming the enum and both. A table, an extension and an enum of
// one name are three things, and each may start from `none`.
#[test]
fn two_migrations_of_an_enum_from_the_same_point_are_refused() {
    let (create, a, b) = (
        "m20260101_000000_create_genre_enum",
        "m20260102_000000_alter_genre_enum",
        "m20260103_000000_alter_genre_enum",
    );
    let dir = TempDir::new();
    let path = with_migrations(
        &dir,
        &[(create, Some("none")), (a, Some(create)), (b, Some(create))],
    );
    assert_eq!(
        check_parallel(&path).unwrap_err().to_string(),
        tf(
            runique_i18n::keys::cli::makemigrations::error::PARALLEL_CHANGES,
            &[format!("genre: {a}, {b}")]
        )
    );

    let dir = TempDir::new();
    let path = with_migrations(
        &dir,
        &[
            (create, Some("none")),
            ("m20260101_000000_create_genre_table", Some("none")),
            ("m20260101_000000_extend_genre_table", Some("none")),
            (a, Some(create)),
            ("m20260103_000000_rename_category_enum", Some("none")),
            (
                "m20260104_000000_alter_category_enum",
                Some("m20260103_000000_rename_category_enum"),
            ),
        ],
    );
    check_parallel(&path).unwrap();
}

// ── An enum that goes, an enum that comes back ───────────────────────────────

// The columns of the enum leave a table that stays: once applied, no table
// uses the enum any more, and its snapshot goes.
fn an_enum_whose_columns_left_their_table_loses_its_snapshot(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(
        format!("{entities}/book.rs"),
        r#"model! { Book, table: "books", pk: id => i32, { title: text [required] } }"#,
    )
    .unwrap();

    run_on(&entities, &path, true, engine).unwrap();
    assert!(genre_recorded(&path).is_some());
    applied(&entities, &path);

    assert_eq!(genre_recorded(&path), None);
    assert!(Path::new(&snapshot_file_path(&path, "books")).exists());
}
on_every_engine!(an_enum_whose_columns_left_their_table_loses_its_snapshot);

// A table dropped after its enum was given a value: on the way back the
// enum is created again with the values it has now, the added one included.
fn a_dropped_table_brings_its_enum_back_with_the_values_it_has(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = books_applied(&dir, engine);
    fs::write(
        format!("{entities}/book.rs"),
        BOOKS.replace(NOVEL.0, "[Roman, Policier, Essai]"),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::remove_file(format!("{entities}/book.rs")).unwrap();

    run_on(&entities, &path, true, engine).unwrap();

    let dropping = migration(&path, "drop_books_table");
    let down = dropping.split("async fn down").nth(1).unwrap();
    assert!(
        down.contains(
            r#"runtime::create_enum_type(manager, "genre", &["Roman", "Policier", "Essai"]).await?;"#
        ),
        "{dropping}"
    );
}
on_every_engine!(a_dropped_table_brings_its_enum_back_with_the_values_it_has);
