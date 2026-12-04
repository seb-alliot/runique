/// The package of the migration crate in a cargo description, when it holds
/// one: the local package named `migration`, as `runique new` writes it.
pub(in crate::master) fn migration_package(json: &serde_json::Value) -> Option<&serde_json::Value> {
    json["packages"].as_array()?.iter().find(|package| {
        package["name"].as_str() == Some("migration") && package["source"].is_null()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_migration_crate_is_the_local_package_named_migration() {
        let found = |packages: serde_json::Value| {
            migration_package(&serde_json::json!({ "packages": packages })).is_some()
        };
        assert!(found(
            serde_json::json!([{ "name": "migration", "source": null }])
        ));
        assert!(found(serde_json::json!([{ "name": "migration" }])));
        // A crate of that name from a registry is not the project's.
        assert!(!found(serde_json::json!([
            { "name": "migration", "source": "registry+https://github.com/rust-lang/crates.io-index" }
        ])));
        assert!(!found(
            serde_json::json!([{ "name": "runique", "source": null }])
        ));
        assert!(migration_package(&serde_json::json!({})).is_none());
    }
}
