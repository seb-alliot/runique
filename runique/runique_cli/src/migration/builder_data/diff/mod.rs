//! Diff calculation between two [`ParsedSchema`]: what changed between the
//! snapshot of a table and its model. What each case finds is in `data`, by
//! type then by action (`find`); the functions here put them together.
mod extensions;
mod follow_renames;
mod models;

pub use crate::migration::data::table::{
    create::find as creation_of, delete::find as dropped_tables, rename::effective_renames,
};
pub use extensions::plan_extend_changes;
pub use follow_renames::follow_renames;
pub use models::compute_main_changes;

use crate::migration::{
    data::{column, enum_type, enum_value, index, key},
    types::{Changes, EnumChange, EnumChanges, ParsedEnum, ParsedSchema, TableChange},
};

/// Calculates differences between two table schemas. The values of an enum
/// are not compared here: an enum is an object of its own ([`diff_enum`]),
/// whatever the number of columns that use it.
pub fn diff_schemas(previous: &ParsedSchema, current: &ParsedSchema) -> Changes {
    let prev_cols = column::by_name(previous);
    let curr_cols = column::by_name(current);

    // A rename is found first: what it names is neither added nor dropped.
    let renamed_columns = column::rename::find(&prev_cols, &curr_cols);

    Changes {
        table_name: current.table_name.clone(),
        added_columns: column::create::find(&prev_cols, &curr_cols, &renamed_columns),
        dropped_columns: column::delete::find(previous, &curr_cols, &renamed_columns),
        modified_columns: column::update::find(&prev_cols, &curr_cols, &renamed_columns),
        renames: Default::default(),
        added_fks: key::create::find(previous, current),
        dropped_fks: key::delete::find(previous, current),
        added_indexes: index::create::find(previous, current),
        dropped_indexes: index::delete::find(previous, current),
        table: TableChange::Altered,
        renamed_columns,
    }
}

/// Calculates what changed in an enum: `previous` is its snapshot, `None`
/// for an enum the database doesn't have yet, which is then created with
/// the values of `current`.
pub fn diff_enum(previous: Option<&ParsedEnum>, current: &ParsedEnum) -> EnumChanges {
    let shared = EnumChanges {
        name: current.name.clone(),
        values: current.values.clone(),
        places: current.places.clone(),
        ..EnumChanges::default()
    };
    let Some(previous) = previous else {
        return EnumChanges {
            change: EnumChange::Created,
            ..shared
        };
    };
    // A rename is found first: what it names is neither added nor dropped.
    let renamed = enum_value::rename::find(&previous.values, &current.values);
    EnumChanges {
        added_values: enum_value::create::find(&previous.values, &current.values, &renamed),
        dropped_values: enum_value::delete::find(&previous.values, &current.values, &renamed),
        renamed_values: renamed,
        ..shared
    }
}

/// Calculates what changed in every enum of the models, `previous` being the
/// enums the database has: the entries of each enum that has something to
/// migrate, in the order of `current`. An enum the models no longer declare
/// is not in the result: its type goes with the last column that used it.
///
/// An enum is looked up in three steps. The database has it under its name:
/// its values are compared. It has it under another name, which no model
/// declares any more and whose columns are now this enum's: it is renamed,
/// then its values are compared with the former ones, as a second entry.
/// Otherwise it is new, and created.
pub fn diff_enums(previous: &[ParsedEnum], current: &[ParsedEnum]) -> Vec<EnumChanges> {
    let renamed = enum_type::rename::find(previous, current);
    let mut all = Vec::new();
    for declared in current {
        let former = renamed
            .iter()
            .find(|(_, name)| *name == declared.name)
            .map(|(former, _)| former);
        let known_as = former.unwrap_or(&declared.name);
        let snapshot = previous.iter().find(|known| known.name == *known_as);
        if let Some(former) = former {
            all.push(EnumChanges {
                name: declared.name.clone(),
                change: EnumChange::Renamed,
                renamed_from: Some(former.clone()),
                values: declared.values.clone(),
                places: declared.places.clone(),
                ..EnumChanges::default()
            });
        }
        let changes = diff_enum(snapshot, declared);
        if !changes.is_empty() {
            all.push(changes);
        }
    }
    all
}
