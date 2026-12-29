//! `relations: { belongs_to: ..., has_many: ..., has_one: ..., many_to_many: ... }`
//! entry parsing.
use runique_i18n::keys::crates::dsl::error;
use syn::{
    Ident, LitStr, Result, Token,
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
};

use super::{
    keys::{foreign_key_action::parse_fk_action, several_fields::KEY_FIELDS},
    sql_identifier::validate_key_name,
};
use crate::{
    ast::{FkAction, RelationDef},
    message::say,
};

impl Parse for RelationDef {
    fn parse(input: ParseStream) -> Result<Self> {
        // belongs_to: users via user_id [cascade],
        // belongs_to: users via user_id [cascade] as "posts_userId_fkey",
        // belongs_to: member via (guild_id, user_id) to (guild_id, user_id) [cascade],
        // has_many: comments via user_id as user_comments,
        // has_one: profile via user_id as user_profile,
        // many_to_many: Role through user_roles linked role_id,
        // many_to_many: User through friends via from_id linked to_id,
        let kind: Ident = input.parse()?;
        input.parse::<Token![:]>()?;
        let model: Ident = input.parse()?;

        let relation = match kind.to_string().as_str() {
            "belongs_to" => {
                let (via, to) = joined_columns(input, &model)?;
                let place = via.first().map_or_else(|| model.span(), Ident::span);
                // [on_delete] or [on_delete, on_update]
                let mut actions = Vec::new();
                if input.peek(syn::token::Bracket) {
                    let opts;
                    syn::bracketed!(opts in input);
                    let parsed = opts.parse_terminated(Ident::parse, Token![,])?;
                    if parsed.len() > 2 {
                        return Err(syn::Error::new(
                            place,
                            say(error::BELONGS_TO_TOO_MANY_ACTIONS, &[]),
                        ));
                    }
                    for ident in &parsed {
                        actions.push(parse_fk_action(ident)?);
                    }
                }
                let mut actions = actions.into_iter();
                let Some(on_delete) = actions.next() else {
                    return Err(syn::Error::new(
                        place,
                        say(error::BELONGS_TO_NEEDS_ON_DELETE, &[]),
                    ));
                };
                let on_update = actions.next().unwrap_or(FkAction::NoAction);
                RelationDef::BelongsTo {
                    model,
                    via,
                    to,
                    on_delete,
                    on_update,
                    name: optional_key_name(input)?,
                }
            }
            "has_many" => RelationDef::HasMany {
                model,
                via: keyword_then_ident(input, "via", error::EXPECTED_VIA)?,
                as_name: as_then_ident(input)?,
            },
            "has_one" => RelationDef::HasOne {
                model,
                via: keyword_then_ident(input, "via", error::EXPECTED_VIA)?,
                as_name: as_then_ident(input)?,
            },
            "many_to_many" => RelationDef::ManyToMany {
                model,
                through: keyword_then_ident(input, "through", error::EXPECTED_THROUGH)?,
                via: optional_keyword_then_ident(input, "via")?,
                linked: keyword_then_ident(input, "linked", error::EXPECTED_LINKED)?,
            },
            other => {
                return Err(syn::Error::new(
                    kind.span(),
                    say(error::UNKNOWN_RELATION, &[&other]),
                ));
            }
        };

        let _ = input.parse::<Token![,]>();
        Ok(relation)
    }
}

/// The columns of a `belongs_to`: `via column`, with no target column since
/// it refers to the primary key, or `via (a, b) to (c, d)`, where each column
/// has its own in `model`.
fn joined_columns(input: ParseStream, model: &Ident) -> Result<(Vec<Ident>, Vec<Ident>)> {
    keyword(input, "via", &say(error::EXPECTED_VIA, &[]))?;
    if !input.peek(syn::token::Paren) {
        let via: Ident = input.parse()?;
        if next_is(input, "to") {
            return Err(input.error(say(error::BELONGS_TO_TO_WITH_ONE_COLUMN, &[&via])));
        }
        return Ok((vec![via], Vec::new()));
    }
    let via = column_list(input)?;
    let needs_to = say(error::BELONGS_TO_NEEDS_TO, &[model]);
    keyword(input, "to", &needs_to)?;
    if !input.peek(syn::token::Paren) {
        return Err(input.error(needs_to));
    }
    let to = column_list(input)?;
    if via.len() != to.len() || !KEY_FIELDS.contains(&via.len()) {
        return Err(syn::Error::new(
            model.span(),
            say(error::BELONGS_TO_COLUMN_COUNT, &[&via.len(), &to.len()]),
        ));
    }
    Ok((via, to))
}

/// `(a, b)`: the names of columns, each written once.
fn column_list(input: ParseStream) -> Result<Vec<Ident>> {
    let content;
    syn::parenthesized!(content in input);
    let columns: Vec<Ident> = Punctuated::<Ident, Token![,]>::parse_terminated(&content)?
        .into_iter()
        .collect();
    for (i, column) in columns.iter().enumerate() {
        if columns[..i].contains(column) {
            return Err(syn::Error::new(
                column.span(),
                say(error::BELONGS_TO_COLUMN_TWICE, &[column]),
            ));
        }
    }
    Ok(columns)
}

/// The word `keyword`; refused with `expected` when it is not there, whatever
/// comes instead (another word, a Rust keyword such as `as`, nothing).
fn keyword(input: ParseStream, keyword: &str, expected: &str) -> Result<()> {
    if !input.peek(Ident) {
        return Err(input.error(expected));
    }
    let word: Ident = input.parse()?;
    if word != keyword {
        return Err(syn::Error::new(word.span(), expected));
    }
    Ok(())
}

/// The word `word`, then the name it introduces; `expected` is the key of the
/// message when the word is not there.
fn keyword_then_ident(input: ParseStream, word: &str, expected: &str) -> Result<Ident> {
    keyword(input, word, &say(expected, &[]))?;
    input.parse()
}

/// Whether the word `keyword` comes next; nothing is read.
fn next_is(input: ParseStream, keyword: &str) -> bool {
    input
        .fork()
        .parse::<Ident>()
        .is_ok_and(|word| word == keyword)
}

/// The word `keyword`, then the name it introduces, when the word comes
/// next; `None` when anything else does, left for what follows to read.
fn optional_keyword_then_ident(input: ParseStream, keyword: &str) -> Result<Option<Ident>> {
    if !next_is(input, keyword) {
        return Ok(None);
    }
    input.parse::<Ident>()?;
    Ok(Some(input.parse()?))
}

/// The optional `as "name"` after the actions of a `belongs_to`.
fn optional_key_name(input: ParseStream) -> Result<Option<String>> {
    if !input.peek(Token![as]) {
        return Ok(None);
    }
    input.parse::<Token![as]>()?;
    let given: LitStr = input.parse()?;
    validate_key_name(&given)?;
    Ok(Some(given.value()))
}

/// `as`, then the name the relation is given. `as` is a strict Rust keyword:
/// it is no `Ident`, it is read as `Token![as]`.
fn as_then_ident(input: ParseStream) -> Result<Ident> {
    if !input.peek(Token![as]) {
        return Err(input.error(say(error::EXPECTED_AS, &[])));
    }
    input.parse::<Token![as]>()?;
    input.parse()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(src: &str) -> Result<RelationDef> {
        syn::parse_str::<RelationDef>(src)
    }

    #[test]
    fn belongs_to_basic() {
        let rel = parse("belongs_to: User via user_id [no_action]").unwrap();
        match rel {
            RelationDef::BelongsTo { model, via, .. } => {
                assert_eq!(model.to_string(), "User");
                assert_eq!(via, ["user_id"]);
            }
            _ => panic!("expected BelongsTo"),
        }
    }

    #[test]
    fn belongs_to_joins_on_several_columns() {
        let src = r#"belongs_to: Member via (guild_id, user_id) to (guild, user) [cascade] as "k""#;
        let rel = parse(src).unwrap();
        assert_eq!(rel.name().unwrap(), "guild_id_user_id");
        let RelationDef::BelongsTo { via, to, name, .. } = rel else {
            panic!("expected BelongsTo");
        };
        assert_eq!(via, ["guild_id", "user_id"]);
        assert_eq!(to, ["guild", "user"]);
        assert_eq!(name.as_deref(), Some("k"));

        let RelationDef::BelongsTo { to, .. } =
            parse("belongs_to: User via user_id [cascade]").unwrap()
        else {
            panic!("expected BelongsTo");
        };
        assert!(to.is_empty());
    }

    #[test]
    fn belongs_to_columns_that_do_not_pair_are_rejected() {
        let count = |via: usize, to: usize| say(error::BELONGS_TO_COLUMN_COUNT, &[&via, &to]);
        let needs_to = || say(error::BELONGS_TO_NEEDS_TO, &[&"M"]);
        for (columns, expected) in [
            ("via (a, b)", needs_to()),
            ("via (a, b) [cascade]", needs_to()),
            ("via (a, b) to c", needs_to()),
            ("via (a, b) from (c, d)", needs_to()),
            (
                "via a to (c)",
                say(error::BELONGS_TO_TO_WITH_ONE_COLUMN, &[&"a"]),
            ),
            ("via (a, b) to (c)", count(2, 1)),
            ("via (a) to (c)", count(1, 1)),
            ("via () to ()", count(0, 0)),
            (
                "via (a, a) to (c, d)",
                say(error::BELONGS_TO_COLUMN_TWICE, &[&"a"]),
            ),
            (
                "via (a, b) to (c, c)",
                say(error::BELONGS_TO_COLUMN_TWICE, &[&"c"]),
            ),
        ] {
            let refusal = refused(&format!("belongs_to: M {columns} [cascade]"));
            assert!(refusal.contains(&expected), "{columns}: {refusal}");
        }
    }

    #[test]
    fn belongs_to_missing_via_rejected() {
        let refusal = refused("belongs_to: User");
        assert!(
            refusal.contains(&say(error::EXPECTED_VIA, &[])),
            "{refusal}"
        );
    }

    #[test]
    fn belongs_to_actions_are_read() {
        let RelationDef::BelongsTo {
            on_delete,
            on_update,
            ..
        } = parse("belongs_to: User via user_id [cascade, set_null]").unwrap()
        else {
            panic!("expected BelongsTo");
        };
        assert_eq!(on_delete, FkAction::Cascade);
        assert_eq!(on_update, FkAction::SetNull);
    }

    #[test]
    fn belongs_to_may_name_its_key() {
        for (src, expected) in [
            ("belongs_to: User via user_id [cascade]", None),
            (
                r#"belongs_to: User via user_id [cascade, cascade] as "posts_userId_fkey""#,
                Some("posts_userId_fkey"),
            ),
        ] {
            let RelationDef::BelongsTo { name, .. } = parse(src).unwrap() else {
                panic!("expected BelongsTo");
            };
            assert_eq!(name.as_deref(), expected, "{src}");
        }
        let long = "k".repeat(64);
        for bad in ["", "1key", "a key", "k;", long.as_str()] {
            let refusal = refused(&format!(
                r#"belongs_to: User via user_id [cascade] as "{bad}""#
            ));
            assert_eq!(refusal, say(error::INVALID_KEY_NAME, &[&bad]));
        }
    }

    #[test]
    fn belongs_to_without_on_delete_action_rejected() {
        for src in [
            "belongs_to: User via user_id",
            "belongs_to: User via user_id []",
        ] {
            let err = parse(src).err().expect(src).to_string();
            assert!(err.contains("ON DELETE"), "{src}: {err}");
        }
    }

    #[test]
    fn belongs_to_on_update_defaults_to_no_action() {
        let RelationDef::BelongsTo {
            on_delete,
            on_update,
            ..
        } = parse("belongs_to: User via user_id [cascade]").unwrap()
        else {
            panic!("expected BelongsTo");
        };
        assert_eq!(on_delete, FkAction::Cascade);
        assert_eq!(on_update, FkAction::NoAction);
    }

    #[test]
    fn belongs_to_explicit_no_action_accepted() {
        let RelationDef::BelongsTo { on_delete, .. } =
            parse("belongs_to: User via user_id [no_action]").unwrap()
        else {
            panic!("expected BelongsTo");
        };
        assert_eq!(on_delete, FkAction::NoAction);
    }

    #[test]
    fn belongs_to_unknown_or_extra_action_rejected() {
        assert!(parse("belongs_to: User via user_id [cascad]").is_err());
        assert!(parse("belongs_to: User via user_id [cascade, cascade, cascade]").is_err());
    }

    /// The message of the refusal of `src`. At the end of the input, syn
    /// puts "unexpected end of input, " before it: the tests look for the
    /// message inside.
    fn refused(src: &str) -> String {
        parse(src).err().expect(src).to_string()
    }

    #[test]
    fn has_many_reads_its_column_and_its_name() {
        let RelationDef::HasMany {
            model,
            via,
            as_name,
        } = parse("has_many: Comment via user_id as user_comments").unwrap()
        else {
            panic!("expected HasMany");
        };
        assert_eq!(model.to_string(), "Comment");
        assert_eq!(via.to_string(), "user_id");
        assert_eq!(as_name.to_string(), "user_comments");
    }

    #[test]
    fn has_one_reads_its_column_and_its_name() {
        let RelationDef::HasOne {
            model,
            via,
            as_name,
        } = parse("has_one: Profile via user_id as user_profile").unwrap()
        else {
            panic!("expected HasOne");
        };
        assert_eq!(model.to_string(), "Profile");
        assert_eq!(via.to_string(), "user_id");
        assert_eq!(as_name.to_string(), "user_profile");
    }

    // `via` and `as` are both mandatory, in that order: each one missing is
    // refused with the word expected, whatever comes instead.
    #[test]
    fn has_many_and_has_one_need_via_then_as() {
        for kind in ["has_many", "has_one"] {
            for (src, expected) in [
                (format!("{kind}: Comment"), error::EXPECTED_VIA),
                (format!("{kind}: Comment as comments"), error::EXPECTED_VIA),
                (
                    format!("{kind}: Comment by user_id as comments"),
                    error::EXPECTED_VIA,
                ),
                (format!("{kind}: Comment via user_id"), error::EXPECTED_AS),
                (
                    format!("{kind}: Comment as comments via user_id"),
                    error::EXPECTED_VIA,
                ),
            ] {
                let refusal = refused(&src);
                assert!(refusal.contains(&say(expected, &[])), "{src}: {refusal}");
            }
        }
    }

    #[test]
    fn many_to_many_reads_its_junction_and_its_linked_column() {
        let RelationDef::ManyToMany {
            model,
            through,
            via,
            linked,
        } = parse("many_to_many: Role through user_roles linked role_id").unwrap()
        else {
            panic!("expected ManyToMany");
        };
        assert_eq!(model.to_string(), "Role");
        assert_eq!(through.to_string(), "user_roles");
        assert!(via.is_none());
        assert_eq!(linked.to_string(), "role_id");
    }

    // `via`, when written, comes between the junction and `linked`.
    #[test]
    fn many_to_many_reads_its_via_when_written() {
        let RelationDef::ManyToMany { via, linked, .. } =
            parse("many_to_many: User through friends via from_id linked to_id").unwrap()
        else {
            panic!("expected ManyToMany");
        };
        assert_eq!(via.map(|v| v.to_string()).as_deref(), Some("from_id"));
        assert_eq!(linked.to_string(), "to_id");
    }

    // `through` and `linked` are mandatory, in that order; `as` and `to`
    // are no longer read: what comes instead of `linked` is refused.
    #[test]
    fn many_to_many_needs_through_then_linked() {
        for (src, expected) in [
            ("many_to_many: Role linked role_id", error::EXPECTED_THROUGH),
            (
                "many_to_many: Role through user_roles",
                error::EXPECTED_LINKED,
            ),
            (
                "many_to_many: Role through user_roles via user_id",
                error::EXPECTED_LINKED,
            ),
            (
                "many_to_many: Role through user_roles via user_id to role_id as roles",
                error::EXPECTED_LINKED,
            ),
            (
                "many_to_many: Role through user_roles as roles",
                error::EXPECTED_LINKED,
            ),
        ] {
            let refusal = refused(src);
            assert!(refusal.contains(&say(expected, &[])), "{src}: {refusal}");
        }
    }

    #[test]
    fn unknown_relation_kind_rejected() {
        assert!(parse("unknown_kind: Something").is_err());
    }
}
