use crate::migration::builder_data::read::treat::*;

pub(in crate::migration::builder_data::read::treat) fn extract_seaorm_fk(
    expr: &Expr,
) -> Option<ParsedFk> {
    let chain = collect_chain(expr);
    let mut name: Option<String> = None;
    let mut table: Option<String> = None;
    let mut from_col: Option<String> = None;
    let mut to_table: Option<String> = None;
    let mut to_col: Option<String> = None;
    // The other columns of a key of several, one call each.
    let (mut more_from, mut more_to) = (Vec::new(), Vec::new());
    let mut on_delete = FkAction::NoAction;
    let mut on_update = FkAction::NoAction;

    for mc in &chain {
        match mc.method.to_string().as_str() {
            "name" => name = mc.args.first().and_then(literal),
            "from" if mc.args.len() >= 2 => {
                table = extract_alias_new_str_inner(&mc.args[0]);
                from_col = extract_alias_new_str_inner(&mc.args[1]);
            }
            "to" if mc.args.len() >= 2 => {
                to_table = extract_alias_new_str_inner(&mc.args[0]);
                to_col = extract_alias_new_str_inner(&mc.args[1]);
            }
            "from_col" => more_from.extend(mc.args.first().and_then(extract_alias_new_str_inner)),
            "to_col" => more_to.extend(mc.args.first().and_then(extract_alias_new_str_inner)),
            "on_delete" => {
                if let Some(arg) = mc.args.first() {
                    on_delete = extract_fk_action_value(arg);
                }
            }
            "on_update" => {
                if let Some(arg) = mc.args.first() {
                    on_update = extract_fk_action_value(arg);
                }
            }
            _ => {}
        }
    }

    let mut key = ParsedFk {
        from_column: from_col?,
        to_table: to_table?,
        to_column: to_col.unwrap_or_else(|| "id".to_string()),
        more_columns: more_from.into_iter().zip(more_to).collect(),
        on_delete,
        on_update,
        name: None,
    };
    // Kept only when a model gave it: the name built from the tables follows
    // them when they are renamed.
    if name.is_some() && name != table.map(|table| key.name_in(&table)) {
        key.name = name;
    }
    Some(key)
}

/// The text of a string literal.
fn literal(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(text),
            ..
        }) => Some(text.value()),
        _ => None,
    }
}
