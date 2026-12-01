//! The migration crate's `lib.rs` as `makemigrations` plans it; its reader
//! is shared (`utils::lib_file`).
use crate::migration::utils::lib_file::*;
use anyhow::Result;
use std::{fs, path::Path};

/// `module_name` must be in SeaORM format: `m{timestamp}_create_{table}_table`
pub fn update_migration_lib(migrations_path: &str, module_name: &str) -> Result<()> {
    let lib = lib_path(migrations_path);
    let box_entry = format!("Box::new({}::Migration)", module_name);

    let mut state = if Path::new(&lib).exists() {
        parse_lib_state(&fs::read_to_string(&lib)?)
    } else {
        LibState::default()
    };

    // Runs whether `lib.rs` pre-existed or not: `sea-orm-cli migrate init` always
    // leaves this exact placeholder wired in (its `up()`/`down()` are both a bare
    // `todo!()`, which panics the first time any migration actually runs).
    strip_sea_orm_cli_placeholder_file(migrations_path);

    if state.mods.contains(&module_name.to_string()) {
        return Ok(());
    }
    state.mods.push(module_name.to_string());
    state
        .entries
        .retain(|e| !e.contains(SEA_ORM_CLI_PLACEHOLDER_MODULE));
    state.entries.push(box_entry);

    fs::write(&lib, render_lib(&state))?;
    Ok(())
}

/// The `lib.rs` once `dropped` modules are taken out, `modules` registered
/// and the framework's migrations put first, or `None` when there is nothing
/// to write: no `lib.rs` and no module to register, or a `lib.rs` already as
/// it should be. Reads, never writes.
pub(crate) fn planned_lib(
    migrations_path: &str,
    modules: &[String],
    dropped: &[String],
) -> Result<Option<String>> {
    let current = match fs::read_to_string(lib_path(migrations_path)) {
        Ok(content) => Some(content),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(error.into()),
    };
    if current.is_none() && modules.is_empty() {
        return Ok(None);
    }
    let mut state = current.as_deref().map(parse_lib_state).unwrap_or_default();
    for module_name in dropped {
        let entry = format!("Box::new({module_name}::Migration)");
        state.mods.retain(|m| m != module_name);
        state.entries.retain(|e| *e != entry);
    }
    for module_name in modules {
        if !state.mods.contains(module_name) {
            state.mods.push(module_name.clone());
            state
                .entries
                .push(format!("Box::new({module_name}::Migration)"));
        }
    }
    position_framework_migrations(&mut state);
    let planned = render_lib(&state);
    Ok((current.as_deref() != Some(planned.as_str())).then_some(planned))
}

/// Deletes the `sea-orm-cli migrate init` placeholder migration file, if present.
pub(crate) fn strip_sea_orm_cli_placeholder_file(migrations_path: &str) {
    let placeholder_file = format!("{}/{}.rs", migrations_path, SEA_ORM_CLI_PLACEHOLDER_MODULE);
    if Path::new(&placeholder_file).exists() {
        let _ = fs::remove_file(&placeholder_file);
    }
}

/// Puts the framework migrations (`eihwaz_users`, sessions, admin tables,
/// reset tokens) at the top of `lib.rs`, before the app's own.
///
/// - Adds `use runique::prelude::migrations_table;` if missing
/// - Drops app migrations that would recreate a framework table
/// - No effect when `lib.rs` doesn't exist yet
pub fn ensure_admin_migration_positioned(migrations_path: &str) -> Result<()> {
    let lib_file = lib_path(migrations_path);

    if !Path::new(&lib_file).exists() {
        return Ok(());
    }

    let content = fs::read_to_string(&lib_file)?;
    strip_sea_orm_cli_placeholder_file(migrations_path);
    let mut state = parse_lib_state(&content);
    position_framework_migrations(&mut state);

    let result = render_lib(&state);
    if result != content {
        fs::write(&lib_file, &result)?;
    }

    Ok(())
}

#[cfg(test)]
mod planned_lib_tests {
    use super::*;
    use crate::atomic::tests::TempDir;

    const OLD_LIB: &str = "use sea_orm_migration::prelude::*;
mod m20250101_000000_create_old_table;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![Box::new(m20250101_000000_create_old_table::Migration)]
    }
}
";

    /// A `migration/src` folder holding `lib`, when given.
    fn migrations(dir: &TempDir, lib: Option<&str>) -> String {
        let src = dir.join("src");
        fs::create_dir_all(&src).unwrap();
        let path = src.to_str().unwrap().to_string();
        if let Some(content) = lib {
            fs::write(lib_path(&path), content).unwrap();
        }
        path
    }

    #[test]
    fn nothing_is_planned_without_a_lib_and_without_a_module() {
        let dir = TempDir::new();
        let path = migrations(&dir, None);

        assert!(planned_lib(&path, &[], &[]).unwrap().is_none());
    }

    #[test]
    fn a_lib_already_as_it_should_be_is_left_alone() {
        let dir = TempDir::new();
        let path = migrations(&dir, Some(&initial_lib()));

        assert!(planned_lib(&path, &[], &[]).unwrap().is_none());
    }

    #[test]
    fn a_lib_without_the_framework_migrations_is_planned_even_without_a_module() {
        let dir = TempDir::new();
        let path = migrations(&dir, Some(OLD_LIB));

        let planned = planned_lib(&path, &[], &[]).unwrap().unwrap();

        assert!(planned.contains("migrations_table::EihwazUsersMigration"));
        assert!(planned.contains("m20250101_000000_create_old_table::Migration"));
    }

    // Planning reads only: the file on disk is the one from before.
    #[test]
    fn planning_writes_nothing() {
        let dir = TempDir::new();
        let path = migrations(&dir, Some(OLD_LIB));

        planned_lib(
            &path,
            &["m20260101_000000_create_shop_table".to_string()],
            &[],
        )
        .unwrap();

        assert_eq!(fs::read_to_string(lib_path(&path)).unwrap(), OLD_LIB);
        assert_eq!(dir.entries(), ["src", "src/lib.rs"]);
    }

    // The single write must give the very file the step-by-step writes gave,
    // whether `lib.rs` existed or not, and with a module registered twice.
    #[test]
    fn the_planned_lib_is_what_the_step_by_step_writes_produce() {
        let modules = [
            "m20260101_000000_create_shop_table".to_string(),
            "m20260101_000001_create_item_table".to_string(),
            "m20260101_000000_create_shop_table".to_string(),
        ];
        for existing in [None, Some(OLD_LIB)] {
            let dir = TempDir::new();
            let path = migrations(&dir, existing);

            let planned = planned_lib(&path, &modules, &[]).unwrap().unwrap();

            for module_name in &modules {
                update_migration_lib(&path, module_name).unwrap();
            }
            ensure_admin_migration_positioned(&path).unwrap();
            assert_eq!(planned, fs::read_to_string(lib_path(&path)).unwrap());
        }
    }

    // A `lib.rs` that is there but can't be read (a directory by that name)
    // is an error, never taken for a missing one: a new `lib.rs` would
    // otherwise be planned over it.
    #[test]
    fn a_lib_that_cannot_be_read_is_not_taken_for_a_missing_one() {
        let dir = TempDir::new();
        let path = migrations(&dir, None);
        fs::create_dir(lib_path(&path)).unwrap();

        assert!(planned_lib(&path, &[], &[]).is_err());
        assert!(planned_lib(&path, &["m1_create_shop_table".to_string()], &[]).is_err());
    }

    // A dropped module leaves with its entry, and only it; one that is both
    // dropped and registered again ends up registered, last.
    #[test]
    fn a_dropped_module_leaves_lib_with_its_entry() {
        let dir = TempDir::new();
        let path = migrations(&dir, Some(&initial_lib()));
        let (shop, menu) = (
            "m20260101_000000_create_shop_table".to_string(),
            "m20260101_000000_create_menu_table".to_string(),
        );
        let both = planned_lib(&path, &[shop.clone(), menu.clone()], &[])
            .unwrap()
            .unwrap();
        fs::write(lib_path(&path), &both).unwrap();

        let without_shop = planned_lib(&path, &[], std::slice::from_ref(&shop))
            .unwrap()
            .unwrap();
        assert!(
            !without_shop.contains("create_shop_table"),
            "{without_shop}"
        );
        assert_eq!(without_shop.matches("create_menu_table").count(), 2);
        assert!(without_shop.contains("migrations_table::EihwazUsersMigration"));

        // Dropping a module `lib.rs` doesn't hold changes nothing.
        let unknown = "m1_unknown".to_string();
        assert!(planned_lib(&path, &[], &[unknown]).unwrap().is_none());

        let moved = planned_lib(
            &path,
            std::slice::from_ref(&shop),
            std::slice::from_ref(&shop),
        )
        .unwrap()
        .unwrap();
        assert!(
            moved
                .find("mod m20260101_000000_create_menu_table")
                .unwrap()
                < moved
                    .find("mod m20260101_000000_create_shop_table")
                    .unwrap(),
            "{moved}"
        );
        assert_eq!(moved.matches("create_shop_table").count(), 2);
    }
}
