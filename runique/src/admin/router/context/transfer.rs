//! Handing a group over to another admin.
use serde::Serialize;

use super::chrome::ResourceRef;

/// The responsable of a group.
#[derive(Serialize)]
pub struct TransferChoice {
    /// Who took the group back after a departure.
    pub taken_by: Option<String>,
    /// The transfer page, when the viewer may hand the group over.
    pub action: Option<String>,
    /// `(id, username)` of the accounts it may be handed to.
    pub receivers: Vec<(String, String)>,
}

/// `admin/transfer.html`: what handing a group over does, and its form.
#[derive(Serialize)]
pub struct TransferContext {
    pub resource: ResourceRef,
    /// `"transfer"`.
    pub current_page: &'static str,
    pub list_url: String,
    pub detail_url: String,
    /// Where the confirmation posts.
    pub form_action: String,
    /// The group's name.
    pub group: String,
    /// Its responsable now, and the receiver.
    pub from: String,
    pub to: String,
    pub to_id: String,
    /// The rights at stake: kept, the receiver gets them; not kept, the
    /// members lose them. Empty when the receiver covers the whole group.
    pub lines: Vec<TransferLine>,
    /// The same lines as the gate compares them, sent back with the
    /// confirmation.
    pub shown: String,
}

/// One right at stake in a transfer.
#[derive(Serialize)]
pub struct TransferLine {
    /// Its box.
    pub name: String,
    pub table: String,
    pub right: String,
    /// Ticked at first.
    pub kept: bool,
    /// False for a full right on the groups: lost, never given to an admin.
    pub keepable: bool,
}
