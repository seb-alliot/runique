//! A change of rank: never a form field, only this operation. The superuser
//! names directors, a director names admins; nobody touches their own rank
//! or one equal to theirs, and the admin keeps a director above them.
use sea_orm::{ColumnTrait, DbErr, EntityTrait, QueryFilter, TransactionTrait, sea_query::Expr};

use crate::auth::gate::{
    account::handover::{admins_keep_a_director, lock_active_directors, take_back},
    decision::refusal::{Refusal, RefusalReason},
};
use crate::{
    aliases::ADb,
    auth::{
        constants::resource_key,
        history::{ActionLog, entry_of, insert_rows},
        permissions::{group_rights, rank::Rank},
        user::{self, Column, current_user::CurrentUser},
    },
    schema::pk_type::{Pk, copy_pk},
};

fn refused(reason: RefusalReason) -> DbErr {
    DbErr::Custom(Refusal::new(reason).message())
}

/// The three flags of `rank`.
fn flags(rank: Rank) -> (bool, bool, bool) {
    match rank {
        Rank::Superuser => (true, false, false),
        Rank::Director => (false, true, false),
        Rank::Admin => (false, false, true),
        Rank::Member => (false, false, false),
    }
}

/// Gives the accounts `ids` the rank `to`, as `actor`: all of them or none,
/// with one history row each. Refused, with the gate's one message, when the
/// actor's rank isn't strictly above `to`, when an account is the actor's
/// own, missing or out of reach, or when admins would be left without an
/// active director. The groups of an account losing rank go to the actor,
/// taken back.
pub(crate) async fn set_rank(
    actor: &CurrentUser,
    ids: &[Pk],
    to: Rank,
    db: &ADb,
) -> Result<u64, DbErr> {
    if actor.rank < Rank::Director || to >= actor.rank {
        return Err(refused(RefusalReason::RankTooLow));
    }
    if ids.is_empty() || ids.contains(&actor.id) {
        return Err(refused(RefusalReason::NoRight));
    }
    let Some(reach) = actor.rank.manageable_accounts() else {
        return Err(refused(RefusalReason::RankTooLow));
    };

    let txn = db.begin().await?;
    lock_active_directors(&txn).await?;
    // Every account must exist and be of a rank strictly below the actor's.
    let targets = user::Entity::find()
        .filter(Column::Id.is_in(ids.iter().map(copy_pk)))
        .filter(reach.clone())
        .all(&txn)
        .await?;
    if targets.len() != ids.len() {
        return Err(refused(RefusalReason::NotFound));
    }

    // Any loss of rank caps a manager's groups by the lower rank: the
    // actor takes them back first, whole.
    let demoted = targets
        .iter()
        .filter(|t| Rank::from(*t) > to)
        .map(|t| copy_pk(&t.id));
    take_back(&txn, actor, demoted).await?;
    let leaving_admin: Vec<Pk> = targets
        .iter()
        .filter(|t| Rank::from(*t) == Rank::Admin && to != Rank::Admin)
        .map(|t| copy_pk(&t.id))
        .collect();

    let given = targets.len() as u64;
    let (superuser, director, admin) = flags(to);
    let written = user::Entity::update_many()
        .col_expr(Column::IsSuperuser, Expr::value(superuser))
        .col_expr(Column::IsDirector, Expr::value(director))
        .col_expr(Column::IsAdmin, Expr::value(admin))
        .filter(Column::Id.is_in(ids.iter().map(copy_pk)))
        .filter(Column::Id.ne(copy_pk(&actor.id)))
        .filter(reach)
        .exec(&txn)
        .await?;
    if written.rows_affected != given {
        return Err(refused(RefusalReason::StaleRow));
    }
    admins_keep_a_director(&txn).await?;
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
            "rank": { "old": format!("{:?}", Rank::from(target)), "new": format!("{to:?}") }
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
#[path = "tests/rank.rs"]
mod tests;

#[cfg(all(test, any(feature = "postgres", feature = "mysql")))]
#[path = "../../../../tests/helpers/db_isolation.rs"]
mod db_isolation;

/// Two changes at once, on the engines that run them side by side. Each test
/// has its own database, next to the one `tests/` uses: nothing is shared.
#[cfg(all(test, any(feature = "postgres", feature = "mysql")))]
#[path = "tests/concurrent_tests.rs"]
mod concurrent_tests;
