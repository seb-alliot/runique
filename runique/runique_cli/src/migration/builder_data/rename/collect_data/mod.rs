//! Rename 1: what the finds found.
use super::Rename;
use crate::migration::{
    builder_data::read::{
        ReadState,
        apply::compared::{compared_enums, compared_extensions, compared_tables},
        treat::NameChange,
    },
    data::{
        column::{self, rename::RenameColumn},
        enum_type::{self, rename::RenameEnumType},
        enum_value::{self, rename::RenameEnumValue},
        index::{self, rename::RenameIndex},
        key::{self, rename::RenameKey},
        table::{self, rename::RenameTable},
    },
    types::{ParsedEnum, ParsedSchema},
    utils::{Couple, snapshot_of},
};

/// The renames the finds found.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct RenameFound(pub Vec<Rename>);

impl RenameFound {
    /// Everything renamed in the run, from what the read handed over: the
    /// tables, then in each table the keys, the indexes and the columns;
    /// the columns of the extended framework tables; the enums and their
    /// values.
    pub(crate) fn collect(state: &ReadState) -> Self {
        let tables = table::rename::find(
            &state.renames,
            &state.models,
            &state.paused,
            &state.snapshots,
        );
        let mut found: Vec<Rename> = tables.iter().cloned().map(Rename::Table).collect();
        let compared = compared_tables(state, &tables);
        // A key follows the columns renamed in the table it points to.
        let in_run = Self(
            compared
                .iter()
                .flat_map(|(previous, current)| Self::collect_columns(previous, current).0)
                .collect(),
        );
        for (previous, current) in compared {
            let columns = Self::collect_columns(&previous, current);
            found.extend(Self::collect_keys(&previous, current, &tables, &in_run).0);
            found.extend(Self::collect_indexes(&previous, current, &columns).0);
            found.extend(columns.0);
        }
        for (previous, block) in compared_extensions(state) {
            if let Some(previous) = previous {
                found.extend(Self::collect_columns(previous, &block).0);
            }
        }
        let (before, declared) = compared_enums(state);
        found.extend(Self::collect_enums(&before, &declared).0);
        Self(found)
    }

    /// What was found in the table `table`: its columns, its keys and its
    /// indexes.
    pub fn in_table(&self, table: &str) -> Self {
        Self(
            self.0
                .iter()
                .filter(|rename| rename.in_table(table))
                .cloned()
                .collect(),
        )
    }

    /// What is renamed in the enums, `previous` being those the database has
    /// and `current` those the models declare. In the order of `current`:
    /// the type of an enum, then its values, compared with the ones it had
    /// under its former name.
    pub fn collect_enums(previous: &[ParsedEnum], current: &[ParsedEnum]) -> Self {
        let types = enum_type::rename::find(previous, current);
        let mut found = Vec::new();
        let sides: Vec<_> = types.iter().map(RenameEnumType::sides).collect();
        for declared in current {
            if let Some(rename) = types.iter().find(|rename| rename.to == declared.name) {
                found.push(Rename::EnumType(rename.clone()));
            }
            if let Some(snapshot) =
                snapshot_of(&declared.name, previous, &sides, |known| &known.name)
            {
                found.extend(
                    enum_value::rename::find(snapshot, declared)
                        .into_iter()
                        .map(Rename::EnumValue),
                );
            }
        }
        Self(found)
    }

    /// The tables renamed: the renames the models declare (`declared`) that
    /// hold against the `snapshots`, `schemas` being the tables of the
    /// models and `paused` those of the models set aside.
    pub fn collect_tables(
        declared: &[NameChange],
        schemas: &[ParsedSchema],
        paused: &[String],
        snapshots: &[ParsedSchema],
    ) -> Self {
        Self(
            table::rename::find(declared, schemas, paused, snapshots)
                .into_iter()
                .map(Rename::Table)
                .collect(),
        )
    }

    /// The tables renamed.
    pub fn tables(&self) -> Vec<RenameTable> {
        super::tables(self.0.iter())
    }

    /// What is renamed in the columns of a table, `previous` being its
    /// snapshot and `current` its model.
    pub fn collect_columns(previous: &ParsedSchema, current: &ParsedSchema) -> Self {
        let (prev_cols, curr_cols) = (column::by_name(previous), column::by_name(current));
        Self(
            column::rename::find(&current.table_name, &prev_cols, &curr_cols)
                .into_iter()
                .map(Rename::Column)
                .collect(),
        )
    }

    /// The keys of a table whose name holds a renamed table, `previous`
    /// being its snapshot, under the name the table had, and `current` its
    /// model: `renames` are the tables renamed in the run, `columns` what is
    /// renamed in the columns of its tables.
    pub fn collect_keys(
        previous: &ParsedSchema,
        current: &ParsedSchema,
        renames: &[RenameTable],
        columns: &Self,
    ) -> Self {
        Self(
            key::rename::find(previous, current, renames, &columns.columns())
                .into_iter()
                .map(Rename::Key)
                .collect(),
        )
    }

    /// The indexes of a renamed table that were named after its former
    /// name, `previous` being its snapshot, under that name, and `current`
    /// its model, `columns` what is renamed in its columns. None when the
    /// table keeps its name.
    pub fn collect_indexes(
        previous: &ParsedSchema,
        current: &ParsedSchema,
        columns: &Self,
    ) -> Self {
        match previous.table_name == current.table_name {
            true => Self::default(),
            false => Self(
                index::rename::find(previous, current, &columns.columns())
                    .into_iter()
                    .map(Rename::Index)
                    .collect(),
            ),
        }
    }

    /// The keys renamed.
    pub fn keys(&self) -> Vec<RenameKey> {
        super::keys(self.0.iter())
    }

    /// The indexes renamed.
    pub fn indexes(&self) -> Vec<RenameIndex> {
        super::indexes(self.0.iter())
    }

    /// The columns renamed.
    pub fn columns(&self) -> Vec<RenameColumn> {
        super::columns(self.0.iter())
    }

    /// The enum types renamed.
    pub fn enum_types(&self) -> Vec<RenameEnumType> {
        super::enum_types(self.0.iter())
    }

    /// The values renamed in the enum `enum_name`.
    pub fn enum_values(&self, enum_name: &str) -> Vec<RenameEnumValue> {
        super::enum_values(self.0.iter(), enum_name)
    }
}
