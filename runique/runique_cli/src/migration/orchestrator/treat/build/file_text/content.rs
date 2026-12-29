use crate::migration::{data::table::rename::renamed_table_line, orchestrator::treat::build::*};

impl FileChanges {
    /// The migration the file holds, written from what it changes. No
    /// snapshot: `migration up` writes it once the migration is applied, or
    /// removes it once a drop is.
    pub(crate) fn content(&self, storage: EnumStorage) -> String {
        match self {
            Self::CreateEnum(created) => generate_enum_create_file(created, storage),
            Self::RenameEnum(renamed) => generate_enum_rename_file(renamed, storage),
            Self::AddEnumValues {
                name,
                renamed,
                created,
            } => generate_enum_alter_file(name, renamed, created, &[], storage),
            Self::EnumValues {
                name,
                renamed,
                deleted,
            } => generate_enum_alter_file(name, renamed, &[], deleted, storage),
            Self::CreateTable { table, cycle } => generate_create_file_in_cycle(table, cycle),
            // The first line is what `migration up` reads to take the former
            // snapshot away.
            Self::RenameTable {
                table,
                rename,
                delete,
            } => format!(
                "{}{}",
                renamed_table_line(&table.from),
                generate_alter_file(
                    &table.to,
                    rename,
                    &CreateAnswer::default(),
                    &UpdateAnswer::default(),
                    delete
                )
            ),
            Self::AlterTable {
                table,
                rename,
                create,
                update,
                delete,
            } => generate_alter_file(table, rename, create, update, delete),
            Self::DropTable {
                table,
                cycle,
                renamed,
            } => generate_drop_file(table, cycle, renamed),
            Self::DropEnum(deleted) => generate_enum_drop_file(deleted, storage),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The former name is above the statements: `migration up` reads it to take
    // the snapshot of that name away.
    #[test]
    fn a_renamed_table_says_the_name_it_had_above_its_change() {
        let rename = RenameAnswer(
            RenameFound(vec![Rename::Table(RenameTable {
                from: "shop".into(),
                to: "bakery".into(),
            })])
            .treat()
            .0,
        );
        let change = generate_alter_file(
            "bakery",
            &rename,
            &CreateAnswer::default(),
            &UpdateAnswer::default(),
            &DeleteAnswer::default(),
        );
        let file = FileChanges::RenameTable {
            table: RenameTable {
                from: "shop".into(),
                to: "bakery".into(),
            },
            rename,
            delete: DeleteAnswer::default(),
        };

        assert_eq!(
            file.content(EnumStorage::Database),
            format!("{}{change}", renamed_table_line("shop"))
        );
    }
}
