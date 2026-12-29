use crate::migration::builder_data::read::treat::*;

/// Finds a call to `method_name` (e.g. `"on_delete"`/`"on_update"`) anywhere in
/// `expr` and resolves its argument to a foreign key action. Returns
/// `NoAction` if the method isn't called or its argument isn't recognized.
pub fn extract_fk_action(expr: &Expr, method_name: &str) -> FkAction {
    if let Expr::MethodCall(mc) = expr {
        if mc.method == method_name
            && let Some(arg) = mc.args.first()
        {
            return extract_fk_action_value(arg);
        }
        let action = extract_fk_action(&mc.receiver, method_name);
        if action != FkAction::NoAction {
            return action;
        }
        for arg in &mc.args {
            let action = extract_fk_action(arg, method_name);
            if action != FkAction::NoAction {
                return action;
            }
        }
    }
    FkAction::NoAction
}

#[cfg(test)]
mod tests {
    use super::*;

    fn action(source: &str, method: &str) -> FkAction {
        extract_fk_action(&syn::parse_str::<Expr>(source).unwrap(), method)
    }

    // The call asked for is the outermost one.
    #[test]
    fn the_call_at_the_top_is_resolved() {
        assert_eq!(
            action("key.on_delete(ForeignKeyAction::Cascade)", "on_delete"),
            FkAction::Cascade
        );
        assert_eq!(
            action("key.on_delete(ForeignKeyAction::SetNull)", "on_delete"),
            FkAction::SetNull
        );
        assert_eq!(
            action("key.on_delete(ForeignKeyAction::Restrict)", "on_delete"),
            FkAction::Restrict
        );
    }

    // A call in the receiver chain, whichever place it has in it.
    #[test]
    fn a_call_deeper_in_the_chain_is_found() {
        let chain = "ForeignKey::create().on_delete(ForeignKeyAction::Cascade).on_update(ForeignKeyAction::SetNull).to_owned()";
        assert_eq!(action(chain, "on_delete"), FkAction::Cascade);
        assert_eq!(action(chain, "on_update"), FkAction::SetNull);
    }

    // A call in an argument of another one.
    #[test]
    fn a_call_in_an_argument_is_found() {
        let wrapped = "key.foreign_key(ForeignKey::create().on_update(ForeignKeyAction::Restrict))";
        assert_eq!(action(wrapped, "on_update"), FkAction::Restrict);
        let second =
            "key.foreign_key(first, ForeignKey::create().on_update(ForeignKeyAction::SetDefault))";
        assert_eq!(action(second, "on_update"), FkAction::SetDefault);
    }

    #[test]
    fn what_is_not_asked_for_is_no_action() {
        let chain = "ForeignKey::create().on_update(ForeignKeyAction::Cascade)";
        assert_eq!(action(chain, "on_delete"), FkAction::NoAction);
        assert_eq!(action("key.to_owned()", "on_delete"), FkAction::NoAction);
        assert_eq!(action("key", "on_delete"), FkAction::NoAction);
        assert_eq!(
            action(
                "wrap(ForeignKey::create().on_delete(ForeignKeyAction::Cascade))",
                "on_delete"
            ),
            FkAction::NoAction,
            "a plain function call is not looked into"
        );
    }

    #[test]
    fn a_call_without_a_known_action_is_no_action() {
        assert_eq!(action("key.on_delete()", "on_delete"), FkAction::NoAction);
        assert_eq!(
            action("key.on_delete(ForeignKeyAction::Unknown)", "on_delete"),
            FkAction::NoAction
        );
        // The call without argument does not hide the one behind it.
        assert_eq!(
            action(
                "key.on_delete(ForeignKeyAction::Cascade).on_delete()",
                "on_delete"
            ),
            FkAction::Cascade
        );
    }
}
