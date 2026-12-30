//! What the gate HAS authorized.
use std::marker::PhantomData;

use sea_orm::{Condition, EntityTrait};

use super::rights::ReadableColumns;
use crate::{schema::pk_type::Pk, utils::PkOf};

/// Permission to perform the operation `O` on one row of `E` (no row for a
/// create). Built only by the gate; neither `Clone` nor `Copy`, so a write
/// consumes it and it can't be reused.
///
/// A write asks for the proof of ITS operation, so a create path can't reach
/// an update (the 3.0.3 `bulk_create` flaw):
///
/// ```compile_fail
/// use runique::auth::gate::{Authorized, Create, Update};
/// fn update<E: sea_orm::EntityTrait>(_proof: Authorized<Update, E>) {}
/// fn create_handler<E: sea_orm::EntityTrait>(proof: Authorized<Create, E>) {
///     update(proof);
/// }
/// ```
pub struct Authorized<O, E: EntityTrait> {
    /// The write takes the id HERE, never from a separate argument: a proof
    /// for one row can't be used on another.
    id: Option<PkOf<E>>,
    /// What the gate checked (owner, parent, not a superuser, business
    /// filter), replayed by the write in its `WHERE`.
    conditions: Condition,
    _op: PhantomData<O>,
    /// This column a read may be return, bayond the key: set by the gate on a list or a view proof, none on any other.
    readable: ReadableColumns,
    /// On a list of every row, the columns the account's own rows show when
    /// they show more than the others.
    readable_on_own: Option<OwnRows>,
    /// The row belongs to the account: the gate read it, and `conditions`
    /// hold the write to it.
    own_row: bool,
}

/// What a list shows of the rows of `owner` alone.
#[derive(Debug, Clone)]
// Read by the admin's list alone.
#[cfg_attr(not(feature = "admin"), allow(dead_code))]
pub(crate) struct OwnRows {
    pub(crate) owner: Pk,
    pub(crate) readable: ReadableColumns,
}

impl<O, E: EntityTrait> Authorized<O, E> {
    pub(in crate::auth::gate) fn new(id: Option<PkOf<E>>, conditions: Condition) -> Self {
        Self {
            id,
            conditions,
            _op: PhantomData,
            readable: ReadableColumns::Only(Vec::new()),
            readable_on_own: None,
            own_row: false,
        }
    }

    pub(in crate::auth::gate) fn with_own_rows(mut self, own: Option<OwnRows>) -> Self {
        self.readable_on_own = own;
        self
    }

    pub(in crate::auth::gate) fn on_own_row(mut self, own_row: bool) -> Self {
        self.own_row = own_row;
        self
    }

    #[cfg(feature = "admin")]
    pub(crate) fn readable_on_own(&self) -> Option<&OwnRows> {
        self.readable_on_own.as_ref()
    }

    /// Whether the row was read as the account's own.
    pub(crate) fn is_own_row(&self) -> bool {
        self.own_row
    }

    pub fn id(&self) -> Option<&PkOf<E>> {
        self.id.as_ref()
    }

    /// Consumed by the write: the row and the conditions to replay.
    pub(in crate::auth::gate) fn into_parts(self) -> (Option<PkOf<E>>, Condition) {
        (self.id, self.conditions)
    }

    /// The columns this read proof lets out, set by the gate alone.
    pub(in crate::auth::gate) fn reading(mut self, readable: ReadableColumns) -> Self {
        self.readable = readable;
        self
    }

    pub fn readable(&self) -> &ReadableColumns {
        &self.readable
    }
}

/// Conditions checked by the gate, replayed by the write: a guarded update
/// or delete that touches no row is refused (the row changed in between).
pub trait Guarded {
    fn conditions(&self) -> Condition;
}

impl<O, E: EntityTrait> Guarded for Authorized<O, E> {
    fn conditions(&self) -> Condition {
        self.conditions.clone()
    }
}

/// Ids sent by the client (foreign key, many-to-many targets) that the user
/// can read. One id refused refuses the whole field.
pub struct ReadableIds<E: EntityTrait>(Vec<PkOf<E>>);

impl<E: EntityTrait> ReadableIds<E> {
    pub(in crate::auth::gate) fn new(ids: Vec<PkOf<E>>) -> Self {
        Self(ids)
    }

    pub fn ids(&self) -> &[PkOf<E>] {
        &self.0
    }
}

/// Proofs allowed to write a parent's many-to-many links: create and update.
/// A deletion relies on the cascade declared in the database.
pub trait WritesLinks<E: EntityTrait> {}
impl<E: EntityTrait> WritesLinks<E> for Authorized<super::operation::Create, E> {}
impl<E: EntityTrait> WritesLinks<E> for Authorized<super::operation::Update, E> {}
