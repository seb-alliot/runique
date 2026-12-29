use crate::migration::builder_data::read::treat::*;

/// The column a `ColumnDef::new(...)` chain defines, in a snapshot or in a
/// migration; `None` for another expression.
pub(crate) fn column_of_def(expr: &Expr) -> Option<ParsedColumn> {
    if !is_column_def(expr) {
        return None;
    }
    let mut methods = method_names_in_expr(expr);
    methods.extend(array_call(expr));
    if holds_enum_array(expr) {
        methods.push(ColumnType::EnumArray.method().to_string());
    }
    let has = |name: &str| methods.iter().any(|method| method == name);
    let name = extract_alias_new_str(expr).or_else(|| extract_str_from_call(expr))?;
    // Only a timestamp default sets `has_default_now`; a literal default
    // (`.default(0)`, `.default(true)`, …) is kept separately so it round-trips
    // through the snapshot without being mistaken for a CURRENT_TIMESTAMP default.
    let default = extract_default_arg(expr);
    let has_default_now = default
        .as_deref()
        .is_some_and(|value| value.contains("current_timestamp"));
    let (enum_name, enum_string_values) = if has("enum_type") {
        extract_enum_type_info(expr)
    } else {
        // ColumnDef::new_with_type(..., ColumnType::Enum { name: ..., variants: [...] })
        extract_column_type_enum_struct(expr)
    };
    Some(ParsedColumn {
        name,
        col_type: ColumnType::from_methods(&methods),
        nullable: has("null"),
        unique: has("unique") || has("unique_key"),
        ignored: false,
        has_default_now,
        default_value: default.filter(|_| !has_default_now),
        enum_name,
        enum_string_values,
        changed_from: None,
        enum_changes: Vec::new(),
        fill: None,
        max_length: extract_length_arg(expr),
        decimal_len: extract_decimal_len_arg(expr),
    })
}

/// The `.array(ColumnType::Text)` of a column chain, with what it holds, which
/// the names of the methods don't say.
fn array_call(expr: &Expr) -> Option<String> {
    collect_chain(expr).into_iter().find_map(|call| {
        let Some(Expr::Path(item)) = call.args.first() else {
            return None;
        };
        let item = &item.path.segments.last()?.ident;
        (call.method == "array").then(|| format!("array(ColumnType::{item})"))
    })
}

/// Whether the column is an array of an enum: its type is then written whole,
/// `ColumnType::Array(…::new(ColumnType::Enum { … }))`.
fn holds_enum_array(expr: &Expr) -> bool {
    let Expr::Call(definition) = get_root_expr(expr) else {
        return false;
    };
    definition.args.iter().any(|arg| {
        matches!(arg, Expr::Call(syn::ExprCall { func, .. })
            if matches!(&**func, Expr::Path(path)
                if path.path.segments.last().is_some_and(|name| name.ident == "Array")))
    })
}
