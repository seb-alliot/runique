//! `migration down` 1.4: what the `down` of each migration to roll back does
//! to the tables, the columns and the enums whose rows may need a value.
mod action;
mod down_visitor;

use std::fs;

pub(in crate::migration::down) use action::Action;
use anyhow::{Context, Result};
use down_visitor::DownVisitor;
use syn::visit::Visit;

use crate::migration::utils::{migration_status::MigrationFile, module_file_path};

/// An action of the `down` of `migration`.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::migration::down) struct Undone {
    pub(in crate::migration::down) migration: String,
    pub(in crate::migration::down) action: Action,
}

/// The actions of the migrations `files`, the most recent first, in the
/// order they run.
pub(in crate::migration::down) fn undone<'a>(
    migrations_path: &str,
    files: impl Iterator<Item = &'a MigrationFile>,
) -> Result<Vec<Undone>> {
    let mut undone = Vec::new();
    for file in files {
        let path = module_file_path(migrations_path, &file.name);
        let source = fs::read_to_string(&path).with_context(|| path.clone())?;
        let actions = actions_of(&source).with_context(|| path)?;
        undone.extend(actions.into_iter().map(|action| Undone {
            migration: file.name.clone(),
            action,
        }));
    }
    Ok(undone)
}

/// The actions of the `down` of a migration.
pub(in crate::migration::down) fn actions_of(source: &str) -> syn::Result<Vec<Action>> {
    let mut visitor = DownVisitor::default();
    visitor.visit_file(&syn::parse_str(source)?);
    Ok(visitor.actions)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{
        data::{
            column::sample_column,
            enum_value::{create::CreateEnumValue, rename::RenameEnumValue},
        },
        orchestrator::{
            generate_enum_alter_file,
            instruction::{Create, Delete, Instruction, Modify, Rename, write},
        },
        types::{ColumnType, EnumPlace, EnumStorage, ParsedColumn},
        utils::treat::down,
    };

    /// What is read of the `down` that undoes `instructions`.
    fn read(instructions: &[Instruction]) -> Vec<Action> {
        let body: String = down(instructions).iter().map(write).collect();
        actions_of(&format!(
            "impl MigrationTrait for Migration {{ async fn up(&self) {{ ignored(); }} async fn down(&self, manager: &SchemaManager) {{ {body} Ok(()) }} }}"
        ))
        .unwrap()
    }

    fn pages() -> ParsedColumn {
        ParsedColumn {
            col_type: ColumnType::Integer,
            ..sample_column("pages")
        }
    }

    fn place() -> EnumPlace {
        EnumPlace {
            table: "books".into(),
            column: "genre".into(),
        }
    }

    // The definition is read whole: it says what the value must be.
    #[test]
    fn a_column_brought_back_is_added_filled_then_required() {
        let dropped = Instruction::Delete(Delete::Column {
            table: "books".into(),
            column: pages(),
        });
        assert_eq!(
            read(&[dropped]),
            [
                Action::ColumnAdded {
                    table: "books".into(),
                    column: ParsedColumn {
                        nullable: true,
                        ..pages()
                    },
                },
                Action::ColumnToFill {
                    table: "books".into(),
                    column: pages(),
                },
                Action::ColumnRequired {
                    table: "books".into(),
                    column: "pages".into(),
                },
            ]
        );
    }

    // SQLite is given such a column in two steps of its own: the definition
    // of the other engines is the one read.
    #[test]
    fn the_steps_of_sqlite_are_left_out() {
        let written = ParsedColumn {
            col_type: ColumnType::DateTime,
            has_default_now: true,
            ..sample_column("written")
        };
        let dropped = Instruction::Delete(Delete::Column {
            table: "books".into(),
            column: written.clone(),
        });
        assert_eq!(
            read(&[dropped]),
            [Action::ColumnAdded {
                table: "books".into(),
                column: written,
            }]
        );
    }

    #[test]
    fn a_column_required_again_takes_its_default_or_a_value_asked_for() {
        let was = |default: Option<&str>| {
            read(&[Instruction::Modify(Modify::Column {
                table: "books".into(),
                from: ParsedColumn {
                    default_value: default.map(str::to_string),
                    ..sample_column("title")
                },
                to: ParsedColumn {
                    nullable: true,
                    ..sample_column("title")
                },
            })])
        };
        let required = Action::ColumnRequired {
            table: "books".into(),
            column: "title".into(),
        };
        assert_eq!(
            was(None),
            [
                Action::ColumnToFill {
                    table: "books".into(),
                    column: sample_column("title"),
                },
                required.clone(),
            ]
        );
        assert_eq!(
            was(Some("\"draft\"")),
            [
                Action::EmptyRowsFilled {
                    table: "books".into(),
                    column: "title".into(),
                    value: Some("draft".into()),
                },
                required,
            ]
        );
    }

    #[test]
    fn the_names_that_change_are_read_in_the_order_of_down() {
        let given = [
            Instruction::Rename(Rename::Table {
                from: "shelf".into(),
                to: "books".into(),
            }),
            Instruction::Rename(Rename::Column {
                table: "books".into(),
                from: "title".into(),
                to: "name".into(),
            }),
        ];
        assert_eq!(
            read(&given),
            [
                Action::ColumnRenamed {
                    table: "books".into(),
                    from: "name".into(),
                    to: "title".into(),
                },
                Action::TableRenamed {
                    from: "books".into(),
                    to: "shelf".into(),
                },
            ]
        );
    }

    #[test]
    fn the_changes_of_an_enum_are_read_from_its_file() {
        let added = CreateEnumValue {
            enum_name: "Genre".into(),
            value: "Conte".into(),
            former_values: vec!["Roman".into(), "Essai".into()],
            places: vec![place()],
        };
        let renamed = RenameEnumValue {
            enum_name: "Genre".into(),
            from: "Roman".into(),
            to: "Novel".into(),
            places: vec![place()],
        };
        let file =
            generate_enum_alter_file("Genre", &[renamed], &[added], &[], EnumStorage::Database);
        assert_eq!(
            actions_of(&file).unwrap(),
            [
                Action::EnumValueRenamed {
                    name: "genre".into(),
                    from: "Novel".into(),
                    to: "Roman".into(),
                    places: vec![place()],
                },
                Action::EnumValueToRemove {
                    name: "genre".into(),
                    value: "Conte".into(),
                    former_values: vec!["Roman".into(), "Essai".into()],
                    places: vec![place()],
                },
            ]
        );
    }

    #[test]
    fn a_table_created_again_is_read_by_its_name() {
        let source = "impl MigrationTrait for Migration { async fn down(&self) { manager.create_table(Table::create().table(Alias::new(\"books\")).to_owned()).await?; } }";
        assert_eq!(
            actions_of(source).unwrap(),
            [Action::TableCreated {
                table: "books".into()
            }]
        );
    }

    // What `up` does is not what is rolled back.
    #[test]
    fn up_is_not_read() {
        let body = write(&Instruction::Create(Create::Column {
            table: "books".into(),
            column: pages(),
        }));
        let source =
            format!("impl MigrationTrait for Migration {{ async fn up(&self) {{ {body} }} }}");
        assert!(actions_of(&source).unwrap().is_empty());
    }
}
