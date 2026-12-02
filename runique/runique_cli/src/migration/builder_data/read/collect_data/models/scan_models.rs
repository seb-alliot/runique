use super::*;

/// Scans every `.rs` file in `entities_path` for `model!{}` schemas and
/// parses each one. A `belongs_to` target is resolved the way the `model!{}`
/// macro resolves it — the entity module of that name, i.e. the file
/// `<target>.rs`, or a framework table — and its FK then references that
/// model's real table and primary key; a target that matches nothing is an
/// error. Skips the framework's own tables (`eihwaz_*`).
///
/// The three steps of the read, one after the other: the files are read
/// (`read_models`, `read_extend_blocks`), put in form (`treat_models`), then
/// checked: what could not be read is refused first (`validate_files`), then
/// the models that can't stand together (`validate_models`).
pub fn scan_models(entities_path: &str) -> Result<ScannedEntities> {
    let mut unreadable = Vec::new();
    let files = read_models(entities_path, &mut unreadable);
    let blocks = read_extend_blocks(entities_path, &mut unreadable);
    validate_files(unreadable)?;
    let treated = treat_models(files, &blocks);
    validate_models(
        &treated.schemas,
        &treated.paused,
        &treated.checks,
        entities_path,
    )?;
    Ok(ScannedEntities {
        schemas: treated.schemas,
        paused: treated.paused,
        renames: treated.renames,
    })
}
