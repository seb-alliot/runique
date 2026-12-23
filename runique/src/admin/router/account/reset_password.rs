//! `POST {admin}/{resource}/{id}/reset-password`: sends an account's owner a
//! link to choose a new password. The staff never sees it, nor any password.
use std::sync::Arc;

use axum::{
    Extension,
    extract::Path,
    response::{IntoResponse, Redirect, Response},
};

use crate::{
    admin::{
        builder::site::AdminSite,
        router::{failure, routes::AdminState, unknown_resource},
    },
    auth::{
        current_user::CurrentUser,
        history::{ActionLog, log_action},
        password::{ResetMail, send_reset_link},
        user::BuiltinUserEntity,
    },
    component::{ComponentKey, admin::Component},
    http::request::Request,
    mailer::mailer_configured,
    schema::pk::Pk,
    translation::{current_lang, t, tf},
    utils::aliases::AppResult,
};

/// Which email carries the link.
#[derive(Clone, Copy)]
pub(crate) enum AccountLink {
    /// "Reset your password", from the account's page.
    Reset,
    /// "Choose your password", to an account the staff just created.
    Welcome,
}

impl AccountLink {
    pub(crate) const ALL: [Self; 2] = [Self::Reset, Self::Welcome];

    pub(crate) fn template(self) -> &'static str {
        match self {
            Self::Reset => "admin/reset_password_email.html",
            Self::Welcome => "admin/user_created_email.html",
        }
    }

    /// The component that makes the whole of it.
    pub(crate) fn component(self) -> &'static str {
        match self {
            Self::Reset => Component::EmailReset.name(),
            Self::Welcome => Component::EmailWelcome.name(),
        }
    }

    fn subject(self) -> &'static str {
        match self {
            Self::Reset => runique_i18n::keys::admin::reset_password::label::EMAIL_SUBJECT,
            Self::Welcome => runique_i18n::keys::admin::user_created::label::EMAIL_SUBJECT,
        }
    }

    /// The template's `t_*` texts, the link's lifetime in `minutes` filled in.
    pub(crate) fn texts(self, minutes: u64) -> Vec<(&'static str, String)> {
        let text = |key: &str| t(key).into_owned();
        let minutes = [minutes.to_string()];
        // The language the mail is written in, for its `<html lang>`.
        let lang = ("lang", current_lang().code().to_string());
        match self {
            Self::Reset => {
                use runique_i18n::keys::admin::reset_password::label;
                vec![
                    lang,
                    ("t_title", text(label::EMAIL_TITLE)),
                    ("t_greeting", text(label::EMAIL_GREETING)),
                    ("t_body", tf(label::EMAIL_BODY, &minutes)),
                    ("t_btn", text(label::EMAIL_BTN)),
                    ("t_note", text(label::EMAIL_IGNORE)),
                ]
            }
            Self::Welcome => {
                use runique_i18n::keys::admin::user_created::label;
                let button = text(label::EMAIL_BTN);
                vec![
                    lang,
                    ("t_title", button.clone()),
                    ("t_greeting", text(label::EMAIL_GREETING)),
                    ("t_body", text(label::EMAIL_BODY)),
                    ("t_btn", button),
                    ("t_note", tf(label::EMAIL_VALIDITY, &minutes)),
                ]
            }
        }
    }
}

/// Mails `account_id`'s owner the link to the reset page, through the one
/// function that makes reset links, then gives the account's username; the
/// one message the staff sees when it can't, whatever the reason (traced).
pub(crate) async fn send_account_link(
    req: &Request,
    admin: &AdminState,
    account_id: Pk,
    kind: AccountLink,
) -> Result<String, String> {
    let unavailable =
        || t(runique_i18n::keys::admin::reset_password::error::UNAVAILABLE).into_owned();
    // Asked before anything else: no token is written for a link that can't leave.
    if !mailer_configured() {
        tracing::warn!(
            "{}",
            crate::translation::t(
                runique_i18n::keys::admin::log::ADMIN_LINK_NOT_SENT_MAILER_CONFIGURATION
            )
        );
        return Err(t(runique_i18n::keys::admin::reset_password::error::NO_MAILER).into_owned());
    }
    let Some(account) = BuiltinUserEntity::find_by_id(&req.engine.db, account_id).await else {
        return Err(unavailable());
    };
    // No public URL or no reset page: the link could only be shown to the
    // staff, who must never hold it.
    let (Some(host), Some(link)) = (req.public_url(), admin.config.reset_link.as_ref()) else {
        return Err(unavailable());
    };
    let mail = ResetMail::Template {
        name: kind.template().to_string(),
        subject: t(kind.subject()).to_string(),
        texts: kind.texts(link.minutes()),
    };
    match send_reset_link(&req.engine, &host, link, &account, mail).await {
        Ok(()) => Ok(account.username),
        Err(e) => {
            tracing::warn!(error = %e, "{}", crate::translation::t(runique_i18n::keys::admin::log::ADMIN_RESET_LINK_NOT_SENT));
            Err(unavailable())
        }
    }
}

pub(crate) async fn reset_password_view(
    Path((resource, id)): Path<(String, String)>,
    Extension(site): Extension<Arc<AdminSite>>,
    Extension(admin): Extension<Arc<AdminState>>,
    Extension(user): Extension<CurrentUser>,
    req: Request,
) -> AppResult<Response> {
    let Some(model) = site.model(&resource) else {
        return unknown_resource(&resource);
    };
    let detail = admin.paths.detail_of(&site, model.key(), &id);
    let account = match model.reset_password(&req, &user, &id).await {
        Ok(Some(account)) => account,
        Ok(None) => {
            req.notices
                .error(t(
                    runique_i18n::keys::framework::csrf::error::INVALID_OR_MISSING,
                ))
                .await;
            return Ok(Redirect::to(&detail).into_response());
        }
        Err(error) => return failure(error, &req, &admin).await,
    };
    match send_account_link(&req, &admin, account, AccountLink::Reset).await {
        Ok(username) => {
            // The action is traced like a write: who sent a link to whom,
            // the account known by its username as in every other entry.
            if let Err(e) = log_action(
                &req.engine.db,
                ActionLog {
                    user_id: user.id,
                    username: &user.username,
                    resource_key: model.key(),
                    object_pk: &id,
                    object_repr: &username,
                    action: "reset_password",
                    summary: None,
                    batch_id: None,
                },
            )
            .await
            {
                tracing::error!(error = %e, "{}", crate::translation::t(runique_i18n::keys::admin::log::ADMIN_RESET_TRACE_FAILED));
            }
            req.notices
                .success(t(
                    runique_i18n::keys::admin::reset_password::info::SUCCESS_EMAIL,
                ))
                .await;
        }
        Err(message) => req.notices.error(message).await,
    }
    Ok(Redirect::to(&detail).into_response())
}

#[cfg(test)]
mod tests {
    use super::AccountLink;

    #[test]
    fn each_mail_has_its_own_subject() {
        let reset = AccountLink::Reset.subject();
        let welcome = AccountLink::Welcome.subject();
        assert_eq!(
            reset,
            runique_i18n::keys::admin::reset_password::label::EMAIL_SUBJECT
        );
        assert_eq!(
            welcome,
            runique_i18n::keys::admin::user_created::label::EMAIL_SUBJECT
        );
        assert_ne!(reset, welcome);
        assert!(!crate::translation::t(reset).is_empty());
        assert!(!crate::translation::t(welcome).is_empty());
    }

    /// Every text the mail's component asks for, the user and the link aside.
    #[test]
    fn each_mail_has_every_text_of_its_component() {
        for link in AccountLink::ALL {
            let texts = link.texts(60);
            for name in ["lang", "t_title", "t_greeting", "t_body", "t_btn", "t_note"] {
                assert!(
                    texts
                        .iter()
                        .any(|(key, text)| *key == name && !text.is_empty()),
                    "{name}"
                );
            }
        }
    }
}
