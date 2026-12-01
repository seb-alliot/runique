use crate::migration::data::by_manager;

/// The `create_index` statement itself, without any check around it.
pub(super) fn statement(table: &str, name: &str, columns: &[String], unique: bool) -> String {
    let mut statement = format!(
        "                Index::create()\n                    .name(\"{name}\")\n                    .table(Alias::new(\"{table}\"))"
    );
    for column in columns {
        statement.push_str(&format!(
            "\n                    .col(Alias::new(\"{column}\"))"
        ));
    }
    if unique {
        statement.push_str("\n                    .unique()");
    }
    by_manager("create_index", &statement, "        ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_index_names_its_table_and_each_of_its_columns() {
        assert_eq!(
            statement("books", "idx_books_a_b", &["a".into(), "b".into()], false),
            "        manager\n            .create_index(\n                Index::create()\n                    .name(\"idx_books_a_b\")\n                    .table(Alias::new(\"books\"))\n                    .col(Alias::new(\"a\"))\n                    .col(Alias::new(\"b\"))\n                    .to_owned(),\n            )\n            .await?;\n"
        );
    }

    #[test]
    fn a_unique_index_says_so_after_its_columns() {
        assert_eq!(
            statement("books", "idx_books_a", &["a".into()], true),
            "        manager\n            .create_index(\n                Index::create()\n                    .name(\"idx_books_a\")\n                    .table(Alias::new(\"books\"))\n                    .col(Alias::new(\"a\"))\n                    .unique()\n                    .to_owned(),\n            )\n            .await?;\n"
        );
    }
}
