use std::path::Path;

/// Whether the file `path` is named `name`, whatever the case: under
/// Windows and macOS two names that differ by case are one file.
pub(crate) fn same_name(path: &Path, name: &str) -> bool {
    path.file_name()
        .is_some_and(|own| own.to_string_lossy().to_lowercase() == name.to_lowercase())
}
