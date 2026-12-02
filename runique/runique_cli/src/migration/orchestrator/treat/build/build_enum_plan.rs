use super::*;

/// Adds the migration files/modules of enums to the plan of their stage:
/// each `(module, file)` as the orchestrator made it, one per enum. No
/// snapshot: `migration up` writes it once the migration is applied.
pub(crate) fn build_enum_plan(
    plan: &mut Plan,
    files: impl IntoIterator<Item = (String, String)>,
    migrations_path: &str,
) {
    for (module_name, file) in files {
        plan.files
            .push((seaorm_enum_file_path(migrations_path, &module_name), file));
        plan.lib_modules.push(module_name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::{
        enum_type::{create::CreateEnumType, rename::RenameEnumType},
        enum_value::create::CreateEnumValue,
    };

    const TIMESTAMP: &str = "20260101_000000";

    fn plan_of(module_name: String, file: String) -> Plan {
        let mut plan = Plan::default();
        build_enum_plan(&mut plan, [(module_name, file)], "migration/src");
        plan
    }

    #[test]
    fn a_created_enum_gets_a_create_module_and_its_creation_file() {
        let created = CreateEnumType {
            name: "genre".into(),
            values: vec!["A".into()],
        };
        let plan = plan_of(
            seaorm_enum_create_module_name(TIMESTAMP, &created.name),
            generate_enum_create_file(&created, EnumStorage::Database),
        );
        assert_eq!(plan.lib_modules, ["m20260101_000000_create_genre_enum"]);
        assert_eq!(plan.files.len(), 1);
        assert_eq!(
            plan.files[0].0,
            "migration/src/m20260101_000000_create_genre_enum.rs"
        );
        assert!(
            plan.files[0].1.contains("create_enum_type"),
            "{}",
            plan.files[0].1
        );
    }

    #[test]
    fn a_renamed_enum_gets_a_rename_module_and_its_rename_file() {
        let renamed = RenameEnumType {
            from: "old".into(),
            to: "genre".into(),
        };
        let plan = plan_of(
            seaorm_enum_rename_module_name(TIMESTAMP, &renamed.to),
            generate_enum_rename_file(&renamed, EnumStorage::Database),
        );
        assert_eq!(plan.lib_modules, ["m20260101_000000_rename_genre_enum"]);
        assert_eq!(
            plan.files[0].0,
            "migration/src/m20260101_000000_rename_genre_enum.rs"
        );
        assert!(
            plan.files[0].1.contains("rename_enum_type"),
            "{}",
            plan.files[0].1
        );
    }

    #[test]
    fn an_altered_enum_gets_an_alter_module_and_its_value_file() {
        let added = CreateEnumValue {
            enum_name: "genre".into(),
            value: "B".into(),
        };
        let plan = plan_of(
            seaorm_enum_alter_module_name(TIMESTAMP, "genre"),
            generate_enum_alter_file("genre", &[], &[added], &[], EnumStorage::Database),
        );
        assert_eq!(plan.lib_modules, ["m20260101_000000_alter_genre_enum"]);
        assert_eq!(
            plan.files[0].0,
            "migration/src/m20260101_000000_alter_genre_enum.rs"
        );
        assert!(!plan.files[0].1.contains("create_enum_type"));
        assert!(
            plan.files[0].1.contains("add_enum_value"),
            "{}",
            plan.files[0].1
        );
    }

    #[test]
    fn no_file_gives_no_module() {
        let mut plan = Plan::default();
        build_enum_plan(&mut plan, std::iter::empty(), "m");
        assert!(plan.files.is_empty() && plan.lib_modules.is_empty());
    }
}
