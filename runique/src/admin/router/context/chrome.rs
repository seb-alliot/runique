//! What surrounds every page: menu, breadcrumb, links.
use axum::http::StatusCode;
use serde::Serialize;
use tera::Context;

use crate::{
    aliases::AppResult,
    errors::{AppError, ErrorContext},
    http::Request,
};

/// The model a page is about.
#[derive(Serialize)]
pub struct ResourceRef {
    /// Its key, the `{resource}` of the URL.
    pub key: &'static str,
    /// Its name in the admin.
    pub title: String,
}

impl ResourceRef {
    pub(crate) fn new(key: &'static str, title: String) -> Self {
        Self { key, title }
    }
}

/// What surrounds every page: the side menu, the top bar, the site's identity.
#[derive(Serialize)]
pub struct Chrome {
    pub admin_prefix: String,
    /// The one the project set, else the admin's own: never empty.
    pub site_title: String,
    pub nav: NavLinks,
    /// The menu's models, the account's rights applied.
    pub resources: Vec<NavResource>,
    /// The key of the page's model, empty when it is about none.
    pub current_resource: String,
    /// Empty until the page gives its own.
    pub current_page: &'static str,
    /// Empty until the page gives its own.
    pub crumbs: Vec<Crumb>,
}

impl Chrome {
    /// Adds it to a page's context.
    pub(crate) fn insert_into(&self, context: &mut Context) {
        let Self {
            admin_prefix,
            site_title,
            nav,
            resources,
            current_resource,
            current_page,
            crumbs,
        } = self;
        context.insert("admin_prefix", admin_prefix);
        context.insert("site_title", site_title);
        context.insert("nav", nav);
        context.insert("resources", resources);
        context.insert("current_resource", current_resource);
        context.insert("current_page", current_page);
        context.insert("crumbs", crumbs);
    }
}

/// A model in the side menu.
#[derive(Serialize)]
pub struct NavResource {
    pub key: String,
    pub title: String,
    pub list_url: String,
}

/// A step of the path to a page, in the top bar.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct Crumb {
    pub label: String,
    /// `None`: the page itself.
    pub href: Option<String>,
}

impl Crumb {
    /// A page above this one.
    pub(crate) fn link(label: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: Some(href.into()),
        }
    }

    /// The page itself, last.
    pub(crate) fn here(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: None,
        }
    }
}

/// The menu's links, on every page (`nav`).
#[derive(Serialize)]
pub struct NavLinks {
    pub dashboard: String,
    /// The history, when the account reads one.
    pub history: Option<String>,
    /// Where the sign-out form posts.
    pub logout: String,
    /// "Back to the site".
    pub site: String,
}

/// A list's own links.
#[derive(Serialize)]
pub struct ResourceLinks {
    pub list: String,
    pub create: Option<String>,
    /// Where the grouped actions' bar posts, when it offers any.
    pub bulk: Option<String>,
    /// On the groups' list, the shortcut to their rights, when the account
    /// may set one.
    pub rights: Option<String>,
}

/// A row's links: its list menu, its detail page's buttons.
#[derive(Serialize)]
pub struct RowLinks {
    /// The row's page: the route the developer declared to replace it, if any.
    pub detail: String,
    pub edit: Option<String>,
    pub delete: Option<String>,
}

/// Adds `page`'s fields to the request's template context.
pub(crate) fn insert_page_fields<T: Serialize>(req: &mut Request, page: &T) -> AppResult<()> {
    let context = Context::from_serialize(page).map_err(|e| {
        Box::new(AppError::new(ErrorContext::generic(
            StatusCode::INTERNAL_SERVER_ERROR,
            &crate::translation::tf(runique_i18n::keys::admin::common::error::PAGE_CONTEXT, &[e]),
        )))
    })?;
    req.context.extend(context);
    Ok(())
}

/// The path to the page, the page itself last.
pub(crate) fn put_crumbs(req: &mut Request, crumbs: &[Crumb]) {
    req.context.insert("crumbs", crumbs);
}
