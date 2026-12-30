//! `GET/POST {admin}/{resource}/create`: a new row's form, written through the gate.
use axum::{
    extract::Path,
    response::{IntoResponse, Redirect},
};

use crate::{
    admin::{
        builder::registered::FormOutcome,
        error::AdminResult,
        router::{
            account::reset_password::{AccountLink, send_account_link},
            admin_env::AdminEnv,
            context::{CreateContext, Crumb, FormTexts, ResourceRef},
        },
        template::Page,
    },
    auth::user::BuiltinUserEntity,
    http::request::Request,
    mailer::mailer_configured,
    translation::t,
};

pub(crate) async fn create_view(
    Path(resource): Path<String>,
    env: AdminEnv,
    req: Request,
) -> AdminResult {
    let AdminEnv { admin, user, .. } = &env;
    let model = env.model(&resource)?;
    let key = model.key();
    let list = admin.paths.list_of(key);
    // The staff never holds a password: a created account is opened by the
    // link mailed to its owner. Without a complete mailer configuration that
    // link can't leave, so no account is created at all.
    if model.is_account_table() && !mailer_configured() {
        crate::log::admin::account_not_created_without_mailer();
        req.notices
            .error(t(
                runique_i18n::keys::admin::reset_password::error::NO_MAILER,
            ))
            .await;
        return Ok(Redirect::to(&list).into_response());
    }
    let form = match model.create(&req, user).await {
        Ok(FormOutcome::Show(form)) => form,
        Ok(FormOutcome::Saved(account_email)) => {
            req.notices
                .success(t(runique_i18n::keys::admin::create::info::SUCCESS))
                .await;
            // A created account: its owner gets the link to choose a password.
            if let Some(email) = account_email {
                let account = BuiltinUserEntity::find_by_email(&req.engine.db, &email).await;
                let sent = match account {
                    Some(account) => {
                        send_account_link(&req, admin, account.id, AccountLink::Welcome).await
                    }
                    None => Err(
                        t(runique_i18n::keys::admin::reset_password::error::UNAVAILABLE)
                            .into_owned(),
                    ),
                };
                match sent {
                    Ok(_) => {
                        req.notices
                            .success(t(runique_i18n::keys::admin::user_created::info::EMAIL_SENT))
                            .await
                    }
                    Err(message) => req.notices.warning(message).await,
                }
            }
            return Ok(Redirect::to(&list).into_response());
        }
        Err(error) => return Err(error),
    };

    let crumbs = [
        Crumb::link(model.title(), &list),
        Crumb::here(t(runique_i18n::keys::admin::create::label::BREADCRUMB)),
    ];
    env.render(
        req,
        Page::Create,
        key,
        &crumbs,
        &CreateContext {
            resource: ResourceRef::new(key, model.title()),
            resource_key: key,
            list_url: list.clone(),
            current_page: "create",
            form_fields: form,
            texts: FormTexts {
                form_action: admin.paths.create_of(key),
                cancel_url: list,
                cancel_label: t(runique_i18n::keys::admin::create::label::BTN_CANCEL).into_owned(),
                submit_label: t(runique_i18n::keys::admin::create::label::BTN_SUBMIT).into_owned(),
                no_fields_label: t(runique_i18n::keys::admin::create::label::NO_FIELDS)
                    .into_owned(),
            },
        },
    )
}
