use std::{fs, path::Path};

use anyhow::Result;

use crate::utils::Refusal;

/// The features a `Cargo.toml` gives `runique` in its `[dependencies]`, as
/// written: `runique = { features = [...] }` or a `[dependencies.runique]`
/// table, which read the same; none for a version alone. A file that can't
/// be read, or that is not TOML, is an error naming it.
pub(in crate::master) fn runique_features_of_manifest(manifest: &Path) -> Result<Vec<String>> {
    let unreadable = |reason: String| {
        anyhow::Error::new(Refusal::new(
            runique_i18n::keys::cli::master::error::MIGRATION_MANIFEST_UNREADABLE,
            [manifest.display().to_string(), reason],
        ))
    };
    let text = fs::read_to_string(manifest).map_err(|e| unreadable(e.to_string()))?;
    let table = text
        .parse::<toml::Table>()
        .map_err(|e| unreadable(e.to_string()))?;
    Ok(table
        .get("dependencies")
        .and_then(|dependencies| dependencies.get("runique"))
        .and_then(|runique| runique.get("features"))
        .and_then(|features| features.as_array())
        .map(|features| {
            features
                .iter()
                .filter_map(|feature| feature.as_str())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atomic::tests::TempDir;

    fn read(text: &str) -> Result<Vec<String>> {
        let dir = TempDir::new();
        let manifest = dir.join("Cargo.toml");
        fs::write(&manifest, text).unwrap();
        runique_features_of_manifest(&manifest)
    }

    #[test]
    fn the_features_runique_is_given_are_read_under_either_form() {
        let inline = "[package]\nname = \"migration\"\n[dependencies]\ntokio = \"1\"\nrunique = { version = \"4.1\", features = [\"postgres\", \"big-pk\"] }\n";
        assert_eq!(read(inline).unwrap(), ["postgres", "big-pk"]);
        let table = "[dependencies.runique]\nversion = \"4.1\"\nfeatures = [\"mysql\"]\n";
        assert_eq!(read(table).unwrap(), ["mysql"]);
        assert!(
            read("[dependencies]\nrunique = \"4.1\"\n")
                .unwrap()
                .is_empty()
        );
        assert!(
            read("[package]\nname = \"migration\"\n")
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn a_manifest_that_cannot_be_read_is_an_error_naming_it() {
        let error = read("[dependencies\nrunique =").unwrap_err().to_string();
        assert!(error.contains("Cargo.toml"), "{error}");
        let dir = TempDir::new();
        let missing = dir.join("Cargo.toml");
        let error = runique_features_of_manifest(&missing)
            .unwrap_err()
            .to_string();
        assert!(error.contains("Cargo.toml"), "{error}");
    }
}
