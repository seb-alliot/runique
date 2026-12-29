//! `runique new`: the project created, then the commands to run next.
use std::path::Path;

use anyhow::Result;
use runique_i18n::{t, tf};

use super::{project_files::write_project_files, project_name::validate_project_name};
use crate::migration::utils::recover::repair_interrupted_run;

/// Scaffolds a new Runique project named `name`: creates the standard directory
/// layout, writes the bundled example files (views, forms, templates, CSS,
/// `Cargo.toml`) and its `migration` crate, and generates a fresh random
/// `SECRET_KEY` into `.env`.
/// Fails if `name` is invalid or a folder with that name already exists.
pub fn create_new_project(name: &str) -> Result<()> {
    validate_project_name(name)?;

    let project_dir = Path::new(name);
    // A creation the power cut short is taken back first: the folder it left
    // would otherwise be refused as an existing project.
    if repair_interrupted_run(project_dir)? {
        crate::master::display::run_repaired(project_dir);
    }
    if project_dir.exists() {
        anyhow::bail!(
            "{}",
            tf(
                runique_i18n::keys::cli::new_project::error::FOLDER_EXISTS,
                &[&name]
            )
        );
    }

    println!(
        "🦀 {}",
        tf(
            runique_i18n::keys::cli::new_project::info::CREATING_PROJECT,
            &[&name]
        )
    );
    let runique_version = crate::versions::VERSION;

    // Every file of the project in one batch: all of them, or nothing at all
    write_project_files(project_dir, name, runique_version)?;

    println!(
        "  {}",
        tf(
            runique_i18n::keys::cli::new_project::info::PROJECT_CREATED,
            &[&name]
        )
    );
    println!(
        "\n  {}",
        t(runique_i18n::keys::cli::new_project::info::GETTING_STARTED)
    );
    println!(
        "  {}",
        tf(runique_i18n::keys::cli::new_project::hint::CD, &[&name])
    );
    // Before `cargo run`: the framework's tables (accounts, sessions) must
    // exist, or the first request fails on a missing table.
    println!(
        "  {}",
        t(runique_i18n::keys::cli::new_project::hint::MIGRATION_UP)
    );
    println!(
        "  {}",
        t(runique_i18n::keys::cli::new_project::hint::CARGO_RUN)
    );

    Ok(())
}
