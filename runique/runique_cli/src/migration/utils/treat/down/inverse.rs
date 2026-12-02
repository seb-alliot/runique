use crate::migration::{
    data::{
        enum_type::{create::CreateEnumType, delete::DeleteEnumType, rename::RenameEnumType},
        enum_value::{create::CreateEnumValue, delete::DeleteEnumValue, rename::RenameEnumValue},
    },
    orchestrator::instruction::{Create, Delete, Instruction, Modify, Rename},
};

impl Instruction {
    /// What undoes this instruction: what was created is deleted, what was
    /// deleted is created again, and a change or a rename is the same case
    /// with its two values the other way round. `None` when nothing undoes
    /// it.
    pub(crate) fn inverse(&self) -> Option<Instruction> {
        Some(match self {
            Instruction::Create(what) => Instruction::Delete(match what {
                Create::Table { schema, .. } => Delete::Table {
                    name: schema.table_name.clone(),
                    if_exists: false,
                },
                Create::Column { table, column } => Delete::Column {
                    table: table.clone(),
                    column: column.clone(),
                },
                Create::Key {
                    table,
                    name,
                    key,
                    file,
                } => Delete::Key {
                    table: table.clone(),
                    name: name.clone(),
                    key: key.clone(),
                    file: *file,
                },
                Create::CycleKeys { keys } => Delete::CycleKeys { keys: keys.clone() },
                Create::Index {
                    table,
                    named_for,
                    index,
                    file,
                } => Delete::Index {
                    table: table.clone(),
                    named_for: named_for.clone(),
                    index: index.clone(),
                    file: *file,
                },
                Create::EnumType(CreateEnumType { name, values }) => {
                    Delete::EnumType(DeleteEnumType {
                        name: name.clone(),
                        values: values.clone(),
                    })
                }
                // Postgres cannot take a value out of an enum type.
                Create::EnumValue(CreateEnumValue { .. }) => return None,
            }),
            Instruction::Delete(what) => Instruction::Create(match what {
                // The file that drops a table writes its way back itself,
                // from the table's snapshot.
                Delete::Table { .. } => return None,
                Delete::Column { table, column } => Create::Column {
                    table: table.clone(),
                    column: column.clone(),
                },
                Delete::Key {
                    table,
                    name,
                    key,
                    file,
                } => Create::Key {
                    table: table.clone(),
                    name: name.clone(),
                    key: key.clone(),
                    file: *file,
                },
                Delete::CycleKeys { keys } => Create::CycleKeys { keys: keys.clone() },
                Delete::Index {
                    table,
                    named_for,
                    index,
                    file,
                } => Create::Index {
                    table: table.clone(),
                    named_for: named_for.clone(),
                    index: index.clone(),
                    file: *file,
                },
                Delete::EnumType(DeleteEnumType { name, values }) => {
                    Create::EnumType(CreateEnumType {
                        name: name.clone(),
                        values: values.clone(),
                    })
                }
                Delete::EnumValue(DeleteEnumValue { enum_name, value }) => {
                    Create::EnumValue(CreateEnumValue {
                        enum_name: enum_name.clone(),
                        value: value.clone(),
                    })
                }
            }),
            Instruction::Modify(what) => Instruction::Modify(match what {
                Modify::Column { table, from, to } => Modify::Column {
                    table: table.clone(),
                    from: to.clone(),
                    to: from.clone(),
                },
                // Not migrated yet: nothing was done, nothing is undone.
                Modify::ColumnType { .. } => return None,
                Modify::EnumColumn { table, from, to } => Modify::EnumColumn {
                    table: table.clone(),
                    from: to.clone(),
                    to: from.clone(),
                },
            }),
            Instruction::Rename(what) => Instruction::Rename(match what {
                Rename::Table { from, to } => Rename::Table {
                    from: to.clone(),
                    to: from.clone(),
                },
                Rename::Column { table, from, to } => Rename::Column {
                    table: table.clone(),
                    from: to.clone(),
                    to: from.clone(),
                },
                Rename::Key {
                    table,
                    from,
                    to,
                    key,
                    target,
                } => Rename::Key {
                    table: table.clone(),
                    from: to.clone(),
                    to: from.clone(),
                    key: key.clone(),
                    target: target.clone(),
                },
                Rename::Index { table, from, to } => Rename::Index {
                    table: table.clone(),
                    from: to.clone(),
                    to: from.clone(),
                },
                Rename::EnumType(RenameEnumType { from, to }) => Rename::EnumType(RenameEnumType {
                    from: to.clone(),
                    to: from.clone(),
                }),
                Rename::EnumValue(RenameEnumValue {
                    enum_name,
                    from,
                    to,
                    places,
                }) => Rename::EnumValue(RenameEnumValue {
                    enum_name: enum_name.clone(),
                    from: to.clone(),
                    to: from.clone(),
                    places: places.clone(),
                }),
            }),
        })
    }
}
