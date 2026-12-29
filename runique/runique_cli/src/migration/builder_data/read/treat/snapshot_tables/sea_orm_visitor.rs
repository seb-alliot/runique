use crate::migration::builder_data::read::treat::*;

/// Parses SeaORM source code and returns an analyzed schema.
///
/// # Example
///
/// ```rust,ignore
/// // let schema = parse_seaorm_source("...");
/// // assert!(schema.is_ok());
/// ```
pub(in crate::migration::builder_data::read::treat) struct SeaOrmVisitor {
    pub table_name: Option<String>,
    pub primary_key: Option<ParsedColumn>,
    pub key_columns: Vec<String>,
    pub columns: Vec<ParsedColumn>,
    pub foreign_keys: Vec<ParsedFk>,
    pub indexes: Vec<ParsedIndex>,
    pub extensions: Vec<String>,
    in_up: bool,
}

impl SeaOrmVisitor {
    pub(in crate::migration::builder_data::read::treat) fn new() -> Self {
        Self {
            table_name: None,
            primary_key: None,
            key_columns: Vec::new(),
            columns: Vec::new(),
            foreign_keys: Vec::new(),
            indexes: Vec::new(),
            extensions: Vec::new(),
            in_up: false,
        }
    }
}

impl<'ast> Visit<'ast> for SeaOrmVisitor {
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        if f.sig.ident == "up" {
            self.in_up = true;
            syn::visit::visit_impl_item_fn(self, f);
            self.in_up = false;
        }
    }

    fn visit_expr(&mut self, expr: &'ast Expr) {
        if self.in_up {
            self.try_extract(expr);
        }
        syn::visit::visit_expr(self, expr);
    }
}

impl SeaOrmVisitor {
    fn try_extract(&mut self, expr: &Expr) {
        if let Expr::Call(call) = expr {
            self.extensions.extend(created_extension(call));
        }
        let mc = if let Expr::MethodCall(mc) = expr {
            mc
        } else {
            return;
        };
        let method = mc.method.to_string();
        if method == "table"
            && self.table_name.is_none()
            && let Some(arg) = mc.args.first()
        {
            let name = extract_alias_new_str_inner(arg).or_else(|| extract_str_from_call(arg));

            if let Some(n) = name {
                self.table_name = Some(n);
            }
        }
        if method == "col"
            && let Some(arg) = mc.args.first()
            && let Some(column) = column_of_def(arg)
        {
            if method_names_in_expr(arg).contains(&"primary_key".to_string()) {
                self.primary_key = Some(ParsedColumn {
                    name: column.name,
                    col_type: column.col_type,
                    ..ParsedColumn::default()
                });
            } else {
                self.columns.push(column);
            }
        }

        // `.primary_key(Index::create().col(a).col(b))` on the table; the key
        // of one column is a call without argument, on that column.
        if method == "primary_key"
            && let Some(arg) = mc.args.first()
        {
            self.key_columns = extract_all_str_args(arg);
        }

        if method == "create_foreign_key"
            && let Some(arg) = mc.args.first()
            && let Some(fk) = extract_seaorm_fk(arg)
        {
            self.foreign_keys.push(fk);
        }

        if method == "create_index"
            && let Some(arg) = mc.args.first()
            && let Some(idx) = extract_seaorm_index(arg)
        {
            self.indexes.push(idx);
        }

        if method == "foreign_key"
            && let Some(arg) = mc.args.first()
        {
            let from_column = extract_alias_new_str(arg)
                .or_else(|| extract_str_from_call(arg))
                .unwrap_or_default();
            let (to_table, to_column) = extract_references_from_expr(arg)
                .unwrap_or_else(|| ("".to_string(), "id".to_string()));
            let on_delete = extract_fk_action(arg, "on_delete");
            let on_update = extract_fk_action(arg, "on_update");
            self.foreign_keys.push(ParsedFk {
                from_column,
                to_table,
                to_column,
                more_columns: Vec::new(),
                on_delete,
                on_update,
                name: None,
            });
        }

        if method == "index"
            && let Some(arg) = mc.args.first()
        {
            let methods = method_names_in_expr(arg);
            let strings = extract_all_str_args(arg);
            let unique = methods.contains(&"unique".to_string());
            if let Some(name) = strings.first() {
                self.indexes.push(ParsedIndex {
                    name: name.clone(),
                    columns: strings[1..].to_vec(),
                    unique,
                    ..ParsedIndex::default()
                });
            }
        }
    }
}

/// The extension a call to `create_extension` of the `runtime` creates.
fn created_extension(call: &ExprCall) -> Option<String> {
    let Expr::Path(function) = call.func.as_ref() else {
        return None;
    };
    let is_it = function.path.segments.last()?.ident == "create_extension";
    match call.args.get(1)? {
        Expr::Lit(ExprLit {
            lit: Lit::Str(name),
            ..
        }) if is_it => Some(name.value()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn up(body: &str) -> String {
        format!("impl MigrationTrait for Migration {{ async fn up(&self) {{ {body} }} }}")
    }

    // `method == "table"`: the table is the one `.table(..)` names, whatever
    // the calls chained after it take as their first string.
    #[test]
    fn the_table_is_the_one_the_table_call_names() {
        let source = up(r#"manager.create_table(
                Table::create()
                    .table(Alias::new("users"))
                    .col(ColumnDef::new(Alias::new("id")).integer().primary_key())
                    .col(ColumnDef::new(Alias::new("name")).string().not_null())
                    .to_owned(),
            )"#);
        let schema = parse_seaorm_source(&source).unwrap();
        assert_eq!(schema.table_name, "users");
        assert_eq!(schema.primary_key.unwrap().name, "id");
        assert_eq!(schema.columns.len(), 1);
        assert_eq!(schema.columns[0].name, "name");
    }

    #[test]
    fn without_a_table_call_no_table_is_taken_from_another_call() {
        let source = up(r#"Table::create()
                .col(ColumnDef::new(Alias::new("id")).integer().primary_key())
                .to_owned()"#);
        assert!(parse_seaorm_source(&source).is_err());
    }

    #[test]
    fn a_call_outside_up_is_not_read() {
        let source = r#"impl MigrationTrait for Migration {
            async fn down(&self) { Table::drop().table(Alias::new("users")).to_owned() }
        }"#;
        assert!(parse_seaorm_source(source).is_err());
    }
}
