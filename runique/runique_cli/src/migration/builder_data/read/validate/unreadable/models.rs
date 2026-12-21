use std::collections::{HashMap, HashSet};

use anyhow::Result;
#[cfg(test)]
use runique_i18n::tf;

use crate::{
    migration::{
        builder_data::read::{treat::ModelChecks, validate::enums_of::DeclaredEnum},
        types::ParsedSchema,
    },
    utils::Refusal,
};

/// Refuses the models that can't stand together, in this order: two files
/// of one name in the entities folder, an enum declared twice, a `belongs_to`
/// whose target is no model, one whose target has a primary key of several
/// columns, one that names columns its target doesn't have or doesn't keep
/// unique together, two models of one table, two tables whose names only differ by
/// upper and lower case. `schemas` and `paused` are the tables once put
/// together, `checks` what the treatment found for the others.
pub(crate) fn validate_models(
    schemas: &[ParsedSchema],
    paused: &[String],
    checks: &ModelChecks,
    entities_path: &str,
) -> Result<()> {
    // Each file of the entities folder, at any depth, is declared as a
    // module of the folder by its name, and a `belongs_to` names a model by
    // its file: two files of one name can't be told apart.
    if let Some((module, files)) = checks.modules_twice.iter().next() {
        let listed: Vec<String> = files.iter().map(|file| format!("  {file}")).collect();
        let refusal = files.iter().fold(
            Refusal::new(
                runique_i18n::keys::cli::makemigrations::error::ENTITY_FILE_TWICE,
                [module.clone(), listed.join("\n")],
            ),
            |refusal, file| refusal.about_file(file),
        );
        return Err(refusal.into());
    }

    // One enum name is one type in the database: a second declaration would
    // silently get the values of the first, whose type already exists. Models
    // that say it is the same one, and give it the same values, share it.
    let clash = |declared: &&Vec<DeclaredEnum>| {
        !declared[1..]
            .iter()
            .all(|other| declared[0].shares_its_type(other))
    };
    let declared_twice: Vec<String> = checks
        .enums
        .values()
        .filter(clash)
        .map(|declared| {
            let mut models: Vec<&str> = declared.iter().map(|one| one.model.as_str()).collect();
            models.sort_unstable();
            let mut names: Vec<&str> = declared
                .iter()
                .map(|one| one.name.trim_matches('"'))
                .collect();
            names.sort_unstable();
            names.dedup();
            format!("  {}: {}", names.join(", "), models.join(", "))
        })
        .collect();
    if !declared_twice.is_empty() {
        let refusal = checks
            .enums
            .iter()
            .filter(|(_, declared)| clash(declared))
            .fold(
                Refusal::new(
                    runique_i18n::keys::cli::makemigrations::error::ENUM_DECLARED_TWICE,
                    [declared_twice.join("\n")],
                ),
                |refusal, (_, declared)| refusal.about_enum(&declared[0].name),
            );
        return Err(refusal.into());
    }

    if let Some(unknown) = checks.unknown_targets.first() {
        return Err(Refusal::new(
            runique_i18n::keys::cli::makemigrations::error::BELONGS_TO_UNKNOWN,
            [
                unknown.table.as_str(),
                unknown.target.as_str(),
                unknown.column.as_str(),
                unknown.target.as_str(),
                entities_path,
                unknown.target.as_str(),
            ],
        )
        .about_table(&unknown.table)
        .into());
    }

    if let Some(refused) = checks.several_columns_targets.first() {
        return Err(Refusal::new(
            runique_i18n::keys::cli::makemigrations::error::BELONGS_TO_SEVERAL_FIELDS_KEY,
            [
                refused.table.as_str(),
                refused.target.as_str(),
                refused.column.as_str(),
                refused.target.as_str(),
            ],
        )
        .about_table(&refused.table)
        .into());
    }

    if let Some(refused) = checks.unknown_columns.first() {
        return Err(Refusal::new(
            runique_i18n::keys::cli::makemigrations::error::BELONGS_TO_COLUMN_UNKNOWN,
            [
                refused.table.as_str(),
                refused.target.as_str(),
                refused.column.as_str(),
                refused.target.as_str(),
                refused.to.as_str(),
            ],
        )
        .about_table(&refused.table)
        .into());
    }

    if let Some(refused) = checks.columns_not_unique.first() {
        return Err(Refusal::new(
            runique_i18n::keys::cli::makemigrations::error::BELONGS_TO_COLUMNS_NOT_UNIQUE,
            [
                refused.table.as_str(),
                refused.target.as_str(),
                refused.column.as_str(),
                refused.to.as_str(),
                refused.target.as_str(),
            ],
        )
        .about_table(&refused.table)
        .into());
    }

    let mut seen = HashSet::new();
    // Windows and macOS keep one file for two names that only differ by
    // case: the migrations and the snapshots of the two tables would be the
    // same files.
    let mut spelled: HashMap<String, &str> = HashMap::new();
    for table in schemas.iter().map(|s| &s.table_name).chain(paused) {
        if !seen.insert(table.as_str()) {
            return Err(Refusal::new(
                runique_i18n::keys::cli::makemigrations::error::DUPLICATE_TABLE,
                [table],
            )
            .about_table(table)
            .into());
        }
        if let Some(other) = spelled.insert(table.to_lowercase(), table.as_str()) {
            return Err(Refusal::new(
                runique_i18n::keys::cli::makemigrations::error::TABLES_DIFFER_BY_CASE,
                [other, table.as_str()],
            )
            .about_table(other)
            .about_table(table)
            .into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use runique_i18n::keys::cli::makemigrations::error as key;

    use super::*;
    use crate::{
        migration::{builder_data::read::treat::RefusedTarget, data::table::sample_table},
        utils::About,
    };

    fn twice() -> ModelChecks {
        let mut checks = ModelChecks::default();
        checks.enums.insert(
            "genre".into(),
            vec![
                declared("works", "genre", &["Roman"]),
                declared("books", "genre", &["Roman"]),
            ],
        );
        checks
            .enums
            .insert("state".into(), vec![declared("books", "state", &["Open"])]);
        checks
    }

    fn declared(model: &str, name: &str, values: &[&str]) -> DeclaredEnum {
        DeclaredEnum {
            model: model.into(),
            name: name.into(),
            values: values.iter().map(ToString::to_string).collect(),
        }
    }

    fn enums(declared: Vec<DeclaredEnum>) -> anyhow::Result<()> {
        let mut checks = ModelChecks::default();
        checks.enums.insert("genre".into(), declared);
        validate_models(&[sample_table("books")], &[], &checks, "src/entities")
    }

    // The same `as` and the same values: one type, for as many models as
    // wanted.
    #[test]
    fn models_share_the_enum_they_name_alike() {
        let shared = |model: &str| declared(model, "\"Genre\"", &["Roman", "Essai"]);
        enums(vec![shared("works"), shared("books"), shared("notes")]).unwrap();
    }

    #[test]
    fn an_enum_is_not_shared_with_other_values_or_another_name() {
        let first = || declared("books", "\"Genre\"", &["Roman", "Essai"]);
        for (other, names) in [
            (declared("works", "\"Genre\"", &["Roman"]), "Genre"),
            (declared("works", "\"Genre\"", &["Essai", "Roman"]), "Genre"),
            // The same files, but two types under PostgreSQL.
            (
                declared("works", "\"GENRE\"", &["Roman", "Essai"]),
                "GENRE, Genre",
            ),
            (declared("works", "Genre", &["Roman", "Essai"]), "Genre"),
        ] {
            let error = enums(vec![first(), other]).unwrap_err();
            assert_eq!(
                error.to_string(),
                tf(
                    key::ENUM_DECLARED_TWICE,
                    &[&format!("  {names}: books, works")]
                )
            );
        }
    }

    fn refused_target() -> RefusedTarget {
        RefusedTarget {
            table: "books".into(),
            target: "author".into(),
            column: "author_id".into(),
            to: String::new(),
        }
    }

    #[test]
    fn models_that_stand_together_are_accepted() {
        let mut checks = ModelChecks::default();
        checks
            .enums
            .insert("state".into(), vec![declared("books", "state", &["Open"])]);
        validate_models(
            &[sample_table("books"), sample_table("authors")],
            &["notes".to_string()],
            &checks,
            "src/entities",
        )
        .unwrap();
    }

    // An enum used by one model alone is not named, and the models that
    // declare the other come sorted.
    #[test]
    fn an_enum_declared_twice_is_refused_with_its_models() {
        let error =
            validate_models(&[sample_table("books")], &[], &twice(), "src/entities").unwrap_err();
        assert_eq!(
            error.to_string(),
            tf(key::ENUM_DECLARED_TWICE, &["  genre: books, works"])
        );
        assert_eq!(Refusal::about_of(&error), [About::Enum("genre".into())]);
    }

    #[test]
    fn a_key_to_no_model_is_refused_by_its_table_its_target_and_its_column() {
        let mut checks = ModelChecks::default();
        checks.unknown_targets.push(refused_target());
        let error =
            validate_models(&[sample_table("books")], &[], &checks, "src/entities").unwrap_err();
        assert_eq!(
            error.to_string(),
            tf(
                key::BELONGS_TO_UNKNOWN,
                &[
                    "books",
                    "author",
                    "author_id",
                    "author",
                    "src/entities",
                    "author"
                ]
            )
        );
        assert_eq!(Refusal::about_of(&error), [About::Table("books".into())]);
    }

    #[test]
    fn a_key_to_a_table_known_by_several_columns_is_refused() {
        let mut checks = ModelChecks::default();
        checks.several_columns_targets.push(refused_target());
        let error =
            validate_models(&[sample_table("books")], &[], &checks, "src/entities").unwrap_err();
        assert_eq!(
            error.to_string(),
            tf(
                key::BELONGS_TO_SEVERAL_FIELDS_KEY,
                &["books", "author", "author_id", "author"]
            )
        );
        assert_eq!(Refusal::about_of(&error), [About::Table("books".into())]);
    }

    // A paused table counts: a managed model can't take its name.
    #[test]
    fn two_models_of_one_table_are_refused() {
        let checks = ModelChecks::default();
        for (schemas, paused) in [
            (vec![sample_table("books"), sample_table("books")], vec![]),
            (vec![sample_table("books")], vec!["books".to_string()]),
        ] {
            let error = validate_models(&schemas, &paused, &checks, "src/entities").unwrap_err();
            assert_eq!(error.to_string(), tf(key::DUPLICATE_TABLE, &["books"]));
            assert_eq!(Refusal::about_of(&error), [About::Table("books".into())]);
        }
    }

    // `Post` and `post` are two names for the code and one file under Windows
    // and macOS: refused, whichever comes first, a paused table included.
    #[test]
    fn two_tables_that_only_differ_by_case_are_refused() {
        let checks = ModelChecks::default();
        for (schemas, paused, named) in [
            (
                vec![sample_table("Post"), sample_table("post")],
                vec![],
                ["Post", "post"],
            ),
            (
                vec![sample_table("post"), sample_table("POST")],
                vec![],
                ["post", "POST"],
            ),
            (
                vec![sample_table("post")],
                vec!["Post".to_string()],
                ["post", "Post"],
            ),
        ] {
            let error = validate_models(&schemas, &paused, &checks, "src/entities").unwrap_err();
            assert_eq!(error.to_string(), tf(key::TABLES_DIFFER_BY_CASE, &named));
            assert_eq!(
                Refusal::about_of(&error),
                named.map(|name| About::Table(name.into()))
            );
        }
        // An upper case alone is no refusal, and neither are two names that
        // differ by more than their case.
        for schemas in [
            vec![sample_table("Post")],
            vec![sample_table("Post"), sample_table("Posts")],
            vec![sample_table("post_tag"), sample_table("post_table")],
        ] {
            assert!(validate_models(&schemas, &[], &checks, "src/entities").is_ok());
        }
    }

    // Two files of one name are refused with their files, each one named as
    // what the refusal is about.
    #[test]
    fn two_files_of_one_name_are_refused_with_their_files() {
        let mut checks = ModelChecks::default();
        checks.modules_twice.insert(
            "post".into(),
            vec![
                "src/entities/blog/post.rs".into(),
                "src/entities/forum/post.rs".into(),
            ],
        );

        let error =
            validate_models(&[sample_table("posts")], &[], &checks, "src/entities").unwrap_err();

        assert_eq!(
            error.to_string(),
            tf(
                key::ENTITY_FILE_TWICE,
                &[
                    "post",
                    "  src/entities/blog/post.rs\n  src/entities/forum/post.rs"
                ]
            )
        );
        assert_eq!(
            Refusal::about_of(&error),
            [
                About::File("src/entities/blog/post.rs".into()),
                About::File("src/entities/forum/post.rs".into()),
            ]
        );
    }

    // Two files of one name come before every other refusal: the targets of
    // the keys can't be trusted until then.
    #[test]
    fn two_files_of_one_name_come_first() {
        let mut checks = twice();
        checks.unknown_targets.push(refused_target());
        checks
            .modules_twice
            .insert("post".into(), vec!["a/post.rs".into(), "b/post.rs".into()]);

        let error = validate_models(
            &[sample_table("books"), sample_table("books")],
            &[],
            &checks,
            "e",
        )
        .unwrap_err();

        assert_eq!(
            error.to_string(),
            tf(
                key::ENTITY_FILE_TWICE,
                &["post", "  a/post.rs\n  b/post.rs"]
            )
        );
    }

    // The three refusals at once: the enum first, then the key, then the
    // table.
    #[test]
    fn the_refusals_come_in_their_order() {
        let twice_books = [sample_table("books"), sample_table("books")];
        let mut checks = twice();
        checks.unknown_targets.push(refused_target());
        let first = validate_models(&twice_books, &[], &checks, "e").unwrap_err();
        assert_eq!(
            first.to_string(),
            tf(key::ENUM_DECLARED_TWICE, &["  genre: books, works"])
        );

        checks.enums.clear();
        let second = validate_models(&twice_books, &[], &checks, "e").unwrap_err();
        assert_eq!(
            second.to_string(),
            tf(
                key::BELONGS_TO_UNKNOWN,
                &["books", "author", "author_id", "author", "e", "author"]
            )
        );

        checks.unknown_targets.clear();
        let third = validate_models(&twice_books, &[], &checks, "e").unwrap_err();
        assert_eq!(third.to_string(), tf(key::DUPLICATE_TABLE, &["books"]));
    }
}
