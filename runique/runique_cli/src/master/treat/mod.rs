//! Step 2, what the master makes of what it read, once whatever the
//! command: the features of `runique` that are on in the project, then the
//! type `Pk` stands for there.
//!
//! `Pk` follows a feature of `runique` (`big-pk`, `pk-uuid`, `pk-string`). The command is
//! built once and serves every project: its own features say nothing of the
//! project's, so it asks cargo which ones the project turns on. The same
//! answer names the engine the project is compiled for (`validate`).
mod features;
mod primary_key;

#[cfg(test)]
pub(in crate::master) use features::features_of;
pub(in crate::master) use features::{EngineData, TreatFeatures};
pub(in crate::master) use primary_key::TreatPrimaryKey;

#[cfg(test)]
mod tests {
    use runique_dsl::ast::PkType;
    use runique_i18n::t;

    use super::{features::features_of, primary_key::pk_of};

    /// Cargo's description of a project whose `runique` has `features`.
    fn metadata(features: &[&str]) -> serde_json::Value {
        serde_json::json!({
            "packages": [
                { "name": "serde", "id": "registry+https://example#serde@1.0.0" },
                { "name": "runique", "id": "path+file:///work/runique#4.1.0" },
                { "name": "runique_dsl", "id": "path+file:///work/runique_dsl#0.2.0" },
            ],
            "resolve": { "nodes": [
                { "id": "registry+https://example#serde@1.0.0", "features": ["big-pk", "pk-uuid"] },
                { "id": "path+file:///work/runique_dsl#0.2.0", "features": ["pk-uuid"] },
                { "id": "path+file:///work/runique#4.1.0", "features": features },
            ] },
        })
    }

    /// The type of `Pk` in a project whose `runique` has `features`.
    fn key_of(features: &[&str]) -> PkType {
        pk_of(&features_of(&metadata(features)).unwrap())
    }

    // Only the features of `runique` itself count, not those of a neighbour.
    #[test]
    fn the_type_follows_the_features_of_runique() {
        assert_eq!(key_of(&["default", "postgres"]), PkType::I32);
        assert_eq!(key_of(&[]), PkType::I32);
        assert_eq!(key_of(&["postgres", "big-pk"]), PkType::I64);
        assert_eq!(key_of(&["pk-uuid", "admin"]), PkType::Uuid);
        assert_eq!(key_of(&["pk-string", "admin"]), PkType::String);
        // The framework's own order when both are on.
        assert_eq!(key_of(&["big-pk", "pk-uuid"]), PkType::Uuid);
        // A name that only looks like one.
        assert_eq!(key_of(&["big-pk-extra", "not-pk-uuid"]), PkType::I32);
    }

    // No `runique` in the project, or a description cargo didn't write:
    // an error, never a type guessed.
    #[test]
    fn a_project_without_runique_is_an_error() {
        let without = serde_json::json!({
            "packages": [{ "name": "serde", "id": "a" }],
            "resolve": { "nodes": [{ "id": "a", "features": [] }] },
        });
        assert_eq!(
            features_of(&without).unwrap_err().to_string(),
            t(runique_i18n::keys::cli::master::error::PROJECT_PK_NO_RUNIQUE)
        );

        // Listed, but absent from what cargo resolved.
        let unresolved = serde_json::json!({
            "packages": [{ "name": "runique", "id": "r" }],
            "resolve": { "nodes": [{ "id": "other", "features": ["big-pk"] }] },
        });
        assert!(features_of(&unresolved).is_err());

        assert!(features_of(&serde_json::json!({})).is_err());
    }
}
