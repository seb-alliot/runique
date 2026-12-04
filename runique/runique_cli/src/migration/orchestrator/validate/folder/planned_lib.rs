use crate::migration::utils::lib_file::*;

/// The `lib.rs` once `dropped` modules are taken out, `modules` registered
/// and the framework's migrations put first, or `None` when there is nothing
/// to write: no `lib.rs` (`current`) and no module to register, or a
/// `lib.rs` already as it should be. Works on what the read read, never on
/// the disk. `makemigrations` takes no module out: it never writes over a
/// migration; `migration down` will (morceau 12).
pub(crate) fn planned_lib(
    current: Option<&str>,
    modules: &[String],
    dropped: &[String],
) -> Option<String> {
    if current.is_none() && modules.is_empty() {
        return None;
    }
    let mut state = current.map(parse_lib_state).unwrap_or_default();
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
    (current != Some(planned.as_str())).then_some(planned)
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn nothing_is_planned_without_a_lib_and_without_a_module() {
        assert!(planned_lib(None, &[], &[]).is_none());
    }

    #[test]
    fn a_lib_already_as_it_should_be_is_left_alone() {
        assert!(planned_lib(Some(&initial_lib()), &[], &[]).is_none());
    }

    #[test]
    fn a_lib_without_the_framework_migrations_is_planned_even_without_a_module() {
        let planned = planned_lib(Some(OLD_LIB), &[], &[]).unwrap();

        assert!(planned.contains("migrations_table::EihwazUsersMigration"));
        assert!(planned.contains("m20250101_000000_create_old_table::Migration"));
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
            let planned = planned_lib(existing, &modules, &[]).unwrap();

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
            assert!(planned_lib(Some(&planned), &modules, &[]).is_none());
        }
    }

    // A dropped module leaves with its entry, and only it; one that is both
    // dropped and registered again ends up registered, last.
    #[test]
    fn a_dropped_module_leaves_lib_with_its_entry() {
        let (shop, menu) = (
            "m20260101_000000_create_shop_table".to_string(),
            "m20260101_000000_create_menu_table".to_string(),
        );
        let both = planned_lib(Some(&initial_lib()), &[shop.clone(), menu.clone()], &[]).unwrap();

        let without_shop = planned_lib(Some(&both), &[], std::slice::from_ref(&shop)).unwrap();
        assert!(
            !without_shop.contains("create_shop_table"),
            "{without_shop}"
        );
        assert_eq!(without_shop.matches("create_menu_table").count(), 2);
        assert!(without_shop.contains("migrations_table::EihwazUsersMigration"));

        // Dropping a module `lib.rs` doesn't hold changes nothing.
        let unknown = "m1_unknown".to_string();
        assert!(planned_lib(Some(&both), &[], &[unknown]).is_none());

        let moved = planned_lib(
            Some(&both),
            std::slice::from_ref(&shop),
            std::slice::from_ref(&shop),
        )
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
