//! The admin's writes. Each takes the proof of ITS operation and consumes it.
//!
//! An update or a delete replays the proof's conditions in its `WHERE` and
//! must touch exactly one row: if the row changed between the gate and the
//! write (new owner, promoted out of reach, deleted), nothing is written.
use sea_orm::{
    ActiveModelBehavior, ActiveModelTrait, ActiveValue, ColumnTrait, Condition, ConnectionTrait,
    EntityTrait, IdenStatic, IntoActiveModel, Iterable, PrimaryKeyToColumn, QueryFilter, Value,
    sea_query::IntoValueTuple,
};

use crate::auth::gate::decision::{
    operation::{Create, Delete, Update},
    proof::Authorized,
    refusal::{Refusal, RefusalReason},
};
use crate::{
    auth::constants::RANK_FLAGS, db::error::is_foreign_key_violation, translation::t, utils::PkOf,
};

fn write_failed(e: sea_orm::DbErr) -> Refusal {
    tracing::warn!(error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::auth::log::ADMIN_WRITE_REFUSED_DATABASE));
    Refusal::new(RefusalReason::WriteFailed)
}

/// A delete the engine refused because another row still points here.
/// Any other error is returned unchanged. The engine text is logged, never shown.
pub(crate) fn linked_delete_error(err: sea_orm::DbErr) -> sea_orm::DbErr {
    if is_foreign_key_violation(&err) {
        tracing::warn!(error = %err, "{}", crate::translation::t(runique_i18n::keys::framework::auth::log::DELETE_BLOCKED_FOREIGN_KEY));
        sea_orm::DbErr::Custom(
            t(runique_i18n::keys::framework::forms::error::DELETE_LINKED).into_owned(),
        )
    } else {
        err
    }
}

/// `primary key = id`, composite keys included.
pub(in crate::auth::gate) fn pk_condition<E: EntityTrait>(id: PkOf<E>) -> Condition {
    E::PrimaryKey::iter()
        .zip(id.into_value_tuple())
        .fold(Condition::all(), |cond, (key, value)| {
            cond.add(key.into_column().eq(value))
        })
}

fn one_row(rows_affected: u64) -> Result<(), Refusal> {
    if rows_affected == 1 {
        Ok(())
    } else {
        Err(Refusal::new(RefusalReason::StaleRow))
    }
}

/// A generic write must not carry `is_superuser`, `is_dirigeant` or `is_admin`.
/// Giving or taking a rank goes through `set_rank`: the ceiling, the last
/// active dirigeant, the groups and the history live there. An insert may
/// leave the columns unset, or set them `false` (the table default, a lambda).
/// An update may not set them at all: `false` on an admin is a demotion.
fn rank_flags_block<A: ActiveModelTrait>(model: &A, update: bool) -> bool {
    <<A as ActiveModelTrait>::Entity as EntityTrait>::Column::iter().any(|column| {
        if !RANK_FLAGS.contains(&column.as_str()) {
            return false;
        }
        match model.get(column) {
            ActiveValue::Set(Value::Bool(Some(false))) => update,
            ActiveValue::Set(_) => true,
            _ => false,
        }
    })
}

pub async fn insert<E, A, C>(
    proof: Authorized<Create, E>,
    model: A,
    db: &C,
) -> Result<E::Model, Refusal>
where
    E: EntityTrait,
    A: ActiveModelTrait<Entity = E> + ActiveModelBehavior + Send,
    E::Model: IntoActiveModel<A>,
    C: ConnectionTrait,
{
    if rank_flags_block(&model, false) {
        return Err(Refusal::new(RefusalReason::RankNotWritable));
    }
    drop(proof);
    model.insert(db).await.map_err(write_failed)
}

/// Writes only the columns `changes` sets (`Set`), on the proof's row. The
/// model's `before_save` runs first: `update_many` skips it, and it stamps
/// the `auto_now_update` columns.
pub async fn update<E, A, C>(
    proof: Authorized<Update, E>,
    changes: A,
    db: &C,
) -> Result<(), Refusal>
where
    E: EntityTrait,
    A: ActiveModelTrait<Entity = E> + ActiveModelBehavior + Send,
    C: ConnectionTrait,
{
    if rank_flags_block(&changes, true) {
        return Err(Refusal::new(RefusalReason::RankNotWritable));
    }
    let (Some(id), conditions) = proof.into_parts() else {
        return Err(Refusal::new(RefusalReason::StaleRow));
    };
    let changes = changes.before_save(db, false).await.map_err(write_failed)?;
    if rank_flags_block(&changes, true) {
        return Err(Refusal::new(RefusalReason::RankNotWritable));
    }
    let result = E::update_many()
        .set(changes)
        .filter(pk_condition::<E>(id))
        .filter(conditions)
        .exec(db)
        .await
        .map_err(write_failed)?;
    one_row(result.rows_affected)
}

/// Replays the proof for a write that sets no column of the row itself (its
/// list fields live in tables of their own): the row must still be there
/// under the proof's conditions, read in the write's transaction. Consumes
/// the proof like [`update`]: nothing is written on a row out of reach since.
pub(in crate::auth::gate) async fn still_granted<E: EntityTrait, C: ConnectionTrait>(
    proof: Authorized<Update, E>,
    db: &C,
) -> Result<(), Refusal> {
    let (Some(id), conditions) = proof.into_parts() else {
        return Err(Refusal::new(RefusalReason::StaleRow));
    };
    let found = E::find()
        .filter(pk_condition::<E>(id))
        .filter(conditions)
        .one(db)
        .await
        .map_err(write_failed)?;
    match found {
        Some(_) => Ok(()),
        None => Err(Refusal::new(RefusalReason::StaleRow)),
    }
}

pub async fn delete<E: EntityTrait, C: ConnectionTrait>(
    proof: Authorized<Delete, E>,
    db: &C,
) -> Result<(), Refusal> {
    let (Some(id), conditions) = proof.into_parts() else {
        return Err(Refusal::new(RefusalReason::StaleRow));
    };
    let result = E::delete_many()
        .filter(pk_condition::<E>(id))
        .filter(conditions)
        .exec(db)
        .await
        .map_err(|error| {
            if is_foreign_key_violation(&error) {
                tracing::warn!(error = %error, "{}", crate::translation::t(runique_i18n::keys::framework::auth::log::DELETE_BLOCKED_FOREIGN_KEY));
                Refusal::new(RefusalReason::LinkedRecords)
            } else {
                write_failed(error)
            }
        })?;
    one_row(result.rows_affected)
}

#[cfg(feature = "sqlite")]
#[cfg(test)]
#[path = "tests/write.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/foreign_key_tests.rs"]
mod foreign_key_tests;

#[cfg(test)]
#[cfg(feature = "sqlite")]
#[path = "tests/driver_tests.rs"]
mod driver_tests;
