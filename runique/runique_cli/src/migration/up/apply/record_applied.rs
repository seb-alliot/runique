//! What follows a `migration up` that succeeded, in one batch: the files
//! prepared (`prepare`), the batch declared with its journal (`journal`),
//! then written (`write_files`).
use anyhow::Result;

use super::prepare::prepare;

/// What a `migration up` recorded once the database took the run.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Recorded {
    /// The migrations given the end of their application, in the order
    /// they were given.
    pub finished: Vec<String>,
    /// How many snapshots of a former format were written again.
    pub upgraded: usize,
}

/// After a run that succeeded: the migrations of `to_finish` (the ones the
/// database applied whose files are not finished) get the end of their
/// application, in one batch; see [`prepare`] for what the batch holds.
pub fn record_applied(
    entities_path: &str,
    migrations_path: &str,
    to_finish: &[String],
) -> Result<Recorded> {
    Ok(prepare(entities_path, migrations_path, to_finish)?
        .journal(migrations_path, entities_path)?
        .write()?
        .recorded)
}

#[cfg(test)]
mod tests {
    use std::{fs, path::Path};

    use runique_i18n::tf;

    use super::*;
    use crate::{
        atomic::tests::TempDir,
        master::{BuilderMaster, Command, Paths},
        migration::{
            ParsedEnum, WAIT_MIGRATION,
            builder_data::read::collect_data::snapshots as snapshot,
            data::table::sample_table,
            enum_snapshot_file_path, extend_snapshot_file_path, generate_enum_snapshot_file,
            generate_snapshot_file, lib_modules, merge_extend_schemas, scan_entities,
            scan_extend_blocks, snapshot_file_path,
            up::apply::prepare::{drop_unused_enum_snapshots, extend_snapshot_content},
            utils::{journal, write_files},
            without_marker,
        },
    };

    /// The snapshots of the enums no table uses, taken away on their own.
    fn drop_unused(migrations_path: &str) -> Result<()> {
        let mut batch = Vec::new();
        drop_unused_enum_snapshots(migrations_path, &mut batch)?;
        write_files(journal(migrations_path, None, batch)?)?;
        Ok(())
    }

    /// Every migration of `lib.rs` finished: what `up` does when the
    /// database applied them all.
    fn record_all(entities_path: &str, migrations_path: &str) -> Result<Recorded> {
        record_applied(
            entities_path,
            migrations_path,
            &lib_modules(migrations_path)?,
        )
    }

    /// The three commands that launch the migration crate.
    const LAUNCHING: [Command; 3] = [Command::Up, Command::Down { count: 1 }, Command::Status];

    /// The folders of a project whose migration crate has its `src` at `migrations`.
    fn paths(migrations: &str) -> Paths {
        Paths {
            entities: Paths::ENTITIES.to_string(),
            migrations: migrations.to_string(),
        }
    }

    /// A migration crate under `dir`; the path of its `src`.
    fn migration_crate(dir: &TempDir) -> String {
        fs::create_dir_all(dir.join("migration/src")).unwrap();
        fs::write(dir.join("migration/Cargo.toml"), "[package]").unwrap();
        dir.join("migration/src").to_str().unwrap().to_string()
    }

    // ── What `up` records once it succeeded: tags cleared, snapshots written ──

    /// An entities folder that doesn't exist: reading it is an error.
    fn missing_entities(dir: &TempDir) -> String {
        dir.join("no_entities").to_str().unwrap().to_string()
    }

    const BODY: &str =
        "use sea_orm_migration::prelude::*;\n// runique: waiting migrate up, quoted\n";

    /// A `migration/src` whose `lib.rs` declares `modules`, with `files`.
    fn migrations(dir: &TempDir, modules: &[&str], files: &[(&str, String)]) -> String {
        let src = dir.join("src");
        fs::create_dir_all(&src).unwrap();
        let mods: String = modules.iter().map(|m| format!("mod {m};\n")).collect();
        fs::write(src.join("lib.rs"), mods).unwrap();
        for (name, content) in files {
            fs::write(src.join(name), content).unwrap();
        }
        src.to_str().unwrap().to_string()
    }

    fn tagged() -> String {
        format!("{WAIT_MIGRATION}\n{BODY}")
    }

    // A run that succeeded tells nothing of the refused one before it: the
    // folder `errors/up/` is emptied in the batch, the rest left alone.
    #[test]
    fn a_run_that_succeeded_empties_the_folder_of_its_errors() {
        let dir = TempDir::new();
        let path = migrations(&dir, &[], &[]);
        let errors = crate::migration::utils::errors_dir(&path, crate::migration::utils::UP);
        fs::create_dir_all(&errors).unwrap();
        fs::write(errors.join("m1_create_a_table.rs"), "// runique: refused").unwrap();
        let others =
            crate::migration::utils::errors_dir(&path, crate::migration::utils::MAKEMIGRATIONS);
        fs::create_dir_all(&others).unwrap();
        fs::write(others.join("post.rs"), "// runique: refused").unwrap();

        record_all(&entities(&dir, &[]), &path).unwrap();

        assert_eq!(fs::read_dir(&errors).unwrap().count(), 0);
        assert!(others.join("post.rs").is_file());
    }

    // Only the first line goes: the rest of the file is the same, byte for
    // byte, even where it quotes the tag.
    #[test]
    fn a_waiting_migration_loses_its_tag_and_nothing_else() {
        let dir = TempDir::new();
        let path = migrations(
            &dir,
            &["m1_create_a_table", "m2_alter_a_table"],
            &[
                ("m1_create_a_table.rs", tagged()),
                ("m2_alter_a_table.rs", tagged()),
            ],
        );

        // Neither name is one Runique gives: no snapshot is asked for.
        record_all(&entities(&dir, &[]), &path).unwrap();

        for name in ["m1_create_a_table.rs", "m2_alter_a_table.rs"] {
            assert_eq!(
                fs::read_to_string(dir.join("src").join(name)).unwrap(),
                BODY
            );
        }
        // The batch is over: no journal is left to stop the next command.
        assert!(!crate::atomic::interrupted(Path::new(&path)));
    }

    // Untagged, quoting the tag inside a longer line (as `BODY` does),
    // declared without a file, or tagged but unknown to `lib.rs`: nothing is
    // rewritten, and the models aren't even read.
    #[test]
    fn only_tagged_migrations_of_lib_are_rewritten() {
        let dir = TempDir::new();
        let path = migrations(
            &dir,
            &["m1_applied", "m3_no_file"],
            &[
                ("m1_applied.rs", BODY.to_string()),
                ("m9_not_in_lib.rs", tagged()),
            ],
        );
        let on_disk = dir.entries();

        record_all(&missing_entities(&dir), &path).unwrap();

        assert_eq!(dir.entries(), on_disk);
        let read = |name: &str| fs::read_to_string(dir.join("src").join(name)).unwrap();
        assert_eq!(read("m1_applied.rs"), BODY);
        assert_eq!(read("m9_not_in_lib.rs"), tagged());
    }

    // The tag is found wherever the developer moved it: below a header, in
    // the middle, on the last line with or without its line break, indented.
    #[test]
    fn the_tag_is_cleared_wherever_it_is() {
        let moved = [
            format!("// header\n{WAIT_MIGRATION}\n{BODY}"),
            format!("{BODY}{WAIT_MIGRATION}\n{BODY}"),
            format!("// header\n{BODY}{WAIT_MIGRATION}\n"),
            format!("// header\n{BODY}{WAIT_MIGRATION}"),
            format!("// header\n  {WAIT_MIGRATION}\t\r\n{BODY}"),
        ];
        let cleared = [
            format!("// header\n{BODY}"),
            format!("{BODY}{BODY}"),
            format!("// header\n{BODY}"),
            format!("// header\n{BODY}"),
            format!("// header\n{BODY}"),
        ];
        for (content, expected) in moved.into_iter().zip(cleared) {
            let dir = TempDir::new();
            let path = migrations(&dir, &["m1_moved"], &[("m1_moved.rs", content.clone())]);

            record_all(&entities(&dir, &[]), &path).unwrap();

            assert_eq!(
                fs::read_to_string(dir.join("src/m1_moved.rs")).unwrap(),
                expected,
                "{content:?}"
            );
        }
    }

    // No `lib.rs`: nothing to clear, and no error.
    #[test]
    fn without_a_lib_nothing_is_cleared() {
        let dir = TempDir::new();
        let path = dir.join("src").to_str().unwrap().to_string();
        record_all(&missing_entities(&dir), &path).unwrap();
        assert!(dir.entries().is_empty());
    }

    const MENUS: &str =
        r#"model! { Menu, table: "menus", pk: id => i32, { titre: text [required], } }"#;
    const PLATS: &str =
        r#"model! { Plat, table: "plats", pk: id => i32, { nom: text [required], } }"#;
    const EXTEND: &str = r#"extend! { table: "eihwaz_users", fields: { bio: text } }"#;

    /// An entities folder holding `files`.
    fn entities(dir: &TempDir, files: &[(&str, &str)]) -> String {
        let folder = dir.join("entities");
        fs::create_dir_all(&folder).unwrap();
        for (name, content) in files {
            fs::write(folder.join(name), content).unwrap();
        }
        folder.to_str().unwrap().to_string()
    }

    // The table of an applied migration gets the snapshot its model gives; a
    // model nothing was applied for gets none, or its table would never be
    // created.
    #[test]
    fn an_applied_table_gets_its_snapshot_and_no_other_does() {
        let dir = TempDir::new();
        let path = migrations(
            &dir,
            &["m20260101_000000_create_menus_table"],
            &[("m20260101_000000_create_menus_table.rs", tagged())],
        );
        let models = entities(&dir, &[("menus.rs", MENUS), ("plats.rs", PLATS)]);

        record_all(&models, &path).unwrap();

        let menus = scan_entities(&models)
            .unwrap()
            .into_iter()
            .find(|s| s.table_name == "menus")
            .unwrap();
        assert_eq!(
            fs::read_to_string(snapshot_file_path(&path, "menus")).unwrap(),
            generate_snapshot_file(&menus)
        );
        assert!(!Path::new(&snapshot_file_path(&path, "plats")).exists());
        assert_eq!(
            fs::read_to_string(dir.join("src/m20260101_000000_create_menus_table.rs")).unwrap(),
            BODY
        );
    }

    // An `extend!{}` migration writes the extension's snapshot, in its own
    // folder, and never one at the root.
    #[test]
    fn an_applied_extension_gets_its_snapshot_in_its_folder() {
        let dir = TempDir::new();
        let path = migrations(
            &dir,
            &["m20260101_000000_extend_eihwaz_users_table"],
            &[("m20260101_000000_extend_eihwaz_users_table.rs", tagged())],
        );
        let models = entities(&dir, &[("ext.rs", EXTEND)]);

        record_all(&models, &path).unwrap();

        let extension = merge_extend_schemas(scan_extend_blocks(&models).unwrap()).remove(0);
        assert_eq!(
            fs::read_to_string(extend_snapshot_file_path(&path, "eihwaz_users")).unwrap(),
            extend_snapshot_content(&extension)
        );
        assert!(!Path::new(&snapshot_file_path(&path, "eihwaz_users")).exists());
    }

    // Created then altered in the same run: one snapshot, written once.
    #[test]
    fn two_applied_migrations_of_a_table_write_one_snapshot() {
        let dir = TempDir::new();
        let path = migrations(
            &dir,
            &[
                "m20260101_000000_create_menus_table",
                "m20260102_000000_alter_menus_table",
            ],
            &[
                ("m20260101_000000_create_menus_table.rs", tagged()),
                ("m20260102_000000_alter_menus_table.rs", tagged()),
            ],
        );
        let models = entities(&dir, &[("menus.rs", MENUS)]);

        record_all(&models, &path).unwrap();

        assert!(Path::new(&snapshot_file_path(&path, "menus")).exists());
        assert!(!crate::atomic::interrupted(Path::new(&path)));
    }

    // Two tables changed in the same run: each gets its own snapshot. Only the
    // same table, of the same kind, counts once.
    #[test]
    fn two_applied_tables_each_get_their_snapshot() {
        let dir = TempDir::new();
        let path = migrations(
            &dir,
            &[
                "m20260101_000000_create_menus_table",
                "m20260101_000000_create_plats_table",
            ],
            &[
                ("m20260101_000000_create_menus_table.rs", tagged()),
                ("m20260101_000000_create_plats_table.rs", tagged()),
            ],
        );
        let models = entities(&dir, &[("menus.rs", MENUS), ("plats.rs", PLATS)]);

        record_all(&models, &path).unwrap();

        assert!(Path::new(&snapshot_file_path(&path, "menus")).exists());
        assert!(Path::new(&snapshot_file_path(&path, "plats")).exists());
    }

    // The model is gone since: the tag still goes, no snapshot is written.
    #[test]
    fn an_applied_table_without_a_model_gets_no_snapshot() {
        let dir = TempDir::new();
        let path = migrations(
            &dir,
            &["m20260101_000000_create_menus_table"],
            &[("m20260101_000000_create_menus_table.rs", tagged())],
        );
        let models = entities(&dir, &[("plats.rs", PLATS)]);

        record_all(&models, &path).unwrap();

        assert!(!Path::new(&crate::migration::snapshot_dir(&path)).exists());
        assert_eq!(
            fs::read_to_string(dir.join("src/m20260101_000000_create_menus_table.rs")).unwrap(),
            BODY
        );
    }

    // Something was applied and the models can't be read: an error, and the
    // tags stay, so the next run records it.
    #[test]
    fn unreadable_models_leave_the_tags_in_place() {
        let dir = TempDir::new();
        let path = migrations(
            &dir,
            &["m20260101_000000_create_menus_table"],
            &[("m20260101_000000_create_menus_table.rs", tagged())],
        );

        assert!(record_all(&missing_entities(&dir), &path).is_err());
        assert_eq!(
            fs::read_to_string(dir.join("src/m20260101_000000_create_menus_table.rs")).unwrap(),
            tagged()
        );
    }

    // ── The `changed_from` just applied leaves the entity file ───────────────

    const BAKERY: &str = "model! {\n    Shop,\n    table: \"bakery\",\n    changed_from: \"shop\",\n    pk: id => i32,\n    { title: text [required], }\n}\n";
    const BAKERY_CLEARED: &str = "model! {\n    Shop,\n    table: \"bakery\",\n    pk: id => i32,\n    { title: text [required], }\n}\n";

    /// A migration that renamed `shop`, still waiting.
    fn renaming() -> String {
        format!(
            "{WAIT_MIGRATION}\n{}shop\n{BODY}",
            crate::migration::RENAMED_TABLE
        )
    }

    // Applied: the directive goes from the model, the snapshot is under the
    // new name, the one of the former name is removed. One batch, no journal
    // left, and no other file in the entities folder.
    #[test]
    fn an_applied_rename_leaves_the_model_file() {
        let dir = TempDir::new();
        let path = migrations(
            &dir,
            &["m20260101_000000_alter_bakery_table"],
            &[("m20260101_000000_alter_bakery_table.rs", renaming())],
        );
        let models = entities(&dir, &[("shop.rs", BAKERY), ("plats.rs", PLATS)]);
        fs::create_dir_all(crate::migration::snapshot_dir(&path)).unwrap();
        fs::write(snapshot_file_path(&path, "shop"), snapshot_content("shop")).unwrap();

        record_all(&models, &path).unwrap();

        let read = |name: &str| fs::read_to_string(dir.join("entities").join(name)).unwrap();
        assert_eq!(read("shop.rs"), BAKERY_CLEARED);
        assert_eq!(read("plats.rs"), PLATS);
        assert!(Path::new(&snapshot_file_path(&path, "bakery")).exists());
        assert!(!Path::new(&snapshot_file_path(&path, "shop")).exists());
        assert!(!crate::atomic::interrupted(Path::new(&path)));
        let left: Vec<String> = dir
            .entries()
            .into_iter()
            .filter(|entry| entry.starts_with("entities/"))
            .collect();
        assert_eq!(left, ["entities/plats.rs", "entities/shop.rs"]);
    }

    // A directive of a table nothing was applied for stays where it is.
    #[test]
    fn a_rename_not_applied_yet_stays_in_the_model_file() {
        let dir = TempDir::new();
        let path = migrations(
            &dir,
            &["m20260101_000000_create_plats_table"],
            &[("m20260101_000000_create_plats_table.rs", tagged())],
        );
        let models = entities(&dir, &[("shop.rs", BAKERY), ("plats.rs", PLATS)]);

        record_all(&models, &path).unwrap();

        assert_eq!(
            fs::read_to_string(dir.join("entities/shop.rs")).unwrap(),
            BAKERY
        );
        assert!(Path::new(&snapshot_file_path(&path, "plats")).exists());
    }

    // The column directive of an extension goes the same way.
    #[test]
    fn an_applied_column_rename_leaves_the_extension_file() {
        let dir = TempDir::new();
        let path = migrations(
            &dir,
            &["m20260101_000000_extend_eihwaz_users_table"],
            &[("m20260101_000000_extend_eihwaz_users_table.rs", tagged())],
        );
        let models = entities(
            &dir,
            &[(
                "ext.rs",
                r#"extend! { table: "eihwaz_users", fields: { bio: text [changed_from: "about"] } }"#,
            )],
        );

        record_all(&models, &path).unwrap();

        assert_eq!(
            fs::read_to_string(dir.join("entities/ext.rs")).unwrap(),
            r#"extend! { table: "eihwaz_users", fields: { bio: text [] } }"#
        );
    }

    // The batch is one: when a snapshot can't be written, the model file
    // keeps its directive and the migration its tag.
    #[test]
    fn a_batch_that_fails_leaves_the_model_file_as_it_was() {
        let dir = TempDir::new();
        let path = migrations(
            &dir,
            &["m20260101_000000_alter_bakery_table"],
            &[("m20260101_000000_alter_bakery_table.rs", renaming())],
        );
        let models = entities(&dir, &[("shop.rs", BAKERY)]);
        // A file where the folder of the snapshots is to be.
        fs::create_dir_all(crate::migration::former_snapshot_dir(&path)).unwrap();
        fs::write(crate::migration::snapshot_dir(&path), "not a folder").unwrap();

        assert!(record_all(&models, &path).is_err());

        assert_eq!(
            fs::read_to_string(dir.join("entities/shop.rs")).unwrap(),
            BAKERY
        );
        assert_eq!(
            fs::read_to_string(dir.join("src/m20260101_000000_alter_bakery_table.rs")).unwrap(),
            renaming()
        );
        assert!(!crate::atomic::interrupted(Path::new(&path)));
    }

    // `.env` asks for SQLite, the project is compiled for PostgreSQL:
    // whatever the command, the crate is not launched.
    #[tokio::test]
    async fn an_engine_the_project_is_not_compiled_for_launches_nothing() {
        let dir = TempDir::new();
        let path = migration_crate(&dir);
        let master = || {
            BuilderMaster::new()
                .env(|key| (key == "DATABASE_URL").then(|| "sqlite::memory:".to_string()))
                .cargo(|| {
                    Ok(serde_json::json!({
                        "packages": [{ "name": "runique", "id": "runique 4.1.0" }],
                        "resolve": { "nodes": [{ "id": "runique 4.1.0", "features": ["postgres"] }] },
                    })
                    .to_string())
                })
        };

        for command in LAUNCHING {
            assert_eq!(
                master()
                    .execute(command, Some(paths(&path)))
                    .await
                    .unwrap_err()
                    .to_string(),
                tf(
                    runique_i18n::keys::cli::master::error::ENGINE_NOT_IN_FEATURES,
                    &["SQLite", "postgres", "SQLite", "sqlite"]
                ),
                "{command:?}"
            );
        }
    }

    // ── Tables that go, extensions, and the snapshots that follow an enum ────

    const DROP_MENUS: &str = "m20260101_000000_drop_menus_table";
    const CREATE_MENUS: &str = "m20260102_000000_create_menus_table";
    const CREATE_PLATS: &str = "m20260102_000000_create_plats_table";

    /// `files` made, and an old snapshot of `table`; the snapshots folder.
    /// The snapshot of `table`, as Runique writes it: a table without
    /// column.
    fn snapshot_content(table: &str) -> String {
        generate_snapshot_file(&sample_table(table))
    }

    /// The snapshot of the extension of `table`, as Runique writes it.
    fn extension_content(table: &str) -> String {
        extend_snapshot_content(&sample_table(table))
    }

    fn old_snapshot(path: &str, table: &str) {
        fs::create_dir_all(crate::migration::snapshot_dir(path)).unwrap();
        fs::write(snapshot_file_path(path, table), snapshot_content(table)).unwrap();
    }

    // A drop applied takes the snapshot of its table: the one of another
    // table stays, and the one of a table created in the same run is written.
    #[test]
    fn an_applied_drop_removes_the_snapshot_of_its_table_only() {
        let dir = TempDir::new();
        let path = migrations(
            &dir,
            &[DROP_MENUS, CREATE_PLATS],
            &[
                (&format!("{DROP_MENUS}.rs"), tagged()),
                (&format!("{CREATE_PLATS}.rs"), tagged()),
            ],
        );
        old_snapshot(&path, "menus");
        fs::write(
            snapshot_file_path(&path, "other"),
            snapshot_content("other"),
        )
        .unwrap();
        let models = entities(&dir, &[("plats.rs", PLATS)]);

        record_all(&models, &path).unwrap();

        assert!(!Path::new(&snapshot_file_path(&path, "menus")).exists());
        assert_eq!(
            fs::read_to_string(snapshot_file_path(&path, "other")).unwrap(),
            snapshot_content("other")
        );
        assert!(Path::new(&snapshot_file_path(&path, "plats")).exists());
    }

    // The drop was applied by an earlier run (its tag is gone): the snapshot
    // that is there now belongs to a table created since.
    #[test]
    fn a_drop_that_is_not_waiting_removes_nothing() {
        let dir = TempDir::new();
        let path = migrations(
            &dir,
            &[DROP_MENUS],
            &[(&format!("{DROP_MENUS}.rs"), BODY.to_string())],
        );
        old_snapshot(&path, "menus");

        record_all(&missing_entities(&dir), &path).unwrap();

        assert_eq!(
            fs::read_to_string(snapshot_file_path(&path, "menus")).unwrap(),
            snapshot_content("menus")
        );
    }

    // The snapshot is already gone (removed by hand): nothing to take away,
    // nothing to read either, and no folder made for it.
    #[test]
    fn an_applied_drop_without_a_snapshot_is_not_an_error() {
        let dir = TempDir::new();
        let path = migrations(
            &dir,
            &[DROP_MENUS],
            &[(&format!("{DROP_MENUS}.rs"), tagged())],
        );

        record_all(&missing_entities(&dir), &path).unwrap();

        assert!(!Path::new(&crate::migration::snapshot_dir(&path)).exists());
        assert_eq!(
            fs::read_to_string(dir.join("src").join(format!("{DROP_MENUS}.rs"))).unwrap(),
            BODY
        );
    }

    // Dropped and created in the same run: the last of the two migrations says
    // whether the table is there, and so whether it has a snapshot.
    #[test]
    fn the_last_migration_of_a_table_says_whether_it_keeps_a_snapshot() {
        for (order, kept) in [
            ([DROP_MENUS, CREATE_MENUS], true),
            ([CREATE_MENUS, DROP_MENUS], false),
        ] {
            let dir = TempDir::new();
            let path = migrations(
                &dir,
                &order,
                &[
                    (&format!("{DROP_MENUS}.rs"), tagged()),
                    (&format!("{CREATE_MENUS}.rs"), tagged()),
                ],
            );
            old_snapshot(&path, "menus");
            let models = entities(&dir, &[("menus.rs", MENUS)]);

            record_all(&models, &path).unwrap();

            assert_eq!(
                Path::new(&snapshot_file_path(&path, "menus")).exists(),
                kept,
                "{order:?}"
            );
        }
    }

    // The extension of a table is not the table: dropping the table doesn't
    // keep the extension from being recorded.
    #[test]
    fn an_extension_is_recorded_though_a_table_of_its_name_was_dropped() {
        let dir = TempDir::new();
        let (drop, extend) = (
            "m20260101_000000_drop_eihwaz_users_table",
            "m20260102_000000_extend_eihwaz_users_table",
        );
        let path = migrations(
            &dir,
            &[drop, extend],
            &[
                (&format!("{drop}.rs"), tagged()),
                (&format!("{extend}.rs"), tagged()),
            ],
        );
        old_snapshot(&path, "eihwaz_users");
        let models = entities(
            &dir,
            &[(
                "ext.rs",
                r#"extend! { table: "eihwaz_users", fields: { bio: text } }"#,
            )],
        );

        record_all(&models, &path).unwrap();

        assert!(!Path::new(&snapshot_file_path(&path, "eihwaz_users")).exists());
        let extension = merge_extend_schemas(scan_extend_blocks(&models).unwrap()).remove(0);
        assert_eq!(
            fs::read_to_string(extend_snapshot_file_path(&path, "eihwaz_users")).unwrap(),
            extend_snapshot_content(&extension)
        );
    }

    // A block with no field left: its snapshot goes, when there is one; when
    // there is none, nothing happens.
    #[test]
    fn an_extension_left_without_a_field_loses_its_snapshot() {
        let module = "m20260101_000000_extend_eihwaz_users_table";
        let emptied = r#"extend! { table: "eihwaz_users", fields: { } }"#;
        for present in [true, false] {
            let dir = TempDir::new();
            let path = migrations(&dir, &[module], &[(&format!("{module}.rs"), tagged())]);
            let models = entities(&dir, &[("ext.rs", emptied)]);
            if present {
                let snapshot = extend_snapshot_file_path(&path, "eihwaz_users");
                fs::create_dir_all(Path::new(&snapshot).parent().unwrap()).unwrap();
                fs::write(&snapshot, extension_content("eihwaz_users")).unwrap();
            }

            record_all(&models, &path).unwrap();

            assert!(
                !Path::new(&extend_snapshot_file_path(&path, "eihwaz_users")).exists(),
                "{present}"
            );
            assert_eq!(
                fs::read_to_string(dir.join("src").join(format!("{module}.rs"))).unwrap(),
                BODY
            );
        }
    }

    // An extension whose block is gone altogether, not only emptied: its
    // snapshot goes too, and no new one is written in its place.
    #[test]
    fn an_extension_whose_block_is_gone_loses_its_snapshot() {
        let module = "m20260101_000000_extend_eihwaz_users_table";
        let dir = TempDir::new();
        let path = migrations(&dir, &[module], &[(&format!("{module}.rs"), tagged())]);
        let models = entities(&dir, &[("menu.rs", MENUS)]);
        let snapshot = extend_snapshot_file_path(&path, "eihwaz_users");
        fs::create_dir_all(Path::new(&snapshot).parent().unwrap()).unwrap();
        fs::write(&snapshot, extension_content("eihwaz_users")).unwrap();

        record_all(&models, &path).unwrap();

        assert!(!Path::new(&snapshot).exists());
        assert_eq!(
            fs::read_to_string(dir.join("src").join(format!("{module}.rs"))).unwrap(),
            BODY
        );
    }

    // The former name of a renamed table goes only when the rename is the one
    // applied now.
    #[test]
    fn the_former_snapshot_of_a_rename_goes_only_with_the_migration_that_applies_it() {
        let module = "m20260101_000000_alter_bakery_table";
        for (content, kept) in [
            (renaming(), false),
            (
                renaming().replacen(&format!("{WAIT_MIGRATION}\n"), "", 1),
                true,
            ),
        ] {
            let dir = TempDir::new();
            let path = migrations(&dir, &[module], &[(&format!("{module}.rs"), content)]);
            old_snapshot(&path, "shop");
            let models = entities(&dir, &[("shop.rs", BAKERY)]);

            record_all(&models, &path).unwrap();

            assert_eq!(Path::new(&snapshot_file_path(&path, "shop")).exists(), kept);
        }
    }

    const BOOKS: &str = r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Policier] },
        { title: text [required], genre: choice [enum(Genre), required], kind: choice [enum(Genre), nullable] } }"#;
    const STATUT: &str = r#"extend! { table: "eihwaz_users", enums: { Statut: [Actif, Inactif] },
        fields: { statut: choice [enum(Statut), nullable] } }"#;
    const ALTER_GENRE: &str = "m20260103_000000_alter_genre_enum";
    const ALTER_STATUT: &str = "m20260103_000000_alter_statut_enum";

    fn snapshot_of_books(values: &str) -> String {
        let model = BOOKS.replace("[Roman, Policier]", values);
        generate_snapshot_file(
            &crate::migration::parse_model_from_source(&model)
                .unwrap()
                .unwrap()
                .schema,
        )
    }

    /// The values `table` records for `column`.
    fn recorded_values(path: &str, table: &str, column: &str) -> Vec<String> {
        snapshot::parse_create_file(&snapshot_file_path(path, table))
            .unwrap()
            .columns
            .into_iter()
            .find(|found| found.name == column)
            .unwrap()
            .enum_string_values
    }

    // Every column of a table that holds the enum follows it: the snapshot is
    // read, corrected where the enum is, and written back; a table with no
    // snapshot gets none.
    #[test]
    fn an_applied_enum_is_followed_by_every_column_that_holds_it() {
        let dir = TempDir::new();
        let path = migrations(
            &dir,
            &[ALTER_GENRE],
            &[(&format!("{ALTER_GENRE}.rs"), tagged())],
        );
        fs::create_dir_all(crate::migration::snapshot_dir(&path)).unwrap();
        fs::write(
            snapshot_file_path(&path, "books"),
            snapshot_of_books("[Roman, Policier]"),
        )
        .unwrap();
        let models = entities(
            &dir,
            &[(
                "book.rs",
                &BOOKS.replace("[Roman, Policier]", "[Novel, Policier]"),
            )],
        );

        record_all(&models, &path).unwrap();

        for column in ["genre", "kind"] {
            assert_eq!(
                recorded_values(&path, "books", column),
                ["Novel", "Policier"],
                "{column}"
            );
        }
        assert!(!Path::new(&snapshot_file_path(&path, "books_genres")).exists());
    }

    // A table with no snapshot: nothing to correct, no snapshot invented.
    #[test]
    fn an_applied_enum_of_a_table_without_a_snapshot_writes_none() {
        let dir = TempDir::new();
        let path = migrations(
            &dir,
            &[ALTER_GENRE],
            &[(&format!("{ALTER_GENRE}.rs"), tagged())],
        );
        let models = entities(&dir, &[("book.rs", BOOKS)]);

        record_all(&models, &path).unwrap();

        assert!(!Path::new(&snapshot_file_path(&path, "books")).exists());
        // No snapshot of a table holds it: it goes with the last that did.
        assert!(!Path::new(&enum_snapshot_file_path(&path, "genre")).exists());
    }

    // The snapshot of an extension follows the enum too. One that doesn't
    // record lengths is written again from its block, whole (Sébastien,
    // 2026-12-03): the values are the block's either way.
    #[test]
    fn an_applied_enum_is_followed_by_the_extension_that_holds_it() {
        for lengths in [true, false] {
            let expected = vec!["Actif", "Inactif"];
            let dir = TempDir::new();
            let path = migrations(
                &dir,
                &[ALTER_STATUT],
                &[(&format!("{ALTER_STATUT}.rs"), tagged())],
            );
            let models = entities(&dir, &[("ext.rs", STATUT)]);
            let old_models = dir.join("old_entities");
            fs::create_dir_all(&old_models).unwrap();
            fs::write(
                old_models.join("ext.rs"),
                STATUT.replace("[Actif, Inactif]", "[Actif]"),
            )
            .unwrap();
            let old =
                merge_extend_schemas(scan_extend_blocks(old_models.to_str().unwrap()).unwrap())
                    .remove(0);
            let mut content = extend_snapshot_content(&old);
            if !lengths {
                content = without_marker(&content, crate::migration::SNAPSHOT_LENGTHS_MARKER);
            }
            fs::create_dir_all(crate::migration::extend_snapshot_dir(&path)).unwrap();
            fs::write(extend_snapshot_file_path(&path, "eihwaz_users"), &content).unwrap();

            record_all(&models, &path).unwrap();

            let read =
                snapshot::parse_create_file(&extend_snapshot_file_path(&path, "eihwaz_users"))
                    .unwrap();
            let values = &read
                .columns
                .iter()
                .find(|c| c.name == "statut")
                .unwrap()
                .enum_string_values;
            assert_eq!(values, &expected, "{lengths}");
            let written =
                fs::read_to_string(extend_snapshot_file_path(&path, "eihwaz_users")).unwrap();
            assert!(
                written.starts_with(crate::migration::SNAPSHOT_LENGTHS_MARKER),
                "{lengths}: {written}"
            );
        }
    }

    // A table with a migration of its own in the run has its snapshot written
    // from its model; a table dropped in the run has none at all. The
    // enum doesn't write them a second time.
    #[test]
    fn a_table_rewritten_or_dropped_in_the_run_is_not_followed() {
        let dir = TempDir::new();
        let (create, drop) = (
            "m20260102_000000_create_books_table",
            "m20260102_000000_drop_books_table",
        );
        for (module, table_kept) in [(create, true), (drop, false)] {
            let path = migrations(
                &dir,
                &[ALTER_GENRE, module],
                &[
                    (&format!("{ALTER_GENRE}.rs"), tagged()),
                    (&format!("{module}.rs"), tagged()),
                ],
            );
            fs::create_dir_all(crate::migration::snapshot_dir(&path)).unwrap();
            fs::write(
                snapshot_file_path(&path, "books"),
                snapshot_of_books("[Roman, Policier]"),
            )
            .unwrap();
            let model = BOOKS.replace("[Roman, Policier]", "[Novel, Policier]");
            let models = entities(&dir, &[("book.rs", &model)]);

            record_all(&models, &path).unwrap();

            assert_eq!(
                Path::new(&snapshot_file_path(&path, "books")).exists(),
                table_kept
            );
            if table_kept {
                let schema = crate::migration::parse_model_from_source(&model)
                    .unwrap()
                    .unwrap()
                    .schema;
                assert_eq!(
                    fs::read_to_string(snapshot_file_path(&path, "books")).unwrap(),
                    generate_snapshot_file(&schema)
                );
            }
            fs::remove_dir_all(dir.join("src")).unwrap();
        }
    }

    // ── The enums no table holds any more ────────────────────────────────────

    fn enum_snapshot(path: &str, name: &str) {
        let found = ParsedEnum {
            name: name.to_string(),
            values: vec!["A".to_string()],
            places: Vec::new(),
            changes: Vec::new(),
        };
        fs::create_dir_all(
            Path::new(&enum_snapshot_file_path(path, name))
                .parent()
                .unwrap(),
        )
        .unwrap();
        fs::write(
            enum_snapshot_file_path(path, name),
            generate_enum_snapshot_file(&found),
        )
        .unwrap();
    }

    // An enum held by the snapshot of a table, or of an extension, stays;
    // the one nothing holds goes. Without any enum snapshot, nothing is read
    // and nothing happens.
    #[test]
    fn only_an_enum_no_snapshot_holds_loses_its_own() {
        let dir = TempDir::new();
        let path = migrations(&dir, &[], &[]);
        drop_unused(&path).unwrap();
        assert!(!Path::new(&crate::migration::snapshot_dir(&path)).exists());

        for name in ["genre", "statut", "size"] {
            enum_snapshot(&path, name);
        }
        fs::create_dir_all(crate::migration::snapshot_dir(&path)).unwrap();
        fs::write(
            snapshot_file_path(&path, "books"),
            snapshot_of_books("[Roman, Policier]"),
        )
        .unwrap();
        let extension = merge_extend_schemas(
            scan_extend_blocks(&entities(&dir, &[("ext.rs", STATUT)])).unwrap(),
        )
        .remove(0);
        fs::create_dir_all(crate::migration::extend_snapshot_dir(&path)).unwrap();
        fs::write(
            extend_snapshot_file_path(&path, "eihwaz_users"),
            extend_snapshot_content(&extension),
        )
        .unwrap();

        drop_unused(&path).unwrap();

        let exists = |name: &str| Path::new(&enum_snapshot_file_path(&path, name)).exists();
        assert!(exists("genre"));
        assert!(exists("statut"));
        assert!(!exists("size"));
        assert!(!crate::atomic::interrupted(Path::new(&path)));
    }

    // ── The table snapshots of the former folder, moved into `tables/` ───────

    /// The snapshot of `table` as the former folder holds it.
    fn former_snapshot(path: &str, table: &str, content: &str) {
        let folder = crate::migration::former_snapshot_dir(path);
        fs::create_dir_all(&folder).unwrap();
        fs::write(format!("{folder}/{table}.rs"), content).unwrap();
    }

    fn former_exists(path: &str, table: &str) -> bool {
        Path::new(&format!(
            "{}/{table}.rs",
            crate::migration::former_snapshot_dir(path)
        ))
        .exists()
    }

    fn in_folder(path: &str, folder: &str) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(Path::new(path).join(folder))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    // A run with nothing to finish moves them all, as they were written; the
    // former folder keeps its folders and what isn't a snapshot.
    #[test]
    fn the_snapshots_of_the_former_folder_move_into_tables_unchanged() {
        let dir = TempDir::new();
        let path = migrations(&dir, &[], &[]);
        for table in ["menus", "plats"] {
            former_snapshot(&path, table, &snapshot_content(table));
        }
        fs::write(dir.join("src/snapshots/notes.md"), "the developer's").unwrap();

        let recorded = record_all(&missing_entities(&dir), &path).unwrap();

        assert_eq!(recorded, Recorded::default());
        assert_eq!(
            in_folder(&path, "snapshots/tables"),
            ["menus.rs", "plats.rs"]
        );
        assert_eq!(in_folder(&path, "snapshots"), ["notes.md", "tables"]);
        assert_eq!(
            fs::read_to_string(snapshot_file_path(&path, "menus")).unwrap(),
            snapshot_content("menus")
        );
        assert!(!crate::atomic::interrupted(Path::new(&path)));
    }

    // `tables/` holds the table already: its snapshot stays, the former one
    // goes; the one alone still moves. The read found each table once, from
    // `tables/`, before as after.
    #[test]
    fn a_table_tables_holds_already_keeps_its_snapshot() {
        let dir = TempDir::new();
        let path = migrations(&dir, &[], &[]);
        for table in ["menus", "plats"] {
            former_snapshot(&path, table, &snapshot_content(table));
        }
        let kept = format!("// kept\n{}", snapshot_content("menus"));
        old_snapshot(&path, "menus");
        fs::write(snapshot_file_path(&path, "menus"), &kept).unwrap();
        let tables = |path: &str| -> Vec<String> {
            let mut names: Vec<String> = snapshot::read_all(path)
                .unwrap()
                .into_iter()
                .map(|schema| schema.table_name)
                .collect();
            names.sort();
            names
        };
        assert_eq!(tables(&path), ["menus", "plats"]);

        record_all(&missing_entities(&dir), &path).unwrap();

        assert_eq!(tables(&path), ["menus", "plats"]);
        assert_eq!(
            in_folder(&path, "snapshots/tables"),
            ["menus.rs", "plats.rs"]
        );
        assert_eq!(in_folder(&path, "snapshots"), ["tables"]);
        assert_eq!(
            fs::read_to_string(snapshot_file_path(&path, "menus")).unwrap(),
            kept
        );
    }

    // One that can't be read stops the run: nothing moves, not even the
    // others.
    #[test]
    fn a_former_snapshot_that_cannot_be_read_moves_nothing() {
        let dir = TempDir::new();
        let path = migrations(&dir, &[], &[]);
        former_snapshot(&path, "menus", &snapshot_content("menus"));
        former_snapshot(&path, "broken", "not rust {");

        let error = record_all(&missing_entities(&dir), &path)
            .unwrap_err()
            .to_string();

        assert!(error.contains("broken.rs"), "{error}");
        assert_eq!(in_folder(&path, "snapshots"), ["broken.rs", "menus.rs"]);
    }

    // A drop applied takes the former snapshot of its table; the table
    // created in the same run is written in `tables/`, and the other one
    // moves there.
    #[test]
    fn an_applied_drop_takes_the_former_snapshot_of_its_table() {
        let dir = TempDir::new();
        let path = migrations(
            &dir,
            &[DROP_MENUS, CREATE_PLATS],
            &[
                (&format!("{DROP_MENUS}.rs"), tagged()),
                (&format!("{CREATE_PLATS}.rs"), tagged()),
            ],
        );
        for table in ["menus", "other"] {
            former_snapshot(&path, table, &snapshot_content(table));
        }
        let models = entities(&dir, &[("plats.rs", PLATS)]);

        record_all(&models, &path).unwrap();

        assert!(!former_exists(&path, "menus"));
        assert!(!Path::new(&snapshot_file_path(&path, "menus")).exists());
        assert_eq!(
            in_folder(&path, "snapshots/tables"),
            ["other.rs", "plats.rs"]
        );
        assert_eq!(in_folder(&path, "snapshots"), ["tables"]);
    }

    // A table of the former folder that holds an applied enum: its snapshot
    // is read where it is, corrected, and written in `tables/`; the enum
    // keeps its own snapshot, held by it.
    #[test]
    fn an_applied_enum_follows_a_former_snapshot_into_tables() {
        let dir = TempDir::new();
        let path = migrations(
            &dir,
            &[ALTER_GENRE],
            &[(&format!("{ALTER_GENRE}.rs"), tagged())],
        );
        former_snapshot(&path, "books", &snapshot_of_books("[Roman, Policier]"));
        let models = entities(
            &dir,
            &[(
                "book.rs",
                &BOOKS.replace("[Roman, Policier]", "[Novel, Policier]"),
            )],
        );

        record_all(&models, &path).unwrap();

        assert!(!former_exists(&path, "books"));
        for column in ["genre", "kind"] {
            assert_eq!(
                recorded_values(&path, "books", column),
                ["Novel", "Policier"],
                "{column}"
            );
        }
        assert!(Path::new(&enum_snapshot_file_path(&path, "genre")).exists());
    }
}
