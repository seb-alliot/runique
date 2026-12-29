//! `bulk_as`: one change on several rows, in one transaction with its history.
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DbErr, IntoActiveModel, Iterable, PrimaryKeyToColumn,
    TransactionTrait, Value,
};

use super::{
    guarded_write,
    save::{refused, summary, trace_entry},
};
use crate::auth::gate::{
    account::handover::{admins_keep_a_director, deactivates, keeps_manager, may_lose_a_director},
    decision::{
        check::{GateCtx, authorize_row},
        operation::{AdminOperation, Delete, Update},
        proof::Authorized,
        refusal::{Refusal, RefusalReason},
        rights::Crud,
    },
};
use crate::utils::PkOf;
use crate::{
    aliases::ADb,
    auth::{history::insert_rows, model_meta::ModelMeta, user::current_user::CurrentUser},
};

/// What a grouped action does to each selected row. The admin's list bar
/// is its only caller.
pub(crate) enum BulkChange<E: ModelMeta> {
    /// Sets one column to one value.
    Set(E::Column, Value),
    Delete,
}

/// A grouped action on the rows `ids`, as `user`: all of them or none. Each
/// row asks the gate for its own proof, each write replays it in its `WHERE`,
/// each leaves its history row under one batch id, the rows inserted together
/// in the same transaction. One refusal (a right, a
/// column, a row gone) rolls the whole back, with the gate's one message:
/// which row said no is never told.
pub(crate) async fn bulk_as<E: ModelMeta>(
    user: &CurrentUser,
    ids: &[PkOf<E>],
    change: &BulkChange<E>,
    db: &ADb,
) -> Result<u64, DbErr>
where
    E::ActiveModel: Send,
    E::Model: IntoActiveModel<E::ActiveModel>,
{
    let gate = GateCtx { db, user };
    let batch = uuid::Uuid::new_v4().to_string();
    // Every proof before the transaction: a proof may read the row on its
    // own connection, which would wait on the transaction's (SQLite's only
    // one). Each write replays its proof in its `WHERE`, so nothing is lost.
    match change {
        BulkChange::Set(col, value) => {
            may_set_column::<E>(user, col)?;
            let proofs = proofs::<Update, E>(&gate, ids).await?;
            set_on_rows(&gate, ids, proofs, (*col, value.clone()), &batch).await?;
        }
        BulkChange::Delete => {
            let proofs = proofs::<Delete, E>(&gate, ids).await?;
            delete_rows(&gate, ids, proofs, &batch).await?;
        }
    }
    Ok(ids.len() as u64)
}

/// The same floor as a form: a secret, the key, a column not ticked for
/// update, the owner through `_own` alone.
fn may_set_column<E: ModelMeta>(user: &CurrentUser, col: &E::Column) -> Result<(), DbErr> {
    let rights = user.rights_on(E::KEY);
    let name = col.json_key();
    if E::SECRET.iter().any(|s| s.json_key() == name)
        || E::PrimaryKey::iter().any(|k| k.into_column().json_key() == name)
        || !rights.columns.can_update(name)
        || (!rights.crud.has(Crud::Update) && E::OWNER.is_some_and(|o| o.json_key() == name))
    {
        return Err(refused(Refusal::new(RefusalReason::NoRight)));
    }
    Ok(())
}

/// The gate's proof for each row, in the order of `ids`.
async fn proofs<Op: AdminOperation, E: ModelMeta>(
    gate: &GateCtx<'_>,
    ids: &[PkOf<E>],
) -> Result<Vec<Authorized<Op, E>>, DbErr> {
    let mut proofs = Vec::with_capacity(ids.len());
    for id in ids {
        proofs.push(
            authorize_row::<Op, E>(gate, id.clone())
                .await
                .map_err(refused)?,
        );
    }
    Ok(proofs)
}

async fn set_on_rows<E: ModelMeta>(
    gate: &GateCtx<'_>,
    ids: &[PkOf<E>],
    proofs: Vec<Authorized<Update, E>>,
    (col, value): (E::Column, Value),
    batch: &str,
) -> Result<(), DbErr>
where
    E::ActiveModel: Send,
    E::Model: IntoActiveModel<E::ActiveModel>,
{
    let GateCtx { db, user } = *gate;
    let mut model = <E::ActiveModel as ActiveModelTrait>::default();
    model.try_set(col, value)?;
    let leaves = deactivates::<E>(&model);
    let txn = db.begin().await?;
    let at_risk = may_lose_a_director::<E, _>(&txn, leaves).await?;
    let mut entries = Vec::with_capacity(ids.len());
    for (id, proof) in ids.iter().zip(proofs) {
        let Some(old) = E::find_by_id(id.clone()).one(&txn).await? else {
            return Err(refused(Refusal::new(RefusalReason::NotFound)));
        };
        keeps_manager::<E, _>(&txn, user, &old, leaves).await?;
        let summary = summary::<E>(&old, &model, &[]);
        guarded_write::update(proof, model.clone(), &txn)
            .await
            .map_err(refused)?;
        entries.push(trace_entry::<E>(user, &old, "update", summary, Some(batch)));
    }
    insert_rows(&txn, entries).await?;
    if at_risk {
        admins_keep_a_director(&txn).await?;
    }
    txn.commit().await
}

async fn delete_rows<E: ModelMeta>(
    gate: &GateCtx<'_>,
    ids: &[PkOf<E>],
    proofs: Vec<Authorized<Delete, E>>,
    batch: &str,
) -> Result<(), DbErr>
where
    E::ActiveModel: Send,
    E::Model: IntoActiveModel<E::ActiveModel>,
{
    let GateCtx { db, user } = *gate;
    let txn = db.begin().await?;
    let at_risk = may_lose_a_director::<E, _>(&txn, true).await?;
    let mut entries = Vec::with_capacity(ids.len());
    for (id, proof) in ids.iter().zip(proofs) {
        let Some(old) = E::find_by_id(id.clone()).one(&txn).await? else {
            return Err(refused(Refusal::new(RefusalReason::NotFound)));
        };
        keeps_manager::<E, _>(&txn, user, &old, true).await?;
        guarded_write::delete(proof, &txn).await.map_err(refused)?;
        entries.push(trace_entry::<E>(user, &old, "delete", None, Some(batch)));
    }
    insert_rows(&txn, entries).await?;
    if at_risk {
        admins_keep_a_director(&txn).await?;
    }
    txn.commit().await
}
