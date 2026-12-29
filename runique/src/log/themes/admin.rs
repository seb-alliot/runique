//! Admin panel tracing, per-operation granularity.
#[cfg(feature = "admin")]
use runique_i18n::keys;
use tracing::Level;

#[cfg(feature = "admin")]
use crate::log::messages::messages;

#[cfg(feature = "admin")]
const TARGET: &str = "runique::log::admin";

/// Admin panel tracing.
#[derive(Debug, Clone, Default)]
pub struct AdminTracing {
    /// Auth checks: login, permission gate, write-access guard.
    pub auth: Option<Level>,
    /// Writes through the admin's forms: create, edit, delete, done or refused.
    pub crud: Option<Level>,
    /// List view: page, rows, total, filters and search applied; dashboard counts.
    pub list: Option<Level>,
    /// Bulk actions: done (with the number of rows) or refused.
    pub bulk: Option<Level>,
}

impl AdminTracing {
    /// Creates a config with all admin panel channels disabled.
    pub fn new() -> Self {
        Self::default()
    }
    /// Sets the level for admin auth checks (login, permission gate, write-access guard).
    #[must_use]
    pub fn auth(mut self, level: Level) -> Self {
        self.auth = Some(level);
        self
    }
    /// Sets the level for CRUD handler events (detail, create, edit, delete).
    #[must_use]
    pub fn crud(mut self, level: Level) -> Self {
        self.crud = Some(level);
        self
    }
    /// Sets the level for list-view events (pagination, ordering, column resolution).
    #[must_use]
    pub fn list(mut self, level: Level) -> Self {
        self.list = Some(level);
        self
    }
    /// Sets the level for bulk operations (`group_action`, `group_set`, `bulk_delete`).
    #[must_use]
    pub fn bulk(mut self, level: Level) -> Self {
        self.bulk = Some(level);
        self
    }
    /// Enables every admin panel channel at `Level::DEBUG`.
    pub fn dev(self) -> Self {
        self.auth(Level::DEBUG)
            .crud(Level::DEBUG)
            .list(Level::DEBUG)
            .bulk(Level::DEBUG)
    }
}

#[cfg(feature = "admin")]
messages! {
    fn bulk_done(resource, %action, rows) [admin.bulk] => keys::admin::log::BULK_DONE;
    fn bulk_refused(resource, %action) [admin.bulk] => keys::admin::log::BULK_REFUSED;
    fn write(resource, %outcome) [admin.crud] => keys::admin::log::WRITE;
    fn access(%path, user, ?rank, is_staff, granted) [admin.auth] => keys::admin::log::ADMIN_ACCESS_GATE;
    fn no_admin_access(%user) [admin.auth] => keys::admin::log::ADMIN_REFUSED_NO_ADMIN_ACCESS_SENT;
    fn account_gone(%&user_id) [admin.auth] => keys::admin::log::ADMIN_ACCOUNT_GONE_INACTIVE_SESSION_CLOSED;
    fn account_not_read(%&user_id, %error) [WARN] => keys::framework::auth::log::ADMIN_ACCOUNT_NOT_READ;
    fn declared_route_refused(%user) [admin.auth] => keys::admin::log::DECLARED_ADMIN_ROUTE_REFUSED_NO_ADMIN;
    fn account_groups_write_failed(%error) [ERROR] => keys::admin::log::ACCOUNT_GROUPS_WRITE_FAILED;
    fn reset_link_not_sent_without_mailer() [WARN] => keys::admin::log::ADMIN_LINK_NOT_SENT_MAILER_CONFIGURATION;
    fn reset_link_not_sent(%error) [WARN] => keys::admin::log::ADMIN_RESET_LINK_NOT_SENT;
    fn reset_not_recorded(%error) [ERROR] => keys::admin::log::ADMIN_RESET_TRACE_FAILED;
    fn account_not_created_without_mailer() [WARN] => keys::admin::log::ACCOUNT_NOT_CREATED_MAILER_CONFIGURATION_MISSING;
    fn list(%resource, page, rows, total, filters, search) [admin.list] => keys::admin::log::LIST;
    fn dashboard_counts_failed(?error) [admin.list] => keys::admin::log::DASHBOARD_COUNTS;
    fn group_transfer_failed(%error) [ERROR] => keys::admin::log::GROUP_TRANSFER_FAILED;
    fn account_rights_write_failed(%error) [ERROR] => keys::admin::log::ADMIN_RIGHTS_GRID_WRITE_FAILED;
    fn group_rights_write_failed(%error) [ERROR] => keys::admin::log::GROUP_RIGHTS_GRID_WRITE_FAILED;
}
