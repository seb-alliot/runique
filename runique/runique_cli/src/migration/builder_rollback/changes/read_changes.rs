use syn::{
    Expr, ExprCall, ExprIf, ExprMacro, ExprMethodCall, ImplItemFn, Token,
    parse::Parser,
    punctuated::Punctuated,
    visit::{self, Visit},
};

use super::{
    SchemaChange,
    arguments::{SqliteTest, function_called, items, sqlite_test, string, table_of, two_names},
};
use crate::migration::{
    builder_data::read::treat::{
        collect_chain, column_of_def, extract_alias_new_str, extract_alias_new_str_inner,
        extract_all_str_args, extract_seaorm_fk, extract_seaorm_index, get_root_expr,
        method_names_in_expr,
    },
    types::{ParsedColumn, ParsedSchema},
    utils::Direction,
};

/// What a body of a migration changes, in the order it runs.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct ReadChanges {
    pub(crate) changes: Vec<SchemaChange>,
    /// The operations of a migration whose arguments were not understood.
    pub(crate) not_understood: Vec<String>,
}

/// Reads the `up` or the `down` of the migration `source`. A definition is
/// written several ways there, one for each engine: each change is read
/// once, where it is written whole. A statement the migration runs on its
/// own (`execute`) is taken for one that changes rows.
pub(crate) fn read_changes(source: &str, direction: Direction) -> syn::Result<ReadChanges> {
    let mut reader = BodyReader {
        body: match direction {
            Direction::Up => "up",
            Direction::Down => "down",
        },
        in_body: false,
        table_in_steps: None,
        read: ReadChanges::default(),
    };
    reader.visit_file(&syn::parse_str(source)?);
    let mut read = reader.read;
    drop_the_partial_definitions(&mut read.changes);
    Ok(read)
}

/// A column redefined is written for each engine in the steps it needs, then
/// whole for SQLite: only the whole definition stays.
fn drop_the_partial_definitions(changes: &mut Vec<SchemaChange>) {
    let whole: Vec<(String, String)> = changes
        .iter()
        .filter_map(|change| match change {
            SchemaChange::ColumnRedefined { table, column } => {
                Some((table.clone(), column.name.clone()))
            }
            _ => None,
        })
        .collect();
    changes.retain(|change| match change {
        SchemaChange::ColumnRetyped { table, column, .. } => !whole
            .iter()
            .any(|(of, name)| of == table && *name == column.name),
        _ => true,
    });
}

struct BodyReader {
    body: &'static str,
    in_body: bool,
    /// The table created in several statements: `let mut table = …`.
    table_in_steps: Option<ParsedSchema>,
    read: ReadChanges,
}

impl<'ast> Visit<'ast> for BodyReader {
    fn visit_impl_item_fn(&mut self, function: &'ast ImplItemFn) {
        if function.sig.ident == self.body {
            self.in_body = true;
            visit::visit_impl_item_fn(self, function);
            self.in_body = false;
        }
    }

    /// SQLite takes the same changes in statements of its own, which say
    /// them again.
    fn visit_expr_if(&mut self, condition: &'ast ExprIf) {
        match sqlite_test(&condition.cond) {
            Some(SqliteTest::Others) => self.visit_block(&condition.then_branch),
            Some(SqliteTest::Alone) => {
                if let Some((_, others)) = &condition.else_branch {
                    self.visit_expr(others);
                }
            }
            None => visit::visit_expr_if(self, condition),
        }
    }

    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        if self.in_body {
            if is_named(&call.receiver, "manager") {
                self.by_manager(call);
            } else if is_named(get_root_expr(&call.receiver), "table") {
                // The outermost call holds the whole chain.
                self.table_in_steps = created_table(&chain_of(call));
                return;
            }
        }
        visit::visit_expr_method_call(self, call);
    }

    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if self.in_body
            && let Some((function, arguments)) = function_called(call)
            && let Some(read) = by_runtime(&function, &arguments)
        {
            self.note(&function, read);
        }
        visit::visit_expr_call(self, call);
    }
}

impl BodyReader {
    fn note(&mut self, operation: &str, read: Option<Vec<SchemaChange>>) {
        match read {
            Some(changes) => self.read.changes.extend(changes),
            None => self.read.not_understood.push(operation.to_string()),
        }
    }

    fn by_manager(&mut self, call: &ExprMethodCall) {
        let operation = call.method.to_string();
        let Some(statement) = call.args.first() else {
            return;
        };
        let chain = collect_chain(statement);
        let read = match operation.as_str() {
            "create_table" if is_named(get_root_expr(statement), "table") => self
                .table_in_steps
                .take()
                .map(|schema| vec![SchemaChange::TableCreated(schema)]),
            "create_table" => {
                created_table(&chain).map(|schema| vec![SchemaChange::TableCreated(schema)])
            }
            "drop_table" => {
                table_of(&chain).map(|table| vec![SchemaChange::TableDropped { table }])
            }
            "rename_table" => chain
                .iter()
                .find(|call| call.method == "table")
                .and_then(|call| two_names(call))
                .map(|(from, to)| vec![SchemaChange::TableRenamed { from, to }]),
            "alter_table" => altered_table(&chain),
            "create_index" => table_of(&chain)
                .zip(extract_seaorm_index(statement))
                .map(|(table, index)| vec![SchemaChange::IndexCreated { table, index }]),
            "drop_index" => table_of(&chain)
                .zip(name_of(&chain))
                .map(|(table, name)| vec![SchemaChange::IndexDropped { table, name }]),
            "create_foreign_key" => chain
                .iter()
                .find(|call| call.method == "from")
                .and_then(|call| extract_alias_new_str_inner(call.args.first()?))
                .zip(extract_seaorm_fk(statement))
                .map(|(table, key)| vec![SchemaChange::KeyAdded { table, key }]),
            "drop_foreign_key" => table_of(&chain)
                .zip(name_of(&chain))
                .map(|(table, name)| vec![SchemaChange::KeyRemoved { table, name }]),
            "create_type" => type_named(&chain, "as_enum")
                .zip(type_values(&chain))
                .map(|(name, values)| vec![SchemaChange::EnumCreated { name, values }]),
            "drop_type" => {
                type_named(&chain, "name").map(|name| vec![SchemaChange::EnumDropped { name }])
            }
            "alter_type" => altered_type(&chain),
            _ => return,
        };
        self.note(&operation, read);
    }
}

/// `expr` is the variable `name`.
fn is_named(expr: &Expr, name: &str) -> bool {
    matches!(expr, Expr::Path(path) if path.path.is_ident(name))
}

/// The calls of the chain `call` ends, the first one first.
fn chain_of(call: &ExprMethodCall) -> Vec<&ExprMethodCall> {
    let mut chain = collect_chain(&call.receiver);
    chain.push(call);
    chain
}

/// The table a `Table::create()` chain describes.
fn created_table(chain: &[&ExprMethodCall]) -> Option<ParsedSchema> {
    let mut schema = ParsedSchema {
        table_name: table_of(chain)?,
        ..ParsedSchema::default()
    };
    for call in chain {
        let argument = call.args.first();
        match (call.method.to_string().as_str(), argument) {
            ("col", Some(definition)) => {
                let column = column_of_def(definition)?;
                let is_key = method_names_in_expr(definition)
                    .iter()
                    .any(|name| name == "primary_key");
                if is_key {
                    schema.primary_key = Some(ParsedColumn {
                        name: column.name,
                        col_type: column.col_type,
                        ..ParsedColumn::default()
                    });
                } else {
                    schema.columns.push(column);
                }
            }
            ("primary_key", Some(columns)) => schema.key_columns = extract_all_str_args(columns),
            ("foreign_key", Some(key)) => schema.foreign_keys.push(extract_seaorm_fk(key)?),
            _ => {}
        }
    }
    Some(schema)
}

fn altered_table(chain: &[&ExprMethodCall]) -> Option<Vec<SchemaChange>> {
    let table = table_of(chain)?;
    let mut changes = Vec::new();
    for call in chain {
        let table = table.clone();
        let argument = call.args.first();
        changes.push(match call.method.to_string().as_str() {
            "add_column" | "add_column_if_not_exists" => SchemaChange::ColumnAdded {
                table,
                column: column_of_def(argument?)?,
            },
            "drop_column" => SchemaChange::ColumnDropped {
                table,
                column: extract_alias_new_str_inner(argument?)?,
            },
            "rename_column" => {
                let (from, to) = two_names(call)?;
                SchemaChange::ColumnRenamed { table, from, to }
            }
            "modify_column" => {
                let definition = argument?;
                let methods = method_names_in_expr(definition);
                let says = |method: &str| methods.iter().any(|name| name == method);
                SchemaChange::ColumnRetyped {
                    table,
                    column: column_of_def(definition)?,
                    nullable: (says("null") || says("not_null")).then(|| says("null")),
                }
            }
            _ => continue,
        });
    }
    Some(changes)
}

/// The `.name("..")` of an index or of a key.
fn name_of(chain: &[&ExprMethodCall]) -> Option<String> {
    chain
        .iter()
        .find(|call| call.method == "name")
        .and_then(|call| string(call.args.first()?))
}

/// The type `method` names in a statement of the types of PostgreSQL.
fn type_named(chain: &[&ExprMethodCall], method: &str) -> Option<String> {
    chain
        .iter()
        .find(|call| call.method == method)
        .and_then(|call| extract_alias_new_str(call.args.first()?))
}

fn type_values(chain: &[&ExprMethodCall]) -> Option<Vec<String>> {
    let values = chain.iter().find(|call| call.method == "values")?;
    let Expr::Array(values) = values.args.first()? else {
        return None;
    };
    values.elems.iter().map(extract_alias_new_str).collect()
}

fn altered_type(chain: &[&ExprMethodCall]) -> Option<Vec<SchemaChange>> {
    let name = type_named(chain, "name")?;
    chain.iter().find_map(|call| {
        let mut names = call.args.iter().map(extract_alias_new_str);
        match call.method.to_string().as_str() {
            "add_value" => Some(vec![SchemaChange::EnumValueAdded {
                name: name.clone(),
                value: names.next()??,
            }]),
            "rename_value" => Some(vec![SchemaChange::EnumValueRenamed {
                name: name.clone(),
                from: names.next()??,
                to: names.next()??,
            }]),
            _ => None,
        }
    })
}

/// The changes a call to the `runtime` makes: `None` for another function,
/// `Some(None)` when its arguments are not understood.
fn by_runtime(function: &str, arguments: &[&Expr]) -> Option<Option<Vec<SchemaChange>>> {
    let one = |change: Option<SchemaChange>| Some(change.map(|change| vec![change]));
    match (function, arguments) {
        ("rebuild_table", [_, table, columns]) => Some(redefined_columns(table, columns)),
        ("drop_column", [_, table, column]) => one(string(table)
            .zip(string(column))
            .map(|(table, column)| SchemaChange::ColumnDropped { table, column })),
        ("drop_index", [_, table, name]) => one(string(table)
            .zip(string(name))
            .map(|(table, name)| SchemaChange::IndexDropped { table, name })),
        ("rename_index", [_, table, from, index]) => Some(
            string(table)
                .zip(string(from))
                .zip(extract_seaorm_index(index))
                .map(|((table, name), index)| {
                    vec![
                        SchemaChange::IndexCreated {
                            table: table.clone(),
                            index,
                        },
                        SchemaChange::IndexDropped { table, name },
                    ]
                }),
        ),
        ("add_foreign_key", [_, table, key]) => one(string(table)
            .zip(extract_seaorm_fk(key))
            .map(|(table, key)| SchemaChange::KeyAdded { table, key })),
        ("remove_foreign_key", [_, table, key]) => one(string(table)
            .zip(extract_seaorm_fk(key))
            .map(|(table, key)| SchemaChange::KeyRemoved {
                name: key.name_in(&table),
                table,
            })),
        ("drop_foreign_key", [_, table, name]) => one(string(table)
            .zip(string(name))
            .map(|(table, name)| SchemaChange::KeyRemoved { table, name })),
        ("rename_foreign_key", [_, table, from, key]) => one(string(table)
            .zip(string(from))
            .zip(extract_seaorm_fk(key))
            .map(|((table, from), key)| SchemaChange::KeyRenamed { table, from, key })),
        ("create_extension", [_, name]) => {
            one(string(name).map(|name| SchemaChange::ExtensionCreated { name }))
        }
        ("create_enum_type", [_, name, values]) => one(string(name)
            .zip(items(values).and_then(|values| values.map(string).collect()))
            .map(|(name, values)| SchemaChange::EnumCreated { name, values })),
        ("drop_enum_type", [_, name]) => {
            one(string(name).map(|name| SchemaChange::EnumDropped { name }))
        }
        ("rename_enum_type", [_, from, to]) => one(string(from)
            .zip(string(to))
            .map(|(from, to)| SchemaChange::EnumRenamed { from, to })),
        ("add_enum_value", [_, name, value]) => one(string(name)
            .zip(string(value))
            .map(|(name, value)| SchemaChange::EnumValueAdded { name, value })),
        ("remove_enum_value", [_, _, name, value, ..]) => one(string(name)
            .zip(string(value))
            .map(|(name, value)| SchemaChange::EnumValueRemoved { name, value })),
        ("merge_enum_value", [_, name, value, to, ..]) => one(string(name)
            .zip(string(value))
            .zip(string(to))
            .map(|((name, value), to)| SchemaChange::EnumValueMerged { name, value, to })),
        ("rename_enum_value", [_, name, from, to, ..]) => one(string(name)
            .zip(string(from))
            .zip(string(to))
            .map(|((name, from), to)| SchemaChange::EnumValueRenamed { name, from, to })),
        _ => None,
    }
}

/// The columns `rebuild_table` is given, in its `vec![..]`.
fn redefined_columns(table: &Expr, columns: &Expr) -> Option<Vec<SchemaChange>> {
    let table = string(table)?;
    let Expr::Macro(ExprMacro { mac, .. }) = columns else {
        return None;
    };
    Punctuated::<Expr, Token![,]>::parse_terminated
        .parse2(mac.tokens.clone())
        .ok()?
        .iter()
        .map(|definition| {
            Some(SchemaChange::ColumnRedefined {
                table: table.clone(),
                column: column_of_def(definition)?,
            })
        })
        .collect()
}
