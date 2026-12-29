//! `RuniqueEngine` implementation: construction, middleware attachment, store access.
use std::{
    any::{Any, TypeId},
    collections::HashMap,
    sync::Arc,
};

#[cfg(feature = "orm")]
use sea_orm::DatabaseConnection;
use tera::Tera;

use crate::{
    aliases::{ADb, ARlockmap, ARuniqueConfig, ATera, new, new_registry},
    auth::BuiltinUserEntity,
    config::RuniqueConfig,
    engine::{PageDefaults, SecurityPolicies, SessionStores},
    schema::pk_type::{Pk, copy_pk},
    templates::dev_templates::DevTemplates,
};
/// Central machine of the framework: groups config, template engine,
/// database, URL registry, and all security policies.
#[derive(Debug)]
pub struct RuniqueEngine {
    /// General application configuration, shared with what reads it outside
    /// the engine.
    pub config: ARuniqueConfig,
    /// Shared Tera instance for read/write.
    pub tera: ATera,
    #[cfg(feature = "orm")]
    /// Database connection (feature `orm`).
    pub db: ADb,
    /// Global registry of named routes (reverse URL).
    pub url_registry: ARlockmap,
    /// What the security middlewares need prepared: hosts, the CSP's header.
    pub security: SecurityPolicies,
    /// The memory store (anonymous sessions + CSRF) and the database store
    /// (authenticated sessions, table `eihwaz_sessions`).
    pub sessions: SessionStores,
    /// Extension map: custom external connections registered via `with_custom_db()`.
    /// Keyed by `TypeId`, supports multiple types simultaneously.
    pub extensions: HashMap<TypeId, Arc<dyn Any + Send + Sync>>,
    /// The configuration's values every page gets, converted for Tera once.
    /// Nothing to set: `PageDefaults::default()`.
    #[doc(hidden)]
    pub page_defaults: PageDefaults,
    /// The templates of the development mode, loaded again when a file
    /// changes. Nothing to set: `DevTemplates::default()`.
    #[doc(hidden)]
    pub dev_templates: DevTemplates,
}

impl RuniqueEngine {
    /// Constructs a new engine from config, Tera, and DB connection.
    #[cfg(feature = "orm")]
    pub fn new(config: RuniqueConfig, tera: Tera, db: DatabaseConnection) -> Self {
        let security = SecurityPolicies::prepared(&config.server, config.dev);

        Self {
            config: new(config),
            tera: new(tera),
            db: ADb::from_connection(db),
            url_registry: new_registry(),
            security,
            sessions: SessionStores::default(),
            extensions: HashMap::new(),
            page_defaults: PageDefaults::default(),
            dev_templates: DevTemplates::default(),
        }
    }

    /// `true` if the in-memory session store has reached its high watermark: a new
    /// session would be refused. Lets a login handler fail fast and clean (503 +
    /// `Retry-After`) instead of letting tower's commit-time `create` error surface
    /// as a generic 500. Returns `false` when Runique owns no memory store.
    ///
    /// # Examples
    /// ```rust,ignore
    /// // At the top of a public login handler:
    /// if engine.session_store_saturated() {
    ///     return StatusCode::SERVICE_UNAVAILABLE.into_response();
    /// }
    /// ```
    #[must_use]
    pub fn session_store_saturated(&self) -> bool {
        self.sessions
            .memory
            .as_ref()
            .is_some_and(|store| store.is_saturated())
    }

    /// Closes every session of `user_id`, whatever the device or the store: its
    /// `session_version` increases, which ends them all at their next request,
    /// in a store plugged in with `with_session_store()` too; then its rows in
    /// `eihwaz_sessions` and its copies in memory go. On a database error the
    /// error is returned and the sessions may survive: try again.
    pub async fn close_user_sessions(&self, user_id: Pk) -> Result<(), sea_orm::DbErr> {
        BuiltinUserEntity::increase_session_version(&self.db, copy_pk(&user_id)).await?;
        if let Some(store) = &self.sessions.database {
            store.invalidate_all(copy_pk(&user_id)).await?;
        }
        self.forget_user_sessions(user_id).await;
        Ok(())
    }

    /// Drops the memory copies of `user_id`'s sessions. Cleanup only: the
    /// database decides whether a session lives, so this runs once the rows
    /// are gone, as after a password reset's transaction.
    pub(crate) async fn forget_user_sessions(&self, user_id: Pk) {
        if let Some(store) = &self.sessions.memory {
            store.invalidate_user_sessions(user_id).await;
        }
    }

    /// Retrieves a custom extension registered via `with_custom_db()`.
    ///
    /// Returns `Option<Arc<T>>`; `None` if this type was not registered.
    ///
    /// # Examples
    /// ```rust,ignore
    /// // In a handler:
    /// if let Some(mongo) = req.engine.extension::<mongodb::Client>() {
    ///     let col = mongo.database("mydb").collection::<Document>("items");
    /// }
    ///
    /// // Multiple types:
    /// let redis = req.engine.extension::<redis::Client>();
    /// let mongo = req.engine.extension::<mongodb::Client>();
    /// ```
    pub fn extension<T: Any + Send + Sync + 'static>(&self) -> Option<Arc<T>> {
        self.extensions
            .get(&TypeId::of::<T>())
            .and_then(|arc| arc.clone().downcast::<T>().ok())
    }

    /// Alias for [`extension`](Self::extension), kept for backward compatibility.
    pub fn custom_db<T: Any + Send + Sync + 'static>(&self) -> Option<Arc<T>> {
        self.extension::<T>()
    }
}

#[cfg(all(test, feature = "sqlite"))]
#[path = "tests/runique_engine.rs"]
mod tests;
