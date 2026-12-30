//! `POST {admin}/{resource}/rank`: gives accounts a rank, through the gate's
//! own operation. A rank is never a form field.
use axum::{
    extract::Path,
    response::{IntoResponse, Redirect},
};

use crate::{
    admin::{
        builder::bulk_form::{BULK_ACTION, BULK_IDS, BulkForm},
        constants::form_names,
        error::AdminResult,
        router::{account::summary::rank_label, admin_env::AdminEnv},
    },
    auth::{
        gate::{GateError, account::rank::set_rank, decision::refusal::RefusalReason},
        permissions::rank::Rank,
        user,
    },
    forms::{traits::runique_form::FormAccess, validation_form::ValidationForm},
    http::request::Request,
    schema::pk_type::Pk,
    translation::{t, tf},
};

/// The rank a form value names; the superuser's is never given.
pub(crate) fn parse_rank(value: &str) -> Option<Rank> {
    match value {
        "member" => Some(Rank::Member),
        "admin" => Some(Rank::Admin),
        "director" => Some(Rank::Director),
        _ => None,
    }
}

/// The ranks `actor` may give, as `(value, label)`, lowest first.
pub(crate) fn rank_choices(actor: Rank) -> Vec<(&'static str, String)> {
    [
        ("member", Rank::Member),
        ("admin", Rank::Admin),
        ("director", Rank::Director),
    ]
    .into_iter()
    .filter(|(_, rank)| actor >= Rank::Director && *rank < actor)
    .map(|(value, rank)| {
        let label = rank_label(rank);
        (value, t(label).into_owned())
    })
    .collect()
}

pub(crate) async fn rank_view(
    Path(resource): Path<String>,
    env: AdminEnv,
    req: Request,
) -> AdminResult {
    let AdminEnv { site, admin, user } = &env;
    let model = env.model(&resource)?;
    if !model.is_account_table() {
        return Err(RefusalReason::NotFound.into());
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
        Some([one]) => admin.paths.detail_of(site, model.key(), &one.to_string()),
        _ => admin.paths.list_of(model.key()),
    };
    let outcome = match (form.is_ok(), ids, to) {
        (true, Some(ids), Some(to)) => set_rank(user, &ids, to, &req.engine.db).await,
        _ => Err(RefusalReason::NoRight.into()),
    };
    match outcome {
        Ok(n) => {
            req.notices
                .success(tf(runique_i18n::keys::admin::rank::info::SUCCESS, &[n]))
                .await
        }
        Err(GateError::Refused(refusal)) => req.notices.error(refusal.message()).await,
        Err(e) => return Err(e.into()),
    }
    Ok(Redirect::to(&back).into_response())
}

#[cfg(test)]
#[path = "tests/rank.rs"]
mod tests;
