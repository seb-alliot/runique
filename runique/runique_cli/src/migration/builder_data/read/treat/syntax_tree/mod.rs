//! What is looked for in the `syn` tree of a snapshot.
pub(super) mod collect_chain;
pub(super) mod collect_method_names;
pub(super) mod collect_str_args;
pub(super) mod extract_alias_new_str;
pub(super) mod extract_alias_new_str_inner;
pub(super) mod extract_all_str_args;
pub(super) mod extract_fk_action;
pub(super) mod extract_fk_action_value;
pub(super) mod extract_references_from_expr;
pub(super) mod extract_str_from_call;
pub(super) mod get_root_expr;
pub(super) mod method_names_in_expr;
