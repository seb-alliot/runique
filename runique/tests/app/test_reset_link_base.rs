//! A password reset link is never built from the request's `Host` in
//! production: the app refuses to boot without a public URL when it can send
//! one, through the public reset pages or the admin.

use axum::Router;
use runique::{
    app::{
        BuildFailure, RuniqueApp, RuniqueAppBuilder,
        builder::state::{No, Yes},
    },
    config::RuniqueConfig,
};
use sea_orm::Database;
use serial_test::serial;

/// Database and routes set (their slots taken), everything else still open.
type Base = RuniqueAppBuilder<(No, Yes, No, No, Yes, No)>;

async fn builder(dev: bool) -> Base {
    let mut config = RuniqueConfig::from_env();
    config.dev = dev;
    config.server.security.secret_key =
        "a-long-enough-test-secret-key-for-production-0123456789".into();
    config.server.listen.public_url = None;
    config.server.listen.port = 4321;
    RuniqueApp::builder(config)
        .with_database(Database::connect("sqlite::memory:").await.unwrap())
        .routes(Router::new())
        .static_files(|s| s.enabled(false))
        .middleware(|m| m.with_session_store(tower_sessions::MemoryStore::default()))
}

/// The components the boot check refused, or none when the app built.
async fn refused<P>(b: RuniqueAppBuilder<P>) -> Vec<String> {
    match b.build().await {
        Ok(_) => Vec::new(),
        Err(e) => match e.failure {
            BuildFailure::CheckFailed(report) => {
                report.errors.into_iter().map(|e| e.component).collect()
            }
            other => panic!("unexpected build error: {other:?}"),
        },
    }
}

#[cfg(feature = "admin")]
#[tokio::test]
#[serial]
async fn production_refuses_a_password_reset_or_an_admin_without_public_url() {
    let refused_without = |components: Vec<String>| components.contains(&"PublicUrl".to_string());
    assert!(refused_without(
        refused(builder(false).await.with_password_reset(|pr| pr)).await
    ));
    assert!(refused_without(
        refused(builder(false).await.with_admin(|a| a)).await
    ));

    let with_reset = builder(false)
        .await
        .with_password_reset(|pr| pr)
        .with_public_url("https://mysite.com");
    let components = refused(with_reset).await;
    assert!(!refused_without(components.clone()), "{components:?}");
    let with_admin = builder(false)
        .await
        .with_admin(|a| a)
        .with_public_url("https://mysite.com");
    let components = refused(with_admin).await;
    assert!(!refused_without(components.clone()), "{components:?}");
}

// Nothing that sends a link: no public URL needed.
#[tokio::test]
#[serial]
async fn production_needs_no_public_url_without_reset_nor_admin() {
    assert!(
        !refused(builder(false).await)
            .await
            .contains(&"PublicUrl".to_string())
    );
}

// In development the public URL is the local server: nothing to configure.
#[cfg(feature = "admin")]
#[tokio::test]
#[serial]
async fn dev_boots_without_public_url() {
    let b = builder(true)
        .await
        .with_password_reset(|pr| pr)
        .with_admin(|a| a);
    let components = refused(b).await;
    assert!(
        !components.contains(&"PublicUrl".to_string()),
        "{components:?}"
    );
}

/// The public URL the engine ends up with, whatever the builder was given.
async fn built_public_url(dev: bool, configured: Option<&str>) -> Option<String> {
    let b = builder(dev).await;
    let app = match configured {
        Some(url) => b.with_public_url(url).build().await,
        None => b.build().await,
    }
    .unwrap_or_else(|e| panic!("build failed: {e}"));
    app.engine.config.server.listen.public_url.clone()
}

// In development links and assets lead back to the local server, even when the
// code hard-codes the production URL: a reset sent from a dev machine must not
// point at the live site.
#[tokio::test]
#[serial]
async fn dev_public_url_is_the_local_server_whatever_the_builder_says() {
    let local = Some("http://127.0.0.1:4321".to_string());
    assert_eq!(
        built_public_url(true, Some("https://mysite.com")).await,
        local
    );
    assert_eq!(built_public_url(true, None).await, local);
    let url = built_public_url(true, Some("https://evil.com"))
        .await
        .unwrap();
    assert!(!url.contains("evil.com"), "{url}");
}

#[tokio::test]
#[serial]
async fn production_keeps_the_configured_public_url() {
    assert_eq!(
        built_public_url(false, Some("https://mysite.com")).await,
        Some("https://mysite.com".to_string())
    );
    assert_eq!(
        built_public_url(false, Some("https://mysite.com/")).await,
        Some("https://mysite.com".to_string()),
        "trailing slash trimmed"
    );
    assert_eq!(built_public_url(false, None).await, None);
}

// The boot report follows the configured language, messages and suggestions alike.
#[tokio::test]
#[serial]
async fn the_boot_report_follows_the_language() {
    use runique::translation::{Lang, current_lang};
    use runique_i18n::set_lang;
    let before = current_lang();
    set_lang(Lang::Fr);
    let report = builder(false)
        .await
        .with_password_reset(|pr| pr)
        .build()
        .await
        .err()
        .map(|e| e.to_string());
    set_lang(before);
    let report = report.expect("refused");
    assert!(report.contains("Aucune URL publique"), "{report}");
    assert!(report.contains("Définissez-la dans le builder"), "{report}");
}

/// A reset page that could never send its link: production refuses to boot
/// without a mailer in the environment, and boots with one. The mailer lives
/// in the `.env` alone: nothing in the builder sets it.
#[tokio::test]
#[serial]
async fn production_refuses_a_password_reset_without_a_mailer() {
    let has_mailer_error = |components: &[String]| components.contains(&"Mailer".to_string());
    let without = builder(false)
        .await
        .with_password_reset(|pr| pr)
        .with_public_url("https://mysite.com");
    let components = refused(without).await;
    assert!(has_mailer_error(&components), "{components:?}");

    // An incomplete one is none: the host alone doesn't make a mailer.
    crate::utils::env::set_env("SMTP_HOST", "smtp.example.com");
    let partial = builder(false)
        .await
        .with_password_reset(|pr| pr)
        .with_public_url("https://mysite.com");
    let components = refused(partial).await;
    crate::utils::env::del_env("SMTP_HOST");
    assert!(has_mailer_error(&components), "{components:?}");

    // A complete one, as a `.env` gives it.
    crate::utils::env::set_env("EMAIL_BACKEND", "console");
    let with = builder(false)
        .await
        .with_password_reset(|pr| pr)
        .with_public_url("https://mysite.com");
    let components = refused(with).await;
    crate::utils::env::del_env("EMAIL_BACKEND");
    assert!(!has_mailer_error(&components), "{components:?}");

    // Development boots without one, to develop without a mail server.
    let dev = builder(true).await.with_password_reset(|pr| pr);
    assert!(refused(dev).await.is_empty());
}
