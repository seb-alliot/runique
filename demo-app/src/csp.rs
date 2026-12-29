//! La politique CSP du site : posture stricte, ajustée par thème.
use runique::config::server::headers::{CspConfig, Set};

/// Strict, plus les hôtes de Cloudflare et de Google Analytics (chargés via
/// Google Tag Manager après consentement, voir `templates/utils/consent.html`).
/// Les scripts passent par le nonce et `'strict-dynamic'` : rien de Google
/// n'est listé dans `script-src`.
pub fn config(c: CspConfig) -> CspConfig<Set> {
    c.strict(|t| {
        t.scripts(|s| s.from("'strict-dynamic'"))
            .connections(|x| {
                x.from("https://cloudflareinsights.com")
                    .from("https://*.google-analytics.com")
                    .from("https://*.analytics.google.com")
                    .from("https://*.googletagmanager.com")
            })
            .images(|i| {
                i.from("https://*.google-analytics.com")
                    .from("https://*.googletagmanager.com")
            })
    })
}
