//! The login page.
use serde::Serialize;

/// The sign-in.
#[derive(Serialize)]
pub struct LoginForm {
    pub action: String,
    /// "Back to the site".
    pub site_url: String,
    /// Why the last one failed.
    pub error: Option<String>,
}

/// `admin/login.html`.
#[derive(Serialize)]
pub struct LoginContext {
    pub admin_prefix: String,
    /// The one the project set, else the admin's own: never empty.
    pub site_title: String,
    pub lang: &'static str,
    pub login: LoginForm,
}
