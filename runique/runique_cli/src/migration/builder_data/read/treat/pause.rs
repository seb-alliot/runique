use crate::migration::builder_data::read::ReadState;

impl ReadState {
    /// Sets `table` aside for this run, as a model declared `managed: false`:
    /// no variant compares, renames nor drops it. A table renamed by its
    /// model goes under both names: under one only, the former name would
    /// be dropped, or the new one created. The tables that take or leave one
    /// of these names go with it.
    pub(crate) fn pause(&mut self, table: &str) {
        let mut names = vec![table.to_string()];
        let mut read = 0;
        while let Some(name) = names.get(read).cloned() {
            for change in &self.renames {
                for (known, other) in [(&change.to, &change.from), (&change.from, &change.to)] {
                    if *known == name && !names.contains(other) {
                        names.push(other.clone());
                    }
                }
            }
            read += 1;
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
        data::table::sample_table,
    };

    #[test]
    fn a_paused_table_leaves_the_models_and_its_renamed_side_goes_with_it() {
        for paused in ["writers", "authors"] {
            let mut state = ReadState {
                models: vec![sample_table("writers"), sample_table("books")],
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

    // `a` takes the name `b` leaves, `b` the one `c` leaves: one set aside
    // keeps its name, so the others can't take it.
    #[test]
    fn the_tables_that_pass_their_names_on_are_paused_together() {
        let change = |from: &str, to: &str| NameChange {
            from: from.into(),
            to: to.into(),
        };
        for paused in ["b", "c", "d"] {
            let mut state = ReadState {
                models: ["b", "c", "d", "books"].map(sample_table).to_vec(),
                renames: vec![change("a", "b"), change("b", "c"), change("c", "d")],
                ..ReadState::default()
            };
            state.pause(paused);
            assert_eq!(state.models, [sample_table("books")], "{paused}");
            state.paused.sort();
            assert_eq!(state.paused, ["a", "b", "c", "d"], "{paused}");
        }
    }

    #[test]
    fn a_paused_framework_table_leaves_the_extend_blocks() {
        let mut state = ReadState {
            extensions: vec![sample_table("eihwaz_users"), sample_table("eihwaz_groupes")],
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
            models: vec![sample_table("books")],
            ..ReadState::default()
        };
        state.pause("books");
        state.pause("books");
        assert_eq!(state.paused, ["books"]);
    }
}
