//! A change of rank: never a form field, only this operation. The superuser
//! names dirigeants, a dirigeant names admins; nobody touches their own rank
//! or one equal to theirs, and the admin keeps a dirigeant above them.
use sea_orm::{ColumnTrait, DbErr, EntityTrait, QueryFilter, TransactionTrait, sea_query::Expr};

use super::{
    refusal::{Refusal, RefusalReason},
    save::{admins_keep_a_dirigeant, lock_active_dirigeants, take_back},
};
use crate::{
    auth::{
        constants::resource_key,
        current_user::CurrentUser,
        history::{ActionLog, entry_of, insert_rows},
        permissions::{group_rights, rank::Rang},
        user::{self, Column},
    },
    schema::pk::{Pk, copy_pk},
    utils::aliases::ADb,
};

fn refused(reason: RefusalReason) -> DbErr {
    DbErr::Custom(Refusal::new(reason).message())
}

/// The three flags of `rang`.
fn flags(rang: Rang) -> (bool, bool, bool) {
    match rang {
        Rang::Superuser => (true, false, false),
        Rang::Dirigeant => (false, true, false),
        Rang::Admin => (false, false, true),
        Rang::Lambda => (false, false, false),
    }
}

/// Gives the accounts `ids` the rank `to`, as `actor`: all of them or none,
/// with one history row each. Refused, with the gate's one message, when the
/// actor's rank isn't strictly above `to`, when an account is the actor's
/// own, missing or out of reach, or when admins would be left without an
/// active dirigeant. The groups of an account losing rank go to the actor,
/// taken back.
pub(crate) async fn set_rank(
    actor: &CurrentUser,
    ids: &[Pk],
    to: Rang,
    db: &ADb,
) -> Result<u64, DbErr> {
    if actor.rang < Rang::Dirigeant || to >= actor.rang {
        return Err(refused(RefusalReason::RankTooLow));
    }
    if ids.is_empty() || ids.contains(&actor.id) {
        return Err(refused(RefusalReason::NoRight));
    }
    let Some(reach) = actor.rang.cibles_gerables() else {
        return Err(refused(RefusalReason::RankTooLow));
    };

    let txn = db.begin().await?;
    lock_active_dirigeants(&txn).await?;
    // Every account must exist and be of a rank strictly below the actor's.
    let targets = user::Entity::find()
        .filter(Column::Id.is_in(ids.iter().map(copy_pk)))
        .filter(reach.clone())
        .all(&txn)
        .await?;
    if targets.len() != ids.len() {
        return Err(refused(RefusalReason::NotFound));
    }

    // Any loss of rank caps a responsable's groups by the lower rank: the
    // actor takes them back first, whole.
    let demoted = targets
        .iter()
        .filter(|t| Rang::from(*t) > to)
        .map(|t| copy_pk(&t.id));
    take_back(&txn, actor, demoted).await?;
    let leaving_admin: Vec<Pk> = targets
        .iter()
        .filter(|t| Rang::from(*t) == Rang::Admin && to != Rang::Admin)
        .map(|t| copy_pk(&t.id))
        .collect();

    let given = targets.len() as u64;
    let (superuser, dirigeant, admin) = flags(to);
    let written = user::Entity::update_many()
        .col_expr(Column::IsSuperuser, Expr::value(superuser))
        .col_expr(Column::IsDirigeant, Expr::value(dirigeant))
        .col_expr(Column::IsAdmin, Expr::value(admin))
        .filter(Column::Id.is_in(ids.iter().map(copy_pk)))
        .filter(Column::Id.ne(copy_pk(&actor.id)))
        .filter(reach)
        .exec(&txn)
        .await?;
    if written.rows_affected != given {
        return Err(refused(RefusalReason::StaleRow));
    }
    admins_keep_a_dirigeant(&txn).await?;
    // Leaving the admin rank drops the account's own rights: a later
    // promotion starts from none.
    if !leaving_admin.is_empty() {
        group_rights::Entity::delete_many()
            .filter(group_rights::Column::UserId.is_in(leaving_admin))
            .exec(&txn)
            .await?;
    }

    let batch = uuid::Uuid::new_v4().to_string();
    let mut entries = Vec::with_capacity(targets.len());
    for target in &targets {
        let summary = serde_json::json!({
            "rang": { "old": format!("{:?}", Rang::from(target)), "new": format!("{to:?}") }
        });
        entries.push(entry_of(ActionLog {
            user_id: copy_pk(&actor.id),
            username: &actor.username,
            resource_key: resource_key::USERS,
            object_pk: &target.id.to_string(),
            object_repr: &target.username,
            action: "rank",
            summary: Some(summary.to_string()),
            batch_id: (targets.len() > 1).then(|| batch.clone()),
        }));
    }
    insert_rows(&txn, entries).await?;
    txn.commit().await?;
    Ok(given)
}

#[cfg(all(test, feature = "sqlite"))]
mod tests {
    use sea_orm::{ActiveModelTrait, PaginatorTrait, Set};

    use super::*;
    use crate::auth::{
        gate::test_support::fixtures::{as_rank, groups_db, pk, responsable},
        history,
    };

    async fn rank_of(db: &ADb, n: u8) -> Rang {
        Rang::from(
            &user::Entity::find_by_id(pk(n))
                .one(db)
                .await
                .unwrap()
                .unwrap(),
        )
    }

    /// One row of the admin's (33) own grid.
    async fn grid_row(db: &ADb) {
        group_rights::ActiveModel {
            groupe_id: Set(None),
            user_id: Set(Some(pk(33))),
            resource_key: Set("notes".into()),
            colonne: Set(String::new()),
            can_create: Set(false),
            can_read: Set(true),
            can_read_own: Set(false),
            can_update: Set(false),
            can_update_own: Set(false),
            can_delete: Set(false),
            can_delete_own: Set(false),
            ..Default::default()
        }
        .insert(db)
        .await
        .unwrap();
    }

    async fn grid_rows(db: &ADb) -> u64 {
        group_rights::Entity::find()
            .filter(group_rights::Column::UserId.eq(pk(33)))
            .count(db)
            .await
            .unwrap()
    }

    /// Only from dirigeant up, never onto oneself nor nobody.
    #[tokio::test]
    async fn a_rank_is_given_from_dirigeant_up_to_others_only() {
        let db = groups_db(pk(30)).await;
        let admin = as_rank(33, Rang::Admin);
        assert!(
            set_rank(&admin, &[pk(31)], Rang::Lambda, &db)
                .await
                .is_err()
        );
        let dirigeant = as_rank(32, Rang::Dirigeant);
        assert!(set_rank(&dirigeant, &[], Rang::Lambda, &db).await.is_err());
        assert!(
            set_rank(&dirigeant, &[pk(32), pk(31)], Rang::Lambda, &db)
                .await
                .is_err()
        );
        assert_eq!(rank_of(&db, 31).await, Rang::Lambda);
        set_rank(&dirigeant, &[pk(31)], Rang::Admin, &db)
            .await
            .unwrap();
        assert_eq!(rank_of(&db, 31).await, Rang::Admin);
    }

    /// A rank kept is no loss: the groups stay, the admin's grid too. Losing
    /// the admin rank takes both: the groups back, the grid gone.
    #[tokio::test]
    async fn only_a_lower_rank_takes_the_groups_and_the_grid() {
        let db = groups_db(pk(33)).await;
        grid_row(&db).await;
        let dirigeant = as_rank(32, Rang::Dirigeant);
        set_rank(&dirigeant, &[pk(33)], Rang::Admin, &db)
            .await
            .unwrap();
        assert_eq!(responsable(&db).await, pk(33));
        assert_eq!(grid_rows(&db).await, 1);

        set_rank(&dirigeant, &[pk(33)], Rang::Lambda, &db)
            .await
            .unwrap();
        assert_eq!(responsable(&db).await, pk(32));
        assert_eq!(grid_rows(&db).await, 0);
    }

    /// Admins never stay without an active dirigeant; without any admin, a
    /// change needs none.
    #[tokio::test]
    async fn the_last_dirigeant_is_kept_only_while_admins_remain() {
        let db = groups_db(pk(30)).await;
        let su = as_rank(30, Rang::Superuser);
        // No admin, no dirigeant left: a lambda stays a lambda freely.
        set_rank(&su, &[pk(33), pk(32)], Rang::Lambda, &db)
            .await
            .unwrap();
        set_rank(&su, &[pk(31)], Rang::Lambda, &db).await.unwrap();
        // A first admin with no dirigeant above him: refused.
        assert!(set_rank(&su, &[pk(31)], Rang::Admin, &db).await.is_err());
        assert_eq!(rank_of(&db, 31).await, Rang::Lambda);
    }

    /// An inactive dirigeant is none: promoting one does not cover the admins.
    #[tokio::test]
    async fn an_inactive_dirigeant_does_not_count() {
        let db = groups_db(pk(30)).await;
        let su = as_rank(30, Rang::Superuser);
        user::Entity::update_many()
            .col_expr(Column::IsActive, Expr::value(false))
            .filter(Column::Id.is_in([pk(31), pk(32)]))
            .exec(&db)
            .await
            .unwrap();
        assert!(
            set_rank(&su, &[pk(31)], Rang::Dirigeant, &db)
                .await
                .is_err()
        );
        assert_eq!(rank_of(&db, 31).await, Rang::Lambda, "rolled back");
    }

    /// One account changed: one history row, no batch; several: one batch.
    #[tokio::test]
    async fn several_accounts_share_one_batch() {
        let db = groups_db(pk(30)).await;
        let dirigeant = as_rank(32, Rang::Dirigeant);
        set_rank(&dirigeant, &[pk(31)], Rang::Admin, &db)
            .await
            .unwrap();
        set_rank(&dirigeant, &[pk(31), pk(33)], Rang::Lambda, &db)
            .await
            .unwrap();
        let rows = history::Entity::find()
            .filter(history::Column::Action.eq("rank"))
            .all(&db)
            .await
            .unwrap();
        assert_eq!(rows.len(), 3);
        assert!(rows[0].batch_id.is_none());
        assert!(rows[1].batch_id.is_some() && rows[1].batch_id == rows[2].batch_id);
    }
}

#[cfg(all(test, any(feature = "postgres", feature = "mysql")))]
#[path = "../../../tests/helpers/db_isolation.rs"]
mod db_isolation;

/// Two changes at once, on the engines that run them side by side. Each test
/// has its own database, next to the one `tests/` uses: nothing is shared.
#[cfg(all(test, any(feature = "postgres", feature = "mysql")))]
mod concurrent_tests {
    use sea_orm::{ActiveModelTrait, ConnectionTrait, Database, IntoActiveModel, Schema, Value};

    use super::*;
    use crate::auth::{
        gate::{
            save::{BulkChange, bulk_as},
            test_support::fixtures::{account, as_rank, pk},
        },
        migrations_table::create_eihwaz_history_table,
        permissions::group,
    };

    /// A database of this test's own, with the superuser 30, the dirigeants 32
    /// and 34 and the admin 33. `None` when `key` isn't set: not asked for.
    async fn two_dirigeants(key: &str) -> Option<ADb> {
        let Some(shared) = db_isolation::isolated_url(key).await else {
            eprintln!("SKIPPED: {key} is not set");
            return None;
        };
        let (server, rest) = shared.rsplit_once('/').expect("a database in the URL");
        let name = format!("{}_rank", rest.split('?').next().unwrap_or(rest));
        let conn = Database::connect(&shared).await.expect("reachable");
        for sql in [
            format!("DROP DATABASE IF EXISTS {name}"),
            format!("CREATE DATABASE {name}"),
        ] {
            conn.execute_unprepared(&sql).await.unwrap();
        }
        conn.close().await.unwrap();

        let conn = Database::connect(format!("{server}/{name}")).await.unwrap();
        let schema = Schema::new(conn.get_database_backend());
        for table in [
            schema.create_table_from_entity(user::Entity),
            schema.create_table_from_entity(group::Entity),
            schema.create_table_from_entity(group_rights::Entity),
            create_eihwaz_history_table(),
        ] {
            conn.execute(&table).await.unwrap();
        }
        for row in [
            account(30, Rang::Superuser),
            account(32, Rang::Dirigeant),
            account(33, Rang::Admin),
            account(34, Rang::Dirigeant),
        ] {
            row.into_active_model()
                .reset_all()
                .insert(&conn)
                .await
                .unwrap();
        }
        Some(ADb::from_connection(conn))
    }

    async fn active_dirigeants(db: &ADb) -> usize {
        user::Entity::find()
            .filter(Column::IsDirigeant.eq(true))
            .filter(Column::IsActive.eq(true))
            .all(db)
            .await
            .unwrap()
            .len()
    }

    /// Each change counts on the dirigeant the other takes away: one of the
    /// two is refused, whichever comes first, whatever the path.
    async fn one_dirigeant_stays(key: &str) {
        let Some(db) = two_dirigeants(key).await else {
            return;
        };
        let su = as_rank(30, Rang::Superuser);
        let (first, second) = ([pk(32)], [pk(34)]);
        let off = BulkChange::<user::Entity>::Set(Column::IsActive, Value::from(false));
        for round in 0..10 {
            let (a, b) = if round % 2 == 0 {
                tokio::join!(
                    set_rank(&su, &first, Rang::Lambda, &db),
                    set_rank(&su, &second, Rang::Lambda, &db),
                )
            } else {
                tokio::join!(
                    set_rank(&su, &first, Rang::Lambda, &db),
                    bulk_as::<user::Entity>(&su, &second, &off, &db),
                )
            };
            assert_eq!(
                (a.is_ok() ^ b.is_ok(), active_dirigeants(&db).await),
                (true, 1),
                "round {round}: {a:?} / {b:?}"
            );
            user::Entity::update_many()
                .col_expr(Column::IsDirigeant, Expr::value(true))
                .col_expr(Column::IsActive, Expr::value(true))
                .filter(Column::Id.is_in([pk(32), pk(34)]))
                .exec(&db)
                .await
                .unwrap();
        }
    }

    #[cfg(feature = "postgres")]
    #[tokio::test]
    async fn one_dirigeant_stays_on_postgres() {
        one_dirigeant_stays("DATABASE_URL_PG").await;
    }

    #[cfg(feature = "mysql")]
    #[tokio::test]
    async fn one_dirigeant_stays_on_mysql() {
        one_dirigeant_stays("DATABASE_URL_MYSQL").await;
    }
}
