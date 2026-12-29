//! The create and edit pages.
use serde::Serialize;
use serde_json::Value;

use super::chrome::ResourceRef;

/// What the block of the form reads, the same on every form page.
#[derive(Serialize)]
pub struct FormTexts {
    /// Where the form posts.
    pub form_action: String,
    /// Where "cancel" leads: the row on edit, the list on create.
    pub cancel_url: String,
    pub cancel_label: String,
    pub submit_label: String,
    /// Shown when the form has no field.
    pub no_fields_label: String,
}

/// `admin/edit.html`.
#[derive(Serialize)]
pub struct EditContext {
    pub resource: ResourceRef,
    /// Same as `resource.key`.
    pub resource_key: &'static str,
    /// `"edit"`.
    pub current_page: &'static str,
    pub list_url: String,
    /// The row's key, as in the URL.
    pub object_id: String,
    /// The form: `html` (its fields, CSRF and form name included), `errors`,
    /// `form_errors`, `fields`.
    pub form_fields: Value,
    #[serde(flatten)]
    pub texts: FormTexts,
}

/// `admin/create.html`.
#[derive(Serialize)]
pub struct CreateContext {
    pub resource: ResourceRef,
    /// Same as `resource.key`.
    pub resource_key: &'static str,
    /// `"create"`.
    pub current_page: &'static str,
    pub list_url: String,
    /// The form: `html` (its fields, CSRF and form name included), `errors`,
    /// `form_errors`, `fields`.
    pub form_fields: Value,
    #[serde(flatten)]
    pub texts: FormTexts,
}
