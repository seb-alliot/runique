use runique::prelude::*;
mod admin;
mod backend;
mod csp;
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
            m.with_lang(vec!["fr", "en"])
                .with_session_memory_limit(256 * 1024 * 1024, 512 * 1024 * 1024)
                .with_compression(|c| c.enabled(false))
                .with_session_cleanup_interval(60)
                .with_anonymous_session_duration(300_i64.seconds())
                .with_allowed_hosts(|h| {
                    h.host("runique.io")
                        .host("www.runique.io")
                        .host("localhost:3000")
                        .host("127.0.0.1:3000")
                        // TEST TEMPORAIRE partage de session entre sous-domaines
                        .host("site.fr")
                        .host("app.site.fr")
                        .host("autre.fr")
                })
                // TEST TEMPORAIRE : à retirer après la vérification du partage.
                .share_session_between(vec!["site.fr", "app.site.fr"])
                .with_anti_bot()
                .with_csp(csp::config)
        })
        .with_admin(admin::config)
        .build()
        .await
        .map_err(|e| -> Box<dyn std::error::Error> { Box::new(e) })?
        .run()
        .await?;

    Ok(())
}
