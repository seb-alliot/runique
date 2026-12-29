use std::{fs, path::Path};

use crate::{
    migration::{
        builder_data::read::{
            collect_data::{
                models::read_rust_files::read_rust_files, snapshots::enum_snapshot_dir,
            },
            treat::parse_enum_snapshot,
        },
        data::enum_type::file_name,
        types::ParsedEnum,
    },
    utils::Refusal,
};

/// Reads every snapshot of `snapshots/enums/`: each `.rs` must parse and
/// describe the enum its file is named after. Any other file is ignored, and
/// a project without the folder has no enum snapshot yet. A snapshot that
/// can't be read or is not named after its enum is noted in `unreadable`,
/// and the reading goes on.
pub(crate) fn read_all_enum_snapshots(
    migrations_path: &str,
    unreadable: &mut Vec<anyhow::Error>,
) -> Vec<ParsedEnum> {
    let dir = enum_snapshot_dir(migrations_path);
    if !Path::new(&dir).is_dir() {
        return Vec::new();
    }
    let mut found = Vec::new();
    for path in read_rust_files(Path::new(&dir), unreadable) {
        let Some(parsed) = fs::read_to_string(&path)
            .ok()
            .and_then(|source| parse_enum_snapshot(&source).ok())
        else {
            unreadable.push(anyhow::Error::new(
                Refusal::new(
                    runique_i18n::keys::cli::makemigrations::error::SNAPSHOT_UNREADABLE,
                    [path.display()],
                )
                .about_file(path.display()),
            ));
            continue;
        };
        let expected = file_name(&parsed.name);
        if path.file_stem().and_then(|stem| stem.to_str()) != Some(expected.as_str()) {
            unreadable.push(anyhow::Error::new(
                Refusal::new(
                    runique_i18n::keys::cli::makemigrations::error::ENUM_SNAPSHOT_MISNAMED,
                    [path.display().to_string().as_str(), expected.as_str()],
                )
                .about_enum(&parsed.name),
            ));
            continue;
        }
        found.push(parsed);
    }
    found
}
