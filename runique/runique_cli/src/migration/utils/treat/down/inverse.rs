use crate::migration::{
    data::{
        column::{Fill, create::default_value},
        enum_type::{create::CreateEnumType, delete::DeleteEnumType, rename::RenameEnumType},
        enum_value::{create::CreateEnumValue, delete::DeleteEnumValue, rename::RenameEnumValue},
    },
    orchestrator::instruction::{Create, Delete, Instruction, Modify, Rename},
    types::ParsedColumn,
};

/// A column dropped, as `down` adds it again. Required without a default, its
/// rows need a value: it is asked for then.
fn brought_back(column: &ParsedColumn) -> ParsedColumn {
    let given = column.nullable || column.has_default_now || column.default_value.is_some();
    ParsedColumn {
        fill: (!given).then_some(Fill::AskedByDown),
        ..column.clone()
    }
}

/// What a changed column was, as `down` gives it back. When it becomes
/// required again, its empty rows take its default, or a value asked for
/// then.
fn required_again(column: &ParsedColumn) -> ParsedColumn {
    ParsedColumn {
        fill: default_value(column).is_none().then_some(Fill::AskedByDown),
        ..column.clone()
    }
}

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
                    target,
                    file,
                } => Delete::Key {
                    table: table.clone(),
                    name: name.clone(),
                    key: key.clone(),
                    target: target.clone(),
                    file: *file,
                },
                Create::CycleKeys { keys } => Delete::CycleKeys { keys: keys.clone() },
                Create::Index { table, index, file } => Delete::Index {
                    table: table.clone(),
                    index: index.clone(),
                    file: *file,
                },
                // Something else may use it since.
                Create::Extension { .. } => return None,
                Create::EnumType(CreateEnumType { name, values }) => {
                    Delete::EnumType(DeleteEnumType {
                        name: name.clone(),
                        values: values.clone(),
                    })
                }
                Create::EnumValue(added) => Delete::AddedEnumValue(added.clone()),
            }),
            Instruction::Delete(what) => Instruction::Create(match what {
                // The file that drops a table writes its way back itself,
                // from the table's snapshot.
                Delete::Table { .. } => return None,
                Delete::Column { table, column } => Create::Column {
                    table: table.clone(),
                    column: brought_back(column),
                },
                Delete::Key {
                    table,
                    name,
                    key,
                    target,
                    file,
                } => Create::Key {
                    table: table.clone(),
                    name: name.clone(),
                    key: key.clone(),
                    target: target.clone(),
                    file: *file,
                },
                Delete::CycleKeys { keys } => Create::CycleKeys { keys: keys.clone() },
                Delete::Index { table, index, file } => Create::Index {
                    table: table.clone(),
                    index: index.clone(),
                    file: *file,
                },
                Delete::EnumType(DeleteEnumType { name, values }) => {
                    Create::EnumType(CreateEnumType {
                        name: name.clone(),
                        values: values.clone(),
                    })
                }
                Delete::EnumValue(DeleteEnumValue {
                    enum_name,
                    value,
                    change_to,
                    places,
                }) => Create::EnumValue(CreateEnumValue {
                    enum_name: enum_name.clone(),
                    value: value.clone(),
                    former_values: change_to.iter().cloned().collect(),
                    places: places.clone(),
                }),
                Delete::AddedEnumValue(added) => Create::EnumValue(added.clone()),
            }),
            Instruction::Modify(what) => Instruction::Modify(match what {
                Modify::Column { table, from, to } => Modify::Column {
                    table: table.clone(),
                    from: to.clone(),
                    to: required_again(from),
                },
                Modify::EnumColumn { table, from, to } => Modify::EnumColumn {
                    table: table.clone(),
                    from: to.clone(),
                    to: required_again(from),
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
