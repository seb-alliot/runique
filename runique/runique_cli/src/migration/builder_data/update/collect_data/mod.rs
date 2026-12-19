//! Update 1: what the finds found.
use super::Update;
use crate::migration::{
    builder_data::{
        read::{
            ReadState,
            apply::compared::{compared_extensions, compared_tables},
        },
        rename::RenameFound,
    },
    data::{
        column::{self, update::UpdateColumn},
        enum_column::{self, update::UpdateEnumColumn},
        primary_key,
    },
    types::{EnumStorage, ParsedSchema},
    utils::following_renamed_enums,
};

/// What the finds found to redefine: the couples, and the tables whose
/// primary key changed, one line each as `primary_key::find` writes it. A
/// changed primary key is no couple: nothing migrates it yet, and the
/// validation refuses it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct UpdateFound {
    pub couples: Vec<Update>,
    pub primary_keys: Vec<String>,
}

impl UpdateFound {
    /// Everything redefined in the run, from what the read handed over:
    /// the columns of each table that has a snapshot, and those of the
    /// extended framework tables; and the tables whose primary key changed.
    /// `renamed` is what the variant `rename` found: a renamed column is
    /// compared to what it was under its former name, an enum column to what
    /// its enum is by then. `storage`: how the database keeps an enum.
    pub(crate) fn collect(state: &ReadState, renamed: &RenameFound, storage: EnumStorage) -> Self {
        let mut found = Self::default();
        for (previous, current) in compared_tables(state, &renamed.tables()) {
            let previous = following_renamed_enums(&previous, renamed, storage);
            found
                .primary_keys
                .extend(primary_key::find(&previous, current));
            let renamed = renamed.in_table(&current.table_name);
            found
                .couples
                .extend(Self::collect_columns(&previous, current, &renamed).couples);
        }
        for (previous, block) in compared_extensions(state) {
            if let Some(previous) = previous {
                let previous = following_renamed_enums(previous, renamed, storage);
                let renamed = renamed.in_table(&block.table_name);
                found
                    .couples
                    .extend(Self::collect_columns(&previous, &block, &renamed).couples);
            }
        }
        found
    }

    /// What is redefined in the columns of a table, `previous` being its
    /// snapshot and `current` its model: the columns both have, and whose
    /// definition changed; among them, the one that enters an enum or
    /// leaves it is its own couple. `renamed` is what the variant `rename`
    /// found in the table: a renamed column is compared to what it was
    /// under its former name.
    pub fn collect_columns(
        previous: &ParsedSchema,
        current: &ParsedSchema,
        renamed: &RenameFound,
    ) -> Self {
        let (prev_cols, curr_cols) = (column::by_name(previous), column::by_name(current));
        Self {
            couples: column::update::find(
                &current.table_name,
                &prev_cols,
                &curr_cols,
                &renamed.columns(),
            )
            .into_iter()
            .map(|updated| match enum_column::update::find(&updated) {
                Some(in_enum) => Update::EnumColumn(in_enum),
                None => Update::Column(updated),
            })
            .collect(),
            primary_keys: Vec::new(),
        }
    }

    /// The columns redefined.
    pub fn columns(&self) -> Vec<UpdateColumn> {
        super::columns(self.couples.iter())
    }

    /// The columns that enter an enum or leave it.
    pub fn enum_columns(&self) -> Vec<UpdateEnumColumn> {
        super::enum_columns(self.couples.iter())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::types::ParsedColumn;

    fn column(name: &str) -> ParsedColumn {
        ParsedColumn {
            name: name.into(),
            ..ParsedColumn::default()
        }
    }

    fn plain(name: &str) -> Update {
        Update::Column(UpdateColumn {
            table: "plats".into(),
            name: name.into(),
            from: column(name),
            to: ParsedColumn {
                nullable: true,
                ..column(name)
            },
        })
    }

    fn in_enum(name: &str) -> UpdateEnumColumn {
        UpdateEnumColumn {
            table: "plats".into(),
            column: name.into(),
            enum_name: "mood".into(),
            from: column(name),
            to: ParsedColumn {
                enum_name: Some("mood".into()),
                ..column(name)
            },
        }
    }

    fn found(couples: Vec<Update>) -> UpdateFound {
        UpdateFound {
            couples,
            primary_keys: Vec::new(),
        }
    }

    // A column that enters an enum is its own couple: `enum_columns` hands
    // back those and `columns` the others, neither the other's.
    #[test]
    fn the_enum_columns_are_told_from_the_plain_ones() {
        let found = found(vec![
            plain("a"),
            Update::EnumColumn(in_enum("b")),
            plain("c"),
            Update::EnumColumn(in_enum("d")),
        ]);
        assert_eq!(found.enum_columns(), [in_enum("b"), in_enum("d")]);
        let plain_names: Vec<String> = found.columns().into_iter().map(|c| c.name).collect();
        assert_eq!(plain_names, ["a", "c"]);
    }

    #[test]
    fn without_an_enum_column_none_is_handed_back() {
        assert!(found(vec![plain("a")]).enum_columns().is_empty());
        assert!(found(Vec::new()).enum_columns().is_empty());
    }
}
