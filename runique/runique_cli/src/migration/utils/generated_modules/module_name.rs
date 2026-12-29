/// The name of a generated migration module: `m{timestamp}_{action}_{name}_{kind}`,
/// `kind` saying whether `name` is a table or an enum.
pub(crate) fn module_name(timestamp: &str, action: &str, name: &str, kind: &str) -> String {
    format!("m{timestamp}_{action}_{name}_{kind}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::utils::action_and_name;

    #[test]
    fn a_module_name_reads_back_as_its_action_and_its_name() {
        let module = module_name("20250218_143000", "create", "order_status", "enum");
        assert_eq!(module, "m20250218_143000_create_order_status_enum");
        assert_eq!(
            action_and_name(&module, "enum"),
            Some("create_order_status")
        );
        assert_eq!(action_and_name(&module, "table"), None);
    }
}
