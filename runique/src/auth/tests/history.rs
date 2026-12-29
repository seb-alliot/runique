use serde_json::json;

use super::diff_fields;
use crate::{
    aliases::StrMap, forms::constants::FORM_NAME_KEY, security::csrf::CSRF_TOKEN_KEY,
    test_support::owned_pairs,
};

fn body(pairs: &[(&str, &str)]) -> StrMap {
    owned_pairs(pairs).into_iter().collect()
}

#[test]
fn the_form_name_and_csrf_never_count_as_changes() {
    let old = json!({ FORM_NAME_KEY: "x", CSRF_TOKEN_KEY: "x", "title": "a" });
    let new = body(&[
        (FORM_NAME_KEY, "edit"),
        (CSRF_TOKEN_KEY, "tok"),
        ("title", "a"),
    ]);
    assert_eq!(diff_fields(&old, &new), None);
}

#[cfg(feature = "sqlite")]
#[tokio::test]
async fn a_long_label_is_cut_never_refused() {
    use sea_orm::{ConnectionTrait, EntityTrait, QueryOrder};

    use super::{ActionLog, Entity, OBJECT_REPR_MAX, log_action};

    let db = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    db.execute_unprepared(
        &crate::table_runique::create_eihwaz_history_table()
            .to_string(sea_orm::sea_query::SqliteQueryBuilder),
    )
    .await
    .unwrap();
    for len in [OBJECT_REPR_MAX, OBJECT_REPR_MAX + 1] {
        let label = "é".repeat(len);
        log_action(
            &db,
            ActionLog {
                user_id: crate::schema::pk_type::Pk::default(),
                username: "u",
                resource_key: "articles",
                object_pk: "1",
                object_repr: &label,
                action: "edit",
                summary: None,
                batch_id: None,
            },
        )
        .await
        .expect("a long label never fails the write");
    }
    let rows = Entity::find()
        .order_by_asc(super::Column::Id)
        .all(&db)
        .await
        .unwrap();
    let kept: Vec<usize> = rows.iter().map(|r| r.object_repr.chars().count()).collect();
    assert_eq!(kept, [OBJECT_REPR_MAX, OBJECT_REPR_MAX]);
}

/// Past `ROWS_PER_INSERT`, the rows take several inserts: none is lost,
/// and they keep their order. None to insert asks nothing of the database.
#[cfg(feature = "sqlite")]
#[tokio::test]
async fn rows_inserted_together_are_all_kept_in_their_order() {
    use sea_orm::{ConnectionTrait, EntityTrait, QueryOrder};

    use super::{ActionLog, Entity, ROWS_PER_INSERT, entry_of, insert_rows};

    let db = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    insert_rows(&db, Vec::<super::ActiveModel>::new())
        .await
        .expect("no row, no query: the table doesn't even exist yet");
    db.execute_unprepared(
        &crate::table_runique::create_eihwaz_history_table()
            .to_string(sea_orm::sea_query::SqliteQueryBuilder),
    )
    .await
    .unwrap();
    let keys: Vec<String> = (0..=ROWS_PER_INSERT).map(|n| n.to_string()).collect();
    let entries = keys
        .iter()
        .map(|key| {
            entry_of(ActionLog {
                user_id: crate::schema::pk_type::Pk::default(),
                username: "u",
                resource_key: "articles",
                object_pk: key,
                object_repr: "",
                action: "delete",
                summary: None,
                batch_id: Some("b".into()),
            })
        })
        .collect();
    insert_rows(&db, entries).await.unwrap();
    let kept: Vec<String> = Entity::find()
        .order_by_asc(super::Column::Id)
        .all(&db)
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.object_pk)
        .collect();
    assert_eq!(kept, keys);
}

#[test]
fn a_real_column_change_is_still_reported() {
    let old = json!({ "title": "a" });
    let new = body(&[(FORM_NAME_KEY, "edit"), ("title", "b")]);
    let diff = diff_fields(&old, &new).expect("title changed");
    assert!(diff.contains("title") && !diff.contains(FORM_NAME_KEY));
}
