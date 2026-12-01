/// The folder of the migration crate behind `migrations_path`: its trailing
/// `/src` stripped.
pub(crate) fn crate_dir(migrations_path: &str) -> &str {
    migrations_path
        .trim_end_matches("/src")
        .trim_end_matches("\\src")
}

#[cfg(test)]
mod tests {
    use super::crate_dir;

    // Only a trailing `src` folder goes, with the separator before it.
    #[test]
    fn the_trailing_src_folder_is_stripped() {
        assert_eq!(crate_dir("app/migration/src"), "app/migration");
        assert_eq!(crate_dir("app\\migration\\src"), "app\\migration");
        assert_eq!(crate_dir("app/migration"), "app/migration");
        assert_eq!(crate_dir("app/migration/src/"), "app/migration/src/");
    }

    // A name that only ends like it, or a `src` that is not last, stays.
    #[test]
    fn a_name_that_only_looks_like_src_stays() {
        assert_eq!(crate_dir("app/mysrc"), "app/mysrc");
        assert_eq!(crate_dir("app/src/migration"), "app/src/migration");
        assert_eq!(crate_dir("src"), "src");
    }
}
