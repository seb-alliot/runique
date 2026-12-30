//! Admin panel tracing, per-operation granularity.
#[cfg(feature = "admin")]
use runique_i18n::keys;

use super::channels::channels;
#[cfg(feature = "admin")]
use crate::log::messages::messages;

#[cfg(feature = "admin")]
const TARGET: &str = "runique::log::admin";

channels! {
    /// Admin panel tracing.
    AdminTracing {
        /// Auth checks: login, permission gate, write-access guard.
        auth: Chatty,
        /// Writes through the admin's forms: create, edit, delete, done or refused.
        crud: Useful,
        /// List view: page, rows, total, filters and search applied; dashboard counts.
        list: Chatty,
        /// Bulk actions: done (with the number of rows) or refused.
        bulk: Useful,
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
