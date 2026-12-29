//! Delete 1: what the finds found.
use super::Delete;
use crate::migration::{
    builder_data::{
        read::{
            ReadState,
            apply::compared::{compared_enums, compared_extensions, compared_tables},
            treat::with_enum_values,
        },
        rename::RenameFound,
    },
    data::{
        column::{self, delete::DeleteColumn},
        enum_type::{self, delete::DeleteEnumType, rename::RenameEnumType},
        enum_value::{self, delete::DeleteEnumValue},
        index::{self, delete::DeleteIndex},
        key::{self, delete::DeleteKey},
        table::{self, delete::DeleteTable},
    },
    types::{EnumStorage, ParsedEnum, ParsedSchema},
    utils::{following_renamed_enums, snapshot_of},
};

/// What the finds found to delete.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct DeleteFound(pub Vec<Delete>);

impl DeleteFound {
    /// Everything deleted in the run, from what the read handed over: the
    /// tables no model produces any more, then in each table that has a
    /// snapshot its columns, its keys and its indexes; the columns of the
    /// extended framework tables; the enums and their values. `renamed` is
    /// what the variant `rename` found: what it names is not deleted.
    /// `storage`: how the database keeps an enum.
    pub(crate) fn collect(state: &ReadState, renamed: &RenameFound, storage: EnumStorage) -> Self {
        let (before, declared) = compared_enums(state);
        // A table dropped in this run comes back on the way down with the
        // values its enums have now, not those its snapshot was written with.
        let migrated = state
            .snapshots
            .iter()
            .map(|snapshot| {
                let mut schema = snapshot.clone();
                with_enum_values(&mut schema, &before);
                following_renamed_enums(&schema, renamed, storage)
            })
            .collect();
        let mut found = Self::collect_tables(migrated, &state.models, &state.paused, renamed).0;
        for (previous, current) in compared_tables(state, &renamed.tables()) {
            // A key that goes still has the name it was given under the name
            // the snapshot has.
            let named_for = previous.table_name.as_str();
            found.extend(Self::collect_in_table(
                &following_renamed_enums(&previous, renamed, storage),
                current,
                renamed,
                named_for,
            ));
        }
        for (previous, block) in compared_extensions(state) {
            if let Some(previous) = previous {
                found.extend(Self::collect_in_table(
                    &following_renamed_enums(previous, renamed, storage),
                    &block,
                    renamed,
                    &block.table_name,
                ));
            }
        }
        found.extend(Self::collect_enums(&before, &declared, renamed, &state.paused).0);
        Self(found)
    }

    /// What is deleted in a table that has a snapshot, `previous`: its
    /// columns, its keys and its indexes, `named_for` being the name its keys
    /// were given under.
    fn collect_in_table(
        previous: &ParsedSchema,
        current: &ParsedSchema,
        renamed: &RenameFound,
        named_for: &str,
    ) -> Vec<Delete> {
        let in_table = renamed.in_table(&current.table_name);
        let mut found = Self::collect_columns(previous, current, &in_table).0;
        found.extend(Self::collect_keys(previous, current, renamed, named_for).0);
        found.extend(Self::collect_indexes(previous, current, &in_table).0);
        found
    }

    /// What is deleted in the enums, `previous` being those the database
    /// has and `current` those the models declare: the types no model
    /// declares any more, but those a table of `paused` uses, and the values
    /// the models have no more. `renamed` is what the variant `rename`
    /// found: what it names is not deleted.
    pub fn collect_enums(
        previous: &[ParsedEnum],
        current: &[ParsedEnum],
        renamed: &RenameFound,
        paused: &[String],
    ) -> Self {
        let types = renamed.enum_types();
        let mut found: Vec<Delete> = enum_type::delete::find(previous, current, &types, paused)
            .into_iter()
            .map(Delete::EnumType)
            .collect();
        let sides: Vec<_> = types.iter().map(RenameEnumType::sides).collect();
        for declared in current {
            if let Some(snapshot) =
                snapshot_of(&declared.name, previous, &sides, |known| &known.name)
            {
                found.extend(
                    enum_value::delete::find(
                        snapshot,
                        declared,
                        &renamed.enum_values(&declared.name),
                    )
                    .into_iter()
                    .map(Delete::EnumValue),
                );
            }
        }
        Self(found)
    }

    /// The tables dropped: those Runique migrated (`snapshots`, the
    /// snapshots of `snapshots/tables/`) that no model produces any more
    /// (`schemas`), by name. A table of `paused` stays, and so does the
    /// former name of a table `renamed`, what the variant `rename` found.
    pub fn collect_tables(
        snapshots: Vec<ParsedSchema>,
        schemas: &[ParsedSchema],
        paused: &[String],
        renamed: &RenameFound,
    ) -> Self {
        let kept: Vec<String> = paused
            .iter()
            .cloned()
            .chain(renamed.tables().into_iter().map(|rename| rename.from))
            .collect();
        Self(
            table::delete::find(snapshots, schemas, &kept)
                .into_iter()
                .map(Delete::Table)
                .collect(),
        )
    }

    /// The tables dropped.
    pub fn tables(&self) -> Vec<DeleteTable> {
        super::tables(self.0.iter())
    }

    /// The enum types dropped.
    pub fn enum_types(&self) -> Vec<DeleteEnumType> {
        super::enum_types(self.0.iter())
    }

    /// What is deleted in the columns of a table, `previous` being its
    /// snapshot and `current` its model: the columns the model has no more.
    /// `renamed` is what the variant `rename` found in the table.
    pub fn collect_columns(
        previous: &ParsedSchema,
        current: &ParsedSchema,
        renamed: &RenameFound,
    ) -> Self {
        let curr_cols = column::by_name(current);
        Self(
            column::delete::find(
                &current.table_name,
                previous,
                &curr_cols,
                &renamed.columns(),
            )
            .into_iter()
            .map(Delete::Column)
            .collect(),
        )
    }

    /// The keys removed from a table, `previous` being its snapshot and
    /// `current` its model: those the snapshot has and the model has no
    /// more. `renamed` is what the variant `rename` found in the run: a
    /// key that only changes its name is not removed. `named_for`: the name
    /// the table had when its keys were named.
    pub fn collect_keys(
        previous: &ParsedSchema,
        current: &ParsedSchema,
        renamed: &RenameFound,
        named_for: &str,
    ) -> Self {
        Self(
            key::delete::find(
                previous,
                current,
                &renamed.tables(),
                &renamed.columns(),
                named_for,
            )
            .into_iter()
            .map(Delete::Key)
            .collect(),
        )
    }

    /// The indexes dropped from a table, `previous` being its snapshot and
    /// `current` its model: those the snapshot has and the model has no
    /// more. `renamed` is what the variant `rename` found in the table: an
    /// index that only changes its name is not dropped.
    pub fn collect_indexes(
        previous: &ParsedSchema,
        current: &ParsedSchema,
        renamed: &RenameFound,
    ) -> Self {
        Self(
            index::delete::find(previous, current, &renamed.indexes(), &renamed.columns())
                .into_iter()
                .map(Delete::Index)
                .collect(),
        )
    }

    /// The keys deleted.
    pub fn keys(&self) -> Vec<DeleteKey> {
        super::keys(self.0.iter())
    }

    /// The indexes deleted.
    pub fn indexes(&self) -> Vec<DeleteIndex> {
        super::indexes(self.0.iter())
    }

    /// The columns deleted.
    pub fn columns(&self) -> Vec<DeleteColumn> {
        super::columns(self.0.iter())
    }

    /// The values removed from the enum `enum_name`.
    pub fn enum_values(&self, enum_name: &str) -> Vec<DeleteEnumValue> {
        super::enum_values(self.0.iter(), enum_name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::types::ParsedColumn;

    fn table(name: &str, enum_name: Option<&str>) -> ParsedSchema {
        ParsedSchema {
            table_name: name.into(),
            columns: enum_name
                .map(|enum_name| ParsedColumn {
                    name: "kind".into(),
                    enum_name: Some(enum_name.into()),
                    enum_string_values: vec!["Big".into(), "Small".into()],
                    ..ParsedColumn::default()
                })
                .into_iter()
                .collect(),
            ..ParsedSchema::default()
        }
    }

    #[test]
    fn the_tables_no_model_has_any_more_are_dropped_by_name() {
        let (plats, menus) = (table("plats", Some("Size")), table("menus", None));
        let found = DeleteFound::collect_tables(
            vec![plats.clone(), menus.clone(), table("kept", Some("Mood"))],
            &[table("kept", None)],
            &[],
            &RenameFound::default(),
        );
        assert_eq!(
            found.0,
            [
                Delete::Table(DeleteTable { table: menus }),
                Delete::Table(DeleteTable { table: plats }),
            ]
        );
        assert_eq!(found.tables().len(), 2);
    }

    fn key() -> DeleteKey {
        DeleteKey {
            table: "plats".into(),
            key: crate::migration::data::key::sample_key(),
            named_for: "plats".into(),
            target_at_run: "authors".into(),
        }
    }

    fn index() -> DeleteIndex {
        DeleteIndex {
            table: "plats".into(),
            index: crate::migration::types::ParsedIndex {
                name: "idx_note".into(),
                columns: vec!["note".into()],
                unique: false,
                ..crate::migration::types::ParsedIndex::default()
            },
        }
    }

    fn column() -> DeleteColumn {
        DeleteColumn {
            table: "plats".into(),
            column: ParsedColumn {
                name: "note".into(),
                ..ParsedColumn::default()
            },
        }
    }

    fn value(enum_name: &str, value: &str) -> DeleteEnumValue {
        DeleteEnumValue {
            enum_name: enum_name.into(),
            value: value.into(),
            change_to: None,
            places: Vec::new(),
        }
    }

    // One couple of each kind: each accessor hands back its own kind, whole,
    // and only that.
    fn one_of_each() -> DeleteFound {
        DeleteFound(vec![
            Delete::Table(DeleteTable {
                table: table("plats", None),
            }),
            Delete::Column(column()),
            Delete::Key(key()),
            Delete::Index(index()),
            Delete::EnumType(DeleteEnumType {
                name: "mood".into(),
                values: vec!["Happy".into()],
            }),
            Delete::EnumValue(value("mood", "Sad")),
            Delete::EnumValue(value("kind", "Big")),
        ])
    }

    #[test]
    fn each_accessor_hands_back_its_own_kind() {
        let found = one_of_each();
        assert_eq!(found.columns(), [column()]);
        assert_eq!(found.keys(), [key()]);
        assert_eq!(found.indexes(), [index()]);
        assert_eq!(found.tables().len(), 1);
        assert_eq!(found.enum_types().len(), 1);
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
        let found = DeleteFound::default();
        assert!(found.columns().is_empty());
        assert!(found.keys().is_empty());
        assert!(found.indexes().is_empty());
        assert!(found.enum_values("mood").is_empty());
    }
}
