use syn::{
    BinOp, Expr, ExprCall, ExprIf, ExprLit, ExprMethodCall, ImplItemFn, Lit,
    visit::{self, Visit},
};

use super::Action;
use crate::migration::{
    builder_data::read::treat::{
        collect_chain, column_of_def, extract_alias_new_str_inner, extract_all_str_args,
        method_names_in_expr,
    },
    types::EnumPlace,
};

/// Reads the `down` of a migration, statement after statement.
#[derive(Default)]
pub(super) struct DownVisitor {
    in_down: bool,
    pub(super) actions: Vec<Action>,
}

impl<'ast> Visit<'ast> for DownVisitor {
    fn visit_impl_item_fn(&mut self, function: &'ast ImplItemFn) {
        if function.sig.ident == "down" {
            self.in_down = true;
            visit::visit_impl_item_fn(self, function);
            self.in_down = false;
        }
    }

    /// What is written for every engine but SQLite says the whole change;
    /// its `else` says it again in the steps SQLite needs.
    fn visit_expr_if(&mut self, condition: &'ast ExprIf) {
        if leaves_sqlite_out(&condition.cond) {
            self.visit_block(&condition.then_branch);
        } else {
            visit::visit_expr_if(self, condition);
        }
    }

    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        if self.in_down
            && let Some(statement) = call.args.first()
        {
            match call.method.to_string().as_str() {
                "create_table" => self.create_table(statement),
                "rename_table" => self.rename_table(statement),
                "alter_table" => self.alter_table(statement),
                "execute" => self.fill_rows(statement),
                _ => {}
            }
        }
        visit::visit_expr_method_call(self, call);
    }

    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if self.in_down {
            self.actions.extend(runtime_action(call));
        }
        visit::visit_expr_call(self, call);
    }
}

impl DownVisitor {
    fn create_table(&mut self, statement: &Expr) {
        let table = table_of(&collect_chain(statement));
        self.actions
            .extend(table.map(|table| Action::TableCreated { table }));
    }

    fn rename_table(&mut self, statement: &Expr) {
        let names = collect_chain(statement)
            .into_iter()
            .find(|call| call.method == "table")
            .and_then(two_names);
        self.actions
            .extend(names.map(|(from, to)| Action::TableRenamed { from, to }));
    }

    fn alter_table(&mut self, statement: &Expr) {
        let chain = collect_chain(statement);
        let Some(table) = table_of(&chain) else {
            return;
        };
        for call in chain {
            let definition = call.args.first();
            let action = match call.method.to_string().as_str() {
                "rename_column" => two_names(call).map(|(from, to)| Action::ColumnRenamed {
                    table: table.clone(),
                    from,
                    to,
                }),
                "add_column" => {
                    definition
                        .and_then(column_of_def)
                        .map(|column| Action::ColumnAdded {
                            table: table.clone(),
                            column,
                        })
                }
                "modify_column" => definition
                    .filter(|definition| {
                        method_names_in_expr(definition)
                            .iter()
                            .any(|name| name == "not_null")
                    })
                    .and_then(column_of_def)
                    .map(|column| Action::ColumnRequired {
                        table: table.clone(),
                        column: column.name,
                    }),
                _ => None,
            };
            self.actions.extend(action);
        }
    }

    fn fill_rows(&mut self, statement: &Expr) {
        let Expr::Reference(statement) = statement else {
            return;
        };
        let chain = collect_chain(&statement.expr);
        let Some(table) = table_of(&chain) else {
            return;
        };
        for call in chain {
            if call.method == "value"
                && let [column, value] = call.args.iter().collect::<Vec<_>>()[..]
                && let Some(column) = extract_alias_new_str_inner(column)
            {
                self.actions.push(Action::EmptyRowsFilled {
                    table: table.clone(),
                    column,
                    value: extract_all_str_args(value).into_iter().next(),
                });
            }
        }
    }
}

/// Whether `condition` is the test a migration leaves SQLite out with.
fn leaves_sqlite_out(condition: &Expr) -> bool {
    let Expr::Binary(test) = condition else {
        return false;
    };
    matches!(test.op, BinOp::Ne(_))
        && matches!(&*test.right, Expr::Path(engine)
            if engine.path.segments.last().is_some_and(|name| name.ident == "Sqlite"))
}

/// The table `.table(Alias::new(..))` names.
fn table_of(chain: &[&ExprMethodCall]) -> Option<String> {
    chain
        .iter()
        .find(|call| call.method == "table")
        .and_then(|call| extract_alias_new_str_inner(call.args.first()?))
}

/// The two names `call` is given, the former one first.
fn two_names(call: &ExprMethodCall) -> Option<(String, String)> {
    let mut names = call.args.iter().map(extract_alias_new_str_inner);
    Some((names.next()??, names.next()??))
}

/// What a call to the `runtime` does, when it says something of the rows.
fn runtime_action(call: &ExprCall) -> Option<Action> {
    let Expr::Path(function) = &*call.func else {
        return None;
    };
    let arguments: Vec<&Expr> = call.args.iter().collect();
    match (
        function.path.segments.last()?.ident.to_string().as_str(),
        &arguments[..],
    ) {
        ("fill_empty_rows", [_, _, table, column]) => Some(Action::ColumnToFill {
            table: string(table)?,
            column: column_of_def(column)?,
        }),
        ("remove_enum_value", [_, _, name, value, former, places]) => {
            Some(Action::EnumValueToRemove {
                name: string(name)?,
                value: string(value)?,
                former_values: items(former)?.map(string).collect::<Option<_>>()?,
                places: places_of(places)?,
            })
        }
        ("rename_enum_type", [_, from, to]) => Some(Action::EnumTypeRenamed {
            from: string(from)?,
            to: string(to)?,
        }),
        ("rename_enum_value", [_, name, from, to, places]) => Some(Action::EnumValueRenamed {
            name: string(name)?,
            from: string(from)?,
            to: string(to)?,
            places: places_of(places)?,
        }),
        _ => None,
    }
}

fn string(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Lit(ExprLit {
            lit: Lit::Str(text),
            ..
        }) => Some(text.value()),
        _ => None,
    }
}

/// The items of `&[..]`.
fn items(expr: &Expr) -> Option<impl Iterator<Item = &Expr>> {
    let Expr::Reference(list) = expr else {
        return None;
    };
    let Expr::Array(list) = &*list.expr else {
        return None;
    };
    Some(list.elems.iter())
}

/// The places of an enum: `&[("books", "genre"), ..]`.
fn places_of(expr: &Expr) -> Option<Vec<EnumPlace>> {
    items(expr)?
        .map(|place| {
            let Expr::Tuple(place) = place else {
                return None;
            };
            let mut names = place.elems.iter().map(string);
            Some(EnumPlace {
                table: names.next()??,
                column: names.next()??,
            })
        })
        .collect()
}
