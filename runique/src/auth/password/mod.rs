//! Built-in password reset flow: forgot + reset via email token.
mod config;
mod forms;
mod handlers;
mod mail;
pub use config::{ExtraContextFn, PasswordResetConfig, PasswordResetStaging, ResetLinkConfig};
pub use forms::{ForgotPasswordForm, PasswordResetForm};
pub use handlers::{
    build_reset_router, build_router, handle_forgot_password, handle_password_reset,
};
#[cfg(feature = "admin")]
pub(crate) use mail::ResetMailContext;
pub use mail::{ResetLinkError, ResetMail, may_receive_reset_link, send_reset_link};
