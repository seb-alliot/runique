/// The three engines, as features of `runique`.
const ENGINES: [&str; 3] = ["sqlite", "postgres", "mysql"];

/// The engines among `features`, by their whole name: the same reading for
/// the features the app compiles `runique` with and for those a migration
/// crate out of the workspace gives it.
pub(in crate::master) fn engines_of(features: &[String]) -> Vec<String> {
    features
        .iter()
        .filter(|feature| ENGINES.contains(&feature.as_str()))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(features: &[&str]) -> Vec<String> {
        engines_of(&features.iter().map(|f| f.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn only_the_engines_are_kept_by_their_whole_name() {
        assert_eq!(of(&["orm", "postgres", "big-pk"]), ["postgres"]);
        assert_eq!(
            of(&["all-databases", "sqlite", "postgres", "mysql"]),
            ["sqlite", "postgres", "mysql"]
        );
        assert!(of(&["sqlite-extra", "postgresql", "admin"]).is_empty());
        assert!(of(&[]).is_empty());
    }
}
