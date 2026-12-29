#![doc = include_str!("../README.md")]

// In the crate's own tests, `::runique::…` (what `model!{}` and `extend!{}`
// generate) names the crate itself.
#[cfg(test)]
extern crate self as runique;

// ---------------------------------------------------------------------------
// Mutually exclusive database engines
// ---------------------------------------------------------------------------
// Exemptions: cfg(doc) (docs.rs/`cargo doc`, which builds with `all-databases`
// to document every backend) and the `all-databases` feature itself,
// requested explicitly (multi-engine tooling — see scripts/smoke_migrations.sh).
#[cfg(all(
    not(doc),
    not(feature = "all-databases"),
    feature = "postgres",
    feature = "mysql"
))]
compile_error!(
    "features `postgres` and `mysql` are mutually exclusive — pick a single engine (or `all-databases` explicitly for multi-engine tooling)"
);
#[cfg(all(
    not(doc),
    not(feature = "all-databases"),
    feature = "postgres",
    feature = "sqlite"
))]
compile_error!(
    "features `postgres` and `sqlite` are mutually exclusive — pick a single engine (or `all-databases` explicitly for multi-engine tooling)"
);
#[cfg(all(
    not(doc),
    not(feature = "all-databases"),
    feature = "mysql",
    feature = "sqlite"
))]
compile_error!(
    "features `mysql` and `sqlite` are mutually exclusive — pick a single engine (or `all-databases` explicitly for multi-engine tooling)"
);

// ---------------------------------------------------------------------------
// Main Modules
// ---------------------------------------------------------------------------*
pub mod acme;
pub mod aliases;
pub mod app;
pub mod atomic;
pub mod auth;
pub mod component;
pub mod config;
#[cfg(feature = "orm")]
pub mod db;
pub mod engine;
pub mod flash;
pub mod forms;
pub mod http;
pub mod log;
pub mod macros;
pub mod mailer;
pub mod router;
pub mod schema;
pub mod security;
pub mod table_runique;
pub mod templates;
#[cfg(test)]
pub(crate) mod test_support;

/// Internationalization: the language in use, the `t()` / `tf()` helpers
/// and the project's own translations.
/// The engine and the messages live in the `runique_i18n` crate.
#[doc = include_str!("../doc-tests/i18n/switch_lang.md")]
pub mod translation {
    pub use runique_i18n::{
        Lang, LangId, current_lang, keys,
        project_locales::{LanguageReport, LocaleError, ProjectReport, load_project, project_dir},
        t, tf, with_lang,
    };
}

#[cfg(feature = "admin")]
pub mod admin;
pub mod errors;
pub mod middleware;
#[cfg(feature = "subprocess")]
pub mod subprocess;

/// Every framework migration, under the path the projects' generated
/// `migration/src/lib.rs` imports (`runique::prelude::migrations_table`).
pub use table_runique as migrations_table;

#[cfg(feature = "test-utils")]
pub mod runique_test;

pub use std::sync::LazyLock;

// ---------------------------------------------------------------------------
// Main Dependencies Re-exports
// ---------------------------------------------------------------------------
pub use anyhow;
pub use argon2;
pub use async_trait;
pub use axum;
pub use chrono;
pub use chrono_tz;
pub use derive_form::{extend, model};
pub use dotenvy;
pub use forms::Prisme;
pub use hmac;
pub use pulldown_cmark;
pub use regex;
pub use runique_dsl;
#[cfg(feature = "orm")]
pub use sea_orm;
pub use serde;
pub use serde_json;
pub use sha2;
pub use tera;
pub use tokio;
pub use tower;
pub use tower_http;
pub use tower_sessions;
pub use urlencoding;
pub use uuid;
pub mod utils;
pub mod versions;

// ---------------------------------------------------------------------------
// Simplified Prelude
// ---------------------------------------------------------------------------
pub mod prelude {
    // ========================================================================
    // ERRORS
    // ========================================================================
    pub use std::sync::LazyLock;
    // ========================================================================
    // STANDARD TYPES
    // ========================================================================
    pub use std::{
        collections::{HashMap, HashSet},
        sync::Arc,
    };

    pub use anyhow::{Context as AnyhowContext, Error, Result};
    // ========================================================================
    // ASYNC & TOKIO
    // ========================================================================
    pub use async_trait::async_trait;
    // ========================================================================
    // AXUM & HTTP
    // ========================================================================
    pub use axum::{
        Json, Router,
        extract::{Extension, Form, FromRequestParts, Path, Query, State},
        http::{HeaderMap, HeaderValue, Method, StatusCode, method::*},
        middleware,
        response::{Html, IntoResponse, Redirect, Response},
        routing::{any, delete, get, patch, post, put},
    };
    pub use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
    pub use derive_form::{extend, form, model};
    pub use dotenvy;
    pub use futures_util::future::BoxFuture;
    pub use hmac::{Hmac, Mac};
    pub use regex::Regex;
    #[cfg(feature = "admin")]
    pub use sea_orm::Order;
    #[cfg(feature = "orm")]
    pub use sea_orm::{
        self, ActiveModelBehavior, ActiveModelTrait, ColumnTrait, ConnectOptions, Database,
        DatabaseConnection, DbErr, EntityTrait, ModelTrait, NotSet, QueryFilter, QueryOrder,
        QuerySelect, Set, entity::prelude::*,
    };
    pub use sea_orm_migration::sea_query;
    // ========================================================================
    // SERIALIZATION & DATA
    // ========================================================================
    pub use serde::{Deserialize, Deserializer, Serialize, Serializer};
    pub use serde_json;
    pub use sha2::Sha256;
    // ========================================================================
    // TEMPLATE ENGINE
    // ========================================================================
    pub use tera::{Context, Tera};
    pub use tokio;
    pub use tower_sessions::{Session, SessionManagerLayer};
    pub use tracing::{self, Level as LogLevel};
    pub use uuid::Uuid;

    // Declaring the admin: `src/admin.rs`, its models, the page a view renders.
    #[cfg(feature = "admin")]
    pub use crate::admin::template::Page;
    // ========================================================================
    // Admin
    // ========================================================================
    #[cfg(feature = "admin")]
    pub use crate::admin::AdminStaging;
    #[cfg(feature = "admin")]
    pub use crate::admin::{
        AdminConfig, AdminState, CrudOperation, inject_admin_prefix, insert_admin_messages,
    };
    #[cfg(feature = "admin")]
    pub use crate::admin::{AdminSite, AdminView, ModelAdmin, ModelMeta, admin_page_context};
    // A page declared `admin` in `urlpatterns!`: the route only checks access to
    // the admin, what the handler reads and writes goes through the gate.
    #[cfg(feature = "admin")]
    pub use crate::auth::gate::decision::check::{authorize_list, authorize_view, readable_ids};
    #[cfg(feature = "admin")]
    pub use crate::auth::gate::{
        Authorized, Create, Crud, CrudAction, Delete, GateCtx, List, Refusal, Update, View,
        authorize_create, authorize_row, write::guarded_write,
    };
    // ========================================================================
    // CONFIGURATION
    // ========================================================================
    use crate::chrono;
    // ========================================================================
    // ORM (optional)
    // ========================================================================
    // pub use crate::migration::user_runique;
    #[cfg(feature = "orm")]
    pub use crate::db::{DatabaseConfig, DatabaseConfigBuilder, DatabaseEngine};
    // ========================================================================
    // CONTEXT & TEMPLATE
    // ========================================================================
    pub use crate::http::context::RuniqueContext;
    // ========================================================================
    // SESSIONS & DATES
    // ========================================================================
    pub use crate::tokio::time::Duration;
    // ========================================================================
    // MAIN MODULES
    // ========================================================================
    pub use crate::{
        aliases::*,
        app::{RuniqueApp, RuniqueAppBuilder},
        auth::{permissions::group, reset_token},
        component,
        config::{
            app::RuniqueConfig,
            env::{is_debug, is_dev},
            server::{
                SecurityConfig, ServerConfig,
                delivery::CompressionConfig,
                domains::{HostConfig, HostPolicy, TrustedProxies, TrustedProxiesConfig},
                headers::{
                    CorsConfig, CspConfig, EmbedderPolicy, HTMX_STYLE_HASHES, OpenerPolicy,
                    PermissionValue, PermissionsPolicy, PermissionsPolicyConfig, ResourcePolicy,
                    SecurityPolicy,
                },
            },
        },
        db::sql_dialect::{ilike, text_cast_type, text_eq, text_eq_ci},
        engine::RuniqueEngine,
        errors::{AppError, ErrorContext, RuniqueError},
        flash::{FlashMessage, Message, MessageLevel},
        forms::{
            FormEntity, Forms, Prisme,
            fields::{
                CheckboxField, DateField, DurationField, RadioField, TimeField,
                boolean::BooleanField,
                choice::{ChoiceField, ChoiceOption},
                datetime::DateTimeField,
                file::FileField,
                generic::{GeneratedField, GenericField},
                hidden::HiddenField,
                media::MediaField,
                number::NumericField,
                special::{ColorField, IPAddressField, JSONField, SlugField, UUIDField},
                text::TextField,
                upload::FileSize,
            },
            traits::{
                model_form::ModelForm,
                runique_form::{FormAccess, FormField, RuniqueForm},
            },
            validation_form::ValidationForm,
        },
        http::Request,
        log::{
            AdminTracing, AuthTracing, BuilderTracing, DbTracing, ErrorsTracing, FormTracing,
            LogFormat, LogOutput, LogRecord, LogRotation, LogSink, MailerTracing,
            MiddlewareTracing, MigrationTracing, RuniqueLog, SessionTracing, TemplatesTracing,
            init_logging,
        },
        macros::database::list::{HasLists, ListField},
        migrations_table,
        schema::{ModelSchema, Pk},
        translation::{Lang, current_lang},
    };
    // ========================================================================
    // MIDDLEWARE
    // ========================================================================
    pub use crate::{
        auth::{
            ForgotPasswordForm, PasswordResetConfig, PasswordResetForm, handle_forgot_password,
            handle_password_reset, user as runique_users, user::BuiltinUserEntity, *,
        },
        middleware::{cache::*, errors::*},
        security::{
            abuse::rate_limit::RateLimiter,
            csrf::{CsrfTokenFunction, csrf_middleware},
            headers::security_headers::*,
            hosts::{https_redirect::*, trusted_proxies::*},
        },
    };
    // ========================================================================
    // UTILS
    // ========================================================================
    pub use crate::{
        context_update, error, flash_now, impl_form_access, impl_objects, info,
        router::{
            RouterExt, Routes, UrlError, register_name_url, register_pending, reverse,
            reverse_with_parameters,
        },
        search, search_cond,
        security::headers::csp_nonce::*,
        success, urlpatterns, view, warning,
    };
    // ========================================================================
    // SECURITY - HMAC, Hashing, etc.
    // ========================================================================
    pub use crate::{
        mailer::{Email, dispatch_email, mailer_configured},
        security::{
            csrf::rotate_csrf_token,
            password::{AutoConfig, Manual, PasswordConfig, hash, password_init, verify},
        },
    };
}
