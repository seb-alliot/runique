use crate::migration::utils::action_and_name;

/// The table a generated migration module drops; `None` for any other module.
pub fn dropped_table(module: &str) -> Option<&str> {
    action_and_name(module, "table")?.strip_prefix("drop_")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{
        migration_target, seaorm_alter_module_name, seaorm_create_module_name,
        seaorm_drop_file_path, seaorm_drop_module_name, seaorm_extend_module_name,
    };

    const BASE: &str = "/project/migration/src";
    const TABLE: &str = "eihwaz_users";
    const TS: &str = "20250218_143000";

    #[test]
    fn a_drop_module_names_its_table() {
        let module = seaorm_drop_module_name(TS, "menu_du_jour");
        assert_eq!(module, "m20250218_143000_drop_menu_du_jour_table");
        assert!(
            seaorm_drop_file_path(BASE, TS, "menu_du_jour").ends_with(&format!("/{module}.rs"))
        );
        // Same table as its creation: the two follow each other in a chain.
        assert_eq!(migration_target(&module), Some((false, "menu_du_jour")));
        assert_eq!(dropped_table(&module), Some("menu_du_jour"));
    }

    #[test]
    fn only_a_drop_module_drops_a_table() {
        for module in [
            seaorm_create_module_name(TS, "menus"),
            seaorm_alter_module_name(TS, "menus"),
            seaorm_extend_module_name(TS, TABLE),
            // A table named after the kind is still created, not dropped.
            seaorm_create_module_name(TS, "drop_log"),
            "m20250218_143000_drop_menus".to_string(),
            "drop_menus_table".to_string(),
        ] {
            assert_eq!(dropped_table(&module), None, "{module}");
        }
    }
}
