//! The async gate: reads what the decision needs from the database, decides
//! (`decide`), and hands out the proof with the conditions it checked.
use sea_orm::{
    ColumnTrait, Condition, DbErr, Iterable, PrimaryKeyToColumn, QueryFilter, QuerySelect,
};

use super::{
    decide::{Ownership, rank_allows, rights_allow},
    operation::{AdminOperation, Create, List, View},
    proof::{Authorized, ReadableIds},
    refusal::{Refusal, RefusalReason},
    rights::{Crud, CrudAction, ReadableColumns},
};
use crate::auth::gate::write::guarded_write::pk_condition;
use crate::{
    aliases::ADb,
    auth::{model_meta::ModelMeta, user::current_user::CurrentUser},
    schema::pk_type::{Pk, copy_pk},
    utils::{PkOf, has_several_keys, key_fields},
};

/// Who asks, and where to look the rows up.
pub struct GateCtx<'a> {
    pub db: &'a ADb,
    pub user: &'a CurrentUser,
}

/// A lookup the gate needs failed: refused, never let through.
fn lookup_failed(e: DbErr) -> Refusal {
    tracing::warn!(error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::auth::log::ADMIN_GATE_LOOKUP_FAILED_ACTION_REFUSED));
    Refusal::new(RefusalReason::LookupFailed)
}

/// Creating a row of `E`: the create right, nothing to look up.
pub fn authorize_create<E: ModelMeta>(ctx: &GateCtx<'_>) -> Result<Authorized<Create, E>, Refusal> {
    let rights = CrudAction::resolve(ctx.user, E::KEY);
    rights_allow::<Create>(&rights, Ownership::NotApplicable)?;
    Ok(Authorized::new(None, Condition::all()))
}

/// The operation `O` on the row `id` of `E`.
///
/// The full right opens any row; an `_own` right opens the row only when its
/// owner column holds the user's id, read here. On the account table, an
/// operation that protects accounts only reaches a strictly lower rank: the
/// condition goes into the WHERE, the target is never read beforehand.
/// Whatever was checked goes into the proof's conditions, replayed by the write.
pub async fn authorize_row<O: AdminOperation, E: ModelMeta>(
    ctx: &GateCtx<'_>,
    id: PkOf<E>,
) -> Result<Authorized<O, E>, Refusal> {
    let db = &**ctx.db;
    let rights = CrudAction::resolve(ctx.user, E::KEY);
    let mut conditions = Condition::all();

    let ownership = match (O::RIGHT_OWN, E::OWNER) {
        (Some(own), Some(owner_col)) if !rights.has(O::RIGHT) && rights.has(own) => {
            let owner: Option<Option<Pk>> = E::find_by_id(id.clone())
                .select_only()
                .column(owner_col)
                .into_tuple()
                .one(db)
                .await
                .map_err(lookup_failed)?;
            if owner.flatten().as_ref() == Some(&ctx.user.id) {
                conditions = conditions.add(owner_col.eq(copy_pk(&ctx.user.id)));
                Ownership::Owner
            } else {
                Ownership::NotOwner
            }
        }
        _ => Ownership::NotApplicable,
    };
    rights_allow::<O>(&rights, ownership)?;

    if E::IS_ACCOUNT_TABLE
        && let Some(cibles) = rank_allows::<O>(ctx.user.rang)?
    {
        conditions = conditions.add(cibles);
    }

    Ok(Authorized::new(Some(id), conditions))
}

/// The rows of `E` the user may read: all of them with the full right, their
/// own with the `_own` right (if `E` has an owner column), none otherwise.
fn read_scope<E: ModelMeta>(ctx: &GateCtx<'_>) -> Result<Condition, Refusal> {
    let rights = CrudAction::resolve(ctx.user, E::KEY);
    if rights.has(Crud::Read) {
        Ok(Condition::all())
    } else if rights.has(Crud::ReadOwn)
        && let Some(owner_col) = E::OWNER
    {
        Ok(Condition::all().add(owner_col.eq(copy_pk(&ctx.user.id))))
    } else {
        Err(Refusal::new(RefusalReason::NoRight))
    }
}

/// The columns of `E` the user may read, refused when none is but the key: a
/// page of bare keys shows nothing, and still says which rows exist. A key of
/// several columns is data of the row: its columns count like the others. A
/// secret column never does.
fn readable_columns<E: ModelMeta>(ctx: &GateCtx<'_>) -> Result<ReadableColumns, Refusal> {
    let cols = ReadableColumns::resolve(ctx.user, E::KEY);
    let keys: Vec<&str> = match has_several_keys::<E>() {
        true => Vec::new(),
        false => key_fields::<E>().collect(),
    };
    let one = E::Column::iter().any(|c| {
        let name = c.json_key();
        !keys.contains(&name)
            && !E::SECRET.iter().any(|s| s.json_key() == name)
            && cols.allows(name)
    });
    if one {
        Ok(cols)
    } else {
        Err(Refusal::new(RefusalReason::NoReadableColumn))
    }
}
/// Listing `E`. The proof carries the read scope: the list query and its
/// count both apply it, so a page never shows a row the user can't read.
pub fn authorize_list<E: ModelMeta>(ctx: &GateCtx<'_>) -> Result<Authorized<List, E>, Refusal> {
    let scope = read_scope::<E>(ctx)?;
    Ok(Authorized::new(None, scope).reading(readable_columns::<E>(ctx)?))
}

/// Viewing the row `id` of `E`. Nothing is looked up beforehand: the proof
/// carries the read scope, and the read filtered by it is the check. A row
/// out of scope comes back as no row, refused like a missing one.
pub fn authorize_view<E: ModelMeta>(
    ctx: &GateCtx<'_>,
    id: PkOf<E>,
) -> Result<Authorized<View, E>, Refusal> {
    let scope = read_scope::<E>(ctx)?;
    Ok(Authorized::new(Some(id), scope).reading(readable_columns::<E>(ctx)?))
}

/// Ids sent by the client for a foreign key or a many-to-many field, kept
/// only if the user can read every one of them: they exist and, for an
/// `_own` read right, belong to the user. One query for the whole field; one
/// id out of reach refuses the field.
pub async fn readable_ids<T: ModelMeta>(
    ctx: &GateCtx<'_>,
    ids: Vec<PkOf<T>>,
) -> Result<ReadableIds<T>, Refusal> {
    let mut unique: Vec<PkOf<T>> = Vec::with_capacity(ids.len());
    for id in ids {
        if !unique.contains(&id) {
            unique.push(id);
        }
    }
    if unique.is_empty() {
        return Ok(ReadableIds::new(unique));
    }

    let scope = read_scope::<T>(ctx)?;

    let wanted = unique
        .iter()
        .cloned()
        .fold(Condition::any(), |cond, id| cond.add(pk_condition::<T>(id)));
    let found = T::find()
        .filter(wanted)
        .filter(scope)
        .select_only()
        .columns(T::PrimaryKey::iter().map(|key| key.into_column()))
        .into_tuple::<PkOf<T>>()
        .all(&**ctx.db)
        .await
        .map_err(lookup_failed)?
        .len();
    if found != unique.len() {
        return Err(Refusal::new(RefusalReason::UnreadableTarget));
    }
    Ok(ReadableIds::new(unique))
}

#[cfg(feature = "sqlite")]
#[cfg(test)]
#[path = "tests/check.rs"]
mod tests;
