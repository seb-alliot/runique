use super::{DestructiveItem, of_update::of_update};
use crate::migration::{
    builder_data::{create::CreateAnswer, delete::DeleteAnswer, update::UpdateAnswer},
    data::enum_type,
    types::FkAction,
};

/// The destructive elements of a run, as the data builder answered it, in
/// the order of its couples: the tables dropped, with the enum types that go
/// with them; on the tables that stay,
/// the columns and the keys dropped; every column redefined that may lose
/// data; a required column without a default, or an `ON DELETE CASCADE` key, added to a table that is not created
/// in this run (one created now has no rows yet); and each value of an enum
/// merged into another. The orchestrator puts them
/// in the order they run.
pub fn destructive_items(
    create: &CreateAnswer,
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

    let mut found: Vec<DestructiveItem> = dropped
        .iter()
        .map(|table| DestructiveItem::DropTable {
            table: table.clone(),
        })
        .collect();
    for deleted in &deleted_tables {
        let mut types: Vec<String> = Vec::new();
        for dropped_type in enum_type::delete::find(&deleted.table) {
            if !types.contains(&dropped_type.name) {
                types.push(dropped_type.name);
            }
        }
        found.extend(
            types
                .into_iter()
                .map(|enum_name| DestructiveItem::DropEnumType {
                    table: deleted.table.table_name.clone(),
                    enum_name,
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
        delete
            .keys()
            .into_iter()
            .filter(|deleted| stays(&deleted.table))
            .map(|deleted| DestructiveItem::DropKey {
                table: deleted.table,
                column: deleted.key.from_column,
                to_table: deleted.key.to_table,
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
        create
            .keys()
            .into_iter()
            .filter(|created_key| {
                created_key.key.on_delete == FkAction::Cascade
                    && !created.contains(&created_key.table)
            })
            .map(|created_key| DestructiveItem::AddCascadeKey {
                table: created_key.table,
                column: created_key.key.from_column,
                to_table: created_key.key.to_table,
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
