//! Create 1: what the finds found.
use super::Create;
use crate::migration::{
    builder_data::{
        read::{
            ReadState,
            apply::compared::{compared_enums, compared_extensions, compared_tables},
        },
        rename::RenameFound,
    },
    data::{
        column::{self, create::CreateColumn},
        enum_type::{self, create::CreateEnumType, rename::RenameEnumType},
        enum_value::{self, create::CreateEnumValue},
        extension,
        index::{self, create::CreateIndex},
        key::{self, create::CreateKey},
        table::{self, create::CreateTable},
    },
    types::{EnumStorage, ParsedEnum, ParsedSchema},
    utils::{following_renamed_enums, snapshot_of},
};

/// What the finds found to create.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CreateFound(pub Vec<Create>);

impl CreateFound {
    /// Everything created in the run, from what the read handed over: the
    /// tables Runique has not migrated yet, then in each table that has a
    /// snapshot its columns, its keys and its indexes; the columns of the
    /// extended framework tables; the enums and their values. `renamed` is
    /// what the variant `rename` found: what it names is not created.
    /// `storage`: how the database keeps an enum.
    pub(crate) fn collect(state: &ReadState, renamed: &RenameFound, storage: EnumStorage) -> Self {
        let mut found = Self::collect_tables(&state.models, &state.snapshots, renamed).0;
        for (previous, current) in compared_tables(state, &renamed.tables()) {
            let previous = following_renamed_enums(&previous, renamed, storage);
            found.extend(Self::collect_in_table(&previous, current, renamed));
        }
        for (previous, block) in compared_extensions(state) {
            match previous {
                Some(previous) => found.extend(Self::collect_in_table(previous, &block, renamed)),
                // First time: every column is new. Never a new table: the
                // framework's already exists.
                None => found.extend(block.columns.iter().map(|column| {
                    Create::Column(CreateColumn {
                        table: block.table_name.clone(),
                        column: column.clone(),
                    })
                })),
            }
        }
        let (before, declared) = compared_enums(state);
        found.extend(Self::collect_enums(&before, &declared, renamed).0);
        Self(found)
    }

    /// What is created in a table that has a snapshot, `previous`: its
    /// columns, its keys, its indexes and the extensions it needs.
    fn collect_in_table(
        previous: &ParsedSchema,
        current: &ParsedSchema,
        renamed: &RenameFound,
    ) -> Vec<Create> {
        let in_table = renamed.in_table(&current.table_name);
        let mut found = Self::collect_columns(previous, current, &in_table).0;
        found.extend(Self::collect_keys(previous, current, renamed).0);
        found.extend(Self::collect_indexes(previous, current, &in_table).0);
        found.extend(Self::collect_extensions(previous, current).0);
        found
    }

    /// What is created in the enums, `previous` being those the database
    /// has and `current` those the models declare: the types the database
    /// doesn't have, then the values added to those it has. `renamed` is
    /// what the variant `rename` found: what it names is not created.
    pub fn collect_enums(
        previous: &[ParsedEnum],
        current: &[ParsedEnum],
        renamed: &RenameFound,
    ) -> Self {
        let types = renamed.enum_types();
        let mut found: Vec<Create> = enum_type::create::find(previous, current, &types)
            .into_iter()
            .map(Create::EnumType)
            .collect();
        let sides: Vec<_> = types.iter().map(RenameEnumType::sides).collect();
        for declared in current {
            if let Some(snapshot) =
                snapshot_of(&declared.name, previous, &sides, |known| &known.name)
            {
                found.extend(
                    enum_value::create::find(
                        snapshot,
                        declared,
                        &renamed.enum_values(&declared.name),
                    )
                    .into_iter()
                    .map(Create::EnumValue),
                );
            }
        }
        Self(found)
    }

    /// The tables created: those of the models (`schemas`) Runique has not
    /// migrated yet, by the `snapshots`. `renamed` is what the variant
    /// `rename` found: a table that only takes another name is not created.
    pub fn collect_tables(
        schemas: &[ParsedSchema],
        snapshots: &[ParsedSchema],
        renamed: &RenameFound,
    ) -> Self {
        Self(
            table::create::find(schemas, snapshots, &renamed.tables())
                .into_iter()
                .map(Create::Table)
                .collect(),
        )
    }

    /// The tables created.
    pub fn tables(&self) -> Vec<CreateTable> {
        super::tables(self.0.iter())
    }

    /// What is created in the columns of a table, `previous` being its
    /// snapshot and `current` its model: the columns the snapshot doesn't
    /// have. `renamed` is what the variant `rename` found in the table.
    pub fn collect_columns(
        previous: &ParsedSchema,
        current: &ParsedSchema,
        renamed: &RenameFound,
    ) -> Self {
        let (prev_cols, curr_cols) = (column::by_name(previous), column::by_name(current));
        Self(
            column::create::find(
                &current.table_name,
                &prev_cols,
                &curr_cols,
                &renamed.columns(),
            )
            .into_iter()
            .map(Create::Column)
            .collect(),
        )
    }

    /// The keys created in a table, `previous` being its snapshot and
    /// `current` its model: those the model has and the snapshot has not.
    /// `renamed` is what the variant `rename` found in the run: a key that
    /// only changes its name is not created.
    pub fn collect_keys(
        previous: &ParsedSchema,
        current: &ParsedSchema,
        renamed: &RenameFound,
    ) -> Self {
        Self(
            key::create::find(previous, current, &renamed.tables(), &renamed.columns())
                .into_iter()
                .map(Create::Key)
                .collect(),
        )
    }

    /// The indexes created in a table, `previous` being its snapshot and
    /// `current` its model: those the model has and the snapshot has not.
    /// `renamed` is what the variant `rename` found in the table: an index
    /// that only changes its name is not created.
    pub fn collect_indexes(
        previous: &ParsedSchema,
        current: &ParsedSchema,
        renamed: &RenameFound,
    ) -> Self {
        Self(
            index::create::find(previous, current, &renamed.indexes(), &renamed.columns())
                .into_iter()
                .map(Create::Index)
                .collect(),
        )
    }

    /// The extensions a table needs now, `previous` being its snapshot and
    /// `current` its model.
    pub fn collect_extensions(previous: &ParsedSchema, current: &ParsedSchema) -> Self {
        Self(
            extension::create::find(previous, current)
                .into_iter()
                .map(Create::Extension)
                .collect(),
        )
    }

    /// The keys created.
    pub fn keys(&self) -> Vec<CreateKey> {
        super::keys(self.0.iter())
    }

    /// The indexes created.
    pub fn indexes(&self) -> Vec<CreateIndex> {
        super::indexes(self.0.iter())
    }

    /// The columns created.
    pub fn columns(&self) -> Vec<CreateColumn> {
        super::columns(self.0.iter())
    }

    /// The enum types created.
    pub fn enum_types(&self) -> Vec<CreateEnumType> {
        super::enum_types(self.0.iter())
    }

    /// The values added to the enum `enum_name`.
    pub fn enum_values(&self, enum_name: &str) -> Vec<CreateEnumValue> {
        super::enum_values(self.0.iter(), enum_name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{
        data::key::sample_key,
        types::{ParsedColumn, ParsedIndex},
    };

    fn schema(name: &str) -> ParsedSchema {
        ParsedSchema {
            table_name: name.into(),
            ..ParsedSchema::default()
        }
    }

    fn column() -> ParsedColumn {
        ParsedColumn {
            name: "note".into(),
            ..ParsedColumn::default()
        }
    }

    fn index() -> ParsedIndex {
        ParsedIndex {
            name: "idx_note".into(),
            columns: vec!["note".into()],
            unique: false,
            ..ParsedIndex::default()
        }
    }

    fn value(enum_name: &str, value: &str) -> CreateEnumValue {
        CreateEnumValue {
            enum_name: enum_name.into(),
            value: value.into(),
            ..CreateEnumValue::default()
        }
    }

    // One couple of each kind: each accessor hands back its own kind, whole,
    // and only that.
    fn one_of_each() -> CreateFound {
        CreateFound(vec![
            Create::Table(CreateTable {
                table: schema("plats"),
            }),
            Create::Column(CreateColumn {
                table: "plats".into(),
                column: column(),
            }),
            Create::Key(CreateKey {
                table: "plats".into(),
                key: sample_key(),
            }),
            Create::Index(CreateIndex {
                table: "plats".into(),
                index: index(),
            }),
            Create::EnumType(CreateEnumType {
                name: "mood".into(),
                values: vec!["Happy".into()],
            }),
            Create::EnumValue(value("mood", "Sad")),
            Create::EnumValue(value("kind", "Big")),
        ])
    }

    #[test]
    fn each_accessor_hands_back_its_own_kind() {
        let found = one_of_each();
        assert_eq!(
            found.tables(),
            [CreateTable {
                table: schema("plats")
            }]
        );
        assert_eq!(
            found.columns(),
            [CreateColumn {
                table: "plats".into(),
                column: column()
            }]
        );
        assert_eq!(
            found.keys(),
            [CreateKey {
                table: "plats".into(),
                key: sample_key()
            }]
        );
        assert_eq!(
            found.indexes(),
            [CreateIndex {
                table: "plats".into(),
                index: index()
            }]
        );
        assert_eq!(
            found.enum_types(),
            [CreateEnumType {
                name: "mood".into(),
                values: vec!["Happy".into()]
            }]
        );
    }

    #[test]
    fn the_values_of_an_enum_are_those_of_that_enum_only() {
        let found = one_of_each();
        assert_eq!(found.enum_values("mood"), [value("mood", "Sad")]);
        assert_eq!(found.enum_values("kind"), [value("kind", "Big")]);
        assert!(found.enum_values("other").is_empty());
    }

    #[test]
    fn nothing_found_hands_back_nothing() {
        let found = CreateFound::default();
        assert!(found.tables().is_empty());
        assert!(found.columns().is_empty());
        assert!(found.keys().is_empty());
        assert!(found.indexes().is_empty());
        assert!(found.enum_types().is_empty());
        assert!(found.enum_values("mood").is_empty());
    }
}
