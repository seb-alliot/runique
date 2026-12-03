use crate::migration::builder_data::read::ReadState;

impl ReadState {
    /// Sets `table` aside for this run, as a model declared `managed: false`:
    /// no variant compares, renames nor drops it. A table renamed by its
    /// model goes under both names: under one only, the former name would
    /// be dropped, or the new one created.
    pub(crate) fn pause(&mut self, table: &str) {
        let mut names = vec![table.to_string()];
        for change in &self.renames {
            if change.to == table {
                names.push(change.from.clone());
            }
            if change.from == table {
                names.push(change.to.clone());
            }
        }
        self.models
            .retain(|schema| !names.contains(&schema.table_name));
        self.extensions.retain(|block| block.table_name != table);
        for name in names {
            if !self.paused.contains(&name) {
                self.paused.push(name);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::migration::{
        builder_data::read::{ReadState, treat::NameChange},
        types::ParsedSchema,
    };

    fn schema(table: &str) -> ParsedSchema {
        ParsedSchema {
            table_name: table.into(),
            ..ParsedSchema::default()
        }
    }

    #[test]
    fn a_paused_table_leaves_the_models_and_its_renamed_side_goes_with_it() {
        for paused in ["writers", "authors"] {
            let mut state = ReadState {
                models: vec![schema("writers"), schema("books")],
                renames: vec![NameChange {
                    from: "authors".into(),
                    to: "writers".into(),
                }],
                ..ReadState::default()
            };
            state.pause(paused);
            let models: Vec<&str> = state.models.iter().map(|s| s.table_name.as_str()).collect();
            assert_eq!(models, ["books"], "{paused}");
            assert!(state.paused.contains(&"writers".to_string()), "{paused}");
            assert!(state.paused.contains(&"authors".to_string()), "{paused}");
        }
    }

    #[test]
    fn a_paused_framework_table_leaves_the_extend_blocks() {
        let mut state = ReadState {
            extensions: vec![schema("eihwaz_users"), schema("eihwaz_groupes")],
            ..ReadState::default()
        };
        state.pause("eihwaz_users");
        let blocks: Vec<&str> = state
            .extensions
            .iter()
            .map(|s| s.table_name.as_str())
            .collect();
        assert_eq!(blocks, ["eihwaz_groupes"]);
        assert_eq!(state.paused, ["eihwaz_users"]);
    }

    #[test]
    fn pausing_twice_names_the_table_once() {
        let mut state = ReadState {
            models: vec![schema("books")],
            ..ReadState::default()
        };
        state.pause("books");
        state.pause("books");
        assert_eq!(state.paused, ["books"]);
    }
}
