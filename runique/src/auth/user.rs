//! Runique's built-in user entity (table `eihwaz_users`).
use chrono::{NaiveDateTime, Utc};
use sea_orm::{
    ActiveModelTrait,
    ActiveValue::Set,
    DatabaseTransaction, EntityTrait, TransactionTrait,
    entity::prelude::*,
    sea_query::{Expr, ExprTrait},
};

pub use crate::auth::user_trait::RuniqueUser;
use crate::{
    auth::permissions::{pull_groupes_db, rank::Rang},
    impl_objects,
    log::TraceResult,
    schema::{
        ColumnDef, ModelSchema, PrimaryKeyDef,
        pk::{Pk, copy_pk},
    },
    search,
    security::password::{is_algorithm_current, on_blocking_thread, sign_in_dummy_hash, verify},
    utils::aliases::ADb,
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
    pub is_dirigeant: bool,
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
            .field("is_dirigeant", &self.is_dirigeant)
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
    /// Group memberships (`eihwaz_users_groupes`) for this user.
    #[sea_orm(has_many = "crate::auth::permissions::user_groups::Entity")]
    UsersGroupes,
    /// Authenticated sessions (`eihwaz_sessions`) owned by this user.
    #[sea_orm(has_many = "crate::middleware::session::session_db::Entity")]
    Sessions,
}

impl Related<crate::auth::permissions::user_groups::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::UsersGroupes.def()
    }
}

impl Related<crate::middleware::session::session_db::Entity> for Entity {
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

// ─── Account lookups ─────────────────────────────────────────────────────────
/// Access to the accounts of `eihwaz_users`, the framework's only user model,
/// extended with `extend!{ table: "eihwaz_users", ... }`.
pub struct BuiltinUserEntity;

impl BuiltinUserEntity {
    /// The account with this id.
    pub async fn find_by_id(db: &ADb, id: Pk) -> Option<Model> {
        Self::lookup_by_id(db, id)
            .await
            .trace(
                crate::log::log_level!(db.query),
                runique_i18n::keys::framework::auth::log::FIND_USER_BY_ID,
            )
            .flatten()
    }

    /// The same lookup, a database failure kept apart from "no such account".
    /// The middlewares that close the session of a missing account read it
    /// this way: an outage must not sign everybody out.
    pub(crate) async fn lookup_by_id(db: &ADb, id: Pk) -> Result<Option<Model>, sea_orm::DbErr> {
        Entity::find_by_id(id).one(db).await
    }

    /// The account with this username.
    pub async fn find_by_username(db: &ADb, username: &str) -> Option<Model> {
        search!(Entity => Username eq username)
            .first(db)
            .await
            .trace(
                crate::log::log_level!(db.query),
                runique_i18n::keys::framework::auth::log::FIND_USER_BY_USERNAME,
            )
            .flatten()
    }

    /// The account with this email.
    pub async fn find_by_email(db: &ADb, email: &str) -> Option<Model> {
        search!(Entity => Email eq email)
            .first(db)
            .await
            .trace(
                crate::log::log_level!(db.query),
                runique_i18n::keys::framework::auth::log::FIND_USER_BY_EMAIL,
            )
            .flatten()
    }

    /// Sets the password (already hashed) of the account with this id: the
    /// path for flows where the id comes from a secret (a reset token), never
    /// from a field the client controls. Open sessions stay. To close them,
    /// [`close_user_sessions`](crate::engine::RuniqueEngine::close_user_sessions).
    pub async fn update_password_by_id(
        db: &ADb,
        id: Pk,
        new_hash: &str,
    ) -> Result<(), sea_orm::DbErr> {
        let user = Entity::find_by_id(id).one(db).await?.ok_or_else(|| {
            sea_orm::DbErr::RecordNotFound(
                crate::translation::t(runique_i18n::keys::framework::auth::error::USER_NOT_FOUND)
                    .into_owned(),
            )
        })?;

        let mut active: ActiveModel = user.into();
        active.password = Set(new_hash.to_string());
        active.update(db).await?;
        Ok(())
    }

    /// Activates an account still waiting for its first activation
    /// (`is_active` and `activated_at` together) and returns it, ready for
    /// `login`. An account activated before (active, or deactivated since) is
    /// left as it is (`None`): activation happens once, reactivation is the staff's.
    /// `db` is the connection, or a transaction to create and activate together.
    pub async fn activate_account<C: ConnectionTrait>(
        db: &C,
        id: Pk,
    ) -> Result<Option<Model>, sea_orm::DbErr> {
        let user = Entity::find_by_id(id).one(db).await?.ok_or_else(|| {
            sea_orm::DbErr::RecordNotFound(
                crate::translation::t(runique_i18n::keys::framework::auth::error::USER_NOT_FOUND)
                    .into_owned(),
            )
        })?;
        if user.activated_at.is_some() {
            return Ok(None);
        }
        let mut active: ActiveModel = user.into();
        active.is_active = Set(true);
        active.activated_at = Set(Some(Utc::now().naive_utc()));
        active.update(db).await.map(Some)
    }

    /// The owner sets their password through the emailed link: a pending
    /// account is activated by it, any other only gets the new password. Sessions
    /// opened before it end. All of it or nothing.
    pub async fn set_password_and_activate(
        db: &ADb,
        id: Pk,
        new_hash: &str,
    ) -> Result<(), sea_orm::DbErr> {
        let txn = db.begin().await?;
        Self::set_password_and_activate_in_transaction(&txn, id, new_hash).await?;
        txn.commit().await
    }

    /// Ends every session opened before this call, whatever store holds it.
    /// The update reads the current value in the database: two calls at once
    /// both count, and neither can bring back a value already passed.
    pub async fn increase_session_version<C: ConnectionTrait>(
        db: &C,
        id: Pk,
    ) -> Result<(), sea_orm::DbErr> {
        Entity::update_many()
            .col_expr(
                Column::SessionVersion,
                ExprTrait::add(Expr::col(Column::SessionVersion), 1),
            )
            .filter(Column::Id.eq(id))
            .exec(db)
            .await?;
        Ok(())
    }

    /// Performs the password update and first-time activation inside the
    /// caller's transaction.
    pub(crate) async fn set_password_and_activate_in_transaction(
        db: &DatabaseTransaction,
        id: Pk,
        new_hash: &str,
    ) -> Result<(), sea_orm::DbErr> {
        let user = Entity::find_by_id(copy_pk(&id))
            .one(db)
            .await?
            .ok_or_else(|| {
                sea_orm::DbErr::RecordNotFound(
                    crate::translation::t(
                        runique_i18n::keys::framework::auth::error::USER_NOT_FOUND,
                    )
                    .into_owned(),
                )
            })?;

        let mut password_update: ActiveModel = user.clone().into();
        password_update.password = Set(new_hash.to_string());
        password_update.update(db).await?;

        if user.activated_at.is_none() {
            let mut activation: ActiveModel = user.into();
            activation.is_active = Set(true);
            activation.activated_at = Set(Some(Utc::now().naive_utc()));
            activation.update(db).await?;
        }
        Self::increase_session_version(db, id).await
    }
}

/// Authenticates a user by username and password against the built-in user table.
///
/// Returns `None` if the user is not found, the account is inactive, or the password is wrong.
/// A hash made with an algorithm that is no longer the configured one is rewritten on success.
pub async fn authenticate_user(db: &ADb, username: &str, password: &str) -> Option<Model> {
    let user_opt = BuiltinUserEntity::find_by_username(db, username).await;
    // Always run verify regardless of whether the user exists — prevents user enumeration
    // via timing differences (`ct_eq` equivalent at the hash layer).
    let stored = user_opt.as_ref().map(|u| u.password.clone());
    let typed = password.to_string();
    let password_ok = on_blocking_thread(move || {
        verify(&typed, stored.as_deref().unwrap_or(sign_in_dummy_hash()))
    })
    .await;
    if password_ok && let Some(user) = user_opt.filter(RuniqueUser::can_sign_in) {
        Some(rehash_if_outdated(db, user, password).await)
    } else {
        None
    }
}

/// Rewrites the hash of `user` with the configured algorithm when it was made
/// with another one. Only possible right after a successful sign-in: it's the
/// one moment the plain password is at hand. Written only while the stored
/// hash is still the one just verified: a password changed meanwhile (a reset)
/// stays. A failed rewrite doesn't fail the sign-in; the next one tries again.
async fn rehash_if_outdated(db: &ADb, mut user: Model, password: &str) -> Model {
    if is_algorithm_current(&user.password) {
        return user;
    }
    let typed = password.to_string();
    let rehashed = match on_blocking_thread(move || crate::security::password::hash(&typed)).await {
        Ok(rehashed) => rehashed,
        Err(e) => {
            tracing::error!(user_id = %user.id, error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::auth::log::PASSWORD_REHASH_FAILED));
            return user;
        }
    };
    let replaced = Entity::update_many()
        .col_expr(Column::Password, Expr::value(rehashed.clone()))
        .col_expr(Column::UpdatedAt, Expr::value(Utc::now().naive_utc()))
        .filter(Column::Id.eq(copy_pk(&user.id)))
        .filter(Column::Password.eq(user.password.as_str()))
        .exec(db)
        .await;
    match replaced {
        Ok(result) if result.rows_affected == 1 => user.password = rehashed,
        Ok(_) => {}
        Err(e) => {
            tracing::error!(user_id = %user.id, error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::auth::log::SAVING_REHASHED_PASSWORD_FAILED))
        }
    }
    user
}

/// The account behind an admin sign-in: right password, may sign in, and a
/// rank or a staff group. The password is checked first whatever the account,
/// so an unknown or non-admin username takes as long as a real one; the group
/// lookup only follows a right password.
pub async fn authenticate_admin(db: &ADb, username: &str, password: &str) -> Option<Model> {
    let user = authenticate_user(db, username, password).await?;
    if Rang::from(&user) > Rang::Lambda {
        return Some(user);
    }
    pull_groupes_db(db, copy_pk(&user.id))
        .await
        .iter()
        .any(|g| g.is_staff)
        .then_some(user)
}

// ─── Form Schema ────────────────────────────────────────────────────────

pub const PRIMARY_KEY: &str = "id";

/// Returns the `ModelSchema` of the `eihwaz_users` table.
/// Used by `#[form(schema = runique_users)]`, so there is no need to declare the entity locally.
pub fn schema() -> ModelSchema {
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
            ColumnDef::new("is_dirigeant")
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
}

#[cfg(all(test, feature = "sqlite"))]
mod rehash_race_tests {
    use sea_orm::{ConnectionTrait, Schema};

    use super::*;
    use crate::{auth::gate::test_support::fixtures::pk, security::password::hash};

    const OLD: &str = "old-password";
    const NEW: &str = "new-password";

    fn long_ago() -> NaiveDateTime {
        chrono::NaiveDate::from_ymd_opt(2000, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap()
    }

    /// An account whose hash is a bcrypt one: outdated under the default
    /// configuration (`Auto` with Argon2), so a sign-in rewrites it.
    async fn account_under_bcrypt() -> ADb {
        let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
        let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
        conn.execute(&schema.create_table_from_entity(Entity))
            .await
            .unwrap();
        ActiveModel {
            id: Set(pk(7)),
            username: Set("alice".into()),
            email: Set("alice@example.com".into()),
            password: Set(bcrypt::hash(OLD, 4).unwrap()),
            is_active: Set(true),
            is_dirigeant: Set(false),
            is_admin: Set(false),
            is_superuser: Set(false),
            activated_at: Set(Some(Utc::now().naive_utc())),
            updated_at: Set(Some(long_ago())),
            ..Default::default()
        }
        .insert(&conn)
        .await
        .unwrap();
        ADb::from_connection(conn)
    }

    async fn stored(db: &ADb) -> String {
        Entity::find_by_id(pk(7))
            .one(db)
            .await
            .unwrap()
            .unwrap()
            .password
    }

    async fn updated_at(db: &ADb) -> Option<NaiveDateTime> {
        Entity::find_by_id(pk(7))
            .one(db)
            .await
            .unwrap()
            .unwrap()
            .updated_at
    }

    // The sign-in read the account, then the password was changed (a reset)
    // before its rehash wrote: the change must stay.
    #[tokio::test]
    async fn a_password_changed_during_the_sign_in_is_not_overwritten_by_its_rehash() {
        let db = account_under_bcrypt().await;
        let read_by_the_sign_in = Entity::find_by_id(pk(7)).one(&db).await.unwrap().unwrap();
        BuiltinUserEntity::update_password_by_id(&db, pk(7), &hash(NEW).unwrap())
            .await
            .unwrap();
        let changed_at = updated_at(&db).await;

        let old_hash = read_by_the_sign_in.password.clone();
        let returned = rehash_if_outdated(&db, read_by_the_sign_in, OLD).await;

        let stored = stored(&db).await;
        assert_eq!(returned.password, old_hash, "no rewrite, none claimed");
        assert!(verify(NEW, &stored), "the change made meanwhile stays");
        assert!(!verify(OLD, &stored), "the old password doesn't come back");
        assert_eq!(updated_at(&db).await, changed_at, "nothing written");
    }

    #[tokio::test]
    async fn an_outdated_hash_left_alone_meanwhile_is_rewritten() {
        let db = account_under_bcrypt().await;
        let read_by_the_sign_in = Entity::find_by_id(pk(7)).one(&db).await.unwrap().unwrap();
        assert_eq!(updated_at(&db).await, Some(long_ago()), "dated long ago");

        let signed_in = rehash_if_outdated(&db, read_by_the_sign_in, OLD).await;

        let stored = stored(&db).await;
        assert!(stored.starts_with("$argon2id$"), "{stored}");
        assert_eq!(signed_in.password, stored);
        assert!(verify(OLD, &stored));
        assert!(
            updated_at(&db).await.is_some_and(|at| at > long_ago()),
            "the rewrite dates the account"
        );
    }

    #[tokio::test]
    async fn a_sign_in_rewrites_an_outdated_hash_only_with_the_right_password() {
        let db = account_under_bcrypt().await;
        let before = stored(&db).await;

        assert!(authenticate_user(&db, "alice", NEW).await.is_none());
        assert_eq!(
            stored(&db).await,
            before,
            "a wrong password rewrites nothing"
        );

        let user = authenticate_user(&db, "alice", OLD).await.unwrap();
        let stored = stored(&db).await;
        assert!(stored.starts_with("$argon2id$"), "{stored}");
        assert_eq!(user.password, stored);
        assert!(verify(OLD, &stored));
    }
}
