use runique_dsl::ast::{IndexTest, IndexValue};

use super::tracked::{Snapshots, TrackedEnum, TrackedTable, named};
use crate::migration::{
    builder_rollback::changes::SchemaChange,
    data::enum_type::written_name,
    types::{ParsedColumn, ParsedEnum, ParsedIndex, ParsedSchema},
    utils::enum_name_of,
};

/// What taking back a migration changes: its `down`, with what only its
/// `up` says. An extension stays in the database, but the table no longer
/// asks for it; a value merged comes back with nothing that tells which one
/// took its rows.
pub(crate) fn undone_changes(up: Vec<SchemaChange>, down: Vec<SchemaChange>) -> UndoneChanges {
    let mut undone = UndoneChanges {
        changes: down,
        ..UndoneChanges::default()
    };
    for change in up {
        match change {
            SchemaChange::ExtensionCreated { name } => undone.extensions.push(name),
            SchemaChange::EnumValueMerged { name, value, to } => {
                let back = SchemaChange::EnumValueAdded {
                    name: name.clone(),
                    value: value.clone(),
                };
                if !undone.changes.contains(&back) {
                    undone.changes.push(back);
                }
                undone.merged.push((name, value, to));
            }
            _ => {}
        }
    }
    undone
}

#[derive(Debug, Default)]
pub(crate) struct UndoneChanges {
    changes: Vec<SchemaChange>,
    /// The extensions the `up` created.
    extensions: Vec<String>,
    /// (enum, value back in it, value that took its rows).
    merged: Vec<(String, String, String)>,
}

impl Snapshots {
    /// Takes back one migration. `extended` is the table it adds columns of
    /// an `extend!{}` block to, when it does.
    pub(crate) fn roll_back(&mut self, undone: UndoneChanges, extended: Option<&str>) {
        let mut touched: Vec<String> = extended.map(str::to_string).into_iter().collect();
        for change in undone.changes {
            if let Some(table) = table_after(&change)
                && !touched.contains(&table)
            {
                touched.push(table);
            }
            self.apply(change, extended);
        }
        for (name, value, to) in undone.merged {
            if let Some(known) = self.enum_named(&name)
                && let Some((_, started_as)) = known.values.iter().find(|(held, _)| *held == to)
            {
                known.merged.push((value, started_as.clone()));
            }
        }
        for table in &mut self.tables {
            if touched.contains(&table.schema.table_name) {
                table
                    .schema
                    .extensions
                    .retain(|name| !undone.extensions.contains(name));
            }
            ask_for_the_extensions_of_the_indexes(&mut table.schema);
        }
        // An extension with nothing left was not there before.
        self.tables
            .retain(|table| !table.extension || !table.schema.columns.is_empty());
        self.give_the_columns_their_values();
    }

    fn table(&mut self, name: &str) -> Option<&mut TrackedTable> {
        self.tables
            .iter_mut()
            .find(|table| table.schema.table_name == name)
    }

    fn enum_named(&mut self, name: &str) -> Option<&mut TrackedEnum> {
        let name = written_name(name);
        self.enums
            .iter_mut()
            .find(|known| known.parsed.name == name)
    }

    /// The columns of the enum `name`, with their tables.
    fn tables_of_enum(
        &mut self,
        name: &str,
    ) -> impl Iterator<Item = (&mut ParsedSchema, Vec<String>)> {
        let name = written_name(name);
        self.tables.iter_mut().filter_map(move |table| {
            let columns: Vec<String> = table
                .schema
                .columns
                .iter()
                .filter(|column| uses(column, &name))
                .map(|column| column.name.clone())
                .collect();
            (!columns.is_empty()).then_some((&mut table.schema, columns))
        })
    }

    fn apply(&mut self, change: SchemaChange, extended: Option<&str>) {
        match change {
            SchemaChange::TableCreated(schema) => {
                self.tables
                    .retain(|table| table.schema.table_name != schema.table_name);
                self.tables.push(TrackedTable::brought(schema, false));
            }
            SchemaChange::TableDropped { table } => {
                self.tables.retain(|known| known.schema.table_name != table);
            }
            SchemaChange::TableRenamed { from, to } => self.rename_table(&from, &to),
            SchemaChange::ColumnAdded { table, column } => {
                if self.table(&table).is_none() && extended == Some(&table) {
                    let schema = ParsedSchema {
                        table_name: table.clone(),
                        ..ParsedSchema::default()
                    };
                    self.tables.push(TrackedTable {
                        started_as: Some(table.clone()),
                        ..TrackedTable::brought(schema, true)
                    });
                }
                if let Some(known) = self.table(&table) {
                    known.columns.push((column.name.clone(), None));
                    known.schema.columns.push(column);
                }
            }
            SchemaChange::ColumnDropped { table, column } => {
                if let Some(known) = self.table(&table) {
                    drop_column(known, &column);
                }
            }
            SchemaChange::ColumnRenamed { table, from, to } => {
                self.rename_column(&table, &from, &to);
            }
            SchemaChange::ColumnRedefined { table, column } => {
                if let Some(known) = self.column(&table, &column.name) {
                    *known = column;
                }
            }
            SchemaChange::ColumnRetyped {
                table,
                column,
                nullable,
            } => {
                if let Some(known) = self.column(&table, &column.name) {
                    *known = ParsedColumn {
                        nullable: nullable.unwrap_or(known.nullable),
                        has_default_now: known.has_default_now,
                        default_value: known.default_value.clone(),
                        ..column
                    };
                }
            }
            SchemaChange::IndexCreated { table, index } => {
                if let Some(known) = self.table(&table) {
                    known.schema.indexes.retain(|held| held.name != index.name);
                    known.schema.indexes.push(index);
                }
            }
            SchemaChange::IndexDropped { table, name } => {
                if let Some(known) = self.table(&table) {
                    known.schema.indexes.retain(|held| held.name != name);
                }
            }
            SchemaChange::KeyAdded { table, key } => {
                if let Some(known) = self.table(&table) {
                    let key = named(&key, &table);
                    known
                        .schema
                        .foreign_keys
                        .retain(|held| held.name != key.name);
                    known.schema.foreign_keys.push(key);
                }
            }
            SchemaChange::KeyRemoved { table, name } => {
                if let Some(known) = self.table(&table) {
                    known
                        .schema
                        .foreign_keys
                        .retain(|held| held.name.as_deref() != Some(&name));
                }
            }
            SchemaChange::KeyRenamed { table, from, key } => {
                if let Some(known) = self.table(&table) {
                    let key = named(&key, &table);
                    for held in &mut known.schema.foreign_keys {
                        if held.name.as_deref() == Some(&from) {
                            held.name.clone_from(&key.name);
                        }
                    }
                }
            }
            SchemaChange::ExtensionCreated { .. } => {}
            SchemaChange::EnumCreated { name, values } => {
                let name = written_name(&name);
                self.enums.retain(|known| known.parsed.name != name);
                let mut known = TrackedEnum::read(ParsedEnum {
                    name,
                    values,
                    ..ParsedEnum::default()
                });
                known.started_as = None;
                for (_, started_as) in &mut known.values {
                    *started_as = None;
                }
                self.enums.push(known);
            }
            SchemaChange::EnumDropped { name } => {
                let name = written_name(&name);
                self.enums.retain(|known| known.parsed.name != name);
            }
            SchemaChange::EnumRenamed { from, to } => {
                for (schema, columns) in self.tables_of_enum(&from) {
                    for column in schema.columns.iter_mut() {
                        if columns.contains(&column.name) {
                            column.enum_name = Some(written_name(&to));
                        }
                    }
                }
                if let Some(known) = self.enum_named(&from) {
                    known.parsed.name = written_name(&to);
                }
            }
            SchemaChange::EnumValueAdded { name, value } => {
                self.change_values(&name, |values| {
                    if !values.contains(&value) {
                        values.push(value.clone());
                    }
                });
                if let Some(known) = self.enum_named(&name)
                    && !known.parsed.values.contains(&value)
                {
                    known.parsed.values.push(value.clone());
                    known.values.push((value, None));
                }
            }
            SchemaChange::EnumValueRemoved { name, value }
            | SchemaChange::EnumValueMerged { name, value, .. } => {
                self.change_values(&name, |values| values.retain(|held| *held != value));
                if let Some(known) = self.enum_named(&name) {
                    known.parsed.values.retain(|held| *held != value);
                    known.values.retain(|(held, _)| *held != value);
                    known.merged.retain(|(held, _)| *held != value);
                }
            }
            SchemaChange::EnumValueRenamed { name, from, to } => {
                self.rename_value(&name, &from, &to);
            }
        }
    }

    fn column(&mut self, table: &str, name: &str) -> Option<&mut ParsedColumn> {
        self.table(table)?
            .schema
            .columns
            .iter_mut()
            .find(|column| column.name == name)
    }

    /// The keys to the table follow it, as they do in the database.
    fn rename_table(&mut self, from: &str, to: &str) {
        for table in &mut self.tables {
            for key in &mut table.schema.foreign_keys {
                if key.to_table == from {
                    key.to_table = to.to_string();
                }
            }
        }
        if let Some(known) = self.table(from) {
            known.schema.table_name = to.to_string();
        }
    }

    /// The indexes and the keys on the column follow it, those of the other
    /// tables to it too.
    fn rename_column(&mut self, table: &str, from: &str, to: &str) {
        let now = |name: &str| match name == from {
            true => to.to_string(),
            false => name.to_string(),
        };
        for other in &mut self.tables {
            let own = other.schema.table_name == table;
            for key in &mut other.schema.foreign_keys {
                if key.to_table == table {
                    key.to_column = now(&key.to_column);
                    for (_, target) in &mut key.more_columns {
                        *target = now(target);
                    }
                }
                if own {
                    key.from_column = now(&key.from_column);
                    for (column, _) in &mut key.more_columns {
                        *column = now(column);
                    }
                }
            }
        }
        let Some(known) = self.table(table) else {
            return;
        };
        for column in &mut known.schema.columns {
            // An enum without a name of its own has the one of its column.
            if column.name == from && !column.enum_string_values.is_empty() {
                column.enum_name = Some(enum_name_of(column));
            }
            column.name = now(&column.name);
        }
        for (name, _) in &mut known.columns {
            *name = now(name);
        }
        for name in &mut known.schema.key_columns {
            *name = now(name);
        }
        for index in &mut known.schema.indexes {
            *index = index.with_columns(now);
        }
    }

    /// Changes the values of the columns of the enum `name`: a project may
    /// have no snapshot of it.
    fn change_values(&mut self, name: &str, change: impl Fn(&mut Vec<String>)) {
        for (schema, columns) in self.tables_of_enum(name) {
            for column in schema.columns.iter_mut() {
                if columns.contains(&column.name) {
                    change(&mut column.enum_string_values);
                }
            }
        }
    }

    /// The defaults and the conditions that hold the value follow it, as
    /// they do in the database.
    fn rename_value(&mut self, name: &str, from: &str, to: &str) {
        let renamed = |values: &mut Vec<String>| {
            for value in values.iter_mut().filter(|value| *value == from) {
                *value = to.to_string();
            }
        };
        self.change_values(name, renamed);
        for (schema, columns) in self.tables_of_enum(name) {
            for column in schema.columns.iter_mut() {
                if columns.contains(&column.name)
                    && column.default_value.as_deref() == Some(&format!("{from:?}"))
                {
                    column.default_value = Some(format!("{to:?}"));
                }
            }
            for index in &mut schema.indexes {
                rename_in_condition(index, &columns, from, to);
            }
        }
        if let Some(known) = self.enum_named(name) {
            renamed(&mut known.parsed.values);
            for (value, _) in known.values.iter_mut().chain(&mut known.merged) {
                if value == from {
                    *value = to.to_string();
                }
            }
        }
    }

    /// The enum columns hold the values of their enum.
    fn give_the_columns_their_values(&mut self) {
        let enums: Vec<ParsedEnum> = self
            .enums
            .iter()
            .map(|known| known.parsed.clone())
            .collect();
        for table in &mut self.tables {
            crate::migration::with_enum_values(&mut table.schema, &enums);
        }
    }
}

fn uses(column: &ParsedColumn, name: &str) -> bool {
    !column.enum_string_values.is_empty() && enum_name_of(column) == name
}

fn rename_in_condition(index: &mut ParsedIndex, columns: &[String], from: &str, to: &str) {
    for condition in &mut index.condition {
        if !columns.contains(&condition.column) {
            continue;
        }
        if let IndexTest::Eq(IndexValue::Text(value)) | IndexTest::Ne(IndexValue::Text(value)) =
            &mut condition.test
            && value == from
        {
            *value = to.to_string();
        }
    }
}

/// The indexes and the keys on the column go with it, as they do in the
/// database.
fn drop_column(table: &mut TrackedTable, column: &str) {
    table.columns.retain(|(name, _)| name != column);
    let schema = &mut table.schema;
    schema.columns.retain(|held| held.name != column);
    schema.indexes.retain(|index| {
        !index.columns.iter().any(|name| name == column)
            && !index.condition.iter().any(|test| test.column == column)
    });
    schema
        .foreign_keys
        .retain(|key| !key.columns().any(|(from, _)| from == column));
}

/// A table asks for the extensions its indexes need.
fn ask_for_the_extensions_of_the_indexes(schema: &mut ParsedSchema) {
    let needed: Vec<&str> = schema
        .indexes
        .iter()
        .filter_map(|index| index.method.as_ref()?.extension())
        .collect();
    for name in needed {
        if !schema.extensions.iter().any(|known| known == name) {
            schema.extensions.push(name.to_string());
        }
    }
}

/// The table `change` is about, by the name it has after it.
fn table_after(change: &SchemaChange) -> Option<String> {
    match change {
        SchemaChange::TableCreated(schema) => Some(schema.table_name.clone()),
        SchemaChange::TableRenamed { to, .. } => Some(to.clone()),
        SchemaChange::ColumnAdded { table, .. }
        | SchemaChange::ColumnDropped { table, .. }
        | SchemaChange::ColumnRenamed { table, .. }
        | SchemaChange::ColumnRedefined { table, .. }
        | SchemaChange::ColumnRetyped { table, .. }
        | SchemaChange::IndexCreated { table, .. }
        | SchemaChange::IndexDropped { table, .. }
        | SchemaChange::KeyAdded { table, .. }
        | SchemaChange::KeyRemoved { table, .. }
        | SchemaChange::KeyRenamed { table, .. } => Some(table.clone()),
        SchemaChange::TableDropped { .. }
        | SchemaChange::ExtensionCreated { .. }
        | SchemaChange::EnumCreated { .. }
        | SchemaChange::EnumDropped { .. }
        | SchemaChange::EnumRenamed { .. }
        | SchemaChange::EnumValueAdded { .. }
        | SchemaChange::EnumValueRemoved { .. }
        | SchemaChange::EnumValueMerged { .. }
        | SchemaChange::EnumValueRenamed { .. } => None,
    }
}
