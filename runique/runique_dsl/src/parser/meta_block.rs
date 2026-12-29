//! `meta: { ordering:, unique_together:, indexes:, extensions:, verbose_name:, ... }`
//! block parsing.
use runique_i18n::keys::crates::dsl::error;
use syn::{
    Ident, LitStr, Result, Token,
    parse::{Parse, ParseStream},
};

use super::{sql_identifier::validate_extension_name, table_index::parse_index_list};
use crate::{
    ast::{IndexGroup, MetaDef},
    message::say,
};

/// `["unaccent", "uuid-ossp"]`.
fn parse_extensions(input: ParseStream) -> Result<Vec<String>> {
    let content;
    syn::bracketed!(content in input);
    let mut names = Vec::new();
    while !content.is_empty() {
        let name: LitStr = content.parse()?;
        validate_extension_name(&name)?;
        names.push(name.value());
        let _ = content.parse::<Token![,]>();
    }
    Ok(names)
}

/// `unique_together: [...]`. The indexes `using` makes are never unique.
fn parse_unique_together(input: ParseStream) -> Result<Vec<IndexGroup>> {
    let place = input.span();
    let groups = parse_index_list(input)?;
    match groups.iter().find_map(|group| group.method.as_ref()) {
        Some(method) => Err(syn::Error::new(
            place,
            say(error::INDEX_METHOD_UNIQUE, &[&method.word()]),
        )),
        None => Ok(groups),
    }
}

impl Parse for MetaDef {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut ordering = Vec::new();
        let mut unique_together = Vec::new();
        let mut verbose_name = None;
        let mut verbose_name_plural = None;
        let mut indexes = Vec::new();
        let mut extensions = Vec::new();
        let mut owner = None;
        let mut label = None;
        let mut managed = true;

        while !input.is_empty() {
            let key: Ident = input.parse()?;
            input.parse::<Token![:]>()?;

            match key.to_string().as_str() {
                "ordering" => {
                    let content;
                    syn::bracketed!(content in input);
                    while !content.is_empty() {
                        // - = DESC
                        let desc = content.peek(Token![-]);
                        if desc {
                            content.parse::<Token![-]>()?;
                        }
                        let field: Ident = content.parse()?;
                        ordering.push((desc, field));
                        let _ = content.parse::<Token![,]>();
                    }
                }
                "unique_together" => unique_together = parse_unique_together(input)?,
                "verbose_name" => {
                    let s: LitStr = input.parse()?;
                    verbose_name = Some(s.value());
                }
                "verbose_name_plural" => {
                    let s: LitStr = input.parse()?;
                    verbose_name_plural = Some(s.value());
                }
                "indexes" => indexes = parse_index_list(input)?,
                "extensions" => extensions = parse_extensions(input)?,
                "owner" => owner = Some(input.parse::<Ident>()?),
                "label" => label = Some(input.parse::<Ident>()?),
                "managed" => managed = input.parse::<syn::LitBool>()?.value,
                other => {
                    return Err(syn::Error::new(
                        key.span(),
                        say(error::UNKNOWN_META_KEY, &[&other]),
                    ));
                }
            }

            let _ = input.parse::<Token![,]>();
        }

        Ok(MetaDef {
            ordering,
            unique_together,
            verbose_name,
            verbose_name_plural,
            indexes,
            extensions,
            owner,
            label,
            managed,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(src: &str) -> Result<MetaDef> {
        syn::parse_str::<MetaDef>(src)
    }

    #[test]
    fn ordering_ascending_and_descending() {
        let m = parse("ordering: [name, -created_at]").unwrap();
        assert_eq!(m.ordering.len(), 2);
        assert!(!m.ordering[0].0, "name should be ascending");
        assert_eq!(m.ordering[0].1.to_string(), "name");
        assert!(m.ordering[1].0, "-created_at should be descending");
        assert_eq!(m.ordering[1].1.to_string(), "created_at");
    }

    #[test]
    fn unique_together_tuple_list() {
        let m = parse("unique_together: [(a, b), (c, d)]").unwrap();
        assert_eq!(m.unique_together.len(), 2);
        assert_eq!(m.unique_together[0].columns.len(), 2);
    }

    #[test]
    fn indexes_tuple_list() {
        let m = parse("indexes: [(a, b)]").unwrap();
        assert_eq!(m.indexes.len(), 1);
    }

    #[test]
    fn verbose_name() {
        let m = parse(r#"verbose_name: "Article""#).unwrap();
        assert_eq!(m.verbose_name.as_deref(), Some("Article"));
    }

    #[test]
    fn verbose_name_plural() {
        let m = parse(r#"verbose_name_plural: "Articles""#).unwrap();
        assert_eq!(m.verbose_name_plural.as_deref(), Some("Articles"));
    }

    // Abstract models (Django's `abstract = True`) don't exist in Runique:
    // there's no model inheritance for them to feed. The key used to be read
    // and then ignored, so the table was generated anyway.
    #[test]
    fn is_abstract_rejected() {
        assert!(parse("is_abstract: true").is_err());
    }

    #[test]
    fn an_index_group_takes_a_name_or_none() {
        let m = parse(
            r#"unique_together: [(a, b) as "ab_key", (c, d)], indexes: [(a), (b, c) as "bc_idx",]"#,
        )
        .unwrap();
        let names = |groups: &[IndexGroup]| -> Vec<Option<String>> {
            groups.iter().map(|g| g.name.clone()).collect()
        };
        assert_eq!(names(&m.unique_together), [Some("ab_key".into()), None]);
        assert_eq!(names(&m.indexes), [None, Some("bc_idx".into())]);
        assert_eq!(m.unique_together[0].columns.len(), 2);
    }

    // The name goes unescaped into the generated migrations.
    #[test]
    fn an_index_name_is_a_plain_identifier_of_63_characters_at_most() {
        let named = |name: &str| parse(&format!("indexes: [(a) as {name:?}]"));
        assert!(named(&"i".repeat(63)).is_ok());
        for bad in ["", "1a", "a b", "a-b", "a\"b", "é", &"i".repeat(64)] {
            let error = named(bad).err().expect(bad).to_string();
            assert_eq!(error, say(error::INVALID_INDEX_NAME, &[&bad]));
        }
    }

    #[test]
    fn an_index_name_written_otherwise_is_rejected() {
        assert!(parse("indexes: [(a) as]").is_err(), "no name");
        assert!(parse("indexes: [(a) as my_idx]").is_err(), "not a string");
        assert!(parse(r#"indexes: [(a) "my_idx"]"#).is_err(), "no `as`");
    }

    #[test]
    fn combined_keys() {
        let m = parse(r#"ordering: [-created_at], verbose_name: "Article","#).unwrap();
        assert_eq!(m.ordering.len(), 1);
        assert_eq!(m.verbose_name.as_deref(), Some("Article"));
    }

    // Managed unless the key says `false`; only a boolean literal is read.
    #[test]
    fn managed_is_true_unless_set_to_false() {
        assert!(parse("ordering: [name]").unwrap().managed);
        assert!(parse("").unwrap().managed);
        assert!(parse("managed: true").unwrap().managed);
        assert!(!parse("managed: false").unwrap().managed);
        assert!(
            !parse(r#"managed: false, verbose_name: "A""#)
                .unwrap()
                .managed
        );
    }

    #[test]
    fn managed_takes_a_boolean_only() {
        assert!(parse(r#"managed: "false""#).is_err());
        assert!(parse("managed: 0").is_err());
        assert!(parse("managed: no").is_err());
    }

    #[test]
    fn unknown_key_rejected() {
        assert!(parse("not_a_key: [1]").is_err());
    }

    #[test]
    fn label_is_read_as_a_field_name() {
        let m = parse("label: titre").unwrap();
        assert_eq!(m.label.map(|l| l.to_string()).as_deref(), Some("titre"));
    }

    #[test]
    fn label_absent_is_none() {
        assert!(parse("ordering: [name]").unwrap().label.is_none());
        assert!(parse("").unwrap().label.is_none());
    }

    #[test]
    fn label_combined_with_owner_and_ordering() {
        let m = parse("owner: user_id, label: titre, ordering: [-id]").unwrap();
        assert_eq!(m.owner.map(|o| o.to_string()).as_deref(), Some("user_id"));
        assert_eq!(m.label.map(|l| l.to_string()).as_deref(), Some("titre"));
        assert_eq!(m.ordering.len(), 1);
    }

    #[test]
    fn label_last_without_trailing_comma_and_with_one() {
        assert!(
            parse("ordering: [id], label: titre")
                .unwrap()
                .label
                .is_some()
        );
        assert!(parse("label: titre,").unwrap().label.is_some());
    }

    #[test]
    fn label_does_not_set_owner_nor_the_other_way_round() {
        let m = parse("label: titre").unwrap();
        assert!(m.owner.is_none());
        let m = parse("owner: user_id").unwrap();
        assert!(m.label.is_none());
    }

    #[test]
    fn label_wrong_forms_rejected() {
        assert!(parse(r#"label: "titre""#).is_err(), "a string");
        assert!(parse("label: [titre]").is_err(), "a list");
        assert!(parse("label: 1").is_err(), "a number");
        assert!(parse("label:").is_err(), "no value");
        assert!(parse("label titre").is_err(), "no colon");
    }

    #[test]
    fn an_index_that_searches_is_not_unique() {
        let refused = parse(r#"unique_together: [(a) using contains as "i"]"#).map(|_| ());
        assert_eq!(
            refused.unwrap_err().to_string(),
            say(error::INDEX_METHOD_UNIQUE, &[&"contains"])
        );
    }

    #[test]
    fn an_extension_is_named_as_postgresql_names_it() {
        let m = parse(r#"extensions: ["unaccent", "uuid-ossp"]"#).unwrap();
        assert_eq!(m.extensions, ["unaccent", "uuid-ossp"]);
        assert!(parse(r#"extensions: ["a\"; b"]"#).is_err());
        assert!(parse(r#"extensions: [""]"#).is_err());
    }
}
