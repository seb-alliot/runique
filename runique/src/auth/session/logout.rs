//! Signing out.
use tower_sessions::Session;

use crate::{
    auth::{constants::SESSION_USER_ID_KEY, session::store::RuniqueSessionStore},
    schema::pk_type::Pk,
};

/// Logs out a user: removes the memory session and the DB entry if provided.
/// Does nothing when no one is logged in.
pub async fn logout(
    session: &Session,
    db_store: Option<&RuniqueSessionStore>,
) -> Result<(), tower_sessions::session::Error> {
    // The password reset page calls this once its transaction committed,
    // often from an anonymous session: flushing it would only throw away its
    // CSRF token, and a form shown again on the same page would then carry a
    // dead one.
    if session.get::<Pk>(SESSION_USER_ID_KEY).await?.is_none() {
        return Ok(());
    }

    if let Some(store) = db_store
        && let Some(cookie_id) = session.id().map(|id| id.to_string())
    {
        store.delete(&cookie_id).await.map_err(|e| {
            tower_sessions::session::Error::Store(tower_sessions::session_store::Error::Backend(
                e.to_string(),
            ))
        })?;
    }

    // Revoke before clearing: `delete()` leaves this request's data alone, so
    // if the store fails the session stays whole, its cookie too, and the user
    // can try again. `flush()` clears first: a failure there would drop the
    // cookie while the row still lets a stolen copy in.
    session.delete().await?;

    // `flush()` empties this request's copy too, the CSRF token with it. It
    // keeps the record's old id though, and the store only picks a new one on
    // a collision; since the CSRF middleware writes a new token before the
    // response leaves, the session would be recreated under the same id.
    // `cycle_id()` gives it a fresh one.
    session.flush().await?;
    session.cycle_id().await
}
