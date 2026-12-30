//! The snapshots in memory, each thing with the name it has in the models.
use anyhow::Result;

use crate::migration::{
    builder_data::read::collect_data::snapshots as snapshot,
    extend_snapshot_file_path, read_enum_snapshots, table_snapshot_on_disk,
    types::{ParsedEnum, ParsedFk, ParsedSchema},
};

/// A table or an extension. Its keys all have a name while the migrations
/// are taken back: one built from the names of the tables would change with
/// them, which the database doesn't do.
#[derive(Clone, Debug)]
pub(super) struct TrackedTable {
    pub(super) schema: ParsedSchema,
    /// What an `extend!{}` block adds to a table of the framework.
    pub(super) extension: bool,
    /// Whether the snapshot says the lengths of its columns.
    pub(super) lengths: bool,
    /// The name of the table before anything was taken back; `None` when
    /// taking back a migration brought it.
    pub(super) started_as: Option<String>,
    /// The same for each column: (its name, the one it had).
    pub(super) columns: Vec<(String, Option<String>)>,
}

#[derive(Clone, Debug)]
pub(super) struct TrackedEnum {
    pub(super) parsed: ParsedEnum,
    /// Each value: (its name, the one it had).
    pub(super) values: Vec<(String, Option<String>)>,
    /// The values the migrations had merged: (the value back in the enum,
    /// the name the one that took its rows had).
    pub(super) merged: Vec<(String, Option<String>)>,
    pub(super) started_as: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Snapshots {
    pub(super) tables: Vec<TrackedTable>,
    pub(super) enums: Vec<TrackedEnum>,
}

impl TrackedTable {
    fn read(mut schema: ParsedSchema, extension: bool, lengths: bool) -> Self {
        for index in 0..schema.foreign_keys.len() {
            let key = named(&schema.foreign_keys[index], &schema.table_name);
            schema.foreign_keys[index] = key;
        }
        Self {
            started_as: Some(schema.table_name.clone()),
            columns: schema
                .columns
                .iter()
                .map(|column| (column.name.clone(), Some(column.name.clone())))
                .collect(),
            schema,
            extension,
            lengths,
        }
    }

    /// A table a migration taken back brings.
    pub(super) fn brought(schema: ParsedSchema, extension: bool) -> Self {
        let mut table = Self::read(schema, extension, true);
        table.started_as = None;
        for (_, started_as) in &mut table.columns {
            *started_as = None;
        }
        table
    }

    /// The schema as a snapshot holds it: a key named after its tables
    /// has no name of its own.
    pub(super) fn written(&self) -> ParsedSchema {
        let mut schema = self.schema.clone();
        for key in &mut schema.foreign_keys {
            let unnamed = ParsedFk {
                name: None,
                ..key.clone()
            };
            if key.name.as_deref() == Some(&unnamed.name_in(&schema.table_name)) {
                key.name = None;
            }
        }
        schema
    }
}

/// `key` with the name it has in the database.
pub(super) fn named(key: &ParsedFk, table: &str) -> ParsedFk {
    ParsedFk {
        name: Some(key.name_in(table)),
        ..key.clone()
    }
}

impl TrackedEnum {
    pub(super) fn read(parsed: ParsedEnum) -> Self {
        Self {
            values: parsed
                .values
                .iter()
                .map(|value| (value.clone(), Some(value.clone())))
                .collect(),
            merged: Vec::new(),
            started_as: Some(parsed.name.clone()),
            parsed,
        }
    }
}

impl Snapshots {
    /// The snapshots of the tables, of the extensions and of the enums.
    pub(crate) fn read(migrations_path: &str) -> Result<Self> {
        let mut tables = Vec::new();
        for schema in snapshot::read_all(migrations_path)? {
            let path = table_snapshot_on_disk(migrations_path, &schema.table_name);
            let lengths = snapshot::records_lengths(&path)?;
            tables.push(TrackedTable::read(schema, false, lengths));
        }
        for schema in snapshot::read_extend(migrations_path)? {
            let path = extend_snapshot_file_path(migrations_path, &schema.table_name);
            let lengths = snapshot::records_lengths(&path)?;
            tables.push(TrackedTable::read(schema, true, lengths));
        }
        Ok(Self {
            tables,
            enums: read_enum_snapshots(migrations_path)?
                .into_iter()
                .map(TrackedEnum::read)
                .collect(),
        })
    }

    #[cfg(test)]
    pub(crate) fn of(tables: Vec<ParsedSchema>, enums: Vec<ParsedEnum>) -> Self {
        Self {
            tables: tables
                .into_iter()
                .map(|schema| TrackedTable::read(schema, false, true))
                .collect(),
            enums: enums.into_iter().map(TrackedEnum::read).collect(),
        }
    }

    /// The schemas and the enums, as the snapshots hold them.
    #[cfg(test)]
    pub(crate) fn schemas(&self) -> (Vec<ParsedSchema>, Vec<ParsedEnum>) {
        (
            self.tables.iter().map(TrackedTable::written).collect(),
            self.enums
                .iter()
                .map(|known| known.parsed.clone())
                .collect(),
        )
    }
}
