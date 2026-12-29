//! `RuniqueQueryBuilder<E>`: Django-style query builder (filter, exclude, order_by, limit, all, get, count…).
use crate::macros::database::found_or_404::found_or_404;
use sea_orm::{
    ColumnTrait, Condition, DbErr, EntityTrait, ExprTrait, IntoSimpleExpr, JoinType, QueryFilter,
    QueryOrder, QuerySelect, Related, RelationDef, Select, SelectTwo, Value,
};

/// Django-inspired query builder for SeaORM
///
/// This struct wraps SeaORM's `Select<E>` and provides convenient,
/// chainable methods like `.filter()`, `.exclude()`, `.order_by_desc()`, etc.
///
/// # Examples
///
/// ```rust,ignore
/// #[cfg(feature = "sqlite")]
/// async fn sqlite_query_example() {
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
///     // User insertion
///     ActiveModel {
///         username: Set("Alice".to_owned()),
///         age: Set(30),
///         ..Default::default()
///     }
///     .insert(&db)
///     .await
///     .unwrap();
///
///     // Verification via query
///     let user: Option<Model> = Entity::find()
///         .filter(Column::Username.eq("Alice"))
///         .one(&db)
///         .await
///         .unwrap();
///     assert!(user.is_some());
/// }
///
/// #[cfg(feature = "sqlite")]
/// tokio::runtime::Runtime::new().unwrap().block_on(sqlite_query_example());
/// ```
use crate::aliases::ADb;
use crate::{
    aliases::AppResult,
    auth::gate::{Authorized, Guarded, List},
    http::request::Request,
};

/// Django-style query builder wrapping a SeaORM `Select<E>`. Built by
/// [`Queryable::objects`] or the `search!{}` macro, and consumed by a
/// terminal method (`.all()`, `.one()`, `.first()`, `.count()`, …).
pub struct RuniqueQueryBuilder<E: EntityTrait> {
    query: Select<E>,
}

impl<E: EntityTrait> RuniqueQueryBuilder<E> {
    /// Wraps an existing SeaORM `Select<E>` query.
    pub fn new(query: Select<E>) -> Self {
        Self { query }
    }

    /// Executes the query and returns every matching row.
    pub async fn all(self, db: &ADb) -> Result<Vec<E::Model>, DbErr> {
        self.query.all(db).await
    }

    // In impl<E: EntityTrait> RuniqueQueryBuilder<E>

    // === EXISTING (keeping current filter/exclude) ===
    /// Adds a `WHERE` condition, ANDed with any condition already on the query.
    pub fn filter<C>(mut self, condition: C) -> Self
    where
        C: Into<Condition>,
    {
        self.query = self.query.filter(condition.into());
        self
    }

    /// Adds the row scope authorized for a list operation by the admin gate.
    ///
    /// This constrains which rows the query may return; callers must still
    /// project only the columns allowed by `proof.readable()`.
    pub fn filter_by_gate(mut self, proof: &Authorized<List, E>) -> Self {
        self.query = self.query.filter(proof.conditions());
        self
    }

    /// Adds the negation of `condition`: rows matching it are excluded from the result.
    pub fn exclude<C>(mut self, condition: C) -> Self
    where
        C: Into<Condition>,
    {
        self.query = self.query.filter(condition.into().not());
        self
    }

    // === NEW : vector version, simplified syntax ===
    /// Shorthand for filtering on several `(column, value)` equality pairs at once,
    /// equivalent to calling `.filter(col.eq(val))` for each pair (conditions are ANDed).
    pub fn filter_many<C, V, I>(mut self, filters: I) -> Self
    where
        C: ColumnTrait,
        V: Into<Value>,
        I: IntoIterator<Item = (C, V)>,
    {
        for (col, val) in filters {
            self.query = self.query.filter(col.eq(val));
        }
        self
    }

    /// Shorthand for excluding rows on several `(column, value)` pairs at once,
    /// equivalent to calling `.exclude(col.eq(val))` for each pair (conditions are ANDed,
    /// so a row must differ from every pair's value to be kept).
    pub fn exclude_many<C, V, I>(mut self, filters: I) -> Self
    where
        C: ColumnTrait,
        V: Into<Value>,
        I: IntoIterator<Item = (C, V)>,
    {
        for (col, val) in filters {
            self.query = self.query.filter(col.eq(val).not());
        }
        self
    }

    /// Orders results by `column` ascending.
    pub fn order_by_asc<C: ColumnTrait>(mut self, column: C) -> Self {
        self.query = self.query.order_by_asc(column);
        self
    }

    /// Orders results by `column` descending.
    pub fn order_by_desc<C: ColumnTrait>(mut self, column: C) -> Self {
        self.query = self.query.order_by_desc(column);
        self
    }

    /// Alias for [`order_by_asc`](Self::order_by_asc), used by the `search!{}` macro's
    /// `asc Column` syntax.
    pub fn asc<C: ColumnTrait>(mut self, column: C) -> Self {
        self.query = self.query.order_by_asc(column);
        self
    }

    /// Alias for [`order_by_desc`](Self::order_by_desc), used by the `search!{}` macro's
    /// `desc Column` syntax.
    pub fn desc<C: ColumnTrait>(mut self, column: C) -> Self {
        self.query = self.query.order_by_desc(column);
        self
    }

    /// Orders results randomly (`RANDOM()`, or `RAND()` on MySQL;
    /// sea-query picks it from the backend).
    pub fn order_by_random(mut self) -> Self {
        use sea_orm::Order;
        use sea_query::Func;
        self.query = self.query.order_by(Func::random(), Order::Asc);
        self
    }

    /// Orders results by an arbitrary SeaORM expression and direction, for
    /// cases the `asc`/`desc` helpers can't express directly.
    pub fn order_by_expr<T>(mut self, expr: T, order: sea_orm::Order) -> Self
    where
        T: IntoSimpleExpr,
    {
        self.query = self.query.order_by(expr, order);
        self
    }

    /// Consumes the builder and returns the underlying SeaORM `Select<E>`,
    /// to drop down to raw SeaORM query methods not exposed here (e.g.
    /// `.select_only()`, `.column()`, `.into_tuple()`).
    pub fn into_select(self) -> Select<E> {
        self.query
    }

    /// Caps the number of rows the query can return.
    pub fn limit(mut self, limit: u64) -> Self {
        self.query = self.query.limit(limit);
        self
    }

    /// Skips the first `offset` rows before returning results.
    pub fn offset(mut self, offset: u64) -> Self {
        self.query = self.query.offset(offset);
        self
    }

    /// Executes the query and returns the number of matching rows.
    pub async fn count(self, db: &ADb) -> Result<u64, DbErr>
    where
        E::Model: Sync,
    {
        use sea_orm::PaginatorTrait;
        self.query.count(db).await
    }

    /// Executes the query and returns the first matching row, or `None` if
    /// there are no matches. Unlike [`one`](Self::one), this does not check
    /// whether more than one row would match.
    pub async fn first(self, db: &ADb) -> Result<Option<E::Model>, DbErr> {
        self.query.one(db).await
    }

    /// Executes the query expecting exactly one match: fetches up to two
    /// rows and returns `Err` if both come back, so callers can rely on the
    /// result being unique instead of silently taking the first row.
    pub async fn one(self, db: &ADb) -> Result<Option<E::Model>, DbErr>
    where
        E::Model: Sync,
    {
        use sea_orm::PaginatorTrait;
        let mut results = self.query.paginate(db, 2).fetch_page(0).await?;
        match results.len() {
            0 => Ok(None),
            1 => Ok(Some(results.remove(0))),
            _ => Err(DbErr::Custom(
                crate::translation::t(
                    runique_i18n::keys::framework::database::error::SEARCH_ONE_MULTIPLE,
                )
                .into_owned(),
            )),
        }
    }

    /// Adds an inner join on `rel`.
    pub fn join(mut self, rel: RelationDef) -> Self {
        self.query = self.query.join(JoinType::InnerJoin, rel);
        self
    }

    /// Adds a left join on `rel`.
    pub fn left_join(mut self, rel: RelationDef) -> Self {
        self.query = self.query.join(JoinType::LeftJoin, rel);
        self
    }

    /// Loads the related entity at the same time; returns `Vec<(E::Model, Option<R::Model>)>`.
    ///
    /// ```rust,ignore
    /// search!(ContributionEntity => desc Id,)
    ///     .also_related(eihwaz_users::Entity)
    ///     .all(db).await
    /// ```
    pub fn also_related<R>(self, r: R) -> SelectTwo<E, R>
    where
        R: sea_orm::EntityTrait,
        E: Related<R>,
    {
        self.query.find_also_related(r)
    }

    pub async fn get_or_404(
        self,
        db: &ADb,
        _ctx: &Request,
        error_msg: &str,
    ) -> AppResult<E::Model> {
        found_or_404(self.first(db).await, error_msg)
    }
}

pub trait Queryable {
    fn objects() -> RuniqueQueryBuilder<Self>
    where
        Self: Sized + EntityTrait,
    {
        RuniqueQueryBuilder::new(Self::find())
    }
}

impl<T: EntityTrait> Queryable for T {}

// =====================================================
// SQLite tests enabled with "sqlite" feature
// =====================================================

#[cfg(feature = "sqlite")]
#[cfg(test)]
#[path = "tests/query.rs"]
mod tests;
