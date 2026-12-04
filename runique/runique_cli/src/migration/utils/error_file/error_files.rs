use std::path::{Path, PathBuf};

use super::{file_name, previous_files};
use crate::{atomic::SourceItems, utils::About};

/// The files of `dir` once a run is over: one per thing of `about`, holding
/// `reason`, and every file a run before left taken away. A run without
/// error gives no `about`: the folder is emptied.
pub(crate) fn error_files(
    dir: &Path,
    about: &[About],
    reason: &str,
) -> Vec<(PathBuf, SourceItems)> {
    let previous = previous_files(dir);
    let content = content_of(reason);
    let mut files: Vec<(PathBuf, SourceItems)> = Vec::new();
    for name in about.iter().map(file_name) {
        if files.iter().any(|(written, _)| same_name(written, &name)) {
            continue;
        }
        // Under Windows and macOS two names that differ by case are one
        // file: the file already there keeps its name.
        let path = previous
            .iter()
            .find(|path| same_name(path, &name))
            .cloned()
            .unwrap_or_else(|| dir.join(&name));
        files.push((path, SourceItems::Bytes(content.clone().into_bytes())));
    }
    let written = files.len();
    for path in previous {
        if !files[..written].iter().any(|(kept, _)| *kept == path) {
            files.push((path, SourceItems::Remove));
        }
    }
    files
}

/// Whether the file `path` is named `name`, whatever the case.
fn same_name(path: &Path, name: &str) -> bool {
    path.file_name()
        .is_some_and(|own| own.to_string_lossy().to_lowercase() == name.to_lowercase())
}

/// The reason as the file holds it: each line a `// runique:` comment, like
/// the marks of a migration.
fn content_of(reason: &str) -> String {
    reason
        .lines()
        .map(|line| format!("// runique: {line}").trim_end().to_string() + "\n")
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::atomic::tests::TempDir;

    fn written(files: &[(PathBuf, SourceItems)]) -> Vec<(&Path, Option<String>)> {
        files
            .iter()
            .map(|(path, source)| {
                let content = match source {
                    SourceItems::Bytes(bytes) => Some(String::from_utf8(bytes.clone()).unwrap()),
                    SourceItems::Remove => None,
                    SourceItems::File(_) => panic!("never a copy"),
                };
                (path.as_path(), content)
            })
            .collect()
    }

    #[test]
    fn one_file_per_thing_each_holding_the_reason() {
        let dir = TempDir::new();
        let errors = dir.join("errors/makemigrations");
        let files = error_files(
            &errors,
            &[
                About::Table("post".into()),
                About::Enum("genre".into()),
                About::File("src/entities/tag.rs".into()),
            ],
            "first line\n\n  second line",
        );
        let reason = "// runique: first line\n// runique:\n// runique:   second line\n";
        assert_eq!(
            written(&files),
            [
                (errors.join("post.rs").as_path(), Some(reason.to_string())),
                (errors.join("genre.rs").as_path(), Some(reason.to_string())),
                (errors.join("tag.rs").as_path(), Some(reason.to_string())),
            ]
        );
    }

    // Two things of one name, whatever the case, share one file: the first
    // names it.
    #[test]
    fn two_things_of_one_name_share_one_file() {
        let dir = TempDir::new();
        let files = error_files(
            &dir.join("errors"),
            &[
                About::Table("Post".into()),
                About::Table("post".into()),
                About::Enum("POST".into()),
                About::File("entities/post.rs".into()),
            ],
            "why",
        );
        assert_eq!(
            written(&files),
            [(
                dir.join("errors/Post.rs").as_path(),
                Some("// runique: why\n".to_string())
            )]
        );
    }

    // The folder tells the last run only: what a run before left goes, and
    // a file about the same thing is written again under the name it has.
    #[test]
    fn the_files_of_a_run_before_are_taken_away() {
        let dir = TempDir::new();
        let errors = dir.join("errors");
        fs::create_dir_all(&errors).unwrap();
        for name in ["Post.rs", "genre.rs", "notes.txt"] {
            fs::write(errors.join(name), "before").unwrap();
        }
        let files = error_files(&errors, &[About::Table("post".into())], "why");
        assert_eq!(
            written(&files),
            [
                (
                    errors.join("Post.rs").as_path(),
                    Some("// runique: why\n".to_string())
                ),
                (errors.join("genre.rs").as_path(), None),
            ]
        );

        // A run without error empties the folder, and has nothing to do in
        // one that is empty or not there.
        assert_eq!(
            written(&error_files(&errors, &[], "")),
            [
                (errors.join("Post.rs").as_path(), None),
                (errors.join("genre.rs").as_path(), None),
            ]
        );
        assert!(error_files(&dir.join("absent"), &[], "").is_empty());
    }
}
