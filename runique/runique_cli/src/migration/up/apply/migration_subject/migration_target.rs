use crate::migration::utils::action_and_name;

/// The table a generated migration module changes, and whether it is an
/// `extend!{}` one. `None` for a module Runique didn't name.
pub fn migration_target(module: &str) -> Option<(bool, &str)> {
    let rest = action_and_name(module, "table")?;
    if let Some(table) = rest.strip_prefix("extend_") {
        return Some((true, table));
    }
    rest.strip_prefix("create_")
        .or_else(|| rest.strip_prefix("alter_"))
        .or_else(|| rest.strip_prefix("rename_"))
        .or_else(|| rest.strip_prefix("drop_"))
        .map(|table| (false, table))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{
        seaorm_alter_module_name, seaorm_create_module_name, seaorm_extend_module_name,
    };

    const TABLE: &str = "eihwaz_users";
    const TS: &str = "20250218_143000";

    // The module names are read back to the table they were built from.
    #[test]
    fn a_generated_module_names_its_table() {
        assert_eq!(
            migration_target(&seaorm_create_module_name(TS, "menus")),
            Some((false, "menus"))
        );
        assert_eq!(
            migration_target(&seaorm_alter_module_name(TS, "menu_du_jour")),
            Some((false, "menu_du_jour"))
        );
        assert_eq!(
            migration_target(&seaorm_extend_module_name(TS, TABLE)),
            Some((true, TABLE))
        );
        // The kind is read first: a table may be named after another kind.
        assert_eq!(
            migration_target(&seaorm_create_module_name(TS, "alter_log")),
            Some((false, "alter_log"))
        );
    }

    #[test]
    fn a_module_runique_did_not_name_has_no_target() {
        for module in [
            "m20250218_143000_seed_menus_table",
            "m20250218_143000_create_menus",
            "20250218_143000_create_menus_table",
            "m20250218_create_menus_table",
            "create_menus_table",
            "",
        ] {
            assert_eq!(migration_target(module), None, "{module}");
        }
    }
}
