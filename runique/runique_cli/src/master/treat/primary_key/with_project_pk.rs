use super::alias_used;
use anyhow::Result;
use runique_dsl::ast::PkType;
use std::path::Path;

/// Runs `read`, which reads the models, with `Pk` as the project has it.
/// `pk` is only asked when a file of `entities_path` writes `Pk`: a project
/// that spells its key types out never pays for the question.
pub(crate) fn with_project_pk<T>(
    entities_path: &str,
    pk: impl FnOnce() -> Result<PkType>,
    read: impl FnOnce() -> Result<T>,
) -> Result<T> {
    if !alias_used(Path::new(entities_path)) {
        return read();
    }
    runique_dsl::with_project_pk(pk()?, read)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atomic::tests::TempDir;
    use anyhow::bail;
    use std::fs;

    // No model writes `Pk`: the models are read as they are, and cargo is
    // not asked (the folder isn't even a project).
    #[test]
    fn a_project_without_pk_in_its_models_never_asks_cargo() {
        let dir = TempDir::new();
        fs::write(dir.join("shop.rs"), "pk: id => i32").unwrap();
        let read = with_project_pk(
            dir.path().to_str().unwrap(),
            || bail!("cargo was asked"),
            || Ok(7),
        )
        .unwrap();
        assert_eq!(read, 7);
    }
}
