//! What every admin page needs: the site, the admin's state, the signed-in
//! account; the model it is about, and its rendering.
use std::sync::Arc;

use axum::{
    Extension, RequestPartsExt,
    extract::{FromRequestParts, rejection::ExtensionRejection},
    http::request::Parts,
    response::{IntoResponse, Redirect, Response},
};
use serde::Serialize;

use super::{
    AdminState,
    context::{Crumb, insert_page_fields, put_crumbs},
    page_context::insert_shared_context,
};
use crate::{
    admin::{
        AdminSite,
        builder::registered::RegisteredModel,
        error::{AdminError, AdminResult},
        template::Page,
        translation::insert_admin_messages,
    },
    auth::user::current_user::CurrentUser,
    http::Request,
    translation::t,
};

/// Put in the request by the layers of `build_admin_router`.
pub(crate) struct AdminEnv {
    pub site: Arc<AdminSite>,
    pub admin: Arc<AdminState>,
    pub user: CurrentUser,
}

impl<S: Send + Sync> FromRequestParts<S> for AdminEnv {
    type Rejection = ExtensionRejection;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        let Extension(site) = parts.extract().await?;
        let Extension(admin) = parts.extract().await?;
        let Extension(user) = parts.extract().await?;
        Ok(Self { site, admin, user })
    }
}

impl AdminEnv {
    /// The model `resource` names in the URL.
    pub(super) fn model(&self, resource: &str) -> Result<&dyn RegisteredModel, AdminError> {
        self.site
            .model(resource)
            .ok_or_else(|| AdminError::unknown_resource(resource))
    }

    /// Fills the context of `page`: what every page shares, its messages, its
    /// `crumbs` and its `fields`. `key` is the model it is about, empty when it
    /// is about none.
    pub(super) fn fill<T: Serialize>(
        &self,
        req: &mut Request,
        page: Page,
        key: &str,
        crumbs: &[Crumb],
        fields: &T,
    ) -> Result<(), AdminError> {
        insert_shared_context(req, &self.admin, &self.site, &self.user, key, page);
        for section in page.message_sections().iter().filter(|s| **s != "base") {
            insert_admin_messages(&mut req.context, section);
        }
        put_crumbs(req, crumbs);
        insert_page_fields(req, fields)?;
        Ok(())
    }

    /// `page`, filled then rendered with its own template.
    pub(super) fn render<T: Serialize>(
        &self,
        mut req: Request,
        page: Page,
        key: &str,
        crumbs: &[Crumb],
        fields: &T,
    ) -> AdminResult {
        self.fill(&mut req, page, key, crumbs, fields)?;
        Ok(req.render(page.template())?)
    }
}

/// Back to `page`, with what became of the change sent from it: saved, or the
/// message that says why not.
pub(super) async fn back_with_outcome(
    req: &Request,
    saved: Result<(), String>,
    page: &str,
) -> Response {
    match saved {
        Ok(()) => {
            req.notices
                .success(t(runique_i18n::keys::admin::edit::info::SUCCESS))
                .await
        }
        Err(message) => req.notices.error(message).await,
    }
    Redirect::to(page).into_response()
}
