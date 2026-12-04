//! BuilderOrder 2, the files: the migration each file of the run starts from.
use super::*;

/// A file of the run, as the organizer hands it to the build: the name of
/// its module, the migration it starts from, and what it changes.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RunFile {
    pub(crate) module: String,
    pub(crate) from: String,
    pub(crate) changes: FileChanges,
}

/// Says, for each file of `files`, the files of the run in the order they
/// are written, which migration it starts from: the last one about the same
/// thing among `starting_points`, the migrations of the project, and the
/// files the run puts before it; `none` when there is none.
pub(crate) fn from_point(
    files: Vec<(FileChanges, String)>,
    starting_points: &[String],
) -> Vec<RunFile> {
    let mut before: Vec<String> = starting_points.to_vec();
    files
        .into_iter()
        .map(|(changes, module)| {
            let target = module_target(&module);
            let from = before
                .iter()
                .rev()
                .find(|known| target.is_some() && module_target(known) == target)
                .map_or("none", String::as_str)
                .to_string();
            before.push(module.clone());
            RunFile {
                module,
                from,
                changes,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed(files: &[(Stage, &str)]) -> Vec<(FileChanges, String)> {
        files
            .iter()
            .map(|(stage, module)| (FileChanges::of_stage(*stage), (*module).to_string()))
            .collect()
    }

    fn from_of(files: &[RunFile]) -> Vec<&str> {
        files.iter().map(|file| file.from.as_str()).collect()
    }

    // The last one about the same thing, by its whole name: `post`,
    // `post_tag` and `post_table` are three tables.
    #[test]
    fn a_file_starts_from_the_last_migration_about_the_same_table() {
        let starting_points = [
            "m20250101_000000_create_post_table".to_string(),
            "m20250101_000000_create_post_table_table".to_string(),
            "m20250101_000000_create_post_tag_table".to_string(),
            "m20250102_000000_alter_post_table".to_string(),
        ];
        let files = from_point(
            listed(&[
                (Stage::Tables, "m20260101_000000_alter_post_table"),
                (Stage::Tables, "m20260101_000000_alter_post_tag_table"),
                (Stage::Tables, "m20260101_000000_alter_post_table_table"),
                (Stage::Tables, "m20260101_000000_create_page_table"),
            ]),
            &starting_points,
        );
        assert_eq!(
            from_of(&files),
            [
                "m20250102_000000_alter_post_table",
                "m20250101_000000_create_post_tag_table",
                "m20250101_000000_create_post_table_table",
                "none",
            ]
        );
    }

    // A table, an extension and an enum of one name are three things.
    #[test]
    fn a_table_an_extension_and_an_enum_of_one_name_do_not_cross() {
        let starting_points = [
            "m20250101_000000_create_category_enum".to_string(),
            "m20250101_000000_create_category_table".to_string(),
            "m20250101_000000_extend_category_table".to_string(),
        ];
        let files = from_point(
            listed(&[
                (Stage::Tables, "m20260101_000000_alter_category_table"),
                (Stage::Tables, "m20260101_000000_extend_category_table"),
                (Stage::EnumValues, "m20260101_000000_alter_category_enum"),
            ]),
            &starting_points,
        );
        assert_eq!(
            from_of(&files),
            [
                "m20250101_000000_create_category_table",
                "m20250101_000000_extend_category_table",
                "m20250101_000000_create_category_enum",
            ]
        );
    }

    // A file the run puts before counts like a starting point: an enum
    // renamed then given a value has two files, the second starting from
    // the first.
    #[test]
    fn a_file_starts_from_the_file_the_run_puts_before_it() {
        let files = from_point(
            listed(&[
                (Stage::RenameEnums, "m20260101_000000_rename_category_enum"),
                (Stage::EnumValues, "m20260101_000000_alter_category_enum"),
            ]),
            &["m20250101_000000_create_genre_enum".to_string()],
        );
        assert_eq!(
            from_of(&files),
            ["none", "m20260101_000000_rename_category_enum"]
        );
    }

    // A module Runique didn't name is about nothing: never a starting point.
    #[test]
    fn a_module_runique_did_not_name_is_no_starting_point() {
        let files = from_point(
            listed(&[(Stage::Tables, "m20260101_000000_alter_post_table")]),
            &["seed_the_post_table".to_string()],
        );
        assert_eq!(from_of(&files), ["none"]);
        assert!(from_point(Vec::new(), &[]).is_empty());
    }
}
