use super::*;
use crate::migration::data::table::rename::renamed_table_line;

impl FileChanges {
    /// The migration the file holds, written from what it changes. No
    /// snapshot: `migration up` writes it once the migration is applied, or
    /// removes it once a drop is.
    pub(crate) fn content(&self, storage: EnumStorage) -> String {
        match self {
            Self::CreateEnum(created) => generate_enum_create_file(created, storage),
            Self::RenameEnum(renamed) => generate_enum_rename_file(renamed, storage),
            Self::AddEnumValues { name, created } => {
                generate_enum_alter_file(name, &[], created, &[], storage)
            }
            Self::EnumValues {
                name,
                renamed,
                deleted,
            } => generate_enum_alter_file(name, renamed, &[], deleted, storage),
            Self::CreateTable { table, cycle } => generate_create_file_in_cycle(table, cycle),
            Self::AlterTable {
                table,
                renamed_from,
                rename,
                create,
                update,
                delete,
            } => {
                let file = generate_alter_file(table, rename, create, update, delete);
                match renamed_from {
                    // What `migration up` reads to take the former snapshot
                    // away.
                    Some(from) => format!("{}{file}", renamed_table_line(from)),
                    None => file,
                }
            }
            Self::DropTable {
                table,
                enums,
                cycle,
            } => generate_drop_file(table, enums, cycle),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A renamed table's file is the file of its change, under the line that
    // says the name it had; a table that keeps its name has no such line.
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
        let altered = |renamed_from: Option<&str>| FileChanges::AlterTable {
            table: "bakery".into(),
            renamed_from: renamed_from.map(str::to_string),
            rename: rename.clone(),
            create: CreateAnswer::default(),
            update: UpdateAnswer::default(),
            delete: DeleteAnswer::default(),
        };
        let change = generate_alter_file(
            "bakery",
            &rename,
            &CreateAnswer::default(),
            &UpdateAnswer::default(),
            &DeleteAnswer::default(),
        );

        assert_eq!(
            altered(Some("shop")).content(EnumStorage::Database),
            format!("{}{change}", renamed_table_line("shop"))
        );
        assert_eq!(altered(None).content(EnumStorage::Database), change);
    }
}
