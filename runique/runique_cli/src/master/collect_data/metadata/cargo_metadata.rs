use std::process::Command;

use anyhow::Result;

use super::host_triple;
use crate::utils::Refusal;

/// Cargo's description of the project of the current folder
/// (`cargo metadata`), as it prints it.
pub(in crate::master) fn cargo_metadata() -> Result<String> {
    let mut command = Command::new("cargo");
    command.args(["metadata", "--format-version", "1"]);
    // Without it cargo resolves every platform, and fetches crates no build
    // of this machine needs.
    if let Some(host) = host_triple() {
        command.args(["--filter-platform", &host]);
    }
    let output = command.output().map_err(|e| {
        anyhow::Error::new(Refusal::new(
            runique_i18n::keys::cli::master::error::PROJECT_PK_CARGO,
            [e.to_string()],
        ))
    })?;
    if !output.status.success() {
        let reason = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(Refusal::new(
            runique_i18n::keys::cli::master::error::PROJECT_PK_CARGO,
            [reason],
        )
        .into());
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::master::treat::features_of;

    // Cargo describes this very project: the answer is the description, with
    // the packages and the features the two readers look for.
    #[test]
    fn cargo_describes_the_project_the_command_runs_in() {
        let metadata = cargo_metadata().expect("cargo describes this crate");
        let json: serde_json::Value = serde_json::from_str(&metadata).expect("a JSON answer");
        let packages = json["packages"].as_array().expect("its packages");
        assert!(
            packages
                .iter()
                .any(|package| package["name"].as_str() == Some("runique-cli")),
            "this crate is in its own description"
        );
        // `runique` is a member of the same workspace: its features are read
        // from a real answer, not only from the one the tests above write.
        let features = features_of(&metadata).expect("the features of runique");
        assert!(
            features.iter().any(|feature| feature == "orm"),
            "{features:?}"
        );
    }
}
