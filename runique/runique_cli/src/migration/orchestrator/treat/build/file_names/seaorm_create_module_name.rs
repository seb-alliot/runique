use crate::migration::utils::module_name;

/// SeaORM module name for a CREATE (used in lib.rs and as file name)
#[doc = include_str!("../../../../../../doc-tests/migration/paths_seaorm_module.md")]
pub fn seaorm_create_module_name(timestamp: &str, table_name: &str) -> String {
    module_name(timestamp, "create", table_name, "table")
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = "eihwaz_users";
    const TS: &str = "20250218_143000";

    #[test]
    fn seaorm_create_module_name_format() {
        assert_eq!(
            seaorm_create_module_name(TS, TABLE),
            "m20250218_143000_create_eihwaz_users_table"
        );
    }

    #[test]
    fn seaorm_create_module_name_simple() {
        assert_eq!(
            seaorm_create_module_name("20260118_003649", "users"),
            "m20260118_003649_create_users_table"
        );
    }
}
