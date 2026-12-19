use super::*;

/// What a file of the run changes, as the organizer hands it to the build:
/// everything the file is written from, and nothing else.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum FileChanges {
    CreateEnum(CreateEnumType),
    RenameEnum(RenameEnumType),
    /// The values added to the enum `name`, and those renamed where the
    /// enum is an object of the database.
    AddEnumValues {
        name: String,
        renamed: Vec<RenameEnumValue>,
        created: Vec<CreateEnumValue>,
    },
    /// The values of the enum `name` removed, and those renamed where the
    /// enum is text in the rows.
    EnumValues {
        name: String,
        renamed: Vec<RenameEnumValue>,
        deleted: Vec<DeleteEnumValue>,
    },
    /// A table created, with the keys of a cycle it is part of.
    CreateTable {
        table: CreateTable,
        cycle: CycleKeys,
    },
    /// A table that takes another name, with its indexes and its keys.
    RenameTable {
        table: RenameTable,
        rename: RenameAnswer,
        delete: DeleteAnswer,
    },
    /// A table that stays and changes, declared by a model or extended. The
    /// four answers hold only its couples.
    AlterTable {
        table: String,
        rename: RenameAnswer,
        create: CreateAnswer,
        update: UpdateAnswer,
        delete: DeleteAnswer,
    },
    /// A table dropped, with the keys of a cycle it is part of and the
    /// tables renamed before.
    DropTable {
        table: DeleteTable,
        cycle: CycleKeys,
        renamed: Vec<RenameTable>,
    },
    DropEnum(DeleteEnumType),
}

impl FileChanges {
    /// The stage of the file: where it runs among the others.
    pub(crate) fn stage(&self) -> Stage {
        match self {
            Self::CreateEnum(_) => Stage::CreateEnums,
            Self::RenameEnum(_) => Stage::RenameEnums,
            Self::AddEnumValues { .. } => Stage::AddEnumValues,
            Self::RenameTable { .. } => Stage::RenameTables,
            Self::CreateTable { .. } | Self::AlterTable { .. } => Stage::Tables,
            Self::EnumValues { .. } => Stage::EnumValues,
            Self::DropTable { .. } => Stage::DropTables,
            Self::DropEnum(_) => Stage::DropEnums,
        }
    }

    /// The table the file is about; none for a file of an enum.
    pub(crate) fn table(&self) -> Option<&str> {
        match self {
            Self::CreateTable { table, .. } => Some(&table.table.table_name),
            Self::RenameTable { table, .. } => Some(&table.to),
            Self::AlterTable { table, .. } => Some(table),
            Self::DropTable { table, .. } => Some(&table.table.table_name),
            Self::CreateEnum(_)
            | Self::RenameEnum(_)
            | Self::AddEnumValues { .. }
            | Self::EnumValues { .. }
            | Self::DropEnum(_) => None,
        }
    }

    /// For the tests of the order: the files `files`, each of its stage and
    /// beside its module, changing nothing.
    #[cfg(test)]
    pub(crate) fn listed(files: &[(Stage, &str)]) -> Vec<(Self, String)> {
        files
            .iter()
            .map(|(stage, module)| (Self::of_stage(*stage), (*module).to_string()))
            .collect()
    }

    /// For the tests of the order: a file of `stage`, changing nothing.
    #[cfg(test)]
    pub(crate) fn of_stage(stage: Stage) -> Self {
        let name = String::from("sample");
        match stage {
            Stage::CreateEnums => Self::CreateEnum(CreateEnumType {
                name,
                values: Vec::new(),
            }),
            Stage::RenameEnums => Self::RenameEnum(RenameEnumType {
                from: name.clone(),
                to: name,
            }),
            Stage::RenameTables => Self::RenameTable {
                table: RenameTable {
                    from: name.clone(),
                    to: name,
                },
                rename: RenameAnswer::default(),
                delete: DeleteAnswer::default(),
            },
            Stage::Tables => Self::AlterTable {
                table: name,
                rename: RenameAnswer::default(),
                create: CreateAnswer::default(),
                update: UpdateAnswer::default(),
                delete: DeleteAnswer::default(),
            },
            Stage::AddEnumValues => Self::AddEnumValues {
                name,
                renamed: Vec::new(),
                created: Vec::new(),
            },
            Stage::EnumValues => Self::EnumValues {
                name,
                renamed: Vec::new(),
                deleted: Vec::new(),
            },
            Stage::DropTables => Self::DropTable {
                table: DeleteTable {
                    table: ParsedSchema::default(),
                },
                cycle: CycleKeys::default(),
                renamed: Vec::new(),
            },
            Stage::DropEnums => Self::DropEnum(DeleteEnumType {
                name,
                values: Vec::new(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_file_runs_in_the_stage_of_what_it_changes() {
        for stage in [
            Stage::CreateEnums,
            Stage::RenameEnums,
            Stage::AddEnumValues,
            Stage::RenameTables,
            Stage::Tables,
            Stage::EnumValues,
            Stage::DropTables,
            Stage::DropEnums,
        ] {
            assert_eq!(FileChanges::of_stage(stage).stage(), stage);
        }
        let created = FileChanges::CreateTable {
            table: CreateTable {
                table: ParsedSchema::default(),
            },
            cycle: CycleKeys::default(),
        };
        assert_eq!(created.stage(), Stage::Tables);
    }

    // The table of a file is the one it changes, whichever way; the files of
    // an enum have none.
    #[test]
    fn a_file_names_the_table_it_changes_and_an_enum_file_names_none() {
        let schema = |name: &str| ParsedSchema {
            table_name: name.to_string(),
            ..ParsedSchema::default()
        };
        let created = FileChanges::CreateTable {
            table: CreateTable {
                table: schema("orders"),
            },
            cycle: CycleKeys::default(),
        };
        let dropped = FileChanges::DropTable {
            table: DeleteTable {
                table: schema("carts"),
            },
            cycle: CycleKeys::default(),
            renamed: Vec::new(),
        };
        let altered = FileChanges::AlterTable {
            table: "users".into(),
            rename: RenameAnswer::default(),
            create: CreateAnswer::default(),
            update: UpdateAnswer::default(),
            delete: DeleteAnswer::default(),
        };

        assert_eq!(created.table(), Some("orders"));
        assert_eq!(dropped.table(), Some("carts"));
        assert_eq!(altered.table(), Some("users"));
        for stage in [
            Stage::CreateEnums,
            Stage::RenameEnums,
            Stage::AddEnumValues,
            Stage::EnumValues,
            Stage::DropEnums,
        ] {
            assert_eq!(FileChanges::of_stage(stage).table(), None, "{stage:?}");
        }
    }
}
