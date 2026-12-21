use crate::migration::utils::action_and_name;

/// The enum a generated migration module creates, renames, adds values to,
/// changes or drops, by the name its files have once the migration is applied:
/// the one the database gives it, in lowercase.
/// `None` for any other module: a module of a table ends on `_table`, never on `_enum`.
pub fn enum_target(module: &str) -> Option<&str> {
    let rest = action_and_name(module, "enum")?;
    rest.strip_prefix("create_")
        .or_else(|| rest.strip_prefix("rename_"))
        .or_else(|| rest.strip_prefix("extend_"))
        .or_else(|| rest.strip_prefix("alter_"))
        .or_else(|| rest.strip_prefix("drop_"))
        .filter(|name| !name.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{
        dropped_table, migration_target, module_file_path, seaorm_create_module_name,
        seaorm_enum_alter_module_name, seaorm_enum_create_module_name,
        seaorm_enum_drop_module_name, seaorm_enum_extend_module_name,
        seaorm_enum_rename_module_name,
    };

    const BASE: &str = "/project/migration/src";
    const TS: &str = "20250218_143000";

    #[test]
    fn a_module_of_an_enum_names_its_enum() {
        let created = seaorm_enum_create_module_name(TS, "genre");
        let altered = seaorm_enum_alter_module_name(TS, "order_status");
        assert_eq!(created, "m20250218_143000_create_genre_enum");
        assert_eq!(altered, "m20250218_143000_alter_order_status_enum");
        assert_eq!(enum_target(&created), Some("genre"));
        assert_eq!(enum_target(&altered), Some("order_status"));
        let exact = seaorm_enum_create_module_name(TS, "\"BookGenre\"");
        assert_eq!(enum_target(&exact), Some("bookgenre"));
        // A renamed enum is named as it is once renamed.
        let renamed = seaorm_enum_rename_module_name(TS, "category");
        assert_eq!(renamed, "m20250218_143000_rename_category_enum");
        assert_eq!(enum_target(&renamed), Some("category"));
        let extended = seaorm_enum_extend_module_name(TS, "genre");
        assert_eq!(extended, "m20250218_143000_extend_genre_enum");
        assert_eq!(enum_target(&extended), Some("genre"));
        let dropped = seaorm_enum_drop_module_name(TS, "genre");
        assert_eq!(dropped, "m20250218_143000_drop_genre_enum");
        assert_eq!(enum_target(&dropped), Some("genre"));
        assert_eq!(
            module_file_path(BASE, &created),
            "/project/migration/src/m20250218_143000_create_genre_enum.rs"
        );
        // An enum is not a table, and a table is not an enum.
        assert_eq!(migration_target(&created), None);
        assert_eq!(dropped_table(&created), None);
        assert_eq!(enum_target(&seaorm_create_module_name(TS, "genre")), None);
        // A table named like an enum module ends on `_table` all the same.
        assert_eq!(
            enum_target(&seaorm_create_module_name(TS, "genre_enum")),
            None
        );
    }

    #[test]
    fn a_module_runique_did_not_name_is_no_enum_module() {
        for module in [
            "m20250218_143000_seed_genre_enum",
            "m20250218_143000_create_genre",
            "m20250218_143000_create__enum",
            "20250218_143000_create_genre_enum",
            "m20250218_create_genre_enum",
            "create_genre_enum",
            "",
        ] {
            assert_eq!(enum_target(module), None, "{module}");
        }
    }
}
