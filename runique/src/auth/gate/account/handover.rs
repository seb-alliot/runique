//! What an account leaves behind when it is deactivated, deleted or loses its
//! rank: the groups it is responsible for, and the last active director.
use std::collections::HashMap;

use sea_orm::ActiveModelTrait;
use sea_orm::{
    ActiveValue, ColumnTrait, ConnectionTrait, DbErr, EntityTrait, Iterable, ModelTrait,
    PrimaryKeyToColumn, QueryFilter, Value,
};

use crate::auth::gate::{
    decision::refusal::{Refusal, RefusalReason},
    write::save::refused,
};
use crate::{
    auth::{
        constants::resource_key::GROUPS,
        history::{ActionLog, entry_of, insert_rows},
        model_meta::ModelMeta,
        permissions::{group, rank::Rank},
        user::{self, current_user::CurrentUser},
    },
    schema::pk_type::{Pk, copy_pk},
    translation::t,
};

/// The groups the accounts `ids` answer for, handed to `actor` as taken
/// back (`taken_back_by`): they keep their rights (a director covers them
/// all) and wait for a manager to be named. One history row per group.
/// Below director, the actor takes nothing back: refused while any.
pub(in crate::auth::gate) async fn take_back<C, V>(
    db: &C,
    actor: &CurrentUser,
    ids: impl IntoIterator<Item = V>,
) -> Result<(), DbErr>
where
    C: ConnectionTrait,
    V: Into<Value>,
{
    use sea_orm::{QueryOrder, QuerySelect, sea_query::Expr};
    let groups = group::Entity::find()
        .filter(group::Column::ManagerId.is_in(ids))
        .order_by_asc(group::Column::Id)
        .all(db)
        .await?;
    if groups.is_empty() {
        return Ok(());
    }
    if actor.rank < Rank::Director {
        return Err(still_manager());
    }
    let names: HashMap<Pk, String> = user::Entity::find()
        .select_only()
        .columns([user::Column::Id, user::Column::Username])
        .filter(user::Column::Id.is_in(groups.iter().map(|g| copy_pk(&g.manager_id))))
        .into_tuple::<(Pk, String)>()
        .all(db)
        .await?
        .into_iter()
        .collect();
    group::Entity::update_many()
        .col_expr(group::Column::ManagerId, Expr::value(copy_pk(&actor.id)))
        .col_expr(
            group::Column::TakenBackBy,
            Expr::value(Some(copy_pk(&actor.id))),
        )
        .filter(group::Column::Id.is_in(groups.iter().map(|g| g.id)))
        .exec(db)
        .await?;
    let batch = uuid::Uuid::new_v4().to_string();
    let mut entries = Vec::with_capacity(groups.len());
    for group in &groups {
        let old = names.get(&group.manager_id).cloned().unwrap_or_default();
        let summary = serde_json::json!({
            "manager": { "old": old, "new": actor.username }
        });
        entries.push(entry_of(ActionLog {
            user_id: copy_pk(&actor.id),
            username: &actor.username,
            resource_key: GROUPS,
            object_pk: &group.id.to_string(),
            object_repr: &group.name,
            action: "transfer",
            summary: Some(summary.to_string()),
            batch_id: Some(batch.clone()),
        }));
    }
    insert_rows(db, entries).await
}

/// The refusal of a change that would leave groups without a working
/// manager. Readable, unlike the gate's one message: the actor manages
/// the account and sees its groups, so naming the cause tells nothing new.
pub(in crate::auth::gate) fn still_manager() -> DbErr {
    crate::log::auth::account_still_answers_for_groups();
    DbErr::Custom(t(runique_i18n::keys::admin::access::error::STILL_MANAGER).into_owned())
}

/// Whether `model` turns an account inactive.
pub(in crate::auth::gate) fn deactivates<E: ModelMeta>(model: &E::ActiveModel) -> bool {
    E::Column::iter()
        .find(|c| c.json_key() == "is_active")
        .is_some_and(|c| matches!(model.get(c), ActiveValue::Set(Value::Bool(Some(false)))))
}

/// An account deleted or deactivated (`leaves`) no longer gives its groups
/// anything: they are taken back first, in the write's transaction.
pub(in crate::auth::gate) async fn keeps_manager<E: ModelMeta, C: ConnectionTrait>(
    db: &C,
    actor: &CurrentUser,
    old: &E::Model,
    leaves: bool,
) -> Result<(), DbErr> {
    if !E::IS_ACCOUNT_TABLE || !leaves {
        return Ok(());
    }
    let keys: Vec<Value> = E::PrimaryKey::iter()
        .map(|k| old.get(k.into_column()))
        .collect();
    take_back(db, actor, keys).await
}

/// The active directors, their rows locked until the transaction ends.
/// Called before any write that may take one away: two such writes at once
/// run one after the other, so each sees what the other left. SQLite has no
/// row lock and needs none, it runs one write at a time.
pub(in crate::auth::gate) async fn lock_active_directors<C: ConnectionTrait>(
    db: &C,
) -> Result<Vec<Pk>, DbErr> {
    use sea_orm::{QueryOrder, QuerySelect};
    user::Entity::find()
        .select_only()
        .column(user::Column::Id)
        .filter(user::Column::IsDirector.eq(true))
        .filter(user::Column::IsActive.eq(true))
        .order_by_asc(user::Column::Id)
        .lock_exclusive()
        .into_tuple()
        .all(db)
        .await
}

/// Refuses a change that leaves admins without an active director. Called
/// once the change is written, in its transaction: it reads the accounts as
/// they would stay, and the refusal rolls the change back.
pub(in crate::auth::gate) async fn admins_keep_a_director<C: ConnectionTrait>(
    db: &C,
) -> Result<(), DbErr> {
    use sea_orm::PaginatorTrait;
    if !lock_active_directors(db).await?.is_empty() {
        return Ok(());
    }
    let admins = user::Entity::find()
        .filter(user::Column::IsAdmin.eq(true))
        .count(db)
        .await?;
    if admins > 0 {
        return Err(refused(Refusal::new(RefusalReason::NoRight)));
    }
    Ok(())
}

/// Whether a write that takes an account away (`leaves`: deleted or
/// deactivated) could take the last active director: there is one to lose.
/// The directors' rows are then locked, and the write must be followed by
/// [`admins_keep_a_director`].
pub(in crate::auth::gate) async fn may_lose_a_director<E: ModelMeta, C: ConnectionTrait>(
    db: &C,
    leaves: bool,
) -> Result<bool, DbErr> {
    Ok(E::IS_ACCOUNT_TABLE && leaves && !lock_active_directors(db).await?.is_empty())
}
