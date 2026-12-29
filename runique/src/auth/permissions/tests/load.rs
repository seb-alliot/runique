use super::*;
use crate::auth::permissions::permission::ColumnRight;
#[cfg(feature = "admin")]
use crate::auth::permissions::permission::group_rows_within;

fn perm(set: impl FnOnce(&mut Permission)) -> Permission {
    let mut p = Permission::zeroed("articles".into());
    set(&mut p);
    p
}

fn col(name: &str, read: bool, create: bool, update: bool) -> ColumnRight {
    ColumnRight {
        column_name: name.into(),
        can_read: read,
        can_create: create,
        can_update: update,
    }
}

#[test]
fn a_full_right_stays_only_if_the_holder_has_it() {
    let group = perm(|p| {
        p.can_create = true;
        p.can_read = true;
        p.can_update = true;
        p.can_delete = true;
    });
    let all = group.within(&group.clone());
    assert!(all.can_create && all.can_read && all.can_update && all.can_delete);

    let none = group.within(&Permission::zeroed("articles".into()));
    assert!(!none.can_create && !none.can_read && !none.can_update && !none.can_delete);
}

#[test]
fn a_full_right_the_holder_lacks_never_becomes_its_own() {
    let group = perm(|p| {
        p.can_read = true;
        p.can_update = true;
        p.can_delete = true;
    });
    let holder = perm(|p| {
        p.can_read_own = true;
        p.can_update_own = true;
        p.can_delete_own = true;
    });
    let got = group.within(&holder);
    assert!(!got.can_read && !got.can_update && !got.can_delete);
    assert!(!got.can_read_own && !got.can_update_own && !got.can_delete_own);
}

#[test]
fn an_own_right_is_covered_by_the_holders_own_or_full_right() {
    let group = perm(|p| {
        p.can_read_own = true;
        p.can_update_own = true;
        p.can_delete_own = true;
    });
    let own = group.within(&group.clone());
    assert!(own.can_read_own && own.can_update_own && own.can_delete_own);

    let full = group.within(&perm(|p| {
        p.can_read = true;
        p.can_update = true;
        p.can_delete = true;
    }));
    assert!(full.can_read_own && full.can_update_own && full.can_delete_own);
    assert!(!full.can_read && !full.can_update && !full.can_delete);

    let none = group.within(&Permission::zeroed("articles".into()));
    assert!(!none.can_read_own && !none.can_update_own && !none.can_delete_own);
}

#[test]
fn each_own_right_is_covered_by_its_own_full_right_only() {
    let group = perm(|p| {
        p.can_read_own = true;
        p.can_update_own = true;
        p.can_delete_own = true;
    });
    let only_delete = group.within(&perm(|p| p.can_delete = true));
    assert!(only_delete.can_delete_own);
    assert!(!only_delete.can_update_own, "delete never covers update");
    assert!(!only_delete.can_read_own, "delete never covers read");

    let only_update = group.within(&perm(|p| p.can_update = true));
    assert!(only_update.can_update_own);
    assert!(!only_update.can_delete_own && !only_update.can_read_own);
}

#[test]
fn a_column_stays_only_if_the_holder_has_it_with_each_right_anded() {
    let group = perm(|p| {
        p.columns = vec![
            col("titre", true, true, true),
            col("prix", true, true, true),
            col("resume", true, true, true),
            col("note", false, false, false),
        ];
    });
    let holder = perm(|p| {
        p.columns = vec![
            col("titre", true, true, true),
            col("resume", false, false, false),
            col("note", true, true, true),
        ];
    });
    assert_eq!(
        group.within(&holder).columns,
        vec![
            col("titre", true, true, true),
            col("resume", false, false, false),
            col("note", false, false, false),
        ]
    );
}

#[test]
fn merging_keeps_each_column_right_either_side_gives() {
    let mut mine = perm(|p| {
        p.columns = vec![
            col("titre", true, false, false),
            col("prix", false, false, false),
        ];
    });
    let other = perm(|p| {
        p.columns = vec![
            col("titre", false, true, true),
            col("resume", false, true, false),
        ];
    });
    mine.merge_from(&other);
    assert_eq!(
        mine.columns,
        vec![
            col("titre", true, true, true),
            col("prix", false, false, false),
            col("resume", false, true, false),
        ]
    );
}

#[test]
fn merging_never_turns_one_column_right_into_another() {
    for (read, create, update) in [
        (true, false, false),
        (false, true, false),
        (false, false, true),
    ] {
        let mut mine = perm(|p| p.columns = vec![col("titre", false, false, false)]);
        mine.merge_from(&perm(|p| {
            p.columns = vec![col("titre", read, create, update)];
        }));
        assert_eq!(mine.columns, vec![col("titre", read, create, update)]);
    }
}

#[cfg(feature = "admin")]
type SetRight = fn(&mut group_rights::Model);

/// The seven table rights, in the order `table_rights` reads them back.
#[cfg(feature = "admin")]
const TABLE_RIGHTS: [SetRight; 7] = [
    |r| r.can_create = true,
    |r| r.can_read = true,
    |r| r.can_read_own = true,
    |r| r.can_update = true,
    |r| r.can_update_own = true,
    |r| r.can_delete = true,
    |r| r.can_delete_own = true,
];

#[cfg(feature = "admin")]
fn every_right(row: &mut group_rights::Model) {
    for set in TABLE_RIGHTS {
        set(row);
    }
}

/// A row of group 7 on `articles`: the table's when `column_name` is empty.
#[cfg(feature = "admin")]
fn right_row(column_name: &str, set: SetRight) -> group_rights::Model {
    let mut row = group_rights::Model {
        id: 0,
        group_id: Some(7),
        user_id: None,
        resource_key: "articles".into(),
        column_name: column_name.into(),
        can_create: false,
        can_read: false,
        can_read_own: false,
        can_update: false,
        can_update_own: false,
        can_delete: false,
        can_delete_own: false,
    };
    set(&mut row);
    row
}

#[cfg(feature = "admin")]
fn table_rights(row: &group_rights::ActiveModel) -> [bool; 7] {
    use sea_orm::Set;
    [
        &row.can_create,
        &row.can_read,
        &row.can_read_own,
        &row.can_update,
        &row.can_update_own,
        &row.can_delete,
        &row.can_delete_own,
    ]
    .map(|right| *right == Set(true))
}

#[cfg(feature = "admin")]
#[test]
fn a_table_left_with_a_single_right_is_kept_with_that_right_alone() {
    use sea_orm::Set;
    let holder = [right_row("", every_right)];
    for (i, set) in TABLE_RIGHTS.into_iter().enumerate() {
        let kept = group_rows_within(7, &[right_row("", set)], &holder);
        assert_eq!(kept.len(), 1, "right {i}");
        let mut alone = [false; 7];
        alone[i] = true;
        assert_eq!(table_rights(&kept[0]), alone, "right {i}");
        assert_eq!(kept[0].group_id, Set(Some(7)), "the group's row");
        assert_eq!(kept[0].user_id, Set(None), "never an account's");
        assert_eq!(kept[0].column_name, Set(String::new()), "the table's row");
    }
}

#[cfg(feature = "admin")]
#[test]
fn a_column_left_with_a_single_right_is_kept_and_one_with_none_is_dropped() {
    use sea_orm::Set;
    let rows = [
        right_row("", |r| r.can_read = true),
        right_row("read", |r| r.can_read = true),
        right_row("created", |r| r.can_create = true),
        right_row("updated", |r| r.can_update = true),
        right_row("none", |_| {}),
    ];
    let holder = ["", "read", "created", "updated", "none"].map(|c| right_row(c, every_right));
    let kept = group_rows_within(7, &rows, &holder);
    let columns: Vec<(String, [bool; 3])> = kept[1..]
        .iter()
        .map(|row| {
            (
                row.column_name.clone().take().unwrap_or_default(),
                [&row.can_read, &row.can_create, &row.can_update].map(|right| *right == Set(true)),
            )
        })
        .collect();
    assert_eq!(
        columns,
        vec![
            ("read".to_string(), [true, false, false]),
            ("created".to_string(), [false, true, false]),
            ("updated".to_string(), [false, false, true]),
        ]
    );
}
