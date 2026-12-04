use std::path::PathBuf;

/// The folder of `makemigrations` in `errors/`.
pub(crate) const MAKEMIGRATIONS: &str = "makemigrations";

/// The folder of `migration up` in `errors/`.
pub(crate) const UP: &str = "up";

/// The folder of `migration down` in `errors/`.
pub(crate) const DOWN: &str = "down";

/// Where the command `command` writes its errors: `errors/<command>`,
/// beside `snapshots/`.
pub(crate) fn errors_dir(migrations_path: &str, command: &str) -> PathBuf {
    PathBuf::from(migrations_path).join("errors").join(command)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn the_errors_of_a_command_are_beside_the_snapshots() {
        assert_eq!(
            errors_dir("migration/src", MAKEMIGRATIONS),
            Path::new("migration/src/errors/makemigrations")
        );
    }
}
