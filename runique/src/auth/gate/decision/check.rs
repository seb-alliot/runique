//! The async gate: reads what the decision needs from the database, decides
//! (`decide`), and hands out the proof with the conditions it checked.
use sea_orm::{
    ColumnTrait, Condition, DbErr, Iterable, PrimaryKeyToColumn, QueryFilter, QuerySelect,
};

use super::{
    decide::{Ownership, rank_allows, rights_allow},
    operation::{Create, List, View, WritesRow},
    proof::{Authorized, OwnRows, ReadableIds},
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
    crate::log::auth::gate_lookup_failed(&e);
    Refusal::new(RefusalReason::LookupFailed)
}

/// Creating a row of `E`: the create right, nothing to look up.
pub fn authorize_create<E: ModelMeta>(ctx: &GateCtx<'_>) -> Result<Authorized<Create, E>, Refusal> {
    let rights = CrudAction::resolve(ctx.user, E::KEY);
    rights_allow::<Create>(&rights, Ownership::NotApplicable)?;
    Ok(Authorized::new(None, Condition::all()))
}

/// The write `O` on the row `id` of `E`. A read has its own door,
/// [`authorize_view`], which checks the columns too:
///
/// ```compile_fail
/// use runique::prelude::*;
/// async fn read<E: ModelMeta>(gate: &GateCtx<'_>, id: runique::utils::PkOf<E>) {
///     let _ = authorize_row::<View, E>(gate, id).await;
/// }
/// ```
///
/// The full right opens any row; an `_own` right opens the row only when its
/// owner column holds the user's id, read here. On the account table, an
/// operation that protects accounts only reaches a strictly lower rank: the
/// condition goes into the WHERE, the target is never read beforehand.
/// Whatever was checked goes into the proof's conditions, replayed by the write.
pub async fn authorize_row<O: WritesRow, E: ModelMeta>(
    ctx: &GateCtx<'_>,
    id: PkOf<E>,
) -> Result<Authorized<O, E>, Refusal> {
    let rights = ctx.user.rights_on(E::KEY);
    let mut conditions = Condition::all();

    // Whose row it is counts when only an `_own` right may open it, or when
    // his own rows let him write more columns.
    let own_counts = |own: Crud| {
        rights.crud.has(own)
            && (!rights.crud.has(O::RIGHT)
                || (O::RIGHT == Crud::Update && rights.writes_more_on_own_rows()))
    };
    let ownership = match (O::RIGHT_OWN, E::OWNER) {
        (Some(own), Some(owner_col)) if own_counts(own) => {
            if owns::<E>(ctx, &id, owner_col).await? {
                conditions = conditions.add(owner_col.eq(copy_pk(&ctx.user.id)));
                Ownership::Owner
            } else {
                Ownership::NotOwner
            }
        }
        _ => Ownership::NotApplicable,
    };
    rights_allow::<O>(&rights.crud, ownership)?;

    if E::IS_ACCOUNT_TABLE
        && let Some(reachable) = rank_allows::<O>(ctx.user.rank)?
    {
        conditions = conditions.add(reachable);
    }

    Ok(Authorized::new(Some(id), conditions).on_own_row(ownership == Ownership::Owner))
}

/// Whether the row `id` of `E` holds the user's id in its owner column.
async fn owns<E: ModelMeta>(
    ctx: &GateCtx<'_>,
    id: &PkOf<E>,
    owner_col: E::Column,
) -> Result<bool, Refusal> {
    let owner: Option<Option<Pk>> = E::find_by_id(id.clone())
        .select_only()
        .column(owner_col)
        .into_tuple()
        .one(&**ctx.db)
        .await
        .map_err(lookup_failed)?;
    Ok(owner.flatten().as_ref() == Some(&ctx.user.id))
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
        Ok(owned_by(ctx.user, owner_col))
    } else {
        Err(Refusal::new(RefusalReason::NoRight))
    }
}

/// Whether `cols` show anything of `E` but its key: a page of bare keys shows
/// nothing, and still says which rows exist. A key of several columns is data
/// of the row: its columns count like the others. A secret column never does.
fn shows_data<E: ModelMeta>(cols: &ReadableColumns) -> bool {
    let keys: Vec<&str> = match has_several_keys::<E>() {
        true => Vec::new(),
        false => key_fields::<E>().collect(),
    };
    E::Column::iter().any(|c| {
        let name = c.json_key();
        !keys.contains(&name)
            && !E::SECRET.iter().any(|s| s.json_key() == name)
            && cols.allows(name)
    })
}

/// The rows of `E` a page may show, and the columns with them.
enum Reads<E: ModelMeta> {
    /// Every row; `on_own` when the user's own ones show more columns.
    EveryRow {
        readable: ReadableColumns,
        on_own: Option<(E::Column, ReadableColumns)>,
    },
    /// The user's own rows alone.
    OwnRows {
        owner_col: E::Column,
        readable: ReadableColumns,
    },
}

/// The columns `user` reads on every row of `E`; `None` without the full read
/// right, or when it shows no data.
pub(crate) fn reads_every_row<E: ModelMeta>(user: &CurrentUser) -> Option<ReadableColumns> {
    let rights = user.rights_on(E::KEY);
    let readable = rights.columns.readable();
    (rights.crud.has(Crud::Read) && shows_data::<E>(&readable)).then_some(readable)
}

/// What `user` reads of `E`. A full right without a readable column opens no
/// row: his own ones stay, when an `_own` right shows something of them.
fn reads<E: ModelMeta>(user: &CurrentUser) -> Result<Reads<E>, Refusal> {
    let rights = user.rights_on(E::KEY);
    let own = E::OWNER
        .filter(|_| rights.crud.has(Crud::ReadOwn))
        .map(|owner_col| (owner_col, rights.own_columns.readable()))
        .filter(|(_, readable)| shows_data::<E>(readable));
    if let Some(readable) = reads_every_row::<E>(user) {
        let on_own = own.filter(|(_, on_own)| on_own.exceeds(&readable));
        return Ok(Reads::EveryRow { readable, on_own });
    }
    match own {
        Some((owner_col, readable)) => Ok(Reads::OwnRows {
            owner_col,
            readable,
        }),
        None if rights.crud.has(Crud::Read)
            || (rights.crud.has(Crud::ReadOwn) && E::OWNER.is_some()) =>
        {
            Err(Refusal::new(RefusalReason::NoReadableColumn))
        }
        None => Err(Refusal::new(RefusalReason::NoRight)),
    }
}

/// Listing `E`. The proof carries the read scope: the list query and its
/// count both apply it, so a page never shows a row the user can't read.
pub fn authorize_list<E: ModelMeta>(ctx: &GateCtx<'_>) -> Result<Authorized<List, E>, Refusal> {
    Ok(match reads::<E>(ctx.user)? {
        Reads::EveryRow { readable, on_own } => Authorized::new(None, Condition::all())
            .reading(readable)
            .with_own_rows(on_own.map(|(_, readable)| OwnRows {
                owner: copy_pk(&ctx.user.id),
                readable,
            })),
        Reads::OwnRows {
            owner_col,
            readable,
        } => Authorized::new(None, owned_by(ctx.user, owner_col)).reading(readable),
    })
}

/// Viewing the row `id` of `E`. The proof carries the read scope, and the
/// read filtered by it is the check. A row out of scope comes back as no row,
/// refused like a missing one. Whose row it is gets looked up only when the
/// user's own ones show him more columns than the others.
pub async fn authorize_view<E: ModelMeta>(
    ctx: &GateCtx<'_>,
    id: PkOf<E>,
) -> Result<Authorized<View, E>, Refusal> {
    Ok(match reads::<E>(ctx.user)? {
        Reads::EveryRow {
            on_own: Some((owner_col, on_own)),
            ..
        } if owns::<E>(ctx, &id, owner_col).await? => {
            Authorized::new(Some(id), owned_by(ctx.user, owner_col)).reading(on_own)
        }
        Reads::EveryRow { readable, .. } => {
            Authorized::new(Some(id), Condition::all()).reading(readable)
        }
        Reads::OwnRows {
            owner_col,
            readable,
        } => Authorized::new(Some(id), owned_by(ctx.user, owner_col)).reading(readable),
    })
}

/// The rows whose owner column holds the user's id.
fn owned_by(user: &CurrentUser, owner_col: impl ColumnTrait) -> Condition {
    Condition::all().add(owner_col.eq(copy_pk(&user.id)))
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
