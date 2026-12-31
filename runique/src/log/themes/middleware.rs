//! Middleware/security tracing: one field per security middleware.
use runique_i18n::keys;

use super::channels::channels;
use crate::log::messages::messages;

const TARGET: &str = "runique::log::middleware";

channels! {
    /// Middleware/security tracing.
    MiddlewareTracing {
        /// Detects a `csrf_token` in a GET URL (silent cleanup) and CSRF rejections.
        csrf: Useful,
        /// The Content-Security-Policy in force, said at startup.
        csp: Useful,
        /// CORS (when enabled): the origins allowed, said at startup, then each one refused.
        cors: Useful,
        /// Rate limiter: requests blocked (ip, retry_after).
        rate_limit: Useful,
        /// Host header validation rejections (HTTP/2 `:authority` fallback included).
        host_validation: Useful,
        /// Open redirect: external redirect attempts blocked.
        open_redirect: Useful,
        /// Anti-bot honeypot triggers, captcha puzzles that couldn't be drawn.
        anti_bot: Useful,
        /// HTTPS/ACME-TLS lifecycle: cert loaded, renewed, binding port 443, HTTP→HTTPS upgrade.
        https: Useful,
    }
}

messages! {
    fn csp_source_unusable({directive}, {source}) [WARN] => keys::framework::middleware::log::CSP_SOURCE_UNUSABLE;
    fn csp_active(report_only, %policy) [middleware.csp] => keys::framework::middleware::log::CSP_ACTIVE;
    fn cors_active(%origins, credentials) [middleware.cors] => keys::framework::middleware::log::CORS_ACTIVE;
    fn anti_bot_filled(form) [middleware.anti_bot] => keys::framework::forms::log::ANTI_BOT_FILLED;
    fn honeypot_name_not_read(?error) [middleware.anti_bot] => keys::framework::forms::log::ANTI_BOT_READ_NAME;
    fn honeypot_name_not_kept(%error) [WARN] => keys::framework::middleware::log::HONEYPOT_FIELD_NAME_INSERT_INTO_SESSION;
    fn captcha_not_drawn(%error) [WARN] => keys::framework::middleware::log::CAPTCHA_NOT_DRAWN;
    fn rate_limited(%ip, retry_after) [middleware.rate_limit] => keys::framework::middleware::log::RATE_LIMITED;
    fn csrf_token_not_kept(?error) [middleware.csrf] => keys::framework::csrf::log::KEEP_TOKEN;
    fn csrf_token_dropped() [middleware.csrf] => keys::framework::csrf::log::TOKEN_DROPPED;
    fn csrf_token_not_read(?error) [middleware.csrf] => keys::framework::csrf::log::READ_TOKEN;
    fn csrf_token_new() [middleware.csrf] => keys::framework::csrf::log::TOKEN_NEW;
    fn csrf_token_not_written(?error) [middleware.csrf] => keys::framework::csrf::log::WRITE_TOKEN;
    fn cors_origin_refused(?origin, %method, %path) [middleware.cors] => keys::framework::middleware::log::CORS_ORIGIN_REFUSED;
    fn host_not_allowed(%host) [middleware.host_validation] => keys::framework::middleware::log::HOST_REJECTED_NOT_ALLOWLIST;
    fn host_missing() [middleware.host_validation] => keys::framework::middleware::log::HOST_REJECTED_NO_HOST_HEADER_URI;
    fn https_redirected(%host) [middleware.https] => keys::framework::server::log::HTTPS_REDIRECTED;
    fn open_redirect_blocked(%location) [middleware.open_redirect] => keys::framework::middleware::log::OPEN_REDIRECT_BLOCKED;
    fn csrf_refused(%place, %reason) [middleware.csrf] => keys::framework::csrf::log::REFUSED;
}

#[cfg(feature = "acme")]
messages! {
    fn certificate_requested(domain) [INFO] => keys::framework::server::log::STARTING_ACME_CERTIFICATE_PROVISIONING;
    fn certificate_obtained(domain) [INFO] => keys::framework::server::log::CERTIFICATE_OBTAINED_SUCCESSFULLY;
    fn certificate_unreadable({domain}) [INFO] => keys::framework::server::log::CERTIFICATE_MISSING_UNREADABLE;
    fn certificate_not_pem({domain}) [INFO] => keys::framework::server::log::CERTIFICATE_NOT_VALID_PEM;
    fn certificate_not_x509({domain}) [INFO] => keys::framework::server::log::CERTIFICATE_NOT_VALID_X_509_CERTIFICATE;
    fn certificate_for_another_domain({domain}) [INFO] => keys::framework::server::log::CERTIFICATE_DOES_NOT_COVER_DOMAIN;
    fn certificate_stored(domain) [INFO] => keys::framework::server::log::CERTIFICATE_OBTAINED_STORED;
    fn http_server_stopped(?error) [middleware.https or WARN] => keys::framework::server::log::HTTPS_PORT80_STOPPED;
    fn existing_certificate_loaded(certs_dir) [INFO] => keys::framework::server::log::LOADING_EXISTING_TLS_CERTIFICATE;
    fn first_renewal_failed(%error) [WARN] => keys::framework::server::log::ACME_RENEWAL_FAILED_USING_EXISTING_CERTIFICATE;
    fn renewal_failed(%error) [WARN] => keys::framework::server::log::ACME_RENEWAL_FAILED_KEEPING_CURRENT_CERTIFICATE;
    fn certificate_renewed() [INFO] => keys::framework::server::log::TLS_CERTIFICATE_RENEWED_RELOADED;
    fn renewed_certificate_not_loaded(%error) [WARN] => keys::framework::server::log::RENEWED_CERTIFICATE_NOT_LOADED_KEEPING_CURRENT;
}
