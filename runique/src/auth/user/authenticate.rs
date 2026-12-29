//! Finds an account and checks its password.
use super::model::{ActiveModel, Column, Entity};
use chrono::Utc;
use sea_orm::{
    ActiveModelTrait,
    ActiveValue::Set,
    DatabaseTransaction, EntityTrait, TransactionTrait,
    entity::prelude::*,
    sea_query::{Expr, ExprTrait},
};

use super::{RuniqueUser, model::Model};
use crate::{
    aliases::ADb,
    auth::permissions::{pull_groupes_db, rank::Rang},
    log::TraceResult,
    schema::pk_type::{Pk, copy_pk},
    search,
    security::password::{is_algorithm_current, on_blocking_thread, sign_in_dummy_hash, verify},
};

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

#[cfg(all(test, feature = "sqlite"))]
#[path = "tests/authenticate.rs"]
mod rehash_race_tests;
