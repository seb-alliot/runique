//! `POST {admin}/{resource}/rank`: gives accounts a rank, through the gate's
//! own operation. A rank is never a form field.
use std::sync::Arc;

use axum::{
    Extension,
    extract::Path,
    response::{IntoResponse, Redirect, Response},
};
use sea_orm::DbErr;

use crate::{
    admin::{
        builder::{
            bulk_form::{BULK_ACTION, BULK_IDS, BulkForm},
            registered::AdminError,
            site::AdminSite,
        },
        constants::form_names,
        router::{account::summary::rank_label, failure, routes::AdminState, unknown_resource},
    },
    auth::{
        current_user::CurrentUser,
        gate::{Refusal, rank::set_rank, refusal::RefusalReason},
        permissions::rank::Rang,
        user,
    },
    forms::{traits::runique_form::FormAccess, validation_form::ValidationForm},
    http::request::Request,
    schema::pk::Pk,
    translation::{t, tf},
    utils::aliases::AppResult,
};

/// The rank a form value names; the superuser's is never given.
pub(crate) fn parse_rank(value: &str) -> Option<Rang> {
    match value {
        "lambda" => Some(Rang::Lambda),
        "admin" => Some(Rang::Admin),
        "dirigeant" => Some(Rang::Dirigeant),
        _ => None,
    }
}

/// The ranks `actor` may give, as `(value, label)`, lowest first.
pub(crate) fn rank_choices(actor: Rang) -> Vec<(&'static str, String)> {
    [
        ("lambda", Rang::Lambda),
        ("admin", Rang::Admin),
        ("dirigeant", Rang::Dirigeant),
    ]
    .into_iter()
    .filter(|(_, rang)| actor >= Rang::Dirigeant && *rang < actor)
    .map(|(value, rang)| {
        let label = rank_label(rang);
        (value, t(label).into_owned())
    })
    .collect()
}

pub(crate) async fn rank_view(
    Path(resource): Path<String>,
    Extension(site): Extension<Arc<AdminSite>>,
    Extension(admin): Extension<Arc<AdminState>>,
    Extension(user): Extension<CurrentUser>,
    req: Request,
) -> AppResult<Response> {
    let Some(model) = site.model(&resource) else {
        return unknown_resource(&resource);
    };
    if !model.is_account_table() {
        let not_found = AdminError::Refused(Refusal::new(RefusalReason::NotFound));
        return failure(not_found, &req, &admin).await;
    }
    let form = req.form::<BulkForm<user::Entity>>(form_names::RANK);
    let form = ValidationForm::try_form(form, &req).await;
    let value = |name: &str| match &form {
        Ok(form) => form
            .forms()
            .fields()
            .get(name)
            .map(|f| f.value().to_string())
            .unwrap_or_default(),
        Err(_) => String::new(),
    };
    let ids: Option<Vec<Pk>> = value(BULK_IDS)
        .split(',')
        .filter(|id| !id.trim().is_empty())
        .map(|id| id.trim().parse::<Pk>().ok())
        .collect();
    let to = parse_rank(&value(BULK_ACTION));

    let back = match ids.as_deref() {
        Some([one]) => admin.paths.detail_of(&site, model.key(), &one.to_string()),
        _ => admin.paths.list_of(model.key()),
    };
    let outcome = match (form.is_ok(), ids, to) {
        (true, Some(ids), Some(to)) => set_rank(&user, &ids, to, &req.engine.db).await,
        _ => Err(DbErr::Custom(
            Refusal::new(RefusalReason::NoRight).message(),
        )),
    };
    match outcome {
        Ok(n) => {
            req.notices
                .success(tf(runique_i18n::keys::admin::rank::info::SUCCESS, &[n]))
                .await
        }
        Err(DbErr::Custom(message)) => req.notices.error(message).await,
        Err(e) => return failure(AdminError::Db(e), &req, &admin).await,
    }
    Ok(Redirect::to(&back).into_response())
}

#[cfg(test)]
mod tests {
    use super::{parse_rank, rank_choices};
    use crate::{
        admin::router::account::summary::rank_label, auth::permissions::rank::Rang, translation::t,
    };

    #[test]
    fn a_form_value_names_a_rank_except_the_superuser() {
        assert_eq!(parse_rank("lambda"), Some(Rang::Lambda));
        assert_eq!(parse_rank("admin"), Some(Rang::Admin));
        assert_eq!(parse_rank("dirigeant"), Some(Rang::Dirigeant));
        for refused in ["superuser", "", "Lambda", "ADMIN", "lambda ", "xyzzy"] {
            assert_eq!(parse_rank(refused), None, "{refused:?}");
        }
    }

    fn offered(actor: Rang) -> Vec<(&'static str, String)> {
        rank_choices(actor)
    }

    fn label(rang: Rang) -> String {
        t(rank_label(rang)).into_owned()
    }

    #[test]
    fn a_rank_is_offered_only_below_the_actor_and_from_the_dirigeant_up() {
        assert!(offered(Rang::Lambda).is_empty());
        assert!(offered(Rang::Admin).is_empty(), "an admin gives no rank");
        assert_eq!(
            offered(Rang::Dirigeant),
            [
                ("lambda", label(Rang::Lambda)),
                ("admin", label(Rang::Admin))
            ]
        );
        assert_eq!(
            offered(Rang::Superuser),
            [
                ("lambda", label(Rang::Lambda)),
                ("admin", label(Rang::Admin)),
                ("dirigeant", label(Rang::Dirigeant)),
            ]
        );
    }

    #[test]
    fn each_offered_rank_has_its_own_non_empty_label() {
        let choices = offered(Rang::Superuser);
        for (value, text) in &choices {
            assert!(!text.is_empty(), "{value}");
            assert_ne!(text, "xyzzy");
        }
        assert_ne!(choices[0].1, choices[1].1);
        assert_ne!(choices[1].1, choices[2].1);
    }
}
