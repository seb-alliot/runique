use crate::migration::steps::generate::instruction::{Create, Delete, Instruction, Modify, Rename};

impl<'a> Instruction<'a> {
    /// What undoes this instruction: what was created is deleted, what was
    /// deleted is created again, and a change or a rename is the same case
    /// with its two values the other way round. `None` when nothing undoes
    /// it.
    pub(crate) fn inverse(&self) -> Option<Instruction<'a>> {
        Some(match self {
            Instruction::Create(what) => Instruction::Delete(match *what {
                Create::Table { schema, .. } => Delete::Table {
                    name: &schema.table_name,
                    if_exists: false,
                },
                Create::Column { table, column } => Delete::Column { table, column },
                Create::Key {
                    table,
                    ref name,
                    key,
                    file,
                } => Delete::Key {
                    table,
                    name: name.clone(),
                    key,
                    file,
                },
                Create::CycleKeys { keys } => Delete::CycleKeys { keys },
                Create::Index {
                    table,
                    named_for,
                    index,
                    file,
                } => Delete::Index {
                    table,
                    named_for,
                    index,
                    file,
                },
                Create::EnumType { name, values } => Delete::EnumType { name, values },
                // Postgres cannot take a value out of an enum type.
                Create::EnumValue { .. } => return None,
            }),
            Instruction::Delete(what) => Instruction::Create(match *what {
                // The file that drops a table writes its way back itself,
                // from the table's snapshot.
                Delete::Table { .. } => return None,
                Delete::Column { table, column } => Create::Column { table, column },
                Delete::Key {
                    table,
                    ref name,
                    key,
                    file,
                } => Create::Key {
                    table,
                    name: name.clone(),
                    key,
                    file,
                },
                Delete::CycleKeys { keys } => Create::CycleKeys { keys },
                Delete::Index {
                    table,
                    named_for,
                    index,
                    file,
                } => Create::Index {
                    table,
                    named_for,
                    index,
                    file,
                },
                Delete::EnumType { name, values } => Create::EnumType { name, values },
                Delete::EnumValue { enum_name, value } => Create::EnumValue { enum_name, value },
            }),
            Instruction::Modify(what) => Instruction::Modify(match *what {
                Modify::Column { table, from, to } => Modify::Column {
                    table,
                    from: to,
                    to: from,
                },
                // Not migrated yet: nothing was done, nothing is undone.
                Modify::ColumnType { .. } => return None,
                Modify::EnumColumn { table, from, to } => Modify::EnumColumn {
                    table,
                    from: to,
                    to: from,
                },
            }),
            Instruction::Rename(what) => Instruction::Rename(match *what {
                Rename::Table { from, to } => Rename::Table { from: to, to: from },
                Rename::Column { table, from, to } => Rename::Column {
                    table,
                    from: to,
                    to: from,
                },
                Rename::Key {
                    table,
                    from,
                    to,
                    key,
                    target,
                } => Rename::Key {
                    table,
                    from: to,
                    to: from,
                    key,
                    target,
                },
                Rename::Index { table, from, to } => Rename::Index {
                    table,
                    from: to,
                    to: from,
                },
                Rename::EnumType { from, to } => Rename::EnumType { from: to, to: from },
                Rename::EnumValue {
                    enum_name,
                    from,
                    to,
                    places,
                } => Rename::EnumValue {
                    enum_name,
                    from: to,
                    to: from,
                    places,
                },
            }),
        })
    }
}
