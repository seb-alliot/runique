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
        // many_to_many: roles through user_roles via user_id to role_id as roles,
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
                via: keyword_then_ident(input, "via", error::EXPECTED_VIA)?,
                to: keyword_then_ident(input, "to", error::EXPECTED_TO)?,
                as_name: as_then_ident(input)?,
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
/// is not there.
fn keyword_then_ident(input: ParseStream, keyword: &str, expected: &str) -> Result<Ident> {
    let word: Ident = input.parse()?;
    if word != keyword {
        return Err(syn::Error::new(word.span(), say(expected, &[])));
    }
    input.parse()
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
        assert!(parse("belongs_to: User").is_err());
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

    #[test]
    fn has_many_without_alias() {
        let rel = parse("has_many: Comment").unwrap();
        match rel {
            RelationDef::HasMany { model, as_name } => {
                assert_eq!(model.to_string(), "Comment");
                assert!(as_name.is_none());
            }
            _ => panic!("expected HasMany"),
        }
    }

    #[test]
    fn has_many_with_as_alias() {
        let rel = parse("has_many: Comment as user_comments").unwrap();
        match rel {
            RelationDef::HasMany { as_name, .. } => {
                assert_eq!(as_name.unwrap().to_string(), "user_comments");
            }
            _ => panic!("expected HasMany"),
        }
    }

    #[test]
    fn has_one_without_alias() {
        let rel = parse("has_one: Profile").unwrap();
        assert!(matches!(rel, RelationDef::HasOne { as_name: None, .. }));
    }

    #[test]
    fn has_one_with_as_alias() {
        let rel = parse("has_one: Profile as user_profile").unwrap();
        match rel {
            RelationDef::HasOne { as_name, .. } => {
                assert_eq!(as_name.unwrap().to_string(), "user_profile");
            }
            _ => panic!("expected HasOne"),
        }
    }

    #[test]
    fn many_to_many_basic() {
        let rel = parse("many_to_many: Role through user_roles via user_id").unwrap();
        match rel {
            RelationDef::ManyToMany { model, through } => {
                assert_eq!(model.to_string(), "Role");
                assert_eq!(through.to_string(), "user_roles");
            }
            _ => panic!("expected ManyToMany"),
        }
    }

    #[test]
    fn many_to_many_via_column_required_but_not_stored() {
        // `via <col>` stays mandatory in the grammar (readability at the call
        // site), even though its value is no longer kept on `RelationDef`.
        assert!(parse("many_to_many: Role through user_roles via user_id").is_ok());
        assert!(parse("many_to_many: Role through user_roles via").is_err());
    }

    #[test]
    fn many_to_many_missing_through_rejected() {
        assert!(parse("many_to_many: Role via user_id").is_err());
    }

    #[test]
    fn many_to_many_missing_via_rejected() {
        assert!(parse("many_to_many: Role through user_roles").is_err());
    }

    #[test]
    fn unknown_relation_kind_rejected() {
        assert!(parse("unknown_kind: Something").is_err());
    }
}
