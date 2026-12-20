//! Password reset tokens: DB-backed, single-use, hashed token store
//! (table `eihwaz_reset_tokens`).
//!
//! The raw token lives only in the email link. The DB stores its **hash**, so a
//! DB read leak cannot be replayed. The reset target is the `user_id` carried by
//! the token row (server-derived), never a URL/form field (IDOR-safe). The
//! typed email on the reset form is checked against that account in the
//! database; it is never carried in the link.
use std::time::Duration;

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::Utc;
use sea_orm::{
    ActiveValue::Set, ColumnTrait, DatabaseTransaction, DbErr, EntityTrait, QueryFilter,
    TransactionTrait, sea_query::OnConflict,
};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    log::TraceResult,
    schema::pk::{Pk, copy_pk},
    utils::aliases::ADb,
};

mod entity;

/// Hashes a raw token (the DB lookup key). The raw token is never stored.
fn hash_token(token: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(token.as_bytes()))
}

/// Generates a single-use reset token for `user_id`, valid for `ttl`.
/// Persists the token **hash** + expiry; returns the **raw** token for the link.
///
/// Requesting a new token drops the user's previous tokens (a fresh link
/// invalidates older ones) and any globally expired row.
pub async fn generate(db: &ADb, user_id: Pk, ttl: Duration) -> Result<String, DbErr> {
    let token = Uuid::new_v4().to_string();
    let now = Utc::now().naive_utc();
    let expires_at = chrono::Duration::from_std(ttl)
        .ok()
        .and_then(|d| now.checked_add_signed(d))
        .unwrap_or(now);

    // Expired rows belonging to other accounts can be cleaned independently.
    if let Err(e) = entity::Entity::delete_many()
        .filter(entity::Column::UserId.ne(copy_pk(&user_id)))
        .filter(entity::Column::ExpiresAt.lt(now))
        .exec(db)
        .await
    {
        tracing::warn!(user_id = %user_id, error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::reset::log::RESET_TOKEN_CLEANUP_FAILED));
    }

    let model = entity::ActiveModel {
        token_hash: Set(hash_token(&token)),
        user_id: Set(user_id),
        expires_at: Set(expires_at),
        ..Default::default()
    };
    // One statement, atomic on its own: a concurrent request for the same
    // user waits on the unique index, then overwrites the row. Exactly one
    // live link remains, the last one written; the older hash is gone.
    entity::Entity::insert(model)
        .on_conflict(
            OnConflict::column(entity::Column::UserId)
                .update_columns([entity::Column::TokenHash, entity::Column::ExpiresAt])
                .to_owned(),
        )
        .exec_without_returning(db)
        .await?;
    Ok(token)
}

/// Returns the bound `user_id` if the token is still valid, without consuming it.
pub async fn resolve(db: &ADb, token: &str) -> Option<Pk> {
    let now = Utc::now().naive_utc();
    entity::Entity::find()
        .filter(entity::Column::TokenHash.eq(hash_token(token)))
        .filter(entity::Column::ExpiresAt.gt(now))
        .one(db)
        .await
        .trace(
            crate::log::log_level!(db.query),
            runique_i18n::keys::framework::database::log::READ_RESET_TOKEN,
        )
        .flatten()
        .map(|row| row.user_id)
}

/// Consumes a token (single use) → returns the bound `user_id` if valid.
///
/// The row is claimed by deleting it: under a concurrent double-submit both reads
/// may see the row, but only the delete that affects exactly one row wins.
pub async fn consume(db: &ADb, token: &str) -> Option<Pk> {
    let txn = match db.begin().await {
        Ok(txn) => txn,
        Err(error) => {
            tracing::warn!(error = %error, "{}", crate::translation::t(runique_i18n::keys::framework::reset::log::RESET_TOKEN_CONSUMPTION_COULD_NOT_BEGIN));
            return None;
        }
    };
    let user_id = match consume_in_transaction(&txn, token).await {
        Ok(Some(user_id)) => user_id,
        Ok(None) => {
            if let Err(error) = txn.rollback().await {
                tracing::error!(error = %error, "{}", crate::translation::t(runique_i18n::keys::framework::reset::log::RESET_TOKEN_CONSUMPTION_ROLLBACK_FAILED));
            }
            return None;
        }
        Err(error) => {
            tracing::warn!(error = %error, "{}", crate::translation::t(runique_i18n::keys::framework::reset::log::RESET_TOKEN_CONSUMPTION_FAILED));
            if let Err(rollback_error) = txn.rollback().await {
                tracing::error!(error = %rollback_error, "{}", crate::translation::t(runique_i18n::keys::framework::reset::log::RESET_TOKEN_CONSUMPTION_ROLLBACK_FAILED));
            }
            return None;
        }
    };
    if let Err(error) = txn.commit().await {
        tracing::warn!(error = %error, "{}", crate::translation::t(runique_i18n::keys::framework::reset::log::RESET_TOKEN_CONSUMPTION_COMMIT_FAILED));
        return None;
    }
    Some(user_id)
}

/// Consumes a valid token inside the caller's transaction: what the token
/// allows is written in the same one, so a failure keeps the link usable.
///
/// ```rust,ignore
/// let txn = db.begin().await?;
/// if let Some(id) = reset_token::consume_in_transaction(&txn, &token).await? {
///     BuiltinUserEntity::activate_account(&txn, id).await?;
///     txn.commit().await?;
/// }
/// ```
pub async fn consume_in_transaction(
    txn: &DatabaseTransaction,
    token: &str,
) -> Result<Option<Pk>, DbErr> {
    let now = Utc::now().naive_utc();
    let row = entity::Entity::find()
        .filter(entity::Column::TokenHash.eq(hash_token(token)))
        .filter(entity::Column::ExpiresAt.gt(now))
        .one(txn)
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };

    let deleted = entity::Entity::delete_many()
        .filter(entity::Column::Id.eq(row.id))
        .filter(entity::Column::TokenHash.eq(hash_token(token)))
        .filter(entity::Column::ExpiresAt.gt(now))
        .exec(txn)
        .await?;
    Ok((deleted.rows_affected == 1).then_some(row.user_id))
}

/// Checks a token's validity without consuming it (to display the reset form).
pub async fn peek(db: &ADb, token: &str) -> bool {
    resolve(db, token).await.is_some()
}
