use crate::migration::types::{ParsedFk, RenamedKey};

/// A foreign key of the table `table` that changes its name: a table its
/// name holds was renamed.
#[derive(Clone, Debug, PartialEq)]
pub struct RenameKey {
    pub table: String,
    pub key: RenamedKey,
}

impl RenameKey {
    /// The key as its snapshot holds it, to the name its target had, then
    /// as the model declares it now.
    pub(crate) fn sides(&self) -> (ParsedFk, ParsedFk) {
        (
            ParsedFk {
                to_table: self.key.old_target.clone(),
                ..self.key.key.clone()
            },
            self.key.key.clone(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::key::sample_key;

    #[test]
    fn the_first_side_points_to_the_former_target_and_the_second_to_the_new_one() {
        let now = ParsedFk {
            to_table: "writers".into(),
            ..sample_key()
        };
        let renamed = RenameKey {
            table: "books".into(),
            key: RenamedKey {
                old_table: "books".into(),
                old_target: "authors".into(),
                key: now.clone(),
                target_at_run: "writers".into(),
            },
        };
        assert_eq!(renamed.sides(), (sample_key(), now));
    }
}
