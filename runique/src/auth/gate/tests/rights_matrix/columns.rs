//! The rights of a column under those of its table.
use sea_orm::{EntityTrait, Value};

use super::{
    expected::{ALL, has, mask},
    on_every_engine,
    subject::{
        FIRST, Holder, NOTES, STRANGER, actor, column, every_column, grant, join, note, notes,
        put_everyone, put_group, put_notes, sent, signed_in, take_history,
    },
};
use crate::{
    aliases::ADb,
    auth::{
        gate::{
            decision::check::{GateCtx, authorize_list, authorize_view},
            test_support::fixtures::pk,
            write::{
                bulk::{BulkChange, bulk_as},
                save::save_as,
            },
        },
        permissions::{ColumnRight, rank::Rank, rights::Crud},
    },
    forms::data::save::SaveAction,
};

/// The 8 combinations of read, create and update on one column.
fn ticked(name: &str, bits: u8) -> ColumnRight {
    column(name, bits & 1 != 0, bits & 2 != 0, bits & 4 != 0)
}

/// Read, create, update on the table × the same on `title` × the same on
/// `body`: a column opens under both rights. The secret and the key, ticked
/// and sent every time, never do.
async fn a_column_needs_its_right_and_the_tables(db: ADb) {
    put_everyone(&db).await;
    let n = actor(Rank::Admin);
    let before = put_notes(&db, n).await;
    let first = FIRST.to_string();
    let moved = (FIRST + 50).to_string();
    for case in 0..512u16 {
        let bits = |shift: u16| (case >> shift & 7) as u8;
        let (table, title, body) = (bits(6), ticked("title", bits(0)), ticked("body", bits(3)));
        let who = format!("table {table:03b}, title {title:?}, body {body:?}");
        let held = [Crud::Read, Crud::Create, Crud::Update]
            .into_iter()
            .enumerate()
            .filter(|(i, _)| table >> i & 1 != 0)
            .fold(0, |held, (_, right)| held | mask(&[right]));
        let secret = column("secret", true, true, true);
        let columns = [title.clone(), body.clone(), secret];
        grant(&db, Holder::Account(n), NOTES, held, &columns).await;
        let user = signed_in(&db, n).await;
        let gate = GateCtx {
            db: &db,
            user: &user,
        };

        // Reading: the page opens with one readable column at least.
        let opens = has(held, Crud::Read) && (title.can_read || body.can_read);
        let list = authorize_list::<note::Entity>(&gate);
        let view = authorize_view::<note::Entity>(&gate, FIRST).await;
        assert_eq!((list.is_ok(), view.is_ok()), (opens, opens), "{who}: read");
        if let (Ok(list), Ok(view)) = (list, view) {
            for readable in [list.readable(), view.readable()] {
                assert_eq!(readable.allows("title"), title.can_read, "{who}: title");
                assert_eq!(readable.allows("body"), body.can_read, "{who}: body");
                assert!(!readable.allows("owner_id"), "{who}: never ticked");
            }
        }

        let values = [("title", "t"), ("body", "b"), ("secret", "stolen")];
        let text = |allowed: bool, new: &str, old: Option<&str>| match allowed {
            true => Some(new.to_string()),
            false => old.map(str::to_string),
        };

        // Creating: a column not ticked is left empty.
        let mut form = sent::<note::Entity>(&user, None, &values);
        let done = save_as::<note::Entity>(&mut form, SaveAction::Save, &db).await;
        assert_eq!(done.is_ok(), has(held, Crud::Create), "{who}: create");
        let new: Vec<note::Model> = notes(&db)
            .await
            .into_iter()
            .filter(|row| !before.contains(row))
            .collect();
        assert_eq!(new.len(), usize::from(done.is_ok()), "{who}: create");
        for row in &new {
            assert_eq!(row.title, text(title.can_create, "t", None), "{who}");
            assert_eq!(row.body, text(body.can_create, "b", None), "{who}");
            assert_eq!((row.secret.as_deref(), &row.owner_id), (None, &Some(pk(n))));
            note::Entity::delete_by_id(row.id).exec(&db).await.unwrap();
        }

        // Updating: a column not ticked keeps its value.
        let mut values = values.to_vec();
        values.push(("id", &moved));
        let mut form = sent::<note::Entity>(&user, Some(&first), &values);
        let done = save_as::<note::Entity>(&mut form, SaveAction::Save, &db).await;
        assert_eq!(done.is_ok(), has(held, Crud::Update), "{who}: update");
        let mut rows = before.clone();
        if has(held, Crud::Update) {
            rows[0].title = text(title.can_update, "t", before[0].title.as_deref());
            rows[0].body = text(body.can_update, "b", before[0].body.as_deref());
        }
        assert_eq!(notes(&db).await, rows, "{who}: update");
        if rows != before {
            put_notes(&db, n).await;
        }

        // The grouped action, one column at a time.
        for (target, allowed) in [
            (note::Column::Title, title.can_update),
            (note::Column::Body, body.can_update),
            (note::Column::Secret, false),
            (note::Column::OwnerId, false),
        ] {
            let change = BulkChange::Set(target, Value::from("x"));
            let done = bulk_as::<note::Entity>(&user, &[FIRST], &change, &db).await;
            let allowed = allowed && has(held, Crud::Update);
            assert_eq!(done.is_ok(), allowed, "{who}: grouped {target:?}");
            if allowed {
                put_notes(&db, n).await;
            }
        }
        assert_eq!(notes(&db).await, before, "{who}: grouped");
        take_history(&db).await;
    }
}

/// The owner column hands a row over through the full right alone.
async fn a_row_changes_hands_by_the_full_right(db: ADb) {
    put_everyone(&db).await;
    let n = actor(Rank::Admin);
    let key = pk(STRANGER).to_string();
    let first = FIRST.to_string();
    for case in 0..8u8 {
        let (full, own, tick) = (case & 1 != 0, case & 2 != 0, case & 4 != 0);
        let mut held = 0;
        for (on, right) in [(full, Crud::Update), (own, Crud::UpdateOwn)] {
            held |= if on { mask(&[right]) } else { 0 };
        }
        let who = format!("update {full}, update_own {own}, owner column {tick}");
        grant(
            &db,
            Holder::Account(n),
            NOTES,
            held,
            &[column("owner_id", true, tick, tick)],
        )
        .await;
        let user = signed_in(&db, n).await;
        let mut after = put_notes(&db, n).await;
        if full && tick {
            after[0].owner_id = Some(pk(STRANGER));
        }

        let mut form = sent::<note::Entity>(&user, Some(&first), &[("owner_id", &key)]);
        let done = save_as::<note::Entity>(&mut form, SaveAction::Save, &db).await;
        assert_eq!(done.is_ok(), full || own, "{who}");
        assert_eq!(notes(&db).await, after, "{who}: form");

        put_notes(&db, n).await;
        let change = BulkChange::Set(note::Column::OwnerId, Value::from(pk(STRANGER)));
        let done = bulk_as::<note::Entity>(&user, &[FIRST], &change, &db).await;
        assert_eq!(done.is_ok(), full && tick, "{who}: grouped");
        assert_eq!(notes(&db).await, after, "{who}: grouped");
    }
}

/// Rights on columns without any on the table open nothing, and a table
/// right without any column shows and writes nothing.
async fn neither_half_opens_alone(db: ADb) {
    put_everyone(&db).await;
    let member = actor(Rank::Member);
    put_group(&db, 1, actor(Rank::Director)).await;
    join(&db, member, 1).await;
    for (n, holder) in [
        (actor(Rank::Admin), Holder::Account(actor(Rank::Admin))),
        (member, Holder::Group(1)),
    ] {
        let before = put_notes(&db, n).await;
        for (held, columns) in [(0, every_column(NOTES)), (ALL, Vec::new())] {
            grant(&db, holder, NOTES, held, &columns).await;
            let user = signed_in(&db, n).await;
            let gate = GateCtx {
                db: &db,
                user: &user,
            };
            assert!(authorize_list::<note::Entity>(&gate).is_err());
            assert!(authorize_view::<note::Entity>(&gate, FIRST).await.is_err());
            let key = FIRST.to_string();
            let mut form = sent::<note::Entity>(&user, Some(&key), &[("title", "x")]);
            let done = save_as::<note::Entity>(&mut form, SaveAction::Save, &db).await;
            assert_eq!(done.is_ok(), held == ALL, "nothing to write, or refused");
            let change = BulkChange::Set(note::Column::Title, Value::from("x"));
            assert!(
                bulk_as::<note::Entity>(&user, &[FIRST], &change, &db)
                    .await
                    .is_err()
            );
            assert_eq!(notes(&db).await, before);
        }
    }
}

/// Two groups, `title` ticked in the first and `body` in the second, in the
/// 256 pairs of their read and update rights, full or `_own`: each column
/// follows the rights of its group on each row, never the other's.
#[cfg(feature = "admin")]
async fn a_group_never_widens_anothers_columns(db: ADb) {
    use crate::admin::builder::{list::ListQuery, model_admin::ModelAdmin};

    const PLAYED: [Crud; 4] = [Crud::Read, Crud::ReadOwn, Crud::Update, Crud::UpdateOwn];
    let table = |bits: u16| {
        let ticked: Vec<Crud> = PLAYED
            .into_iter()
            .enumerate()
            .filter(|(bit, _)| bits >> bit & 1 != 0)
            .map(|(_, right)| right)
            .collect();
        mask(&ticked)
    };
    put_everyone(&db).await;
    let n = actor(Rank::Member);
    for id in [1, 2] {
        put_group(&db, id, actor(Rank::Director)).await;
        join(&db, n, id).await;
    }
    let before = put_notes(&db, n).await;
    let columns = [note::Column::Title, note::Column::Body];
    let admin = ModelAdmin::<note::Entity>::new().list(|l| {
        l.display(columns)
            .sortable(columns)
            .search(columns)
            .filter(columns)
    });

    for case in 0..256u16 {
        let held = [table(case & 15), table(case >> 4)];
        let who = format!("title under {:07b}, body under {:07b}", held[0], held[1]);
        grant(
            &db,
            Holder::Group(1),
            NOTES,
            held[0],
            &[column("title", true, false, true)],
        )
        .await;
        grant(
            &db,
            Holder::Group(2),
            NOTES,
            held[1],
            &[column("body", true, false, true)],
        )
        .await;
        let user = signed_in(&db, n).await;
        let gate = GateCtx {
            db: &db,
            user: &user,
        };
        // What each group opens of one row: [title, body].
        let given = |full: Crud, own: Crud, row: &note::Model| {
            held.map(|held| has(held, full) || (has(held, own) && row.owner_id == Some(pk(n))))
        };
        let reads = |row: &note::Model| given(Crud::Read, Crud::ReadOwn, row);

        // The list, plain, then searched, filtered and sorted by each column.
        let shown: Vec<[Option<String>; 2]> = before
            .iter()
            .filter(|row| reads(row).contains(&true))
            .map(|row| {
                let [title, body] = reads(row);
                [
                    row.title.clone().filter(|_| title),
                    row.body.clone().filter(|_| body),
                ]
            })
            .collect();
        match authorize_list::<note::Entity>(&gate) {
            Err(_) => assert!(shown.is_empty(), "{who}: list"),
            Ok(proof) => {
                let page = async |query: ListQuery| {
                    let page = admin.fetch_list(&db, &proof, &query, 25, 25).await.unwrap();
                    let cells = |row: &serde_json::Value| {
                        ["title", "body"]
                            .map(|name| row.get(name).and_then(|v| v.as_str()).map(str::to_string))
                    };
                    let rows: Vec<_> = page.rows.iter().map(cells).collect();
                    assert_eq!(page.total, rows.len() as u64, "{who}: total");
                    for row in &page.rows {
                        assert!(row.get("__owner").is_none(), "{who}: {row}");
                    }
                    (rows, page.filters)
                };
                let (rows, filters) = page(ListQuery::default()).await;
                assert_eq!(rows, shown, "{who}: list");
                for (i, name) in ["title", "body"].into_iter().enumerate() {
                    // A filter offers the values he reads, and no other.
                    let readable: Vec<&String> =
                        shown.iter().filter_map(|row| row[i].as_ref()).collect();
                    let offered: Vec<&String> = filters
                        .iter()
                        .filter(|f| f.column == name)
                        .flat_map(|f| &f.values)
                        .collect();
                    assert_eq!(offered, readable, "{who}: values of {name}");

                    for row in &before {
                        let value = format!("{name} {}", row.id);
                        let found: Vec<_> = shown
                            .iter()
                            .filter(|cells| cells[i].as_ref() == Some(&value))
                            .cloned()
                            .collect();
                        let query = ListQuery {
                            search: Some(value.clone()),
                            ..Default::default()
                        };
                        assert_eq!(page(query).await.0, found, "{who}: search {value}");
                        // A column he reads nowhere is no filter at all.
                        if !readable.is_empty() {
                            let query = ListQuery {
                                filters: vec![(name.to_string(), value.clone())],
                                ..Default::default()
                            };
                            assert_eq!(page(query).await.0, found, "{who}: filter {value}");
                        }
                    }

                    // Sorted down: the cells hidden from him sort alike.
                    let query = ListQuery {
                        sort_by: Some(name.to_string()),
                        sort_dir: Some("desc".to_string()),
                        ..Default::default()
                    };
                    let mut sorted = page(query).await.0;
                    let of_column: Vec<&String> =
                        sorted.iter().filter_map(|row| row[i].as_ref()).collect();
                    let mut expected = readable.clone();
                    if !readable.is_empty() {
                        expected.reverse();
                    }
                    assert_eq!(of_column, expected, "{who}: sort by {name}");
                    sorted.sort();
                    let mut all = shown.clone();
                    all.sort();
                    assert_eq!(sorted, all, "{who}: sort keeps the rows");
                }
            }
        }

        for (i, row) in before.iter().enumerate() {
            let who = format!("{who}, row {}", row.id);
            let [title, body] = reads(row);
            let view = authorize_view::<note::Entity>(&gate, row.id).await;
            let seen = match &view {
                Ok(proof) => admin.fetch_detail(&db, proof).await.unwrap(),
                Err(_) => None,
            };
            assert_eq!(seen.is_some(), title || body, "{who}: view");
            if let (Some(_), Ok(proof)) = (seen, view) {
                assert_eq!(proof.readable().allows("title"), title, "{who}: view");
                assert_eq!(proof.readable().allows("body"), body, "{who}: view");
            }

            let [title, body] = given(Crud::Update, Crud::UpdateOwn, row);
            let values = [("title", "t"), ("body", "b")];
            let key = row.id.to_string();
            let mut form = sent::<note::Entity>(&user, Some(&key), &values);
            let done = save_as::<note::Entity>(&mut form, SaveAction::Save, &db).await;
            assert_eq!(done.is_ok(), title || body, "{who}: update");
            let mut rows = before.clone();
            if title {
                rows[i].title = Some("t".into());
            }
            if body {
                rows[i].body = Some("b".into());
            }
            assert_eq!(notes(&db).await, rows, "{who}: update");
            if rows != before {
                put_notes(&db, n).await;
            }

            for (target, allowed) in columns.into_iter().zip([title, body]) {
                let change = BulkChange::Set(target, Value::from("x"));
                let done = bulk_as::<note::Entity>(&user, &[row.id], &change, &db).await;
                assert_eq!(done.is_ok(), allowed, "{who}: grouped {target:?}");
                if allowed {
                    put_notes(&db, n).await;
                }
            }
        }

        // One row the column is closed on refuses the whole selection.
        let ids: Vec<i32> = before.iter().map(|row| row.id).collect();
        for (i, target) in columns.into_iter().enumerate() {
            let allowed = before
                .iter()
                .all(|row| given(Crud::Update, Crud::UpdateOwn, row)[i]);
            let change = BulkChange::Set(target, Value::from("x"));
            let done = bulk_as::<note::Entity>(&user, &ids, &change, &db).await;
            assert_eq!(done.is_ok(), allowed, "{who}: grouped on all, {target:?}");
            if allowed {
                put_notes(&db, n).await;
            }
        }
        assert_eq!(notes(&db).await, before, "{who}: grouped");
    }
    take_history(&db).await;
}

on_every_engine!(
    a_group_never_widens_anothers_columns,
    a_column_needs_its_right_and_the_tables,
    a_row_changes_hands_by_the_full_right,
    neither_half_opens_alone,
);
