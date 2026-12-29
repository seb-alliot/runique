//! The `eihwaz_users` table.
use chrono::{NaiveDateTime, Utc};
use sea_orm::{ActiveValue::Set, EntityTrait, entity::prelude::*};

use super::RuniqueUser;
use crate::{
    impl_objects,
    schema::{
        ColumnDef, ModelSchema, PrimaryKeyDef,
        pk_type::{Pk, copy_pk},
    },
};

// ─── SeaORM Model ───────────────────────────────────────────────────────────

/// SeaORM model for Runique's built-in user table `eihwaz_users`.
#[derive(Clone, PartialEq, DeriveEntityModel, serde::Serialize, serde::Deserialize)]
#[sea_orm(table_name = "eihwaz_users")]
pub struct Model {
    // `Pk` is a type alias — SeaORM's derive macro infers `auto_increment` from
    // the literal type name (i32/i64/…), so it can't see through the alias and
    // silently defaults to `false`. Explicit per-feature attribute required,
    // matching `schema()` below (i32/i64 auto-increment, Uuid and String never do).
    #[cfg_attr(
        any(feature = "pk-uuid", feature = "pk-string"),
        sea_orm(primary_key, auto_increment = false)
    )]
    #[cfg_attr(
        not(any(feature = "pk-uuid", feature = "pk-string")),
        sea_orm(primary_key, auto_increment = true)
    )]
    pub id: Pk,
    pub username: String,
    pub email: String,
    /// The hash. Never serialized, and shown as `***` by `Debug`. An account
    /// read back from its JSON has an unusable one.
    #[serde(skip_serializing, default = "crate::security::password::unusable_hash")]
    pub password: String,
    pub is_active: bool,
    pub is_director: bool,
    pub is_admin: bool,
    pub is_superuser: bool,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
    /// When the account's owner first took it over through the emailed link.
    /// `None` while the account waits for that; never cleared afterwards. The
    /// database refuses `is_active` without it.
    pub activated_at: Option<NaiveDateTime>,
    /// Increased to close every session of the account, whatever store holds
    /// them: a session opened under an older value ends at its next request.
    #[sea_orm(default_value = 0)]
    pub session_version: i32,
}

/// Written by hand: the password's hash never reaches a log.
impl std::fmt::Debug for Model {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Model")
            .field("id", &self.id)
            .field("username", &self.username)
            .field("email", &self.email)
            .field("password", &"***")
            .field("is_active", &self.is_active)
            .field("is_director", &self.is_director)
            .field("is_admin", &self.is_admin)
            .field("is_superuser", &self.is_superuser)
            .field("created_at", &self.created_at)
            .field("updated_at", &self.updated_at)
            .field("activated_at", &self.activated_at)
            .field("session_version", &self.session_version)
            .finish()
    }
}

impl_objects!(Entity);

/// SeaORM relations for `eihwaz_users`.
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    /// Group memberships (`eihwaz_users_groups`) for this user.
    #[sea_orm(has_many = "crate::auth::permissions::user_groups::Entity")]
    UsersGroups,
    /// Authenticated sessions (`eihwaz_sessions`) owned by this user.
    #[sea_orm(has_many = "crate::auth::session::store::session_db::Entity")]
    Sessions,
}

impl Related<crate::auth::permissions::user_groups::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::UsersGroups.def()
    }
}

impl Related<crate::auth::session::store::session_db::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Sessions.def()
    }
}

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    /// A UUID or text key comes from the application, never from the database: an
    /// account inserted without one gets it here, whoever inserts it (admin,
    /// CLI, a project's own registration form). Its dates too: a date the
    /// writer sets itself is kept.
    async fn before_save<C>(mut self, _db: &C, insert: bool) -> Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        #[cfg(feature = "pk-uuid")]
        if insert && self.id.is_not_set() {
            self.id = Set(uuid::Uuid::now_v7());
        }
        #[cfg(feature = "pk-string")]
        if insert && self.id.is_not_set() {
            self.id = Set(uuid::Uuid::now_v7().to_string());
        }
        let now = Utc::now().naive_utc();
        if insert && !self.created_at.is_set() {
            self.created_at = Set(Some(now));
        }
        if !self.updated_at.is_set() {
            self.updated_at = Set(Some(now));
        }
        Ok(self)
    }
}

// ─── RuniqueUser ─────────────────────────────────────────────────────────────
impl RuniqueUser for Model {
    fn user_id(&self) -> Pk {
        copy_pk(&self.id)
    }
    fn username(&self) -> &str {
        &self.username
    }
    fn email(&self) -> &str {
        &self.email
    }
    fn is_active(&self) -> bool {
        self.is_active
    }
    fn can_sign_in(&self) -> bool {
        self.is_active && self.activated_at.is_some()
    }
    fn is_superuser(&self) -> bool {
        self.is_superuser
    }
    fn session_version(&self) -> i32 {
        self.session_version
    }
}

// ─── Form Schema ────────────────────────────────────────────────────────

pub const PRIMARY_KEY: &str = "id";

/// Returns the `ModelSchema` of the `eihwaz_users` table.
/// Used by `#[form(schema = runique_users)]`, so there is no need to declare the entity locally.
pub fn schema() -> &'static ModelSchema {
    static SCHEMA: std::sync::LazyLock<ModelSchema> = std::sync::LazyLock::new(|| {
        #[cfg(feature = "pk-uuid")]
        let pk = PrimaryKeyDef::new("id").uuid().no_auto_increment();
        #[cfg(feature = "pk-string")]
        let pk = PrimaryKeyDef::new("id").string();
        #[cfg(feature = "big-pk")]
        let pk = PrimaryKeyDef::new("id").i64().auto_increment();
        #[cfg(not(any(feature = "big-pk", feature = "pk-uuid", feature = "pk-string")))]
        let pk = PrimaryKeyDef::new("id").i32().auto_increment();

        ModelSchema::new("EihwazUsers")
            .table_name("eihwaz_users")
            .primary_key(pk)
            .column(ColumnDef::new("username").varchar(150).required().unique())
            .column(ColumnDef::new("email").varchar(254).required().unique())
            .column(ColumnDef::new("password").string().required())
            .column(
                ColumnDef::new("is_active")
                    .boolean()
                    .required()
                    .default(false.into()),
            )
            .column(
                ColumnDef::new("is_director")
                    .boolean()
                    .required()
                    .default(false.into()),
            )
            .column(
                ColumnDef::new("is_admin")
                    .boolean()
                    .required()
                    .default(false.into()),
            )
            .column(
                ColumnDef::new("is_superuser")
                    .boolean()
                    .required()
                    .default(false.into()),
            )
            .column(ColumnDef::new("created_at").datetime().nullable())
            .column(ColumnDef::new("updated_at").datetime().nullable())
            // Written only by the owner's activation link: never a form field.
            .column(
                ColumnDef::new("activated_at")
                    .datetime()
                    .nullable()
                    .ignore(),
            )
            // Written only by the password reset and `close_user_sessions`.
            .column(
                ColumnDef::new("session_version")
                    .integer()
                    .required()
                    .default(0.into())
                    .ignore(),
            )
            .build()
            .unwrap()
    });
    &SCHEMA
}
