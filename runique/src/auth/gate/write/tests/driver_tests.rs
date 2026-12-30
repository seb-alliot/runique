use sea_orm::{ConnectionTrait, Database, DbErr, RuntimeErr};

use super::linked_delete_error;
use crate::db::error::{driver_reports_foreign_key, is_foreign_key_violation};

async fn linked() -> sea_orm::DatabaseConnection {
    let db = Database::connect("sqlite::memory:").await.unwrap();
    for sql in [
        "CREATE TABLE parent (id INTEGER PRIMARY KEY)",
        "CREATE TABLE child (id INTEGER PRIMARY KEY, parent_id INTEGER NOT NULL REFERENCES parent(id), tag TEXT UNIQUE)",
        "INSERT INTO parent (id) VALUES (1)",
        "INSERT INTO child (id, parent_id, tag) VALUES (1, 1, 'taken')",
    ] {
        db.execute_unprepared(sql).await.unwrap();
    }
    db
}

/// The error the driver gives for a row pointing at nothing.
async fn blocked_by_a_foreign_key() -> DbErr {
    linked()
        .await
        .execute_unprepared("INSERT INTO child (id, parent_id) VALUES (2, 99)")
        .await
        .unwrap_err()
}

async fn unique_violation() -> DbErr {
    linked()
        .await
        .execute_unprepared("INSERT INTO child (id, parent_id, tag) VALUES (2, 1, 'taken')")
        .await
        .unwrap_err()
}

fn runtime(err: DbErr) -> RuntimeErr {
    match err {
        DbErr::Exec(runtime) | DbErr::Query(runtime) | DbErr::Conn(runtime) => runtime,
        other => panic!("not a driver error: {other:?}"),
    }
}

/// The driver's own answer, from the three variants it reports through.
#[tokio::test]
async fn the_driver_names_a_blocked_foreign_key_whichever_variant_carries_it() {
    assert!(driver_reports_foreign_key(
        &blocked_by_a_foreign_key().await
    ));
    let wrapped = [
        DbErr::Exec(runtime(blocked_by_a_foreign_key().await)),
        DbErr::Query(runtime(blocked_by_a_foreign_key().await)),
        DbErr::Conn(runtime(blocked_by_a_foreign_key().await)),
    ];
    for err in wrapped {
        assert!(driver_reports_foreign_key(&err), "{err:?}");
    }
}

#[tokio::test]
async fn the_driver_does_not_name_any_other_error_a_foreign_key() {
    let unique = unique_violation().await;
    assert!(matches!(unique, DbErr::Exec(_)), "{unique:?}");
    assert!(!driver_reports_foreign_key(&unique));
    let wrapped = [
        DbErr::Query(runtime(unique_violation().await)),
        DbErr::Conn(runtime(unique_violation().await)),
    ];
    for err in wrapped {
        assert!(!driver_reports_foreign_key(&err), "{err:?}");
    }
    assert!(!driver_reports_foreign_key(&DbErr::Exec(
        RuntimeErr::Internal("foreign key constraint".into())
    )));
    assert!(!driver_reports_foreign_key(&DbErr::Custom(
        "FOREIGN KEY constraint failed".into()
    )));
    assert!(!driver_reports_foreign_key(&DbErr::RecordNotFound(
        "x".into()
    )));
}

/// The wording fallback and the driver agree on a real error; a unique
/// violation is left as it came.
#[tokio::test]
async fn a_real_blocked_delete_is_a_linked_record_and_a_real_unique_violation_is_not() {
    let err = blocked_by_a_foreign_key().await;
    assert!(is_foreign_key_violation(&err));
    let shown = linked_delete_error(err.into()).to_string();
    assert!(
        !shown.to_ascii_lowercase().contains("foreign key"),
        "{shown}"
    );
    assert!(!shown.contains("child"), "{shown}");

    let unique = unique_violation().await;
    assert!(!is_foreign_key_violation(&unique));
    let kept = linked_delete_error(unique.into()).to_string();
    assert!(kept.to_ascii_lowercase().contains("unique"), "{kept}");
}
