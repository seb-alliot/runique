//! The messages of the debug error page: the template variable, then the key
//! of the message. The variable is what the template reads: it stays the same
//! when a key is renamed.
use crate::macros::template::message_keys::message_keys;

message_keys! {
    pub const DEBUG_MESSAGE_KEYS = framework {
        debug::label {
            "debug_info_title" => INFO_TITLE,
            "debug_field_title" => FIELD_TITLE,
            "debug_field_count" => FIELD_COUNT,
            "debug_error_count" => ERROR_COUNT,
            "debug_main_message" => MAIN_MESSAGE,
            "debug_root_cause" => ROOT_CAUSE,
            "debug_details" => DETAILS,
            "debug_request_info" => REQUEST_INFO,
            "debug_http_method" => HTTP_METHOD,
            "debug_path" => PATH,
            "debug_query_params" => QUERY_PARAMS,
            "debug_http_headers" => HTTP_HEADERS,
            "debug_template_info" => TEMPLATE_INFO,
            "debug_template_name" => TEMPLATE_NAME,
            "debug_error_line" => ERROR_LINE,
            "debug_template_source" => TEMPLATE_SOURCE,
            "debug_available_templates" => AVAILABLE_TEMPLATES,
            "debug_stack_trace_title" => STACK_TRACE_TITLE,
            "debug_stack_trace_tip" => STACK_TRACE_TIP,
            "debug_environment" => ENVIRONMENT,
            "debug_debug_mode" => DEBUG_MODE,
            "debug_enabled" => ENABLED,
            "debug_disabled" => DISABLED,
            "debug_rust_version" => RUST_VERSION,
            "debug_app_version" => APP_VERSION,
            "debug_runique_version" => RUNIQUE_VERSION,
            "debug_occurred_at" => OCCURRED_AT,
            "debug_status_code" => STATUS_CODE,
            "debug_header_name" => HEADER_NAME,
            "debug_header_value" => HEADER_VALUE,
        }
    }
}
