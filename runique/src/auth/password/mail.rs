//! The reset link, sent by email, and the built-in messages.
use sea_orm::DbErr;
use serde::Serialize;
use tera::Context;

use super::config::ResetLinkConfig;
use crate::{
    aliases::AEngine,
    auth::{reset_token::generate, user::Model},
    macros::context::insert_fields,
    mailer::{Email, mailer_configured},
    schema::pk_type::copy_pk,
    translation::tf,
};

/// The email carrying the link.
pub enum ResetMail {
    /// `name`, rendered with `username`, `reset_url` and `texts`.
    Template {
        name: String,
        subject: String,
        texts: Vec<(&'static str, String)>,
    },
    /// The built-in body, `reset.email_body`.
    Builtin { subject: String },
}

/// What the email's template reads besides its texts.
#[derive(Serialize)]
pub(crate) struct ResetMailContext<'a> {
    pub(crate) username: &'a str,
    pub(crate) reset_url: &'a str,
}

/// Why no link went out.
#[derive(Debug)]
pub enum ResetLinkError {
    /// The staff blocked the account: activated once, inactive now.
    Blocked,
    /// No mailer: the link could only be shown, and never to the staff.
    NoMailer,
    Token(DbErr),
    Render(String),
    Send(String),
}

impl std::fmt::Display for ResetLinkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Blocked => f.write_str(&crate::translation::t(
                runique_i18n::keys::framework::reset::error::LINK_ACCOUNT_BLOCKED,
            )),
            Self::NoMailer => f.write_str(&crate::translation::t(
                runique_i18n::keys::framework::reset::error::LINK_NO_MAILER,
            )),
            Self::Token(e) => f.write_str(&crate::translation::tf(
                runique_i18n::keys::framework::reset::error::LINK_TOKEN_FAILED,
                &[e],
            )),
            Self::Render(e) => f.write_str(&crate::translation::tf(
                runique_i18n::keys::framework::reset::error::LINK_RENDER_FAILED,
                &[e],
            )),
            Self::Send(e) => f.write_str(&crate::translation::tf(
                runique_i18n::keys::framework::reset::error::LINK_SEND_FAILED,
                &[e],
            )),
        }
    }
}

/// Whether `account` may get a reset link: not one the staff blocked
/// (activated once, inactive now). Its owner hears of the block otherwise.
#[must_use]
pub fn may_receive_reset_link(account: &Model) -> bool {
    account.activated_at.is_none() || account.is_active
}

/// Mails `account`'s owner the link to choose a password: a fresh token valid
/// `link.token_ttl`, to `{host}{reset_route}/{token}`. The one place a reset
/// link is made, for the site's page and the admin alike. The email is never
/// put in the URL; the form checks it against the account bound to the token.
///
/// It waits for the send. The site's page runs it in the background along
/// with the account's lookup, so neither its answer nor its timing tells
/// whether an account exists; the admin waits, to tell the staff.
pub async fn send_reset_link(
    engine: &AEngine,
    host: &str,
    link: &ResetLinkConfig,
    account: &Model,
    mail: ResetMail,
) -> Result<(), ResetLinkError> {
    if !may_receive_reset_link(account) {
        return Err(ResetLinkError::Blocked);
    }
    if !mailer_configured() {
        return Err(ResetLinkError::NoMailer);
    }
    let token = generate(&engine.db, copy_pk(&account.id), link.token_ttl)
        .await
        .map_err(ResetLinkError::Token)?;
    let reset_url = format!(
        "{}/{}/{token}",
        host.trim_end_matches('/'),
        link.reset_route.trim_matches('/')
    );
    let email = Email::new().to(account.email.clone());
    let email = match mail {
        ResetMail::Template {
            name,
            subject,
            texts,
        } => {
            let mut ctx = Context::new();
            insert_fields(
                &mut ctx,
                &ResetMailContext {
                    username: &account.username,
                    reset_url: &reset_url,
                },
            );
            for (key, text) in texts {
                ctx.insert(key, &text);
            }
            email
                .subject(subject)
                .template(&engine.tera, &name, ctx)
                .map_err(ResetLinkError::Render)?
        }
        ResetMail::Builtin { subject } => email.subject(subject).html(builtin_reset_body(
            &account.username,
            link.minutes(),
            &reset_url,
        )),
    };
    email.send().await.map_err(ResetLinkError::Send)
}

#[cfg(test)]
#[path = "tests/reset_link_tests.rs"]
mod reset_link_tests;

/// A value going into the HTML of a built-in email: that HTML is assembled from
/// a translation, not rendered by Tera, so nothing escapes it on the way. `{` is
/// escaped too: `tf` fills the next placeholder at the first `{}` it meets.
fn email_text(value: &str) -> String {
    html_escape::encode_text(value).replace('{', "&#123;")
}

/// The built-in reset email: the account's name, then the link.
fn builtin_reset_body(username: &str, minutes: impl std::fmt::Display, url: &str) -> String {
    tf(
        runique_i18n::keys::framework::reset::label::EMAIL_BODY,
        &[
            email_text(username),
            minutes.to_string(),
            html_escape::encode_double_quoted_attribute(url).replace('{', "&#123;"),
            email_text(url),
        ],
    )
}

/// The built-in email of a blocked account asking for a reset.
pub(super) fn builtin_blocked_body(username: &str) -> String {
    tf(
        runique_i18n::keys::framework::reset::label::BLOCKED_BODY,
        &[email_text(username)],
    )
}

#[cfg(test)]
#[path = "tests/builtin_email_tests.rs"]
mod builtin_email_tests;
