//! The page of one row.
use serde::Serialize;
use serde_json::Value;

use super::{chrome::ResourceRef, rights::GridBox, transfer::TransferChoice};
use crate::admin::router::account::summary::AccountSummary;

/// The rank an account may be given.
#[derive(Serialize)]
pub struct RankForm {
    pub action: String,
    pub object_id: String,
    /// `(value, label)` of the ranks below the viewer's.
    pub choices: Vec<(&'static str, String)>,
    /// The account's rank now.
    pub current: Option<&'static str>,
}

/// The buttons of a row's page.
#[derive(Serialize)]
pub struct DetailActions {
    pub list_url: String,
    pub edit: Option<String>,
    /// On an account, with the right to update it. The gate decides again,
    /// rank rule included.
    pub reset_password: Option<String>,
    /// The rights grid of an admin or of a group, when the viewer may set it.
    pub rights: Option<String>,
    /// On an account the viewer may give a rank to.
    pub rank: Option<RankForm>,
}

/// A column of a row's page.
#[derive(Serialize)]
pub struct DetailField {
    pub key: &'static str,
    pub label: String,
    /// Null when `secret`.
    pub value: Value,
    /// It holds HTML, shown sanitized.
    pub rich: bool,
    /// A password: the page says there is one, never which.
    pub secret: bool,
}

/// What a row's page shows of it.
#[derive(Serialize)]
pub struct DetailSheet {
    pub object_id: String,
    /// The readable columns in their order, the key out.
    pub fields: Vec<DetailField>,
    /// On an account: its rank and groups.
    pub account: Option<AccountSummary>,
}

/// The groups the viewer manages, ticked when the account belongs.
#[derive(Serialize)]
pub struct Memberships {
    pub action: String,
    /// `(group name, its box)`.
    pub groups: Vec<(String, GridBox)>,
}

/// `admin/detail.html`.
#[derive(Serialize)]
pub struct DetailContext {
    pub resource: ResourceRef,
    /// Same as `resource.key`.
    pub resource_key: &'static str,
    /// `"detail"`.
    pub current_page: &'static str,
    /// The row's key, as in the URL.
    pub object_id: String,
    pub actions: DetailActions,
    pub sheet: DetailSheet,
    /// On an account whose groups the viewer manages.
    pub memberships: Option<Memberships>,
    /// On a group waiting for a responsable, or that may be handed over.
    pub transfer: Option<TransferChoice>,
    pub delete_url: Option<String>,
}
