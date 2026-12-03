use super::*;

/// The text of one instruction, as it stands in a migration file.
pub(crate) fn write(instruction: &Instruction) -> String {
    match instruction {
        Instruction::Create(what) => match what {
            Create::Table {
                schema,
                forward,
                file,
            } => data::table::create::write(schema, &forward.iter().collect::<Vec<_>>(), *file),
            Create::Column { table, column } => data::column::create::write(table, column),
            Create::Key {
                table,
                name,
                key,
                file,
            } => match file {
                File::Migration => data::key::create::write(table, name, key),
                File::Snapshot => data::key::create::snapshot_key(table, name, key),
            },
            Create::CycleKeys { keys } => data::key::create::cycle_keys(&borrowed(keys)),
            Create::Index {
                table,
                named_for,
                index,
                file,
            } => data::index::create::write(table, guard(named_for, *file), index),
            Create::EnumType(CreateEnumType { name, values }) => {
                data::enum_type::create::write(name, values)
            }
            Create::EnumValue(CreateEnumValue { enum_name, value }) => {
                data::enum_value::create::write(enum_name, value)
            }
        },
        Instruction::Delete(what) => match what {
            Delete::Table { name, if_exists } => data::table::delete::write(name, *if_exists),
            Delete::Column { table, column } => data::column::delete::write(table, &column.name),
            Delete::Key {
                table, name, file, ..
            } => match file {
                File::Migration => data::key::delete::write(table, name),
                File::Snapshot => data::key::delete::snapshot_key(table, name),
            },
            Delete::CycleKeys { keys } => data::key::delete::cycle_keys(&borrowed(keys)),
            Delete::Index {
                table,
                named_for,
                index,
                file,
            } => data::index::delete::write(table, guard(named_for, *file), index),
            Delete::EnumType(DeleteEnumType { name, .. }) => data::enum_type::delete::write(name),
            Delete::EnumValue(DeleteEnumValue {
                enum_name,
                value,
                change_to,
            }) => data::enum_value::delete::write(enum_name, value, change_to.as_deref()),
        },
        Instruction::Modify(what) => match what {
            Modify::Column { table, from, to } => data::column::update::write(table, from, to),
            Modify::ColumnType { column, from, to } => {
                data::column::update::type_change(column, *from, *to)
            }
            Modify::EnumColumn { table, from, to } => {
                data::enum_column::update::write(table, from, to)
            }
        },
        Instruction::Rename(what) => match what {
            Rename::Table { from, to } => data::table::rename::write(from, to),
            Rename::Column { table, from, to } => data::column::rename::write(table, from, to),
            Rename::Key {
                table,
                from,
                to,
                key,
                target,
            } => data::key::rename::write(
                table,
                &fk_constraint_name(&from.0, &key.from_column, &from.1),
                (to.0.as_str(), to.1.as_str()),
                key,
                target,
            ),
            Rename::Index { table, from, to } => data::index::rename::write(
                table,
                (&from.0, from.1.as_str()),
                (&to.0, to.1.as_str()),
            ),
            Rename::EnumType(RenameEnumType { from, to }) => {
                data::enum_type::rename::write(from, to)
            }
            Rename::EnumValue(RenameEnumValue {
                enum_name,
                from,
                to,
                places,
            }) => data::enum_value::rename::write(enum_name, from, to, places),
        },
    }
}
