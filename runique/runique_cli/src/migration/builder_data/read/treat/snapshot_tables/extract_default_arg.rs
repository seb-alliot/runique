use crate::migration::builder_data::read::treat::*;

/// Returns the rendered argument of the `.default(...)` call in a column chain, if any.
/// E.g. `ColumnDef::new(..).integer().default(0)` → `Some("0")`,
/// `..default(Expr::current_timestamp())` → `Some("Expr :: current_timestamp ()")`.
pub(in crate::migration::builder_data::read::treat) fn extract_default_arg(
    expr: &Expr,
) -> Option<String> {
    for mc in collect_chain(expr) {
        if mc.method == "default"
            && let Some(arg) = mc.args.first()
        {
            return Some(value_of(arg).to_token_stream().to_string());
        }
    }
    None
}

/// The value of a default: a migration writes the one of a long text
/// `text_default(manager, value)`, since MySQL takes it in another form.
fn value_of(default: &Expr) -> &Expr {
    if let Expr::Call(call) = default
        && let Expr::Path(function) = &*call.func
        && let Some(name) = function.path.segments.last()
        && name.ident == "text_default"
        && let Some(value) = call.args.get(1)
    {
        return value;
    }
    default
}
