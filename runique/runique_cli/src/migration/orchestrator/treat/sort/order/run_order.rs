use super::Stage;
use crate::migration::data::Order;

/// `files`, each with its stage, in the order the run writes them: stage
/// after stage (`Order::of`), the files of a stage as they were given.
pub(crate) fn run_order(mut files: Vec<(Stage, String)>) -> Vec<(Stage, String)> {
    files.sort_by_key(|(stage, _)| Order::of(*stage));
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_come_stage_after_stage_and_keep_their_order_inside_one() {
        let file = |stage: Stage, module: &str| (stage, module.to_string());
        assert_eq!(
            run_order(vec![
                file(Stage::DropTables, "drop"),
                file(Stage::Tables, "second"),
                file(Stage::EnumValues, "values"),
                file(Stage::Tables, "first"),
                file(Stage::RenameEnums, "rename"),
                file(Stage::CreateEnums, "create"),
            ]),
            [
                file(Stage::CreateEnums, "create"),
                file(Stage::RenameEnums, "rename"),
                file(Stage::Tables, "second"),
                file(Stage::Tables, "first"),
                file(Stage::EnumValues, "values"),
                file(Stage::DropTables, "drop"),
            ]
        );
        assert!(run_order(Vec::new()).is_empty());
    }
}
