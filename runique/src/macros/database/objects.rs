//! `Objects<E>`: Django-style manager for SeaORM entities, exposed via `impl_objects!`.
use crate::macros::database::found_or_404::found_or_404;
use std::marker::PhantomData;

use sea_orm::{ColumnTrait, Condition, DbErr, EntityTrait, PrimaryKeyTrait, Value};

/// Django-style ORM manager for entities
///
/// This struct provides a Django-like interface for querying database entities.
/// It's designed to be used as a constant field on entity structs, enabling
/// the syntax `User::objects.filter(...)` without parentheses.
///
/// # Examples
///
/// ```rust
/// #[cfg(feature = "sqlite")]
/// async fn sqlite_objects_example() {
///     use sea_orm::entity::prelude::*;
///     use sea_orm::{Database, DbBackend, Schema, Set};
///
///     #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
///     #[sea_orm(table_name = "users")]
///     pub struct Model {
///         #[sea_orm(primary_key)]
///         pub id: i32,
///         pub username: String,
///         pub age: i32,
///     }
///
///     #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
///     pub enum Relation {}
///
///     impl ActiveModelBehavior for ActiveModel {}
///
///     // SQLite in-memory connection
///     let db = Database::connect("sqlite::memory:").await.unwrap();
///
///     // Table creation
///     let stmt = Schema::new(DbBackend::Sqlite).create_table_from_entity(Entity);
///     db.execute(&stmt).await.unwrap();
///
///     // Using ActiveModel for insertion
///     ActiveModel {
///         username: Set("Bob".to_owned()),
///         age: Set(25),
///         ..Default::default()
///     }
///     .insert(&db)
///     .await
///     .unwrap();
///
///     // Retrieval
///     let user: Option<Model> = Entity::find()
///         .filter(Column::Username.eq("Bob"))
///         .one(&db)
///         .await
///         .unwrap();
///     assert!(user.is_some());
/// }
///
/// #[cfg(feature = "sqlite")]
/// tokio::runtime::Runtime::new().unwrap().block_on(sqlite_objects_example());
/// ```
use super::query::RuniqueQueryBuilder;
use crate::{
    aliases::{ADb, AppResult},
    http::Request,
};

/// Django-style ORM manager for entities
///
#[doc = include_str!("../../../doc-tests/macro_db/model_complete.md")]
///
#[doc = include_str!("../../../doc-tests/macro_db/relations.md")]
pub struct Objects<E: EntityTrait> {
    _phantom: PhantomData<E>,
}

impl<E: EntityTrait> Default for Objects<E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<E: EntityTrait> Objects<E> {
    /// Creates an empty manager. Holds no state beyond `PhantomData<E>`,
    /// which is what lets `Objects<E>` be declared as an associated `const`
    /// (see `impl_objects!`).
    pub const fn new() -> Self {
        Self {
            _phantom: PhantomData,
        }
    }

    /// Returns a builder over every row of the entity, equivalent to `E::find()`.
    pub fn all(&self) -> RuniqueQueryBuilder<E> {
        RuniqueQueryBuilder::new(E::find())
    }

    // In impl<E: EntityTrait> Objects<E>

    // === EXISTING (keeping current filter/exclude) ===
    /// Starts a query builder with a `WHERE` condition already applied.
    pub fn filter<C>(&self, condition: C) -> RuniqueQueryBuilder<E>
    where
        C: Into<Condition>,
    {
        RuniqueQueryBuilder::new(E::find()).filter(condition.into())
    }

    /// Starts a query builder that excludes rows matching `condition`.
    pub fn exclude<C>(&self, condition: C) -> RuniqueQueryBuilder<E>
    where
        C: Into<Condition>,
    {
        RuniqueQueryBuilder::new(E::find()).exclude(condition.into())
    }

    // === NEW : simplified vector filter ===
    /// Starts a query builder filtered on several `(column, value)` equality
    /// pairs at once (conditions are ANDed). See
    /// [`RuniqueQueryBuilder::filter_many`].
    pub fn filter_many<C, V, I>(&self, filters: I) -> RuniqueQueryBuilder<E>
    where
        C: ColumnTrait,
        V: Into<Value>,
        I: IntoIterator<Item = (C, V)>,
    {
        RuniqueQueryBuilder::new(E::find()).filter_many(filters)
    }

    /// Starts a query builder that excludes rows matching any of several
    /// `(column, value)` pairs. See [`RuniqueQueryBuilder::exclude_many`].
    pub fn exclude_many<C, V, I>(&self, filters: I) -> RuniqueQueryBuilder<E>
    where
        C: ColumnTrait,
        V: Into<Value>,
        I: IntoIterator<Item = (C, V)>,
    {
        RuniqueQueryBuilder::new(E::find()).exclude_many(filters)
    }

    /// Fetches the row with primary key `id`, or `DbErr::RecordNotFound` if none exists.
    pub async fn get(
        &self,
        db: &ADb,
        id: impl Into<<E::PrimaryKey as PrimaryKeyTrait>::ValueType>,
    ) -> Result<E::Model, DbErr> {
        E::find_by_id(id).one(db).await?.ok_or_else(|| {
            DbErr::RecordNotFound(
                crate::translation::t(
                    runique_i18n::keys::framework::database::error::RECORD_NOT_FOUND,
                )
                .into_owned(),
            )
        })
    }

    /// Fetches the row with primary key `id`, returning `None` instead of an
    /// error if it doesn't exist.
    pub async fn get_optional(
        &self,
        db: &ADb,
        id: impl Into<<E::PrimaryKey as PrimaryKeyTrait>::ValueType>,
    ) -> Result<Option<E::Model>, DbErr> {
        E::find_by_id(id).one(db).await
    }

    /// Returns the total number of rows in the entity's table.
    pub async fn count(&self, db: &ADb) -> Result<u64, DbErr>
    where
        E::Model: Sync,
    {
        use sea_orm::PaginatorTrait;
        E::find().count(db).await
    }
    /// Fetches the row with primary key `id` and returns it, or the error a
    /// handler returns with `?`: `404.html` if it doesn't exist, `500.html`
    /// if the lookup itself fails.
    pub async fn get_or_404(
        &self,
        db: &ADb,
        id: impl Into<<E::PrimaryKey as PrimaryKeyTrait>::ValueType>,
        _ctx: &Request,
        error_msg: &str,
    ) -> AppResult<E::Model> {
        found_or_404(self.get_optional(db, id).await, error_msg)
    }
}

impl<E: EntityTrait> Copy for Objects<E> {}
impl<E: EntityTrait> Clone for Objects<E> {
    fn clone(&self) -> Self {
        *self
    }
}

// =====================================================
// SQLite tests enabled with "sqlite" feature
// =====================================================

#[cfg(feature = "sqlite")]
#[cfg(test)]
#[path = "tests/objects.rs"]
mod tests;
