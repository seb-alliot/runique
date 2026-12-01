use super::*;

/// Adds the migration files/modules of `changes` to the plan: one file per
/// enum, written for a database that keeps its enums as `storage`. No
/// snapshot: `migration up` writes it once the migration is applied.
pub(crate) fn build_enum_plan<'a>(
    plan: &mut Plan,
    changes: impl IntoIterator<Item = &'a EnumChanges>,
    migrations_path: &str,
    timestamp: &str,
    storage: EnumStorage,
) {
    for change in changes {
        let module_name = match change.change {
            EnumChange::Created => seaorm_enum_create_module_name(timestamp, &change.name),
            EnumChange::Renamed => seaorm_enum_rename_module_name(timestamp, &change.name),
            EnumChange::Altered => seaorm_enum_alter_module_name(timestamp, &change.name),
        };
        plan.files.push((
            seaorm_enum_file_path(migrations_path, &module_name),
            generate_enum_file(change, storage),
        ));
        plan.lib_modules.push(module_name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan_of(change: EnumChange, name: &str) -> Plan {
        let mut plan = Plan::default();
        let changes = EnumChanges {
            name: name.into(),
            change,
            renamed_from: Some("old".into()),
            values: vec!["A".into()],
            ..EnumChanges::default()
        };
        build_enum_plan(
            &mut plan,
            [&changes],
            "migration/src",
            "20260101_000000",
            EnumStorage::Database,
        );
        plan
    }

    #[test]
    fn a_created_enum_gets_a_create_module_and_its_creation_file() {
        let plan = plan_of(EnumChange::Created, "genre");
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
        let plan = plan_of(EnumChange::Renamed, "genre");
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
        let plan = plan_of(EnumChange::Altered, "genre");
        assert_eq!(plan.lib_modules, ["m20260101_000000_alter_genre_enum"]);
        assert_eq!(
            plan.files[0].0,
            "migration/src/m20260101_000000_alter_genre_enum.rs"
        );
        assert!(!plan.files[0].1.contains("create_enum_type"));
    }

    #[test]
    fn no_change_gives_no_file() {
        let mut plan = Plan::default();
        build_enum_plan(
            &mut plan,
            std::iter::empty::<&EnumChanges>(),
            "m",
            "t",
            EnumStorage::Text,
        );
        assert!(plan.files.is_empty() && plan.lib_modules.is_empty());
    }
}
