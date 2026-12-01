//! Keys of `cli.new_project`.
pub mod error {
    pub const FOLDER_EXISTS: &str = "cli.new_project.error.folder_exists";
    pub const NAME_DASH: &str = "cli.new_project.error.name_dash";
    pub const NAME_DIGIT: &str = "cli.new_project.error.name_digit";
    pub const NAME_EMPTY: &str = "cli.new_project.error.name_empty";
    pub const NAME_INVALID: &str = "cli.new_project.error.name_invalid";
    pub const NAME_RESERVED: &str = "cli.new_project.error.name_reserved";
}
pub mod hint {
    pub const CARGO_RUN: &str = "cli.new_project.hint.cargo_run";
    pub const CD: &str = "cli.new_project.hint.cd";
    pub const MIGRATION_UP: &str = "cli.new_project.hint.migration_up";
}
pub mod info {
    pub const CREATING_PROJECT: &str = "cli.new_project.info.creating_project";
    pub const GETTING_STARTED: &str = "cli.new_project.info.getting_started";
    pub const PROJECT_CREATED: &str = "cli.new_project.info.project_created";
}
