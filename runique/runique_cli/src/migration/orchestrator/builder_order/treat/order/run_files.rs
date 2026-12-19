use super::*;
use crate::migration::data::key;

/// The files of the run, listed once, in the order they are written: each
/// with what it changes and the name of its module, which says what it is
/// about. What a file starts from (`from_point`) and the build of its
/// content both read this list, and nothing else decides which files a run
/// has. `timestamp` is what they are named with, `storage` how the database
/// keeps an enum.
pub(crate) fn run_files(
    timestamp: &str,
    diff: &Diff,
    sorted: &SortOrder,
    storage: EnumStorage,
) -> Vec<(FileChanges, String)> {
    let mut files: Vec<(FileChanges, String)> = Vec::new();
    for created in diff.create.enum_types() {
        let module = seaorm_enum_create_module_name(timestamp, &created.name);
        files.push((FileChanges::CreateEnum(created), module));
    }
    for renamed in diff.rename.enum_types() {
        let module = seaorm_enum_rename_module_name(timestamp, &renamed.to);
        files.push((FileChanges::RenameEnum(renamed), module));
    }
    // An enum has a file for the values it is given, which the tables may
    // use, and one for those removed, which come after them. A renamed value
    // goes with the first where the enum is an object of the database, which
    // changes it everywhere at once; as text, it is in the rows of the
    // tables, and their columns have their names by then.
    for name in &diff.enums_declared {
        let (renamed, created, deleted) = (
            diff.rename.enum_values(name),
            diff.create.enum_values(name),
            diff.delete.enum_values(name),
        );
        let (renamed_first, renamed) = match storage {
            EnumStorage::Database => (renamed, Vec::new()),
            EnumStorage::Text => (Vec::new(), renamed),
        };
        if !(renamed_first.is_empty() && created.is_empty()) {
            files.push((
                FileChanges::AddEnumValues {
                    name: name.clone(),
                    renamed: renamed_first,
                    created,
                },
                seaorm_enum_extend_module_name(timestamp, name),
            ));
        }
        if !(renamed.is_empty() && deleted.is_empty()) {
            files.push((
                FileChanges::EnumValues {
                    name: name.clone(),
                    renamed,
                    deleted,
                },
                seaorm_enum_alter_module_name(timestamp, name),
            ));
        }
    }
    for (step, changes) in sorted
        .renamed
        .iter()
        .zip(renamed_files(diff, &sorted.renamed))
    {
        files.push((changes, seaorm_rename_module_name(timestamp, &step.to)));
    }
    // A renamed table left what is named after it to its rename.
    let altered = |table: &str| {
        let mut rename = diff.rename.of_table(table);
        let mut delete = DeleteAnswer(of_table(&diff.delete.0, table));
        if sorted.renamed.iter().any(|renamed| renamed.to == table) {
            (rename, delete) = (rename.beside_its_name(), delete.beside_its_name());
        }
        let (rename, delete) = pointing(rename, delete, &sorted.renamed);
        FileChanges::AlterTable {
            table: table.to_string(),
            rename,
            create: CreateAnswer(of_table(&diff.create.0, table)),
            update: UpdateAnswer(of_table(&diff.update.0, table)),
            delete,
        }
    };
    // The keys of a cycle are worked out on the order the tables are
    // created in.
    let schemas: Vec<&ParsedSchema> = sorted
        .created
        .iter()
        .map(|created| &created.table)
        .collect();
    let mut cycles = cycle_keys(&schemas);
    for created in &sorted.created {
        let table = created.table.table_name.as_str();
        files.push((
            FileChanges::CreateTable {
                table: created.clone(),
                cycle: cycles.remove(table).unwrap_or_default(),
            },
            seaorm_create_module_name(timestamp, table),
        ));
    }
    for table in &sorted.existing {
        files.push((altered(table), seaorm_alter_module_name(timestamp, table)));
    }
    for table in &sorted.extended {
        files.push((altered(table), seaorm_extend_module_name(timestamp, table)));
    }
    let schemas: Vec<&ParsedSchema> = sorted
        .dropped
        .iter()
        .map(|dropped| &dropped.table)
        .collect();
    let mut cycles = key::delete::place::cycle_keys(&schemas);
    for dropped in &sorted.dropped {
        let table = dropped.table.table_name.as_str();
        files.push((
            FileChanges::DropTable {
                table: dropped.clone(),
                renamed: sorted.renamed.clone(),
                cycle: cycles.remove(table).unwrap_or_default(),
            },
            seaorm_drop_module_name(timestamp, table),
        ));
    }
    for deleted in diff.delete.enum_types() {
        let module = seaorm_enum_drop_module_name(timestamp, &deleted.name);
        files.push((FileChanges::DropEnum(deleted), module));
    }
    run_order(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::table::sample_table;

    const TS: &str = "20260101_000000";

    // Every kind of file of a run, named and in the order it is written:
    // the enums created and renamed, the values added to them, the tables
    // renamed, created, changed and extended, the values of the enums
    // renamed, the tables dropped.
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
                        ..CreateEnumValue::default()
                    }),
                ])
                .treat()
                .0,
            ),
            rename: RenameAnswer(
                RenameFound(vec![
                    Rename::EnumType(RenameEnumType {
                        from: "genre".into(),
                        to: "category".into(),
                    }),
                    Rename::EnumValue(RenameEnumValue {
                        enum_name: "category".into(),
                        from: "Roman".into(),
                        to: "Novel".into(),
                        places: Vec::new(),
                    }),
                ])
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
                table: sample_table("page"),
            }],
            existing: vec!["post".into()],
            extended: vec!["eihwaz_users".into()],
            dropped: vec![DeleteTable {
                table: sample_table("old"),
            }],
        };

        let files = run_files(TS, &diff, &sorted, EnumStorage::Text);

        let listed: Vec<(Stage, &str)> = files
            .iter()
            .map(|(changes, module)| (changes.stage(), module.as_str()))
            .collect();
        assert_eq!(
            listed,
            [
                (Stage::CreateEnums, "m20260101_000000_create_mood_enum"),
                (Stage::RenameEnums, "m20260101_000000_rename_category_enum"),
                (
                    Stage::AddEnumValues,
                    "m20260101_000000_extend_category_enum"
                ),
                (Stage::RenameTables, "m20260101_000000_rename_bakery_table"),
                (Stage::Tables, "m20260101_000000_create_page_table"),
                (Stage::Tables, "m20260101_000000_alter_post_table"),
                (Stage::Tables, "m20260101_000000_extend_eihwaz_users_table"),
                (Stage::EnumValues, "m20260101_000000_alter_category_enum"),
                (Stage::DropTables, "m20260101_000000_drop_old_table"),
            ]
        );
    }

    // The file of a table holds its own couples, never those of another
    // table nor an enum's; a renamed table's says the name it had; a
    // dropped enum has its own, after those of the dropped tables.
    #[test]
    fn each_file_holds_what_it_changes() {
        let column = |table: &str| CreateColumn {
            table: table.into(),
            column: ParsedColumn {
                name: "bio".into(),
                ..ParsedColumn::default()
            },
        };
        let diff = Diff {
            create: CreateAnswer(
                CreateFound(vec![
                    Create::Column(column("bakery")),
                    Create::Column(column("post")),
                    Create::EnumType(CreateEnumType {
                        name: "mood".into(),
                        values: vec!["Calm".into()],
                    }),
                ])
                .treat()
                .0,
            ),
            delete: DeleteAnswer(
                DeleteFound(vec![
                    Delete::Table(DeleteTable {
                        table: ParsedSchema {
                            table_name: "old".into(),
                            columns: vec![ParsedColumn {
                                name: "mood".into(),
                                enum_name: Some("Mood".into()),
                                enum_string_values: vec!["Calm".into()],
                                ..ParsedColumn::default()
                            }],
                            ..ParsedSchema::default()
                        },
                    }),
                    Delete::EnumType(DeleteEnumType {
                        name: "mood".into(),
                        values: vec!["Calm".into()],
                    }),
                ])
                .treat()
                .0,
            ),
            ..Diff::default()
        };
        let sorted = SortOrder {
            renamed: vec![RenameTable {
                from: "shop".into(),
                to: "bakery".into(),
            }],
            existing: vec!["bakery".into()],
            dropped: diff.delete.tables(),
            ..SortOrder::default()
        };

        let files = run_files(TS, &diff, &sorted, EnumStorage::Text);

        let [
            _,
            (FileChanges::RenameTable { table: renamed, .. }, _),
            (FileChanges::AlterTable { table, create, .. }, _),
            ..,
        ] = files.as_slice()
        else {
            panic!("no files for the renamed table: {files:?}");
        };
        assert_eq!(*renamed, sorted.renamed[0]);
        assert_eq!(table, "bakery");
        assert_eq!(create.columns(), [column("bakery")]);
        assert!(create.enum_types().is_empty());

        let [
            ..,
            (FileChanges::DropTable { table, .. }, _),
            (FileChanges::DropEnum(dropped), module),
        ] = files.as_slice()
        else {
            panic!("no file for the dropped table and its enum: {files:?}");
        };
        assert_eq!(table.table.table_name, "old");
        assert_eq!(dropped.name, "mood");
        assert_eq!(module, "m20260101_000000_drop_mood_enum");
    }

    #[test]
    fn a_run_without_a_change_has_no_file() {
        assert!(
            run_files(
                TS,
                &Diff::default(),
                &SortOrder::default(),
                EnumStorage::Text
            )
            .is_empty()
        );
    }
}
