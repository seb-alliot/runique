//! Everything that protects a site, by theme: the CSRF token, the security
//! headers, the hosts and proxies trusted, the limits on automated requests, the
//! HTML made safe, passwords and session encryption. Each theme holds its
//! middlewares; their settings are in [`crate::config::server`].
pub mod abuse;
pub mod csrf;
pub mod headers;
pub mod hosts;
pub mod html;
pub mod password;
pub mod session_cipher;

pub use abuse::{anti_bot::*, rate_limit::*};
pub use csrf::{
    CsrfContext, CsrfToken, CsrfTokenFunction, csrf_middleware, generation_token,
    generation_user_token, mask_csrf_token, unmask_csrf_token,
};
pub use headers::{csp_nonce::*, security_headers::*};
pub use hosts::{https_redirect::*, open_redirect::*, trusted_proxies::*};
pub use password::*;
