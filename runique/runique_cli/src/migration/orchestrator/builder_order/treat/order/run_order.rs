use super::FileChanges;
use crate::migration::data::Order;

/// `files`, each with what it changes, in the order the run writes them:
/// stage after stage (`Order::of`), the files of a stage as they were given.
pub(crate) fn run_order(mut files: Vec<(FileChanges, String)>) -> Vec<(FileChanges, String)> {
    files.sort_by_key(|(changes, _)| Order::of(changes.stage()));
    files
}

#[cfg(test)]
mod tests {
    use super::{super::Stage, *};

    #[test]
    fn files_come_stage_after_stage_and_keep_their_order_inside_one() {
        assert_eq!(
            run_order(FileChanges::listed(&[
                (Stage::DropTables, "drop"),
                (Stage::Tables, "second"),
                (Stage::EnumValues, "values"),
                (Stage::Tables, "first"),
                (Stage::AddEnumValues, "add"),
                (Stage::RenameEnums, "rename"),
                (Stage::CreateEnums, "create"),
            ])),
            FileChanges::listed(&[
                (Stage::CreateEnums, "create"),
                (Stage::RenameEnums, "rename"),
                (Stage::AddEnumValues, "add"),
                (Stage::Tables, "second"),
                (Stage::Tables, "first"),
                (Stage::EnumValues, "values"),
                (Stage::DropTables, "drop"),
            ])
        );
        assert!(run_order(Vec::new()).is_empty());
    }
}
