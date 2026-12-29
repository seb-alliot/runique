//! `save_as`: a form's save inside the admin's constraint. The account the
//! middleware checked, the row the URL points at, the gate's proof and the
//! columns the rights allow, written in one transaction with its history row.
use std::collections::HashMap;

use sea_orm::ActiveModelTrait;
use sea_orm::{
    ActiveValue, ColumnTrait, ConnectionTrait, DbErr, EntityTrait, IntoActiveModel, Iterable,
    ModelTrait, PrimaryKeyToColumn, TransactionTrait, Value, sea_query::sea_value_to_json_value,
};
use serde_json::Map;

use super::{
    change::{FieldErrors, RowWrite, Secrets, changes},
    guarded_write,
};
use crate::auth::gate::{
    account::handover::{
        admins_keep_a_dirigeant, deactivates, keeps_responsable, may_lose_a_dirigeant,
    },
    decision::{
        check::{GateCtx, authorize_create, authorize_row},
        operation::{Delete, Update},
        refusal::{Refusal, RefusalReason},
        rights::Crud,
    },
};
use crate::{
    aliases::ADb,
    auth::{
        history::{self, ActionLog, entry_of, redact_sensitive},
        model_meta::ModelMeta,
        permissions::rights::ColumnRights,
        user::current_user::CurrentUser,
    },
    forms::{
        data::save::{SaveAction, on_fields, url_key},
        fields::upload::transaction::{write_replacing_uploads, write_with_uploads},
        form::{Forms, SaveMode},
    },
    schema::pk_type::copy_pk,
    translation::t,
};

pub(in crate::auth::gate) fn refused(refusal: Refusal) -> DbErr {
    DbErr::Custom(refusal.message())
}

/// The list fields of `E` the form writes, with their values as the form
/// holds them: in the form, not locked, ticked for this kind of write (the
/// rule [`changes`] applies to a column, under the same name). A list has no
/// column, so `changes` never sees it.
fn list_changes<E: ModelMeta>(
    form: &Forms,
    rights: &ColumnRights,
    kind: RowWrite,
) -> HashMap<String, String> {
    E::LISTS
        .iter()
        .filter_map(|name| {
            let field = form.fields().get(*name)?;
            let allowed = match kind {
                RowWrite::Create => rights.can_create(name),
                RowWrite::Update => rights.can_update(name),
            };
            (allowed && !field.is_locked())
                .then(|| ((*name).to_string(), field.value().to_string()))
        })
        .collect()
}

/// A list field an update changes: its values before and after,
/// comma-separated as a form holds them.
pub(in crate::auth::gate) struct ListChange {
    name: String,
    old: String,
    new: String,
}

/// A list's values as the form sends them, the way they are stored: trimmed,
/// in their order, an empty one or a repeat dropped.
fn joined(raw: &str) -> String {
    let mut values: Vec<&str> = Vec::new();
    for value in raw.split(',').map(str::trim) {
        if !value.is_empty() && !values.contains(&value) {
            values.push(value);
        }
    }
    values.join(",")
}

/// Among the lists the form writes (`written`), those whose values differ
/// from `before`: the only ones written and traced, as a column is. Sorted
/// by name, so the trace doesn't depend on the map's order.
fn changed_lists(
    before: &[(&'static str, String)],
    written: &HashMap<String, String>,
) -> Vec<ListChange> {
    let mut changed: Vec<ListChange> = written
        .iter()
        .filter_map(|(name, raw)| {
            let new = joined(raw);
            let old = before
                .iter()
                .find(|(list, _)| *list == name.as_str())
                .map(|(_, values)| values.clone())
                .unwrap_or_default();
            (old != new).then(|| ListChange {
                name: name.clone(),
                old,
                new,
            })
        })
        .collect();
    changed.sort_by(|a, b| a.name.cmp(&b.name));
    changed
}

/// The gated write of `form` on `E`, as the account its constraint carries.
/// Without a key in the URL `save` creates, with one it updates; `delete`
/// needs one. A key that doesn't read as `E`'s is refused as not found.
pub(crate) async fn save_as<E: ModelMeta>(
    form: &mut Forms,
    action: SaveAction,
    db: &ADb,
) -> Result<(), DbErr>
where
    E::ActiveModel: Send,
    E::Model: IntoActiveModel<E::ActiveModel>,
{
    let SaveMode::Gated { user } = &form.save_mode else {
        return Err(refused(Refusal::new(RefusalReason::NoRight)));
    };
    let user = user.clone();
    let target = url_key::<E>(form).map_err(|()| refused(Refusal::new(RefusalReason::NotFound)))?;
    let gate = GateCtx { db, user: &user };
    let rights = user.rights_on(E::KEY);

    match (action, target) {
        (SaveAction::Save, None) => {
            let proof = authorize_create::<E>(&gate).map_err(refused)?;
            let mut model = changes::<E>(form, &rights.columns, RowWrite::Create, Secrets::Skip)
                .map_err(|e| on_fields(form, e))?;
            // Whoever creates the row owns it, whatever the form sent.
            if let Some(owner) = E::OWNER {
                model.try_set(owner, Value::from(copy_pk(&user.id)))?;
            }
            if E::IS_ACCOUNT_TABLE {
                model = crate::security::password::on_blocking_thread(move || {
                    set_unknown_passwords::<E>(&mut model).map(|()| model)
                })
                .await?;
            }
            missing_required::<E>(&model).map_err(|e| on_fields(form, e))?;
            let lists = list_changes::<E>(form, &rights.columns, RowWrite::Create);
            write_with_uploads(form, async {
                let txn = db.begin().await?;
                let row = guarded_write::insert::<E, E::ActiveModel, _>(proof, model, &txn)
                    .await
                    .map_err(refused)?;
                E::save_lists(&row, &txn, &lists).await?;
                trace::<E, _>(&txn, &user, &row, "create", None).await?;
                Ok(txn)
            })
            .await
        }
        (SaveAction::Save, Some(id)) => {
            let proof = authorize_row::<Update, E>(&gate, id.clone())
                .await
                .map_err(refused)?;
            let mut model = changes::<E>(form, &rights.columns, RowWrite::Update, Secrets::Skip)
                .map_err(|e| on_fields(form, e))?;
            // Through `_own` alone, the owner column is what grants the
            // right: writing it would hand the row over, or take another's.
            if !rights.crud.has(Crud::Update)
                && let Some(owner) = E::OWNER
            {
                model.not_set(owner);
            }
            let lists = list_changes::<E>(form, &rights.columns, RowWrite::Update);
            if !model.is_changed() && lists.is_empty() {
                return Ok(());
            }
            let times = form.sent_to_the_second();
            write_replacing_uploads(form, async {
                let txn = db.begin().await?;
                let leaves = deactivates::<E>(&model);
                let at_risk = may_lose_a_dirigeant::<E, _>(&txn, leaves).await?;
                // The row as it was, read in the write's transaction: the trace
                // compares against what the update replaces.
                let Some(old) = E::find_by_id(id.clone()).one(&txn).await? else {
                    return Err(refused(Refusal::new(RefusalReason::StaleRow)));
                };
                super::change::keep_fractions::<E>(&old, &mut model, &times);
                // The files the columns written held: a field declared with
                // `.replace()` removes its own once the write is committed.
                let replaced = super::change::replaced_files::<E>(&old, &model);
                // The lists as they were, read in the same transaction: only
                // those the form changes are written, and traced.
                let changed = if lists.is_empty() {
                    Vec::new()
                } else {
                    changed_lists(&E::list_values(id, &txn).await?, &lists)
                };
                let lists: HashMap<String, String> = changed
                    .iter()
                    .map(|change| (change.name.clone(), change.new.clone()))
                    .collect();
                if !model.is_changed() && lists.is_empty() {
                    // The form holds what the row already does: nothing to
                    // write, nothing to trace.
                    return Ok((txn, Vec::new()));
                }
                keeps_responsable::<E, _>(&txn, &user, &old, leaves).await?;
                let summary = summary::<E>(&old, &model, &changed);
                if model.is_changed() {
                    guarded_write::update(proof, model, &txn)
                        .await
                        .map_err(refused)?;
                } else {
                    // Only a list changes: no column to write, the proof is
                    // still replayed on the row.
                    guarded_write::still_granted(proof, &txn)
                        .await
                        .map_err(refused)?;
                }
                if at_risk {
                    admins_keep_a_dirigeant(&txn).await?;
                }
                E::save_lists(&old, &txn, &lists).await?;
                trace::<E, _>(&txn, &user, &old, "update", summary).await?;
                Ok((txn, replaced))
            })
            .await
        }
        (SaveAction::Delete, Some(id)) => {
            let proof = authorize_row::<Delete, E>(&gate, id.clone())
                .await
                .map_err(refused)?;
            let txn = db.begin().await?;
            let at_risk = may_lose_a_dirigeant::<E, _>(&txn, true).await?;
            let Some(old) = E::find_by_id(id).one(&txn).await? else {
                return Err(refused(Refusal::new(RefusalReason::StaleRow)));
            };
            keeps_responsable::<E, _>(&txn, &user, &old, true).await?;
            guarded_write::delete(proof, &txn).await.map_err(refused)?;
            if at_risk {
                admins_keep_a_dirigeant(&txn).await?;
            }
            trace::<E, _>(&txn, &user, &old, "delete", None).await?;
            txn.commit().await
        }
        (SaveAction::Delete, None) => Err(refused(Refusal::new(RefusalReason::NotFound))),
    }
}

/// A new account gets passwords nobody knows: its owner chooses them, the
/// first one through the emailed link, and the staff never holds any. Its own
/// password, and each one `extend!{}` added that can't be left empty.
pub(in crate::auth::gate) fn set_unknown_passwords<E: ModelMeta>(
    model: &mut E::ActiveModel,
) -> Result<(), DbErr> {
    let schema = E::schema();
    for column in E::Column::iter() {
        let name = column.json_key();
        let added = E::SECRET.iter().any(|s| s.json_key() == name) && is_required(&schema, name);
        if name == "password" || added {
            let unknown = format!("{}{}", uuid::Uuid::new_v4(), uuid::Uuid::new_v4());
            let hash = crate::security::password::hash(&unknown).map_err(DbErr::Custom)?;
            model.try_set(column, Value::from(hash))?;
        }
    }
    Ok(())
}

/// Whether an insert must give the column `name` a value: NOT NULL, without a
/// default nor anything that fills it.
pub(in crate::auth::gate) fn is_required(schema: &crate::schema::ModelSchema, name: &str) -> bool {
    schema
        .columns_to_fill()
        .iter()
        .find(|c| c.name == name)
        .is_some_and(|c| {
            !(c.nullable || c.default.is_some() || c.auto_now || c.auto_now_update || c.ignored)
        })
}

/// On create, once the gate set its own values: the NOT NULL columns without
/// a default still unset. Shown as required on their field instead of the
/// database refusing the insert.
fn missing_required<E: ModelMeta>(model: &E::ActiveModel) -> Result<(), FieldErrors> {
    let schema = E::schema();
    let missing: FieldErrors = E::Column::iter()
        .filter(|column| is_required(&schema, column.json_key()) && model.get(*column).is_not_set())
        .map(|column| {
            (
                column.json_key().to_string(),
                t(runique_i18n::keys::framework::forms::error::REQUIRED).into_owned(),
            )
        })
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(missing)
    }
}

/// A value as the trace shows it: text without its quotes.
fn shown(value: &Value) -> String {
    let is_temporal = matches!(
        value,
        Value::ChronoDate(_)
            | Value::ChronoTime(_)
            | Value::ChronoDateTime(_)
            | Value::ChronoDateTimeUtc(_)
            | Value::ChronoDateTimeLocal(_)
            | Value::ChronoDateTimeWithTimeZone(_)
    );
    match sea_value_to_json_value(value) {
        // sea-query gives a date or a time as SQL writes it, in quotes.
        serde_json::Value::String(text) if is_temporal => text.trim_matches('\'').to_string(),
        serde_json::Value::String(text) => text,
        other => other.to_string(),
    }
}

/// The key of `row` as text: the trace's `object_pk`.
fn key_of<E: ModelMeta>(row: &E::Model) -> String {
    let values: Vec<String> = E::PrimaryKey::iter()
        .map(|key| shown(&row.get(key.into_column())))
        .collect();
    crate::utils::join_key(&values)
}

/// The label of `row` as the history keeps it: its `LABEL` column, its key
/// when there is none, it is NULL or empty, or it is a secret.
fn label_of<E: ModelMeta>(row: &E::Model) -> String {
    E::LABEL
        .filter(|column| !E::SECRET.iter().any(|s| s.json_key() == column.json_key()))
        .map(|column| row.get(column))
        .filter(|value| *value != value.as_null())
        .map(|value| shown(&value))
        .filter(|label| !label.is_empty())
        .unwrap_or_else(|| key_of::<E>(row))
}

/// `{column: {old, new}}` for the columns `changes` sets to another value
/// than `old` holds, sensitive ones masked, and for the list fields in
/// `lists`, under their name; `None` when nothing differs.
pub(in crate::auth::gate) fn summary<E: ModelMeta>(
    old: &E::Model,
    changes: &E::ActiveModel,
    lists: &[ListChange],
) -> Option<String> {
    let mut diff = Map::new();
    for column in E::Column::iter() {
        let ActiveValue::Set(new) = changes.get(column) else {
            continue;
        };
        let before = old.get(column);
        if before != new {
            diff.insert(
                column.json_key().to_string(),
                serde_json::json!({ "old": shown(&before), "new": shown(&new) }),
            );
        }
    }
    for list in lists {
        diff.insert(
            list.name.clone(),
            serde_json::json!({ "old": list.old, "new": list.new }),
        );
    }
    if diff.is_empty() {
        return None;
    }
    redact_sensitive(&mut diff);
    serde_json::to_string(&diff).ok()
}

/// The write's history row for `row`, in its transaction: both land, or neither.
async fn trace<E: ModelMeta, C: ConnectionTrait>(
    db: &C,
    user: &CurrentUser,
    row: &E::Model,
    action: &str,
    summary: Option<String>,
) -> Result<(), DbErr> {
    let entry = trace_entry::<E>(user, row, action, summary, None);
    history::Entity::insert(entry).exec(db).await.map(|_| ())
}

/// The history row of `action` on `row`, not written yet.
pub(in crate::auth::gate) fn trace_entry<E: ModelMeta>(
    user: &CurrentUser,
    row: &E::Model,
    action: &str,
    summary: Option<String>,
    batch_id: Option<&str>,
) -> history::ActiveModel {
    entry_of(ActionLog {
        user_id: copy_pk(&user.id),
        username: &user.username,
        resource_key: E::KEY,
        object_pk: &key_of::<E>(row),
        object_repr: &label_of::<E>(row),
        action,
        summary,
        batch_id: batch_id.map(str::to_string),
    })
}

#[cfg(all(test, feature = "sqlite"))]
#[path = "tests/save.rs"]
mod tests;
