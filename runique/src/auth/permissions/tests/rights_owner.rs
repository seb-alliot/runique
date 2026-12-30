use sea_orm::Set;

use super::*;
use crate::auth::permissions::{
    ColumnRight,
    rights::{Crud, CrudAction},
    what_opens,
};

fn id() -> Pk {
    Pk::default()
}

fn column(name: &str, rights: &[Crud]) -> ColumnRight {
    ColumnRight::from_fn(name, |right| rights.contains(&right))
}

/// `notes` read with a column per right and one without any; `ghost` with a
/// column but no table right.
fn mixed_grid() -> Vec<Permission> {
    vec![
        Permission {
            resource_key: "notes".into(),
            crud: CrudAction::from_fn(|r| matches!(r, Crud::Read | Crud::ReadOwn)),
            columns: vec![
                column("r", &[Crud::Read]),
                column("c", &[Crud::Create]),
                column("u", &[Crud::Update]),
                column("none", &[]),
            ],
        },
        Permission {
            columns: vec![column("title", &ColumnRight::RIGHTS)],
            ..Permission::zeroed("ghost".into())
        },
    ]
}

#[test]
fn a_holder_gets_a_row_per_table_right_and_per_ticked_column() {
    let rows = RightsOwner::Group(5).rows_of(&what_opens(mixed_grid()));
    assert_eq!(
        rows.len(),
        4,
        "the table's row and three columns, nothing for `ghost`"
    );
    let keys: Vec<_> = rows
        .iter()
        .map(|r| r.column_name.clone().unwrap())
        .collect();
    assert_eq!(keys, ["", "r", "c", "u"]);
    for row in &rows {
        assert_eq!(row.group_id, Set(Some(5)));
        assert_eq!(row.user_id, Set(None));
        assert_eq!(row.resource_key, Set("notes".to_string()));
    }
    let table = &rows[0];
    assert_eq!(table.can_read, Set(true));
    assert_eq!(table.can_read_own, Set(true));
    assert_eq!(table.can_create, Set(false));
    for (row, (read, create, update)) in rows[1..].iter().zip([
        (true, false, false),
        (false, true, false),
        (false, false, true),
    ]) {
        assert_eq!(row.can_read, Set(read));
        assert_eq!(row.can_create, Set(create));
        assert_eq!(row.can_update, Set(update));
        assert_eq!(row.can_read_own, Set(false));
        assert_eq!(row.can_update_own, Set(false));
        assert_eq!(row.can_delete, Set(false));
        assert_eq!(row.can_delete_own, Set(false));
    }
}

#[test]
fn the_rows_belong_to_the_account_when_the_holder_is_one() {
    let rows = RightsOwner::Account(id()).rows_of(&what_opens(mixed_grid()));
    assert_eq!(rows.len(), 4);
    for row in &rows {
        assert_eq!(row.group_id, Set(None));
        assert_eq!(row.user_id, Set(Some(id())));
    }
}

/// A table without a right gets no row of its own, its ticked column does:
/// leaving out what opens nothing is the caller's choice.
#[test]
fn a_column_without_a_table_right_is_written_as_it_is() {
    let rows = RightsOwner::Group(5).rows_of(&mixed_grid()[1..]);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].column_name, Set("title".to_string()));
}
