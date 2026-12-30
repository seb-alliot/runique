//! The messages of the admin's built-in templates.
use crate::macros::template::message_keys::message_keys;

message_keys! {
    /// The messages of the built-in admin templates, grouped by section: the
    /// template variable, then the key of the message.
    /// [`insert_admin_messages`](crate::admin::translation::insert_admin_messages) filters
    /// this list by the `admin.<section>.` prefix of the key and injects each match
    /// into the Tera context under its variable.
    ///
    /// The variable is what a template reads, overridden ones included: it stays
    /// the same when a key is renamed.
    pub const ADMIN_MESSAGE_KEYS = admin {
        login::label {
            "admin_login_title" => TITLE,
            "admin_login_subtitle" => SUBTITLE,
            "admin_login_label_username" => LABEL_USERNAME,
            "admin_login_label_password" => LABEL_PASSWORD,
            "admin_login_btn_submit" => BTN_SUBMIT,
            "admin_login_back_to_site" => BACK_TO_SITE,
        }
        login::error {
            "admin_login_error_session" => SESSION,
            "admin_login_error_credentials" => CREDENTIALS,
            "admin_login_error_locked" => LOCKED,
        }
        logout::info {
            "admin_logout_success" => SUCCESS,
        }
        access::error {
            "admin_access_insufficient_rights" => INSUFFICIENT_RIGHTS,
        }
        dashboard::label {
            "admin_dashboard_subtitle" => SUBTITLE,
            "admin_dashboard_card_resources" => CARD_RESOURCES,
            "admin_dashboard_th_resource" => TH_RESOURCE,
            "admin_dashboard_th_key" => TH_KEY,
            "admin_dashboard_th_permissions" => TH_PERMISSIONS,
            "admin_dashboard_th_actions" => TH_ACTIONS,
            "admin_dashboard_btn_list" => BTN_LIST,
            "admin_dashboard_btn_create" => BTN_CREATE,
            "admin_dashboard_see_list" => SEE_LIST,
            "admin_dashboard_empty_title" => EMPTY_TITLE,
            "admin_dashboard_empty_desc" => EMPTY_DESC,
            "admin_dashboard_kpi_resources" => KPI_RESOURCES,
            "admin_dashboard_kpi_entries" => KPI_ENTRIES,
            "admin_dashboard_kpi_largest" => KPI_LARGEST,
            "admin_dashboard_th_count" => TH_COUNT,
            "admin_dashboard_my_groups_title" => MY_GROUPS_TITLE,
            "admin_dashboard_my_groups_staff" => MY_GROUPS_STAFF,
            "admin_dashboard_my_groups_none" => MY_GROUPS_NONE,
        }
        list::label {
            "admin_list_entries_count_one" => ENTRIES_COUNT_ONE,
            "admin_list_entries_count_many" => ENTRIES_COUNT_MANY,
            "admin_list_btn_create" => BTN_CREATE,
            "admin_list_rank_label" => RANK_LABEL,
            "admin_list_groups_label" => GROUPS_LABEL,
            "admin_list_th_id" => TH_ID,
            "admin_list_th_actions" => TH_ACTIONS,
            "admin_list_bool_true" => BOOL_TRUE,
            "admin_list_bool_false" => BOOL_FALSE,
            "admin_list_btn_detail" => BTN_DETAIL,
            "admin_list_btn_edit" => BTN_EDIT,
            "admin_list_btn_delete" => BTN_DELETE,
            "admin_list_confirm_delete" => CONFIRM_DELETE,
            "admin_list_empty_title" => EMPTY_TITLE,
            "admin_list_empty_desc" => EMPTY_DESC,
            "admin_list_btn_create_first" => BTN_CREATE_FIRST,
            "admin_list_search_placeholder" => SEARCH_PLACEHOLDER,
            "admin_list_per_page" => PER_PAGE,
            "admin_list_filter_per_page" => FILTER_PER_PAGE,
            "admin_list_btn_rights" => BTN_RIGHTS,
            "admin_list_bulk_selected" => BULK_SELECTED,
            "admin_list_bulk_delete" => BULK_DELETE,
            "admin_list_bulk_confirm_delete" => BULK_CONFIRM_DELETE,
            "admin_list_filters" => FILTERS,
            "admin_list_filters_hide" => FILTERS_HIDE,
            "admin_list_filters_clear" => FILTERS_CLEAR,
            "admin_list_select_all" => SELECT_ALL,
            "admin_list_row_details" => ROW_DETAILS,
            "admin_list_manager_pending" => MANAGER_PENDING,
            "admin_list_taken_by" => TAKEN_BY,
        }
        create::label {
            "admin_create_title" => TITLE,
            "admin_create_breadcrumb" => BREADCRUMB,
            "admin_create_card_info" => CARD_INFO,
            "admin_create_no_fields" => NO_FIELDS,
            "admin_create_btn_cancel" => BTN_CANCEL,
            "admin_create_btn_submit" => BTN_SUBMIT,
        }
        create::info {
            "admin_create_success" => SUCCESS,
        }
        edit::label {
            "admin_edit_title" => TITLE,
            "admin_edit_breadcrumb" => BREADCRUMB,
            "admin_edit_card_info" => CARD_INFO,
            "admin_edit_no_fields" => NO_FIELDS,
            "admin_edit_btn_cancel" => BTN_CANCEL,
            "admin_edit_btn_submit" => BTN_SUBMIT,
        }
        edit::info {
            "admin_edit_success" => SUCCESS,
        }
        detail::label {
            "admin_detail_title" => TITLE,
            "admin_detail_breadcrumb" => BREADCRUMB,
            "admin_detail_entry_label" => ENTRY_LABEL,
            "admin_detail_card_info" => CARD_INFO,
            "admin_detail_danger_title" => DANGER_TITLE,
            "admin_detail_danger_desc" => DANGER_DESC,
            "admin_detail_btn_list" => BTN_LIST,
            "admin_detail_btn_edit" => BTN_EDIT,
            "admin_detail_btn_delete" => BTN_DELETE,
            "admin_detail_confirm_delete" => CONFIRM_DELETE,
            "admin_detail_btn_reset_password" => BTN_RESET_PASSWORD,
            "admin_detail_btn_reset_password_short" => BTN_RESET_PASSWORD_SHORT,
            "admin_detail_btn_rights" => BTN_RIGHTS,
            "admin_detail_btn_rank" => BTN_RANK,
            "admin_detail_groups_title" => GROUPS_TITLE,
            "admin_detail_btn_save_groups" => BTN_SAVE_GROUPS,
            "admin_detail_transfer_title" => TRANSFER_TITLE,
            "admin_detail_btn_transfer" => BTN_TRANSFER,
        }
        delete::error {
            "admin_delete_not_found" => NOT_FOUND,
        }
        delete::info {
            "admin_delete_success" => SUCCESS,
        }
        base::label {
            "admin_base_title" => TITLE,
            "admin_base_breadcrumb" => BREADCRUMB,
            "admin_base_toggle" => TOGGLE,
            "admin_base_logout_title" => LOGOUT_TITLE,
            "admin_base_theme_toggle" => THEME_TOGGLE,
            "admin_base_back_to_site" => BACK_TO_SITE,
            "admin_base_modal_delete" => MODAL_DELETE,
            "admin_base_modal_cancel" => MODAL_CANCEL,
            "admin_base_dashboard" => DASHBOARD,
            "admin_base_history" => HISTORY,
        }
        history::label {
            "admin_history_subtitle" => SUBTITLE,
            "admin_history_whole_row" => WHOLE_ROW,
            "admin_history_th_column" => TH_COLUMN,
            "admin_history_th_old" => TH_OLD,
            "admin_history_th_new" => TH_NEW,
            "admin_history_no_changes" => NO_CHANGES,
            "admin_history_all_resources" => ALL_RESOURCES,
            "admin_history_all_actions" => ALL_ACTIONS,
            "admin_history_action_create" => ACTION_CREATE,
            "admin_history_action_update" => ACTION_UPDATE,
            "admin_history_action_delete" => ACTION_DELETE,
            "admin_history_btn_filter" => BTN_FILTER,
            "admin_history_btn_reset" => BTN_RESET,
            "admin_history_th_date" => TH_DATE,
            "admin_history_th_account" => TH_ACCOUNT,
            "admin_history_th_resource" => TH_RESOURCE,
            "admin_history_th_object" => TH_OBJECT,
            "admin_history_th_action" => TH_ACTION,
            "admin_history_btn_entry" => BTN_ENTRY,
            "admin_history_empty" => EMPTY,
            "admin_history_badge_create" => BADGE_CREATE,
            "admin_history_badge_update" => BADGE_UPDATE,
            "admin_history_badge_delete" => BADGE_DELETE,
            "admin_history_badge_rights" => BADGE_RIGHTS,
            "admin_history_badge_rank" => BADGE_RANK,
            "admin_history_badge_reset_password" => BADGE_RESET_PASSWORD,
            "admin_history_badge_groups" => BADGE_GROUPS,
            "admin_history_badge_transfer" => BADGE_TRANSFER,
        }
        rights::label {
            "admin_rights_title" => TITLE,
            "admin_rights_subtitle" => SUBTITLE,
            "admin_rights_group_subtitle" => GROUP_SUBTITLE,
            "admin_rights_group_label" => GROUP_LABEL,
            "admin_rights_btn_show" => BTN_SHOW,
            "admin_rights_group_sheet" => GROUP_SHEET,
            "admin_rights_go_to_table" => GO_TO_TABLE,
            "admin_rights_toc" => TOC,
            "admin_rights_btn_cancel" => BTN_CANCEL,
            "admin_rights_btn_save" => BTN_SAVE,
            "admin_rights_th_column" => TH_COLUMN,
            "admin_rights_col_read" => COL_READ,
            "admin_rights_col_create" => COL_CREATE,
            "admin_rights_col_update" => COL_UPDATE,
        }
        transfer::label {
            "admin_transfer_title" => TITLE,
            "admin_transfer_from" => FROM,
            "admin_transfer_to" => TO,
            "admin_transfer_losses" => LOSSES,
            "admin_transfer_gained_right" => GAINED_RIGHT,
            "admin_transfer_lost_right" => LOST_RIGHT,
            "admin_transfer_no_loss" => NO_LOSS,
            "admin_transfer_btn_confirm" => BTN_CONFIRM,
            "admin_transfer_btn_cancel" => BTN_CANCEL,
        }
    }
}
