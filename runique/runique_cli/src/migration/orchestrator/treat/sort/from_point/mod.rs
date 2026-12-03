//! Orchestrator 2.1.3: the migration each file of the run starts from.
use super::*;

/// A file of the run, as the sort lists it: its stage, the name of its
/// module, and the migration it starts from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RunFile {
    pub(crate) stage: Stage,
    pub(crate) module: String,
    pub(crate) from: String,
}

impl RunFile {
    /// What the file is about, as its name says it.
    pub(crate) fn target(&self) -> Option<ModuleTarget<'_>> {
        module_target(&self.module)
    }
}

/// Says, for each file of `files`, the files of the run in the order they
/// are written, which migration it starts from: the last one about the same
/// thing among `starting_points`, the migrations of the project, and the
/// files the run puts before it; `none` when there is none.
pub(crate) fn from_point(files: Vec<(Stage, String)>, starting_points: &[String]) -> Vec<RunFile> {
    let mut before: Vec<String> = starting_points.to_vec();
    files
        .into_iter()
        .map(|(stage, module)| {
            let target = module_target(&module);
            let from = before
                .iter()
                .rev()
                .find(|known| target.is_some() && module_target(known) == target)
                .map_or("none", String::as_str)
                .to_string();
            before.push(module.clone());
            RunFile {
                stage,
                module,
                from,
            }
        })
        .collect()
}

/// The module of the file of `stage` about `target`, among the files of the
/// run; `None` when the run has no such file.
pub(crate) fn module_of<'a>(
    files: &'a [RunFile],
    stage: Stage,
    target: ModuleTarget<'_>,
) -> Option<&'a str> {
    files
        .iter()
        .find(|file| file.stage == stage && file.target() == Some(target))
        .map(|file| file.module.as_str())
}

/// What each file of the run starts from: the files of the run, listed
/// once in the order they are written, each with the migration it starts
/// from. The build and the writing both read this list.
pub(crate) struct SortFromPoint {
    pub(crate) from: Vec<RunFile>,
}

impl SortFromPoint {
    /// Lists the files of the run on what the variants answered (`diff`)
    /// and the order of the tables (`order`), and says which migration each
    /// starts from among `starting_points` and the files before it. The
    /// files are named here: with the first second, from now on, that no
    /// migration of `starting_points` carries, a migration that was applied
    /// being never written again.
    pub(crate) fn of(diff: &Diff, order: &SortOrder, starting_points: &[String]) -> Self {
        let timestamp = timestamp(Utc::now(), starting_points);
        Self {
            from: from_point(run_files(&timestamp, diff, order), starting_points),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed(files: &[(Stage, &str)]) -> Vec<(Stage, String)> {
        files
            .iter()
            .map(|(stage, module)| (*stage, (*module).to_string()))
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

    #[test]
    fn the_module_of_a_file_is_found_by_its_stage_and_what_it_is_about() {
        let files = from_point(
            listed(&[
                (Stage::RenameEnums, "m20260101_000000_rename_category_enum"),
                (Stage::Tables, "m20260101_000000_alter_category_table"),
                (Stage::Tables, "m20260101_000000_extend_users_table"),
                (Stage::EnumValues, "m20260101_000000_alter_category_enum"),
            ]),
            &[],
        );
        let category = ModuleTarget::Enum("category");
        assert_eq!(
            module_of(&files, Stage::RenameEnums, category),
            Some("m20260101_000000_rename_category_enum")
        );
        assert_eq!(
            module_of(&files, Stage::EnumValues, category),
            Some("m20260101_000000_alter_category_enum")
        );
        assert_eq!(
            module_of(&files, Stage::Tables, ModuleTarget::Table("category")),
            Some("m20260101_000000_alter_category_table")
        );
        assert_eq!(
            module_of(&files, Stage::Tables, ModuleTarget::Extend("users")),
            Some("m20260101_000000_extend_users_table")
        );
        // Not in this stage, or not this kind of thing.
        assert_eq!(module_of(&files, Stage::CreateEnums, category), None);
        assert_eq!(
            module_of(&files, Stage::Tables, ModuleTarget::Table("users")),
            None
        );
        assert_eq!(files[1].target(), Some(ModuleTarget::Table("category")));
    }
}
