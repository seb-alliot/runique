//! One test per arm of the `match` of the parser: each function is given the
//! input that leads to the arm, and the result of the arm is checked.
use crate::migration::{data::index::sample_index_on, tests::*};

fn expr(source: &str) -> syn::Expr {
    syn::parse_str(source).unwrap_or_else(|e| panic!("`{source}`: {e}"))
}

fn model_with(enums: &str, fields: &str, rest: &str) -> ParsedModel {
    parse_model_from_source(&format!(
        r#"model! {{ T, table: "t", pk: id => i32, {enums} {{ {fields} }} {rest} }}"#
    ))
    .unwrap()
    .expect("model! source should parse")
}

fn schema_of(fields: &str) -> ParsedSchema {
    model_with("", fields, "").schema
}

fn schema_with_enums(enums: &str, fields: &str) -> ParsedSchema {
    model_with(enums, fields, "").schema
}

// ── model_tables: declared_renames ───────────────────────────────────────────

const GENRES: &str = "enums: { Genre: [Roman, Policier] },";

// `FormFieldAttr::ChangedFrom` arm, and `_` (the enum reference) skipped on
// the way to it, whichever side of it the rename is written.
#[test]
fn a_list_field_changed_from_renames_its_table() {
    for fields in [
        r#"styles: checkbox [enum(Genre), changed_from: "genres"]"#,
        r#"styles: checkbox [changed_from: "genres", enum(Genre)]"#,
    ] {
        let model = model_with(GENRES, fields, "");
        assert_eq!(
            model.renames,
            [NameChange {
                from: "t_genres".to_string(),
                to: "t_styles".to_string(),
            }],
            "{fields}"
        );
    }
}

// `_` arm: an attribute that is not a rename (the enum alone) leaves the name
// of the table as it is, and declares no rename.
#[test]
fn a_list_field_without_changed_from_renames_nothing() {
    let model = model_with(GENRES, "genres: checkbox [enum(Genre)]", "");
    assert!(model.renames.is_empty());
}

// ── model_tables: decl_to_column ─────────────────────────────────────────────

// `Varchar(n)`, `VarBinary(n)`, `Binary(n)` arms and `_`.
#[test]
fn max_length_is_the_length_of_the_text_and_binary_columns() {
    let schema = schema_of(
        r#"a: text [required, max_length: 80],
           b: email [required],
           c: var_binary [required, max_length: 16],
           d: var_binary [required],
           e: binary [required],
           f: binary [required, max_length: 8],
           g: text [required],
           h: int [required],
           i: blob [required],
           j: decimal [required, max_digits: 10, decimal_places: 2]"#,
    );
    let lengths: Vec<(&str, Option<u32>)> = schema
        .columns
        .iter()
        .map(|c| (c.name.as_str(), c.max_length))
        .collect();
    assert_eq!(
        lengths,
        [
            ("a", Some(80)),
            ("b", Some(254)),
            ("c", Some(16)),
            ("d", Some(255)),
            ("e", Some(255)),
            ("f", Some(8)),
            ("g", None),
            ("h", None),
            ("i", None),
            ("j", None),
        ]
    );
}

// `Decimal(len)` arm; `_` for the others. A decimal without a precision is
// refused by the model, so its `None` is never met here.
#[test]
fn decimal_len_is_the_precision_of_the_decimal_columns() {
    let schema = schema_of(
        r#"a: decimal [required, max_digits: 10, decimal_places: 2],
           b: decimal [required, max_digits: 5, decimal_places: 0],
           c: int [required],
           d: text [required, max_length: 5]"#,
    );
    let lens: Vec<Option<(u32, u32)>> = schema.columns.iter().map(|c| c.decimal_len).collect();
    assert_eq!(lens, [Some((10, 2)), Some((5, 0)), None, None]);
}

// `FieldOption::Default(lit)` arm for each kind of literal; `_` for a column
// whose options hold no default.
#[test]
fn the_default_of_a_column_is_its_literal() {
    let schema = schema_of(
        r#"a: int [default: 0],
           b: bool [default: true],
           c: text [default: "abc"],
           d: float [default: 1.5],
           e: text [required, unique],
           f: text [nullable]"#,
    );
    let defaults: Vec<Option<&str>> = schema
        .columns
        .iter()
        .map(|c| c.default_value.as_deref())
        .collect();
    assert_eq!(
        defaults,
        [
            Some("0"),
            Some("true"),
            Some("\"abc\""),
            Some("1.5"),
            None,
            None
        ]
    );
}

// `FormFieldAttr::ChangedFrom` arm, and `_` (no attribute, another one).
#[test]
fn a_column_changed_from_keeps_the_former_name() {
    let schema = schema_with_enums(
        GENRES,
        r#"a: text [required, changed_from: "old_a"],
           b: text [required],
           c: choice [enum(Genre), required]"#,
    );
    let former: Vec<Option<&str>> = schema
        .columns
        .iter()
        .map(|c| c.changed_from.as_deref())
        .collect();
    assert_eq!(former, [Some("old_a"), None, None]);
}

// ── model_tables: col_type and the enum values ───────────────────────────────

// `FieldType::Enum` arm of `col_type`: an enum follows the type its values are
// declared with. `_`: any other type. In `enum_values`: `Enum` + `Auto` gives
// the name and the stored values, `Enum` with another backing gives none,
// `_` (not an enum) gives none.
#[test]
fn an_enum_column_follows_its_backing_and_the_others_have_no_values() {
    let schema = schema_with_enums(
        r#"enums: {
            Genre: [Roman, Policier="polar"],
            Level: i32 [Low=1, High=2],
            Big: i64 [Small=1, Huge=2],
        },"#,
        r#"genre: choice [enum(Genre), required],
           level: choice [enum(Level), required],
           big: choice [enum(Big), required],
           title: text [required],
           count: int [required]"#,
    );

    let genre = col(&schema, "genre");
    assert_eq!(genre.col_type, "String");
    assert_eq!(genre.enum_name.as_deref(), Some("Genre"));
    assert_eq!(genre.enum_string_values, ["Roman", "polar"]);

    let level = col(&schema, "level");
    assert_eq!(level.col_type, "Integer");
    assert_eq!(level.enum_name, None);
    assert!(level.enum_string_values.is_empty());
    assert_eq!(col(&schema, "big").col_type, "BigInteger");
    assert_eq!(col(&schema, "big").enum_name, None);

    for plain in ["title", "count"] {
        let column = col(&schema, plain);
        assert_eq!(column.enum_name, None, "{plain}");
        assert!(column.enum_string_values.is_empty(), "{plain}");
    }
    assert_eq!(col(&schema, "title").col_type, "String");
    assert_eq!(col(&schema, "count").col_type, "Integer");
}

// ── model_tables: list_tables ────────────────────────────────────────────────

fn list_value_column(fields: &str) -> ParsedColumn {
    let model = model_with(
        "enums: { Genre: [Roman, Policier], Level: i32 [Low=1, High=2] },",
        fields,
        "",
    );
    model.lists[0]
        .columns
        .iter()
        .find(|c| c.name == "value")
        .expect("a list table has a `value` column")
        .clone()
}

// `EnumRef` arm: the value column is the enum; `_` arm: the attributes before
// it that are no enum reference.
#[test]
fn a_list_table_stores_the_values_of_its_enum() {
    let genre = list_value_column("genres: checkbox [enum(Genre)]");
    assert_eq!(genre.col_type, "String");
    assert_eq!(genre.enum_name.as_deref(), Some("Genre"));
    assert_eq!(genre.enum_string_values, ["Roman", "Policier"]);

    let level = list_value_column("levels: checkbox [enum(Level)]");
    assert_eq!(level.col_type, "Integer");
    assert_eq!(level.enum_name, None);

    // The rename comes first: `_` takes it, then the enum is found. A list
    // without an enum is refused by the model, so no list is a plain string.
    let renamed = list_value_column(r#"tags: multichoice [changed_from: "labels", enum(Genre)]"#);
    assert_eq!(renamed.enum_name.as_deref(), Some("Genre"));
    assert_eq!(renamed.enum_string_values, ["Roman", "Policier"]);
}

// ── model_tables: model_to_parsed_schema ─────────────────────────────────────

// `RelationDef::BelongsTo` arm: one key per relation, named after the target;
// `_` arm: `has_many`, `has_one`, `many_to_many` hold no column here.
#[test]
fn only_belongs_to_makes_a_foreign_key() {
    let owned = model_with(
        "",
        "owner_id: int [nullable]",
        "relations: { belongs_to: Account via owner_id [cascade, set_null] }",
    )
    .schema;
    assert_eq!(
        owned.foreign_keys,
        [ParsedFk {
            from_column: "owner_id".into(),
            to_table: "account".into(),
            to_column: "id".into(),
            more_columns: Vec::new(),
            on_delete: FkAction::Cascade,
            on_update: FkAction::SetNull,
            name: None,
        }]
    );

    for relations in [
        "has_many: Comment via user_id as user_comments",
        "has_one: Profile via user_id as profile",
        "many_to_many: Role through user_roles linked role_id",
    ] {
        let schema = model_with(
            "",
            "name: text [required]",
            &format!("relations: {{ {relations} }}"),
        )
        .schema;
        assert!(schema.foreign_keys.is_empty(), "{relations}");
        assert!(schema.indexes.is_empty(), "{relations}");
    }
}

// The key a table shares with its target: a foreign key on the column of the
// primary key, without an index of its own.
#[test]
fn a_belongs_to_on_the_primary_key_adds_no_index() {
    let schema = parse_model_from_source(
        r#"model! {
            T, table: "t", columns: camelCase, pk: guild_id => i32, { name: text [required] },
            relations: { belongs_to: Guild via guild_id [cascade, cascade] }
        }"#,
    )
    .unwrap()
    .expect("model! source should parse")
    .schema;
    assert_eq!(
        schema.foreign_keys,
        [ParsedFk {
            from_column: "guildId".into(),
            to_table: "guild".into(),
            to_column: "id".into(),
            more_columns: Vec::new(),
            on_delete: FkAction::Cascade,
            on_update: FkAction::Cascade,
            name: None,
        }]
    );
    assert!(schema.indexes.is_empty());
}

// ── syntax_tree: collect_method_names ────────────────────────────────────────

// `MethodCall` arm: the method, then its receiver, then its arguments;
// `Call` arm: the function and the arguments; `_`: what is neither.
#[test]
fn the_method_names_are_found_through_calls_and_receivers() {
    assert_eq!(
        method_names_in_expr(&expr("x.b().c(y.e())")),
        ["c", "b", "e"]
    );
    assert_eq!(method_names_in_expr(&expr("f(g.h(), 1)")), ["h"]);
    assert_eq!(method_names_in_expr(&expr("a.f()(b.g())")), ["f", "g"]);
    for none in ["x", "1", "\"s\"", "(x.m())", "[x.m()]", "S { a: x.m() }"] {
        assert!(method_names_in_expr(&expr(none)).is_empty(), "{none}");
    }
}

// ── syntax_tree: collect_str_args ────────────────────────────────────────────

// `Lit::Str` arm, `MethodCall`, `Call`, `Macro` (parsed and not parsed) and
// `_` (a literal that is no string, a path, a tuple, an array).
#[test]
fn the_string_arguments_are_found_through_calls_and_macros() {
    let strings = |source: &str| extract_all_str_args(&expr(source));
    assert_eq!(strings("\"a\""), ["a"]);
    assert_eq!(strings("\"a\".to_string()"), ["a"]);
    assert_eq!(strings("x.f(\"b\", \"c\")"), ["b", "c"]);
    assert_eq!(strings("f(\"a\", g(\"b\"))"), ["a", "b"]);
    assert_eq!(strings("a.f(\"z\")(\"y\")"), ["z", "y"]);
    assert_eq!(
        strings("vec![\"a\".to_string(), \"b\".to_string()]"),
        ["a", "b"]
    );
    assert!(strings("foo!(fn x)").is_empty());
    for none in ["1", "'c'", "true", "x", "(\"a\", \"b\")", "[\"a\", \"b\"]"] {
        assert!(strings(none).is_empty(), "{none}");
    }
}

// ── syntax_tree: extract_alias_new_str ───────────────────────────────────────

// `MethodCall` arm (receiver, then arguments), `Call` arm (an alias with a
// literal, an alias with something else, another call around an alias), `_`.
#[test]
fn an_alias_is_found_in_receivers_arguments_and_calls() {
    let alias = |source: &str| extract_alias_new_str(&expr(source));
    assert_eq!(alias("Alias::new(\"x\").into_iden()"), Some("x".into()));
    assert_eq!(alias("sea_query::Alias::new(\"n\")"), Some("n".into()));
    assert_eq!(alias("foo.bar(Alias::new(\"y\"))"), Some("y".into()));
    assert_eq!(alias("wrap(Alias::new(\"z\"))"), Some("z".into()));
    assert_eq!(
        alias("a.m(Alias::new(\"r\")).k(Alias::new(\"s\"))"),
        Some("r".into())
    );
    assert_eq!(alias("foo.bar(1)"), None);
    assert_eq!(alias("Alias::new(name)"), None);
    assert_eq!(alias("Foo::new(\"n\")"), None);
    for none in [
        "x",
        "\"x\"",
        "S { a: Alias::new(\"q\") }",
        "(Alias::new(\"q\"))",
    ] {
        assert_eq!(alias(none), None, "{none}");
    }
}

// ── syntax_tree: extract_fk_action_value ─────────────────────────────────────

#[test]
fn a_foreign_key_action_is_read_from_its_last_segment() {
    let action = |source: &str| extract_fk_action_value(&expr(source));
    assert_eq!(action("ForeignKeyAction::Cascade"), FkAction::Cascade);
    assert_eq!(action("ForeignKeyAction::SetNull"), FkAction::SetNull);
    assert_eq!(action("ForeignKeyAction::Restrict"), FkAction::Restrict);
    assert_eq!(action("ForeignKeyAction::SetDefault"), FkAction::SetDefault);
    assert_eq!(action("Cascade"), FkAction::Cascade);
    // `_` arm and the other ways out: no action.
    assert_eq!(action("ForeignKeyAction::NoAction"), FkAction::NoAction);
    assert_eq!(action("ForeignKeyAction::Weird"), FkAction::NoAction);
    assert_eq!(action("cascade"), FkAction::NoAction);
    assert_eq!(action("\"Cascade\""), FkAction::NoAction);
}

// ── syntax_tree: extract_references_from_expr ────────────────────────────────

// `0`, `1` and `_` arms of the number of strings; a call that is no
// `references` is searched through its receiver and its arguments.
#[test]
fn references_gives_the_table_and_the_column_if_any() {
    let refs = |source: &str| extract_references_from_expr(&expr(source));
    assert_eq!(refs("a.references(foo)"), None);
    assert_eq!(refs("a.references(\"t\")"), Some(("t".into(), "id".into())));
    assert_eq!(
        refs("a.references(pair(\"t\", \"c\"))"),
        Some(("t".into(), "c".into()))
    );
    assert_eq!(
        refs("a.references(trio(\"t\", \"c\", \"d\"))"),
        Some(("t".into(), "c".into()))
    );
    assert_eq!(
        refs("a.references(\"t\").other()"),
        Some(("t".into(), "id".into()))
    );
    assert_eq!(
        refs("a.m(b.references(\"t\"))"),
        Some(("t".into(), "id".into()))
    );
    assert_eq!(refs("a.m(1)"), None);
    assert_eq!(refs("x"), None);
}

// A `references()` that names nothing is no key: it was read at its first
// argument, which it doesn't have.
#[test]
fn references_without_an_argument_is_no_key() {
    assert_eq!(extract_references_from_expr(&expr("a.references()")), None);
}

// ── syntax_tree: extract_str_from_call ───────────────────────────────────────

// `MethodCall` arm (receiver first, then arguments), `Call` arm (a literal
// argument, a nested one), `_`.
#[test]
fn the_first_string_of_a_call_is_found_receiver_first() {
    let first = |source: &str| extract_str_from_call(&expr(source));
    assert_eq!(first("foo(\"a\")"), Some("a".into()));
    assert_eq!(first("foo(1, bar(\"b\"))"), Some("b".into()));
    assert_eq!(first("foo(\"a\", bar(\"b\"))"), Some("a".into()));
    assert_eq!(first("foo(\"r\").m(bar(\"s\"))"), Some("r".into()));
    assert_eq!(first("x.m(bar(\"s\"))"), Some("s".into()));
    assert_eq!(first("foo(x)"), None);
    assert_eq!(first("x.m(y)"), None);
    // A literal met outside a call is not looked at: `_`.
    for none in ["\"a\"", "x", "x.m(\"s\")", "(foo(\"a\"))", "[foo(\"a\")]"] {
        assert_eq!(first(none), None, "{none}");
    }
}

// ── snapshot_tables: reading a snapshot back ──────────────────────────────────────────

fn read_columns(columns: &str) -> ParsedSchema {
    read_source(&format!(
        r#"manager.create_table(Table::create().table(Alias::new("t")){columns}.to_owned()).await?;"#
    ))
}

fn read_statements(statements: &str) -> ParsedSchema {
    read_source(&format!(
        r#"manager.create_table(Table::create().table(Alias::new("t")).to_owned()).await?; {statements}"#
    ))
}

fn read_source(body: &str) -> ParsedSchema {
    parse_seaorm_source(&format!(
        r#"impl MigrationTrait for Migration {{
            async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {{
                {body}
                Ok(())
            }}
        }}"#
    ))
    .unwrap()
}

fn column(chain: &str) -> String {
    format!(".col(ColumnDef::new(Alias::new(\"c\")){chain}.to_owned())")
}

// `extract_decimal_len_arg`: `Int` arm for both arguments; `_` for an
// argument that is no integer literal; a missing argument.
#[test]
fn a_decimal_len_is_read_back_from_two_integers() {
    let len = |chain: &str| read_columns(&column(chain)).columns[0].decimal_len;
    assert_eq!(len(".decimal_len(10, 2)"), Some((10, 2)));
    assert_eq!(len(".decimal()"), None);
    assert_eq!(len(".decimal_len(10)"), None);
    assert_eq!(len(".decimal_len()"), None);
    assert_eq!(len(".decimal_len(1.5, 2)"), None);
    assert_eq!(len(".decimal_len(10, x)"), None);
    assert_eq!(len(".decimal_len(10, \"2\")"), None);
}

// `extract_length_arg`: `Int` arm for the three methods; `_` for a first
// argument that is no integer literal; no argument; another method.
#[test]
fn a_length_is_read_back_from_its_integer_argument() {
    let len = |chain: &str| read_columns(&column(chain)).columns[0].max_length;
    assert_eq!(len(".string_len(80)"), Some(80));
    assert_eq!(len(".binary_len(255)"), Some(255));
    assert_eq!(len(".var_binary(16)"), Some(16));
    assert_eq!(len(".string()"), None);
    assert_eq!(len(".string_len()"), None);
    assert_eq!(len(".string_len(n)"), None);
    assert_eq!(len(".string_len(\"8\")"), None);
    assert_eq!(len(".string_len(StringLen::N(8))"), None);
    assert_eq!(len(".integer(80)"), None);
}

fn enum_column(column_type: &str) -> String {
    format!(".col(ColumnDef::new_with_type(Alias::new(\"mood\"), {column_type}).to_owned())")
}

const ENUM_STRUCT: &str = "ColumnType::Enum { name: Alias::new(\"Mood\").into_iden(), variants: vec![\"Calm\".to_string(), \"Angry\".to_string()] }";

fn read_enum(column_type: &str) -> (Option<String>, Vec<String>) {
    let schema = read_columns(&enum_column(column_type));
    let found = &schema.columns[0];
    (found.enum_name.clone(), found.enum_string_values.clone())
}

fn mood() -> (Option<String>, Vec<String>) {
    (Some("Mood".into()), vec!["Calm".into(), "Angry".into()])
}

// `extract_column_type_enum_struct`, `Struct` arm: the enum, the struct of
// another type, a struct that holds no name or no variants.
#[test]
fn an_enum_struct_gives_its_name_and_variants() {
    assert_eq!(read_enum(ENUM_STRUCT), mood());
    assert_eq!(
        read_enum("ColumnType::Enum { name: Alias::new(\"Mood\").into_iden() }"),
        (Some("Mood".into()), vec![])
    );
    assert_eq!(
        read_enum("ColumnType::Enum { variants: vec![\"Calm\".to_string()] }"),
        (None, vec![])
    );
    assert_eq!(
        read_enum(
            "ColumnType::Other { name: Alias::new(\"Mood\").into_iden(), variants: vec![\"Calm\".to_string()] }"
        ),
        (None, vec![])
    );
}

// `MethodCall` arm: in the receiver, in an argument, nowhere. `Call` arm: in
// an argument, nowhere.
#[test]
fn the_enum_is_found_through_method_and_function_calls() {
    assert_eq!(read_enum(&format!("wrap({ENUM_STRUCT})")), mood());
    assert_eq!(read_enum(&format!("{ENUM_STRUCT}.clone()")), mood());
    assert_eq!(read_enum(&format!("x.with({ENUM_STRUCT})")), mood());
    assert_eq!(read_enum("wrap(1)"), (None, vec![]));
    assert_eq!(read_enum("x.with(1)"), (None, vec![]));
}

// `If` arm: the enum is the value the `then` branch ends with. `_` of the
// last statement: an empty branch, or one that ends with a `;`. `_` of the
// expression: the enum is not looked for in a block, a parenthesis or the
// `else` branch.
#[test]
fn the_enum_of_a_condition_is_the_end_of_its_then_branch() {
    let string = "ColumnType::String(Default::default())";
    assert_eq!(
        read_enum(&format!(
            "if postgres {{ {ENUM_STRUCT} }} else {{ {string} }}"
        )),
        mood()
    );
    assert_eq!(
        read_enum(&format!(
            "if postgres {{ let _x = 1; {ENUM_STRUCT} }} else {{ {string} }}"
        )),
        mood()
    );
    assert_eq!(
        read_enum(&format!(
            "if postgres {{ {ENUM_STRUCT}; }} else {{ {string} }}"
        )),
        (None, vec![])
    );
    assert_eq!(
        read_enum(&format!("if postgres {{}} else {{ {string} }}")),
        (None, vec![])
    );
    assert_eq!(
        read_enum(&format!(
            "if postgres {{ {string} }} else {{ {ENUM_STRUCT} }}"
        )),
        (None, vec![])
    );
    assert_eq!(read_enum(&format!("({ENUM_STRUCT})")), (None, vec![]));
    assert_eq!(read_enum(&format!("{{ {ENUM_STRUCT} }}")), (None, vec![]));
    assert_eq!(read_enum("some_type"), (None, vec![]));
}

fn read_indexes(index: &str) -> Vec<ParsedIndex> {
    read_statements(&format!(
        "manager.create_index(Index::create(){index}.to_owned()).await?;"
    ))
    .indexes
}

// `extract_seaorm_index`: `name`, `col` (twice, in order) and `unique` arms.
#[test]
fn an_index_is_read_back_with_its_name_columns_and_uniqueness() {
    assert_eq!(
        read_indexes(
            r#".name("idx_t_a_b").table(Alias::new("t")).col(Alias::new("a")).col(Alias::new("b")).unique()"#
        ),
        [sample_index_on("idx_t_a_b", &["a", "b"], true)]
    );
    assert_eq!(
        read_indexes(r#".name("idx_t_a").table(Alias::new("t")).col(Alias::new("a"))"#),
        [sample_index_on("idx_t_a", &["a"], false)]
    );
    // A column given as a string call, as `extract_str_from_call` reads it.
    assert_eq!(
        read_indexes(r#".name("idx_t_a").col(IndexColumn::new("a"))"#),
        [sample_index_on("idx_t_a", &["a"], false)]
    );
}

// `_` arm: `table`, `if_not_exists` and the like change nothing. A `name`
// that is no string literal leaves the index unnamed: it is not read.
#[test]
fn an_index_ignores_the_calls_it_does_not_know() {
    assert_eq!(
        read_indexes(
            r#".if_not_exists().name("idx").table(Alias::new("t")).col(Alias::new("a")).full_text().primary()"#
        ),
        [sample_index_on("idx", &["a"], false)]
    );
    assert!(read_indexes(r#".name(idx_name).col(Alias::new("a"))"#).is_empty());
    assert!(read_indexes(r#".col(Alias::new("a"))"#).is_empty());
    assert_eq!(
        read_indexes(r#".name("idx")"#),
        [sample_index_on("idx", &[], false)]
    );
    // A column that is neither an alias nor a string call is dropped.
    assert_eq!(
        read_indexes(r#".name("idx").col(some_column).col(Alias::new("b"))"#),
        [sample_index_on("idx", &["b"], false)]
    );
}

fn read_keys(key: &str) -> Vec<ParsedFk> {
    read_statements(&format!(
        "manager.create_foreign_key(ForeignKey::create(){key}.to_owned()).await?;"
    ))
    .foreign_keys
}

fn fk(
    from: &str,
    to_table: &str,
    to_column: &str,
    on_delete: FkAction,
    on_update: FkAction,
) -> ParsedFk {
    ParsedFk {
        from_column: from.into(),
        to_table: to_table.into(),
        to_column: to_column.into(),
        more_columns: Vec::new(),
        on_delete,
        on_update,
        name: None,
    }
}

// `extract_seaorm_fk`: `from` and `to` with two arguments, `on_delete` and
// `on_update` each with its own value.
#[test]
fn a_key_is_read_back_with_its_columns_and_actions() {
    assert_eq!(
        read_keys(
            r#".name("fk").from(Alias::new("t"), Alias::new("a")).to(Alias::new("p"), Alias::new("c")).on_delete(ForeignKeyAction::Restrict).on_update(ForeignKeyAction::Cascade)"#
        ),
        [ParsedFk {
            name: Some("fk".into()),
            ..fk("a", "p", "c", FkAction::Restrict, FkAction::Cascade)
        }]
    );
    assert_eq!(
        read_keys(
            r#".from(Alias::new("t"), Alias::new("a")).to(Alias::new("p"), Alias::new("c")).on_delete(ForeignKeyAction::SetNull).on_update(ForeignKeyAction::SetDefault)"#
        ),
        [fk("a", "p", "c", FkAction::SetNull, FkAction::SetDefault)]
    );
}

// Defaults: no action given is `NoAction`; a `to` whose column is no alias
// has the column `id`. Guards: `from` or `to` with fewer than two arguments
// go to `_` and leave the key incomplete, so it is not read. `_` also takes
// `name`, and an `on_delete` with no argument changes nothing.
#[test]
fn a_key_with_less_than_everything_is_read_with_its_defaults_or_not_at_all() {
    assert_eq!(
        read_keys(
            r#".name("fk").from(Alias::new("t"), Alias::new("a")).to(Alias::new("p"), Alias::new("c"))"#
        ),
        [ParsedFk {
            name: Some("fk".into()),
            ..fk("a", "p", "c", FkAction::NoAction, FkAction::NoAction)
        }]
    );
    assert_eq!(
        read_keys(
            r#".from(Alias::new("t"), Alias::new("a")).to(Alias::new("p"), other).on_delete().on_update()"#
        ),
        [fk("a", "p", "id", FkAction::NoAction, FkAction::NoAction)]
    );
    assert!(read_keys(r#".from(Alias::new("a")).to(Alias::new("p"), Alias::new("c"))"#).is_empty());
    assert!(read_keys(r#".from(Alias::new("t"), Alias::new("a")).to(Alias::new("p"))"#).is_empty());
    assert!(read_keys(r#".from(Alias::new("t"), Alias::new("a"))"#).is_empty());
    assert!(read_keys(r#".to(Alias::new("p"), Alias::new("c"))"#).is_empty());
    assert!(
        read_keys(r#".from(Alias::new("t"), a).to(Alias::new("p"), Alias::new("c"))"#).is_empty()
    );
}
