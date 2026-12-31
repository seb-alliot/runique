use super::{DestructiveItem, of_update::of_update};
use crate::migration::{
    builder_data::{
        create::CreateAnswer, delete::DeleteAnswer, read::treat::enums_of_schemas,
        rename::RenameAnswer, update::UpdateAnswer,
    },
    data::key::{added_again, create::CreateKey, delete::DeleteKey},
    types::FkAction,
};

/// The destructive elements of a run, as the data builder answered it, in
/// the order of its couples: the tables dropped, with the enums only they
/// used; on the tables that stay,
/// the columns and the keys dropped; every column redefined that may lose
/// data; a required column without a default, or an `ON DELETE CASCADE` key, added to a table that is not created
/// in this run (one created now has no rows yet); and each value of an enum
/// merged into another. A key removed and added again because one of its
/// columns is renamed is neither dropped nor added. The orchestrator puts them
/// in the order they run.
pub fn destructive_items(
    create: &CreateAnswer,
    rename: &RenameAnswer,
    update: &UpdateAnswer,
    delete: &DeleteAnswer,
) -> Vec<DestructiveItem> {
    let deleted_tables = delete.tables();
    let dropped: Vec<String> = deleted_tables
        .iter()
        .map(|deleted| deleted.table.table_name.clone())
        .collect();
    let created: Vec<String> = create
        .tables()
        .into_iter()
        .map(|created| created.table.table_name)
        .collect();
    let stays = |table: &str| !dropped.iter().any(|known| known == table);

    let (deleted_keys, created_keys) = (delete.keys(), create.keys());
    let (renamed_tables, renamed_columns) = (rename.tables(), rename.columns());
    let same_key = |deleted: &DeleteKey, created: &CreateKey| {
        added_again(deleted, created, &renamed_tables, &renamed_columns)
    };

    let mut found: Vec<DestructiveItem> = dropped
        .iter()
        .map(|table| DestructiveItem::DropTable {
            table: table.clone(),
        })
        .collect();
    let dropped_types = delete.enum_types();
    for deleted in &deleted_tables {
        let used = enums_of_schemas(std::slice::from_ref(&deleted.table));
        found.extend(
            used.into_iter()
                .filter(|used| dropped_types.iter().any(|gone| gone.name == used.name))
                .map(|used| DestructiveItem::DropEnumType {
                    table: deleted.table.table_name.clone(),
                    enum_name: used.name,
                }),
        );
    }
    found.extend(
        delete
            .columns()
            .into_iter()
            .filter(|deleted| stays(&deleted.table))
            .map(|deleted| DestructiveItem::DropColumn {
                table: deleted.table,
                column: deleted.column.name,
            }),
    );
    found.extend(
        deleted_keys
            .iter()
            .filter(|deleted| {
                stays(&deleted.table)
                    && !created_keys
                        .iter()
                        .any(|created| same_key(deleted, created))
            })
            .map(|deleted| DestructiveItem::DropKey {
                table: deleted.table.clone(),
                column: deleted.key.own_columns().join(", "),
                to_table: deleted.key.to_table.clone(),
            }),
    );
    for updated in update.columns() {
        found.extend(of_update(&updated.table, &updated.from, &updated.to));
    }
    for updated in update.enum_columns() {
        found.extend(of_update(&updated.table, &updated.from, &updated.to));
    }
    found.extend(
        create
            .columns()
            .into_iter()
            .filter(|added| {
                !added.column.nullable
                    && added.column.default_value.is_none()
                    && !added.column.has_default_now
                    && !created.contains(&added.table)
            })
            .map(|added| DestructiveItem::AddRequired {
                table: added.table,
                column: Box::new(added.column),
            }),
    );
    found.extend(
        created_keys
            .iter()
            .filter(|created_key| {
                created_key.key.on_delete == FkAction::Cascade
                    && !created.contains(&created_key.table)
                    && !deleted_keys
                        .iter()
                        .any(|deleted| same_key(deleted, created_key))
            })
            .map(|created_key| DestructiveItem::AddCascadeKey {
                table: created_key.table.clone(),
                column: created_key.key.own_columns().join(", "),
                to_table: created_key.key.to_table.clone(),
            }),
    );
    for merged in delete.merged_values() {
        // With no column that uses the enum, there is no row to lose.
        let (Some(to), Some(first)) = (merged.change_to, merged.places.first()) else {
            continue;
        };
        found.push(DestructiveItem::MergeEnumValue {
            table: first.table.clone(),
            enum_name: merged.enum_name,
            from: merged.value,
            to,
            places: merged
                .places
                .iter()
                .map(|place| format!("{}.{}", place.table, place.column))
                .collect(),
        });
    }
    found
}
