use crate::migration::{builder_data::read::ReadState, data::column::Fill};

impl ReadState {
    /// Records the value (`value`, as Rust) the rows of `table` take in its
    /// column `column`, added or made required by this run: kept on the
    /// column, so that the answers given again still have it.
    pub(crate) fn fill(&mut self, table: &str, column: &str, value: &str) {
        self.models
            .iter_mut()
            .chain(&mut self.extensions)
            .filter(|schema| schema.table_name == table)
            .flat_map(|schema| &mut schema.columns)
            .filter(|found| found.name == column)
            .for_each(|found| found.fill = Some(Fill::Given(value.to_string())));
    }
}

#[cfg(test)]
mod tests {
    use crate::migration::{
        builder_data::read::ReadState,
        data::{
            column::{Fill, sample_column},
            table::sample_table,
        },
        types::ParsedSchema,
    };

    #[test]
    fn the_value_is_kept_on_the_column_of_a_model_or_of_a_block() {
        let with_columns = |name: &str| ParsedSchema {
            columns: vec![sample_column("pages"), sample_column("title")],
            ..sample_table(name)
        };
        let mut state = ReadState {
            models: vec![with_columns("books"), with_columns("notes")],
            extensions: vec![with_columns("eihwaz_users")],
            ..ReadState::default()
        };
        state.fill("books", "pages", "1");
        state.fill("eihwaz_users", "title", "2");

        let filled: Vec<(&str, &str, &Fill)> = state
            .models
            .iter()
            .chain(&state.extensions)
            .flat_map(|schema| {
                schema.columns.iter().filter_map(|column| {
                    Some((
                        schema.table_name.as_str(),
                        column.name.as_str(),
                        column.fill.as_ref()?,
                    ))
                })
            })
            .collect();
        assert_eq!(
            filled,
            [
                ("books", "pages", &Fill::Given("1".into())),
                ("eihwaz_users", "title", &Fill::Given("2".into()))
            ]
        );
    }
}
