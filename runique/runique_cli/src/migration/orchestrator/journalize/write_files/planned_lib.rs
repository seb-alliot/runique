use std::fs;

use anyhow::Result;

use crate::migration::utils::lib_file::*;

/// The `lib.rs` once `dropped` modules are taken out, `modules` registered
/// and the framework's migrations put first, or `None` when there is nothing
/// to write: no `lib.rs` and no module to register, or a `lib.rs` already as
/// it should be. Reads, never writes. `makemigrations` takes no module out:
/// it never writes over a migration; `migration down` will (morceau 12).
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

#[cfg(test)]
mod tests {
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

    // Without a `lib.rs` the whole file is planned: the prelude, the
    // migrator, the framework's migrations once, then each module in the
    // order given, its `mod` and its entry. With one, the modules are added
    // to what it holds. A module given twice is registered once.
    #[test]
    fn modules_are_registered_once_in_the_order_given() {
        let modules = [
            "m20260101_000000_create_shop_table".to_string(),
            "m20260101_000001_create_item_table".to_string(),
            "m20260101_000000_create_shop_table".to_string(),
        ];
        for existing in [None, Some(OLD_LIB)] {
            let dir = TempDir::new();
            let path = migrations(&dir, existing);

            let planned = planned_lib(&path, &modules, &[]).unwrap().unwrap();

            assert!(planned.contains("use sea_orm_migration::prelude::*;"));
            assert!(planned.contains("pub struct Migrator;"));
            assert!(planned.contains("impl MigratorTrait for Migrator"));
            for module in &modules[..2] {
                assert_eq!(
                    planned.matches(&format!("mod {module};")).count(),
                    1,
                    "{planned}"
                );
                assert_eq!(
                    planned
                        .matches(&format!("Box::new({module}::Migration)"))
                        .count(),
                    1,
                    "{planned}"
                );
            }
            assert!(
                planned.find(&format!("Box::new({}::Migration)", modules[0]))
                    < planned.find(&format!("Box::new({}::Migration)", modules[1])),
                "{planned}"
            );
            assert_eq!(
                planned
                    .matches("migrations_table::EihwazUsersMigration")
                    .count(),
                1,
                "{planned}"
            );
            // What the `lib.rs` already held stays.
            assert_eq!(
                planned.contains("m20250101_000000_create_old_table::Migration"),
                existing.is_some(),
                "{planned}"
            );
            // Planned again over itself, nothing is left to write.
            fs::write(lib_path(&path), &planned).unwrap();
            assert!(planned_lib(&path, &modules, &[]).unwrap().is_none());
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
