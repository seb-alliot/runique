use super::*;

/// The files of the run, listed once, in the order they are written: each
/// with its stage and the name of its module, which says what it is about.
/// What a file starts from (`from_point`) and the build of its content both
/// read this list, and nothing else decides which files a run has.
/// `timestamp` is what they are named with.
pub(crate) fn run_files(timestamp: &str, diff: &Diff, sorted: &SortOrder) -> Vec<(Stage, String)> {
    let mut files: Vec<(Stage, String)> = Vec::new();
    for created in diff.create.enum_types() {
        files.push((
            Stage::CreateEnums,
            seaorm_enum_create_module_name(timestamp, &created.name),
        ));
    }
    for renamed in diff.rename.enum_types() {
        files.push((
            Stage::RenameEnums,
            seaorm_enum_rename_module_name(timestamp, &renamed.to),
        ));
    }
    // An enum has a file for its values when one of them is renamed, added
    // or removed.
    for name in &diff.enums_declared {
        if !(diff.rename.enum_values(name).is_empty()
            && diff.create.enum_values(name).is_empty()
            && diff.delete.enum_values(name).is_empty())
        {
            files.push((
                Stage::EnumValues,
                seaorm_enum_alter_module_name(timestamp, name),
            ));
        }
    }
    for renamed in &sorted.renamed {
        files.push((
            Stage::Tables,
            seaorm_alter_module_name(timestamp, &renamed.to),
        ));
    }
    for created in &sorted.created {
        files.push((
            Stage::Tables,
            seaorm_create_module_name(timestamp, &created.table.table_name),
        ));
    }
    for table in &sorted.existing {
        files.push((Stage::Tables, seaorm_alter_module_name(timestamp, table)));
    }
    for table in &sorted.extended {
        files.push((Stage::Tables, seaorm_extend_module_name(timestamp, table)));
    }
    for dropped in &sorted.dropped {
        files.push((
            Stage::DropTables,
            seaorm_drop_module_name(timestamp, &dropped.table.table_name),
        ));
    }
    run_order(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::{
        enum_type::{create::CreateEnumType, rename::RenameEnumType},
        enum_value::create::CreateEnumValue,
    };

    const TS: &str = "20260101_000000";

    fn table(name: &str) -> ParsedSchema {
        ParsedSchema {
            table_name: name.into(),
            ..ParsedSchema::default()
        }
    }

    // Every kind of file of a run, named and in the order it is written:
    // the enums created and renamed, the tables renamed, created, changed
    // and extended, the values of the enums, the tables dropped.
    #[test]
    fn the_files_of_a_run_are_listed_once_in_the_order_they_are_written() {
        let diff = Diff {
            create: CreateAnswer(
                CreateFound(vec![
                    Create::EnumType(CreateEnumType {
                        name: "mood".into(),
                        values: vec!["Calm".into()],
                    }),
                    Create::EnumValue(CreateEnumValue {
                        enum_name: "category".into(),
                        value: "Essai".into(),
                    }),
                ])
                .treat()
                .0,
            ),
            rename: RenameAnswer(
                RenameFound(vec![Rename::EnumType(RenameEnumType {
                    from: "genre".into(),
                    to: "category".into(),
                })])
                .treat()
                .0,
            ),
            // `status` is declared and nothing changes in it: it has no file.
            enums_declared: vec!["category".to_string(), "status".to_string()],
            ..Diff::default()
        };
        let sorted = SortOrder {
            renamed: vec![RenameTable {
                from: "shop".into(),
                to: "bakery".into(),
            }],
            created: vec![CreateTable {
                table: table("page"),
            }],
            existing: vec!["post".into()],
            extended: vec!["eihwaz_users".into()],
            dropped: vec![DeleteTable {
                table: table("old"),
            }],
        };

        let files = run_files(TS, &diff, &sorted);

        let listed: Vec<(Stage, &str)> = files
            .iter()
            .map(|(stage, module)| (*stage, module.as_str()))
            .collect();
        assert_eq!(
            listed,
            [
                (Stage::CreateEnums, "m20260101_000000_create_mood_enum"),
                (Stage::RenameEnums, "m20260101_000000_rename_category_enum"),
                (Stage::Tables, "m20260101_000000_alter_bakery_table"),
                (Stage::Tables, "m20260101_000000_create_page_table"),
                (Stage::Tables, "m20260101_000000_alter_post_table"),
                (Stage::Tables, "m20260101_000000_extend_eihwaz_users_table"),
                (Stage::EnumValues, "m20260101_000000_alter_category_enum"),
                (Stage::DropTables, "m20260101_000000_drop_old_table"),
            ]
        );
    }

    #[test]
    fn a_run_without_a_change_has_no_file() {
        assert!(run_files(TS, &Diff::default(), &SortOrder::default()).is_empty());
    }
}
