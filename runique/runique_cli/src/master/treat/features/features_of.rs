use anyhow::Result;

use crate::utils::{Refusal, packages_named};

/// The features of `runique` that are on in the project, in cargo's
/// description of it (`cargo metadata`): the ones the project asks for and
/// the ones they bring with them.
pub(in crate::master) fn features_of(json: &serde_json::Value) -> Result<Vec<String>> {
    let missing = || {
        anyhow::Error::new(Refusal::bare(
            runique_i18n::keys::cli::master::error::PROJECT_PK_NO_RUNIQUE,
        ))
    };
    let id = packages_named(json, "runique")
        .next()
        .and_then(|package| package["id"].as_str())
        .ok_or_else(missing)?;
    let features = json["resolve"]["nodes"]
        .as_array()
        .and_then(|nodes| nodes.iter().find(|node| node["id"].as_str() == Some(id)))
        .and_then(|node| node["features"].as_array())
        .ok_or_else(missing)?;
    Ok(features
        .iter()
        .filter_map(|feature| feature.as_str().map(str::to_string))
        .collect())
}
