use super::*;

/// What a file of the run changes, as the organizer hands it to the build:
/// everything the file is written from, and nothing else.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum FileChanges {
    CreateEnum(CreateEnumType),
    RenameEnum(RenameEnumType),
    /// The values of the enum `name` renamed, added or removed.
    EnumValues {
        name: String,
        renamed: Vec<RenameEnumValue>,
        created: Vec<CreateEnumValue>,
        deleted: Vec<DeleteEnumValue>,
    },
    /// A table created, with the keys of a cycle it is part of.
    CreateTable {
        table: CreateTable,
        cycle: CycleKeys,
    },
    /// A table that stays and changes: renamed (`renamed_from`, the name it
    /// had), declared by a model or extended. The four answers hold only
    /// its couples.
    AlterTable {
        table: String,
        renamed_from: Option<String>,
        rename: RenameAnswer,
        create: CreateAnswer,
        update: UpdateAnswer,
        delete: DeleteAnswer,
    },
    /// A table dropped, with the enum types that go with it and the keys of
    /// a cycle it is part of.
    DropTable {
        table: DeleteTable,
        enums: Vec<DeleteEnumType>,
        cycle: CycleKeys,
    },
}

impl FileChanges {
    /// The stage of the file: where it runs among the others.
    pub(crate) fn stage(&self) -> Stage {
        match self {
            Self::CreateEnum(_) => Stage::CreateEnums,
            Self::RenameEnum(_) => Stage::RenameEnums,
            Self::CreateTable { .. } | Self::AlterTable { .. } => Stage::Tables,
            Self::EnumValues { .. } => Stage::EnumValues,
            Self::DropTable { .. } => Stage::DropTables,
        }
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
            Stage::Tables => Self::AlterTable {
                table: name,
                renamed_from: None,
                rename: RenameAnswer::default(),
                create: CreateAnswer::default(),
                update: UpdateAnswer::default(),
                delete: DeleteAnswer::default(),
            },
            Stage::EnumValues => Self::EnumValues {
                name,
                renamed: Vec::new(),
                created: Vec::new(),
                deleted: Vec::new(),
            },
            Stage::DropTables => Self::DropTable {
                table: DeleteTable {
                    table: ParsedSchema::default(),
                },
                enums: Vec::new(),
                cycle: CycleKeys::default(),
            },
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
            Stage::Tables,
            Stage::EnumValues,
            Stage::DropTables,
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
}
