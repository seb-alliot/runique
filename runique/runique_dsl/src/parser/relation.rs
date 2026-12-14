//! `relations: { belongs_to: ..., has_many: ..., has_one: ..., many_to_many: ... }`
//! entry parsing.
use runique_i18n::keys::crates::dsl::error;
use syn::{
    Ident, Result, Token,
    parse::{Parse, ParseStream},
};

use super::fk::parse_fk_action;
use crate::{
    ast::{FkAction, RelationDef},
    message::say,
};

impl Parse for RelationDef {
    fn parse(input: ParseStream) -> Result<Self> {
        // belongs_to: users via user_id [cascade],
        // has_many: comments via user_id as user_comments,
        // has_one: profile via user_id as user_profile,
        // many_to_many: Role through user_roles linked role_id,
        // many_to_many: User through friends via from_id linked to_id,
        let kind: Ident = input.parse()?;
        input.parse::<Token![:]>()?;
        let model: Ident = input.parse()?;

        let relation = match kind.to_string().as_str() {
            "belongs_to" => {
                let via = keyword_then_ident(input, "via", error::EXPECTED_VIA)?;
                // [on_delete] or [on_delete, on_update]
                let mut actions = Vec::new();
                if input.peek(syn::token::Bracket) {
                    let opts;
                    syn::bracketed!(opts in input);
                    let parsed = opts.parse_terminated(Ident::parse, Token![,])?;
                    if parsed.len() > 2 {
                        return Err(syn::Error::new(
                            via.span(),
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
                        via.span(),
                        say(error::BELONGS_TO_NEEDS_ON_DELETE, &[]),
                    ));
                };
                RelationDef::BelongsTo {
                    model,
                    via,
                    on_delete,
                    on_update: actions.next().unwrap_or(FkAction::NoAction),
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

/// The word `keyword`, then the name it introduces; `expected` when the word
/// is not there, whatever comes instead (another word, a Rust keyword such
/// as `as`, nothing).
fn keyword_then_ident(input: ParseStream, keyword: &str, expected: &str) -> Result<Ident> {
    if !input.peek(Ident) {
        return Err(input.error(say(expected, &[])));
    }
    let word: Ident = input.parse()?;
    if word != keyword {
        return Err(syn::Error::new(word.span(), say(expected, &[])));
    }
    input.parse()
}

/// The word `keyword`, then the name it introduces, when the word comes
/// next; `None` when anything else does, left for what follows to read.
fn optional_keyword_then_ident(input: ParseStream, keyword: &str) -> Result<Option<Ident>> {
    let next_is_keyword = input
        .fork()
        .parse::<Ident>()
        .is_ok_and(|word| word == keyword);
    if !next_is_keyword {
        return Ok(None);
    }
    input.parse::<Ident>()?;
    Ok(Some(input.parse()?))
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
                assert_eq!(via.to_string(), "user_id");
            }
            _ => panic!("expected BelongsTo"),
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
