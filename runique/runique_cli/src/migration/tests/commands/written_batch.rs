//! The plan written as one batch.
use std::{fs, path::Path};

use super::{
    super::*,
    test_engines::{TestEngine, run_on},
};
use crate::{
    atomic::tests::TempDir,
    migration::{
        tests::{plan_src, write_manifest},
        utils::lib_file::*,
    },
};

/// A `migration/src` folder holding `lib`, when given; its path.
pub(super) fn migrations_src(dir: &TempDir, lib: Option<&str>) -> String {
    // A folder of migrations is a crate `runique new` wrote: the master
    // refuses one without its manifest.
    write_manifest(dir.path());
    plan_src(dir, lib)
}

pub(super) fn file(path: &str, name: &str, content: &str) -> (String, String) {
    (format!("{path}/{name}"), content.to_string())
}

#[test]
fn a_plan_writes_its_files_and_registers_its_modules() {
    let dir = TempDir::new();
    let path = plan_src(&dir, Some(&initial_lib()));
    let plan = Plan {
        files: vec![
            file(&path, "m1_create_shop_table.rs", "// shop"),
            file(&path, "snapshots/shop.rs", "// snapshot"),
        ],
        lib_modules: vec!["m1_create_shop_table".to_string()],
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
    let path = plan_src(&dir, Some(&before));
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
    let path = plan_src(&dir, Some(&before));
    let plan = Plan {
        files: vec![
            file(&path, "m1_create_shop_table.rs", "// first"),
            file(&path, "m1_create_shop_table.rs", "// second"),
        ],
        lib_modules: vec!["m1_create_shop_table".to_string()],
    };

    assert!(commit_plan(&plan, &path).is_err());

    assert_eq!(fs::read_to_string(lib_path(&path)).unwrap(), before);
    assert_eq!(dir.entries(), ["src", "src/lib.rs"]);
}

// A file of the folder under the name of a migration of the run, whatever
// its case, is never written over: the run is refused and writes nothing.
#[test]
fn a_plan_over_a_file_already_there_is_refused_and_writes_nothing() {
    for existing in ["m1_create_shop_table.rs", "M1_Create_Shop_Table.rs"] {
        let dir = TempDir::new();
        let before = initial_lib();
        let path = plan_src(&dir, Some(&before));
        fs::write(format!("{path}/{existing}"), "// mine").unwrap();
        let plan = Plan {
            files: vec![file(&path, "m1_create_shop_table.rs", "// shop")],
            lib_modules: vec!["m1_create_shop_table".to_string()],
        };

        let error = commit_plan(&plan, &path).unwrap_err();

        assert_eq!(
            error.to_string(),
            tf(
                runique_i18n::keys::cli::makemigrations::error::FILE_EXISTS,
                &[format!("{path}/m1_create_shop_table.rs").as_str()]
            ),
            "{existing}"
        );
        assert_eq!(fs::read_to_string(lib_path(&path)).unwrap(), before);
        assert_eq!(
            fs::read_to_string(format!("{path}/{existing}")).unwrap(),
            "// mine"
        );
        let mut left = vec![
            "src".to_string(),
            format!("src/{existing}"),
            "src/lib.rs".to_string(),
        ];
        left.sort();
        assert_eq!(dir.entries(), left);
    }
}

#[test]
fn a_plan_without_a_module_creates_no_lib() {
    let dir = TempDir::new();
    let path = plan_src(&dir, None);
    let plan = Plan {
        files: vec![file(&path, "snapshots/shop.rs", "// snapshot")],
        lib_modules: vec![],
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
    let path = plan_src(&dir, Some("use sea_orm_migration::prelude::*;\n"));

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
        .filter(|entry| dir.join(entry).is_file() && entry != "Cargo.toml")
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
