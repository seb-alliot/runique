use runique_dsl::ast::{IndexMethod, IndexTest, IndexValue};

use crate::migration::{
    data::{by_manager, text},
    types::{ParsedCondition, ParsedIndex},
};

/// The `create_index` statement itself, without any check around it. What it
/// writes is what `extract_seaorm_index` reads back from a snapshot.
pub(super) fn statement(table: &str, index: &ParsedIndex) -> String {
    let index = definition(table, index, "                ");
    by_manager("create_index", &index, "        ")
}

/// The `Index::create()` chain of `index`, each line after `indent`, left
/// open for what closes it.
pub(crate) fn definition(table: &str, index: &ParsedIndex, indent: &str) -> String {
    let mut lines = vec![
        "Index::create()".to_string(),
        format!("    .name(\"{}\")", index.name),
        format!("    .table(Alias::new(\"{table}\"))"),
    ];
    if index.method.is_some() {
        lines.push("    .index_type(IndexType::Custom(Alias::new(\"gin\").into_iden()))".into());
    }
    for name in &index.columns {
        lines.push(format!("    .col({})", column(name, index.method.as_ref())));
    }
    if index.unique {
        lines.push("    .unique()".into());
    }
    for condition in &index.condition {
        lines.push(format!("    .and_where({})", test(condition)));
    }
    lines
        .iter()
        .map(|line| format!("{indent}{line}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The column as the index holds it. PostgreSQL only uses an index for a
/// search written on the same expression: `search!` writes `icontains` on
/// `LOWER(column)`.
fn column(name: &str, method: Option<&IndexMethod>) -> String {
    let trigrams = ".with_operator_class(Alias::new(\"gin_trgm_ops\"))";
    match method {
        None => format!("Alias::new(\"{name}\")"),
        Some(IndexMethod::Contains) => {
            format!("IndexColumn::from(Alias::new(\"{name}\")){trigrams}")
        }
        Some(IndexMethod::IContains) => {
            format!("IndexColumn::from(Func::lower(Expr::col(Alias::new(\"{name}\")))){trigrams}")
        }
        Some(IndexMethod::FullText(config)) => format!(
            "Func::cust(Alias::new(\"to_tsvector\")).arg({}).arg(Expr::col(Alias::new(\"{name}\")))",
            text(config)
        ),
    }
}

fn test(condition: &ParsedCondition) -> String {
    let test = match &condition.test {
        IndexTest::IsNull => "is_null()".to_string(),
        IndexTest::NotNull => "is_not_null()".to_string(),
        IndexTest::Eq(against) => format!("eq({})", value(against)),
        IndexTest::Ne(against) => format!("ne({})", value(against)),
    };
    format!("Expr::col(Alias::new(\"{}\")).{test}", condition.column)
}

fn value(value: &IndexValue) -> String {
    match value {
        IndexValue::Text(value) => text(value),
        IndexValue::Integer(value) => format!("{value}i64"),
        IndexValue::Float(value) => format!("{value}f64"),
        IndexValue::Bool(value) => value.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::index::sample_index_on;

    #[test]
    fn an_index_names_its_table_and_each_of_its_columns() {
        assert_eq!(
            statement(
                "books",
                &sample_index_on("idx_books_a_b", &["a", "b"], false)
            ),
            "        manager\n            .create_index(\n                Index::create()\n                    .name(\"idx_books_a_b\")\n                    .table(Alias::new(\"books\"))\n                    .col(Alias::new(\"a\"))\n                    .col(Alias::new(\"b\"))\n                    .to_owned(),\n            )\n            .await?;\n"
        );
    }

    #[test]
    fn a_unique_index_says_so_after_its_columns() {
        assert_eq!(
            statement("books", &sample_index_on("idx_books_a", &["a"], true)),
            "        manager\n            .create_index(\n                Index::create()\n                    .name(\"idx_books_a\")\n                    .table(Alias::new(\"books\"))\n                    .col(Alias::new(\"a\"))\n                    .unique()\n                    .to_owned(),\n            )\n            .await?;\n"
        );
    }

    #[test]
    fn each_test_of_the_condition_has_its_line() {
        let on = |column: &str, test| ParsedCondition {
            column: column.into(),
            test,
        };
        let index = ParsedIndex {
            condition: vec![
                on("guildId", IndexTest::IsNull),
                on("kind", IndexTest::Ne(IndexValue::Text("a\"b".into()))),
                on("hits", IndexTest::Eq(IndexValue::Integer(-1))),
            ],
            ..sample_index_on("i", &["a"], true)
        };
        assert!(
            statement("books", &index).contains(
                "                    .unique()\n                    .and_where(Expr::col(Alias::new(\"guildId\")).is_null())\n                    .and_where(Expr::col(Alias::new(\"kind\")).ne(\"a\\\"b\"))\n                    .and_where(Expr::col(Alias::new(\"hits\")).eq(-1i64))\n"
            )
        );
    }
}
