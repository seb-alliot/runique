//! `new` command: scaffolds a new Runique project (files, dependencies, SECRET_KEY).
mod create_project;
mod project_files;
mod project_name;
pub use create_project::create_new_project;
