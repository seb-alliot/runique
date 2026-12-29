//! `Message`: Axum extractor to read/write flash messages in session.
use axum::{
    extract::FromRequestParts,
    http::{StatusCode, request::Parts},
};
use tower_sessions::Session;

use crate::{
    aliases::Messages,
    flash::{constants::FLASH_KEY, message::FlashMessage},
    log::TraceResult,
};

#[derive(Clone, Debug)]
pub struct Message {
    pub session: Session,
}

impl<S> FromRequestParts<S> for Message
where
    S: Send + Sync,
{
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        let session = parts
            .extensions
            .get::<Session>()
            .cloned()
            .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;

        Ok(Self { session })
    }
}

impl Message {
    /// The messages waiting in the session.
    async fn stored(&self) -> Messages {
        self.session
            .get::<Messages>(FLASH_KEY)
            .await
            .trace(
                crate::log::log_level!(session.store),
                runique_i18n::keys::framework::session::log::READ_FLASH,
            )
            .flatten()
            .unwrap_or_default()
    }

    async fn push(&self, msg: FlashMessage) {
        let mut messages = self.stored().await;

        messages.push(msg);
        self.session.insert(FLASH_KEY, messages).await.trace(
            crate::log::log_level!(session.store),
            runique_i18n::keys::framework::session::log::FLASH_INSERT,
        );
    }

    pub async fn success(&self, msg: impl Into<String>) {
        self.push(FlashMessage::success(msg)).await
    }
    pub async fn error(&self, msg: impl Into<String>) {
        self.push(FlashMessage::error(msg)).await
    }
    pub async fn info(&self, msg: impl Into<String>) {
        self.push(FlashMessage::info(msg)).await
    }
    pub async fn warning(&self, msg: impl Into<String>) {
        self.push(FlashMessage::warning(msg)).await
    }
    pub async fn get_all(&self) -> Messages {
        let messages = self.stored().await;

        // Deletes after reading for “flash” effect
        self.session.remove::<Messages>(FLASH_KEY).await.trace(
            crate::log::log_level!(session.store),
            runique_i18n::keys::framework::session::log::FLASH_REMOVE,
        );
        messages
    }
}
