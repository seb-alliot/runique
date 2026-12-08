use std::fs;

use anyhow::{Context, Result};

use crate::{migration::*, utils::Refusal};

/// Refuses two migrations of `lib.rs` that say they start from the same one
/// for the same table: they were written in parallel, and Runique can't tell
/// which one the table should follow. A migration that doesn't say where it
/// starts from is left out; one whose file can't be read is refused.
pub fn check_parallel(migrations_path: &str) -> Result<()> {
    // (what it is about, started from, module)
    let mut seen: Vec<(String, String, String)> = Vec::new();
    let mut clashes: Vec<String> = Vec::new();
    // The modules that clash: what each is about says where the refusal goes.
    let mut clashing: Vec<String> = Vec::new();
    for module in lib_modules(migrations_path)? {
        let Some(target) = module_target(&module) else {
            continue;
        };
        let path = format!("{migrations_path}/{module}.rs");
        let content = fs::read_to_string(&path).with_context(|| {
            Refusal::new(
                runique_i18n::keys::cli::makemigrations::error::CANNOT_READ_FILE,
                [&path],
            )
            .about_file(&path)
        })?;
        let Some(from) = started_from(&content) else {
            continue;
        };
        // A table, an extension and an enum of one name are three things.
        let about = format!("{target:?}");
        if let Some((.., other)) = seen.iter().find(|(a, f, _)| *a == about && f == from) {
            clashes.push(format!("{}: {other}, {module}", target.name()));
            clashing.push(module.clone());
        }
        seen.push((about, from.to_string(), module.clone()));
    }
    if clashes.is_empty() {
        return Ok(());
    }
    let refusal = clashing
        .iter()
        .filter_map(|module| module_target(module))
        .fold(
            Refusal::new(
                runique_i18n::keys::cli::makemigrations::error::PARALLEL_CHANGES,
                [clashes.join("\n  ")],
            ),
            |refusal, target| match target {
                ModuleTarget::Table(table) | ModuleTarget::Extend(table) => {
                    refusal.about_table(table)
                }
                ModuleTarget::Enum(name) => refusal.about_enum(name),
            },
        );
    Err(refusal.into())
}
