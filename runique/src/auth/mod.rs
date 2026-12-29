//! Authentication: session, guards, permissions, password reset.
pub mod constants;
pub mod gate;
pub mod history;
pub mod login_guard;
pub mod login_required;
pub mod model_meta;
pub mod password;
pub mod permissions;
pub mod reset_token;
pub mod session;
pub mod user;

pub use login_guard::LoginGuard;
pub use model_meta::ModelMeta;
pub use password::{
    ExtraContextFn, ForgotPasswordForm, PasswordResetConfig, PasswordResetForm,
    PasswordResetStaging, handle_forgot_password, handle_password_reset,
};
pub use permissions::{Groupe, Permission, pull_groupes_db, rank::Rang};
pub use session::{
    ExclusiveLogin, LoginError, is_authenticated, login, logout, protect_session, unprotect_session,
};
pub use user::current_user::CurrentUser;
pub use user::forms::LoginAdmin;
pub use user::{BuiltinUserEntity, authenticate_admin, authenticate_user};
