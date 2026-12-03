use std::path::Path;

/// The link that opens the folder `dir`: its `file://` address, or the
/// folder as it was given when it has none.
pub(super) fn errors_link(dir: &Path) -> String {
    std::path::absolute(dir)
        .ok()
        .and_then(|absolute| url::Url::from_directory_path(absolute).ok())
        .map_or_else(|| dir.display().to_string(), String::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_link_is_the_file_address_of_the_folder() {
        let dir = std::env::temp_dir().join("my project").join("errors");
        let link = errors_link(&dir);
        assert!(link.starts_with("file:///"), "{link}");
        assert!(link.ends_with("/my%20project/errors/"), "{link}");
        // A folder given from where the command runs is found from there.
        let relative = errors_link(Path::new("migration/src/errors"));
        assert!(relative.starts_with("file:///"), "{relative}");
        assert!(relative.ends_with("/migration/src/errors/"), "{relative}");
    }
}
