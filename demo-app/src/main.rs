use runique::prelude::*;
mod admin;
mod backend;
mod entities;
mod forms;
mod temp_custom_hasher;
mod url;
mod views;
// TEMPORAIRE — page de test à deux formulaires, à supprimer après vérification.
mod test_deux_formulaires;

#[cfg(test)]
mod runique_test;

use runique::app::builder::RuniqueAppBuilder as builder;
use sea_orm::sea_query::prelude::time::ext::NumericalDuration;

/// The site's password configuration, also set by the tests that sign in.
fn password_config() -> PasswordConfig {
    PasswordConfig::auto_with(Manual::Custom(Box::new(temp_custom_hasher::DemoCustom)))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    password_init(password_config());
    if std::env::var_os("RUNIQUE_TEST_HASH").is_some() {
        let mut password = String::new();
        std::io::Read::read_to_string(&mut std::io::stdin(), &mut password)?;
        println!("{}", runique::security::password::hash(&password)?);
        return Ok(());
    }

    let config: RuniqueConfig = RuniqueConfig::from_env();

    let db_config = DatabaseConfig::from_env()?.build();
    let db: DatabaseConnection = db_config.connect().await?;
    backend::run_seeds(&db).await;
    backend::delete_accounts_inactive(db.clone());

    builder::new(config)
        .routes(url::routes())
        .with_lang("fr")
        .with_public_url("https://runique.io")
        .with_database(db)
        .with_log(|l| l.dev())
        .with_password_reset(|mut pr| {
            pr.max_requests = 10;
            pr.retry_after = 600;
            pr.forgot_template("auth/forgot_password.html")
                .reset_template("auth/reset_password.html")
        })
        .statics()
        .middleware(|m| {
            m.with_session_memory_limit(256 * 1024 * 1024, 512 * 1024 * 1024)
                .with_compression(|c| c.enabled(false))
                .with_session_cleanup_interval(60)
                .with_anonymous_session_duration(300_i64.seconds())
                .with_allowed_hosts(|h| {
                    h.host("runique.io")
                        .host("www.runique.io")
                        .host("localhost:3000")
                        .host("127.0.0.1:3000")
                })
                .with_csp(|c| {
                    c.policy(SecurityPolicy::strict())
                        .scripts(vec!["'strict-dynamic'"])
                        // Google Analytics, loaded through Google Tag Manager
                        // once the visitor accepts (templates/utils/consent.html).
                        // Its scripts pass by the nonce and 'strict-dynamic':
                        // nothing of Google's is listed in script-src.
                        .connect(vec![
                            "'self'",
                            "https://cloudflareinsights.com",
                            "https://*.google-analytics.com",
                            "https://*.analytics.google.com",
                            "https://*.googletagmanager.com",
                        ])
                        .images(vec![
                            "'self'",
                            "https://*.google-analytics.com",
                            "https://*.googletagmanager.com",
                        ])
                })
        })
        .with_admin(admin::config)
        // API TypeScript servie sous /api, derrière tous les middlewares de
        // Runique (CSRF, sessions, CSP, hôtes autorisés...). Nécessite la
        // feature `proxy` de runique (voir Cargo.toml) et Node 22.18+.
        // Runique lance `node server/main.ts` (relatif au dossier de lancement),
        // lui donne RUNIQUE_PROXY_PORT et RUNIQUE_PROXY_SECRET, attend qu'il
        // écoute, le relance s'il plante, et l'arrête avec l'application.
        // Exemple de server/main.ts : runique/tests/proxy/README.md.
        //
        // .with_typescript("/api", |ts| {
        //     ts.program("node")                                   // défaut : "node" (ou "bun", "deno")
        //         .entry("server/main.ts")                         // défaut : "server/main.ts"
        //         .timeout(std::time::Duration::from_secs(30))     // par requête, puis 504
        //         .ready_timeout(std::time::Duration::from_secs(10)) // pour démarrer, sinon build() échoue
        //         .shutdown_timeout(std::time::Duration::from_secs(5)) // pour quitter à l'arrêt, puis tué
        //         .max_restarts(3)                                 // relances de suite, puis /api répond 503
        // })
        .build()
        .await
        .map_err(|e| -> Box<dyn std::error::Error> { Box::new(e) })?
        .run()
        .await?;

    Ok(())
}
