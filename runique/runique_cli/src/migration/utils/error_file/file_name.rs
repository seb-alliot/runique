use std::path::Path;

use crate::utils::About;

/// The name of the file of `errors/` about `about`: the name of the table
/// or of the enum, or the one of the file without its extension, then
/// `.rs`. The name comes from the sources of the project: whatever is not a
/// letter, a digit, `_` or `-` becomes `_`, so that it stays a file of this
/// folder and never a path out of it.
pub(super) fn file_name(about: &About) -> String {
    let name = match about {
        About::Table(name) => name.as_str(),
        About::Enum(name) => name.trim_matches('"'),
        About::File(path) => Path::new(path)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or_default(),
    };
    let safe: String = name
        .chars()
        .map(|c| match c.is_alphanumeric() || c == '_' || c == '-' {
            true => c,
            false => '_',
        })
        .collect();
    match safe.is_empty() {
        true => "_.rs".to_string(),
        false => format!("{safe}.rs"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_and_an_enum_give_their_name_a_file_its_own_without_extension() {
        assert_eq!(file_name(&About::Table("blog_post".into())), "blog_post.rs");
        assert_eq!(file_name(&About::Enum("Genre".into())), "Genre.rs");
        assert_eq!(file_name(&About::Enum("\"Genre\"".into())), "Genre.rs");
        assert_eq!(
            file_name(&About::File("src/entities/post.rs".into())),
            "post.rs"
        );
        assert_eq!(file_name(&About::File("snapshots/tag".into())), "tag.rs");
        assert_eq!(file_name(&About::Table("été-2".into())), "été-2.rs");
    }

    // No name leads out of the folder, whatever the sources say.
    #[test]
    fn a_name_never_leads_out_of_the_folder() {
        for (given, expected) in [
            ("../../lib", "______lib.rs"),
            ("/etc/passwd", "_etc_passwd.rs"),
            ("..", "__.rs"),
            ("a\\b", "a_b.rs"),
            ("a b.c", "a_b_c.rs"),
            ("", "_.rs"),
            ("lib.runique-tmp", "lib_runique-tmp.rs"),
        ] {
            assert_eq!(file_name(&About::Table(given.into())), expected, "{given}");
            assert_eq!(file_name(&About::Enum(given.into())), expected, "{given}");
        }
        assert_eq!(file_name(&About::File("..".into())), "_.rs");
        assert_eq!(file_name(&About::File("".into())), "_.rs");
        assert_eq!(file_name(&About::File("dir/.env".into())), "_env.rs");
    }
}
