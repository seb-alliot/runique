//! `pk: name => type` and `pk: (field, field)`: the primary key.
use std::cell::Cell;

use runique_i18n::keys::crates::dsl::error;
use syn::{
    Ident, Result, Token,
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
};

use crate::{
    ast::{FormFieldAttr, FormFieldDecl, FormFieldType, KeyDef, PkDef, PkType, RelationDef},
    message::say,
};

thread_local! {
    static PROJECT_PK: Cell<Option<PkType>> = const { Cell::new(None) };
}

/// What `Pk` stands for: the type given by [`with_project_pk`] while it runs,
/// else the one of this build's features (`pk-uuid`, `pk-string`, `big-pk`, or `i32`).
pub fn pk_alias() -> PkType {
    if let Some(ty) = PROJECT_PK.with(Cell::get) {
        return ty;
    }
    #[cfg(feature = "pk-uuid")]
    {
        PkType::Uuid
    }
    #[cfg(all(feature = "pk-string", not(feature = "pk-uuid")))]
    {
        PkType::String
    }
    #[cfg(all(
        feature = "big-pk",
        not(any(feature = "pk-uuid", feature = "pk-string"))
    ))]
    {
        PkType::I64
    }
    #[cfg(not(any(feature = "big-pk", feature = "pk-uuid", feature = "pk-string")))]
    {
        PkType::I32
    }
}

/// Reads models with `Pk` standing for `ty`, for as long as `read` runs.
///
/// For a reader that isn't compiled with the project it reads: the `runique`
/// command serves every project with one build, so its own features say
/// nothing of the project's. A macro never calls this: it is compiled with
/// the project, and its features are the project's.
///
/// Only the thread that calls it sees `ty`, and the former value is back when
/// `read` returns, or panics.
pub fn with_project_pk<T>(ty: PkType, read: impl FnOnce() -> T) -> T {
    struct Restore(Option<PkType>);
    impl Drop for Restore {
        fn drop(&mut self) {
            PROJECT_PK.with(|pk| pk.set(self.0));
        }
    }
    let _restore = Restore(PROJECT_PK.with(|pk| pk.replace(Some(ty))));
    read()
}

impl Parse for PkDef {
    fn parse(input: ParseStream) -> Result<Self> {
        // id => i32
        let name: Ident = input.parse()?;
        input.parse::<Token![=>]>()?;
        let ty_ident: Ident = input.parse()?;
        let ty = match ty_ident.to_string().as_str() {
            "i32" => PkType::I32,
            "i64" => PkType::I64,
            "uuid" => PkType::Uuid,
            "Pk" => pk_alias(),
            other => {
                return Err(syn::Error::new(
                    ty_ident.span(),
                    say(error::UNKNOWN_PK_TYPE, &[&other]),
                ));
            }
        };
        Ok(PkDef {
            column: name.to_string(),
            name,
            ty,
        })
    }
}

/// How many fields may make a key together: SeaORM reads up to twelve.
pub(super) const KEY_FIELDS: std::ops::RangeInclusive<usize> = 2..=12;

impl Parse for KeyDef {
    fn parse(input: ParseStream) -> Result<Self> {
        if !input.peek(syn::token::Paren) {
            return PkDef::parse(input).map(KeyDef::One);
        }
        // (guild_id, date_key)
        let content;
        let parens = syn::parenthesized!(content in input);
        let fields: Vec<Ident> = Punctuated::<Ident, Token![,]>::parse_terminated(&content)?
            .into_iter()
            .collect();
        if !KEY_FIELDS.contains(&fields.len()) {
            return Err(syn::Error::new(
                parens.span.join(),
                say(error::PK_FIELD_COUNT, &[&fields.len()]),
            ));
        }
        for (i, field) in fields.iter().enumerate() {
            if fields[..i].contains(field) {
                return Err(syn::Error::new(
                    field.span(),
                    say(error::PK_FIELD_TWICE, &[field]),
                ));
            }
        }
        Ok(KeyDef::Several(fields))
    }
}

/// Whether a field of this type can be part of a key: compared exactly,
/// indexed by the three engines, and written in a URL.
fn may_be_in_a_key(ty: FormFieldType) -> bool {
    use FormFieldType::*;
    matches!(
        ty,
        Text | Email
            | Url
            | Slug
            | Char
            | Int
            | Bigint
            | I8
            | I16
            | U32
            | U64
            | Uuid
            | Date
            | Choice
            | Radio
    )
}

/// Refuses a key of several fields one of which is not a declared field, may
/// be NULL or has a type no key takes; and beside such a key, what refers to
/// a row by one column: a list field, the reverse of a `belongs_to`.
pub(super) fn validate_key(
    key: &KeyDef,
    fields: &[FormFieldDecl],
    lists: &[FormFieldDecl],
    relations: &[RelationDef],
) -> Result<()> {
    let KeyDef::Several(names) = key else {
        return Ok(());
    };
    for name in names {
        let refused = |key: &'static str| Err(syn::Error::new(name.span(), say(key, &[name])));
        let Some(field) = fields.iter().find(|f| f.name == *name) else {
            return refused(error::PK_UNKNOWN_FIELD);
        };
        if field
            .attrs
            .iter()
            .any(|a| matches!(a, FormFieldAttr::Nullable))
        {
            return refused(error::PK_FIELD_NULLABLE);
        }
        if !may_be_in_a_key(field.field_type) {
            return refused(error::PK_FIELD_TYPE);
        }
    }
    let by_one_column = lists
        .iter()
        .map(|list| &list.name)
        .chain(relations.iter().filter_map(|rel| match rel {
            RelationDef::BelongsTo { .. } => None,
            RelationDef::HasMany { as_name, .. } | RelationDef::HasOne { as_name, .. } => {
                Some(as_name)
            }
            RelationDef::ManyToMany { model, .. } => Some(model),
        }));
    if let Some(name) = by_one_column.into_iter().next() {
        return Err(syn::Error::new(
            name.span(),
            say(error::PK_SEVERAL_FIELDS_POINTED_AT, &[name]),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(src: &str) -> Result<PkDef> {
        syn::parse_str::<PkDef>(src)
    }

    #[test]
    fn i32_type() {
        let pk = parse("id => i32").unwrap();
        assert_eq!(pk.name.to_string(), "id");
        assert!(matches!(pk.ty, PkType::I32));
    }

    #[test]
    fn i64_type() {
        let pk = parse("id => i64").unwrap();
        assert!(matches!(pk.ty, PkType::I64));
    }

    #[test]
    fn uuid_type() {
        let pk = parse("id => uuid").unwrap();
        assert!(matches!(pk.ty, PkType::Uuid));
    }

    #[test]
    fn a_text_key_comes_from_the_feature_alone() {
        with_project_pk(PkType::String, || {
            assert_eq!(parse("code => Pk").unwrap().ty, PkType::String);
            assert!(parse("code => String").is_err());
        });
    }

    #[test]
    fn pk_alias_resolves_to_a_concrete_type() {
        // Resolves to whichever of i32/i64/uuid/String is active for the compiled
        // feature set — just confirm it parses to *some* concrete PkType,
        // never left unresolved.
        let pk = parse("id => Pk").unwrap();
        assert!(matches!(
            pk.ty,
            PkType::I32 | PkType::I64 | PkType::Uuid | PkType::String
        ));
    }

    // `Pk` follows the project's type while `with_project_pk` runs, whatever
    // this build's features, and the build's own is back afterwards.
    #[test]
    fn pk_alias_follows_the_project_while_it_is_read() {
        let built = parse("id => Pk").unwrap().ty;
        for ty in [PkType::I32, PkType::I64, PkType::Uuid, PkType::String] {
            let read = with_project_pk(ty, || parse("id => Pk").unwrap().ty);
            assert_eq!(read, ty);
            assert_eq!(parse("id => Pk").unwrap().ty, built, "back after {ty:?}");
        }
    }

    // A type written out is never touched.
    #[test]
    fn a_written_type_ignores_the_project() {
        with_project_pk(PkType::Uuid, || {
            assert_eq!(parse("id => i32").unwrap().ty, PkType::I32);
            assert_eq!(parse("id => i64").unwrap().ty, PkType::I64);
        });
        with_project_pk(PkType::I32, || {
            assert_eq!(parse("id => uuid").unwrap().ty, PkType::Uuid);
        });
    }

    // One inside another: the inner one wins, then the outer one is back.
    #[test]
    fn nested_project_types_unwind_in_order() {
        with_project_pk(PkType::I64, || {
            with_project_pk(PkType::Uuid, || {
                assert_eq!(parse("id => Pk").unwrap().ty, PkType::Uuid);
            });
            assert_eq!(parse("id => Pk").unwrap().ty, PkType::I64);
        });
    }

    // A panic while reading doesn't leave the project's type behind.
    #[test]
    fn a_panic_while_reading_restores_the_type() {
        let built = parse("id => Pk").unwrap().ty;
        let other = if built == PkType::Uuid {
            PkType::I32
        } else {
            PkType::Uuid
        };
        let outcome =
            std::panic::catch_unwind(|| with_project_pk(other, || -> () { panic!("reading") }));
        assert!(outcome.is_err());
        assert_eq!(parse("id => Pk").unwrap().ty, built);
    }

    // Another thread keeps this build's type.
    #[test]
    fn the_project_type_stays_in_its_thread() {
        let built = parse("id => Pk").unwrap().ty;
        let other = if built == PkType::Uuid {
            PkType::I32
        } else {
            PkType::Uuid
        };
        let elsewhere = with_project_pk(other, || {
            std::thread::spawn(|| parse("id => Pk").unwrap().ty)
                .join()
                .unwrap()
        });
        assert_eq!(elsewhere, built);
    }

    #[test]
    fn unknown_type_rejected() {
        assert!(parse("id => not_a_type").is_err());
    }

    #[test]
    fn missing_arrow_rejected() {
        assert!(parse("id i32").is_err());
    }

    fn model(pk: &str, fields: &str, rest: &str) -> Result<crate::ast::ModelInput> {
        syn::parse_str(&format!(
            r#"Stat, table: "stats", columns: camelCase, pk: {pk}, enums: {{ Kind: [A, B] }}, {{ {fields} }}, {rest}"#
        ))
    }

    fn refusal(pk: &str, fields: &str, rest: &str) -> String {
        match model(pk, fields, rest) {
            Ok(_) => panic!("`{pk}` {{ {fields} }} {rest} was accepted"),
            Err(error) => error.to_string(),
        }
    }

    const FIELDS: &str = r#"guild_id: Pk [required], hits: int [required], date_key: date [required], page: text [default: ""], kind: choice [enum(Kind), required], tags: textarea [nullable]"#;

    #[test]
    fn a_key_is_made_of_declared_fields_in_its_own_order() {
        let model = model("(guild_id, kind, date_key, page)", FIELDS, "").unwrap();
        assert!(model.pk.one().is_none());
        assert!(model.key_is_given());
        let names: Vec<String> = model.key_fields().map(|f| f.name.to_string()).collect();
        assert_eq!(names, ["guild_id", "kind", "date_key", "page"]);
        let columns: Vec<String> = model.key_fields().map(|f| f.column.clone()).collect();
        assert_eq!(columns, ["guildId", "kind", "dateKey", "page"]);
        // They stay fields of the model, where it declares them.
        assert_eq!(model.fields[1].name, "hits");
        assert!(!model.is_key_field(&model.fields[1]));
        assert!(model.is_key_field(&model.fields[2]));
    }

    #[test]
    fn a_key_takes_two_to_twelve_fields() {
        for (key, count) in [("()", 0), ("(guild_id)", 1)] {
            assert_eq!(
                refusal(key, FIELDS, ""),
                say(error::PK_FIELD_COUNT, &[&count])
            );
        }
        let names: Vec<String> = (0..13).map(|i| format!("f{i}")).collect();
        let fields: Vec<String> = names
            .iter()
            .map(|n| format!("{n}: int [required]"))
            .collect();
        let key = |count: usize| format!("({})", names[..count].join(", "));
        assert!(model(&key(12), &fields.join(", "), "").is_ok());
        assert_eq!(
            refusal(&key(13), &fields.join(", "), ""),
            say(error::PK_FIELD_COUNT, &[&13])
        );
    }

    #[test]
    fn a_field_no_key_can_hold_is_refused() {
        for (key, reason, name) in [
            ("(guild_id, guild_id)", error::PK_FIELD_TWICE, "guild_id"),
            ("(guild_id, user_id)", error::PK_UNKNOWN_FIELD, "user_id"),
            ("(guild_id, tags)", error::PK_FIELD_NULLABLE, "tags"),
        ] {
            assert_eq!(refusal(key, FIELDS, ""), say(reason, &[&name]), "{key}");
        }
        for ty in ["float", "bool", "textarea", "json", "datetime"] {
            let fields = format!("guild_id: Pk [required], at: {ty} [required]");
            assert_eq!(
                refusal("(guild_id, at)", &fields, ""),
                say(error::PK_FIELD_TYPE, &[&"at"]),
                "{ty}"
            );
        }
    }

    // Its own `belongs_to` goes through one of its fields, as any other.
    #[test]
    fn what_points_at_one_column_is_refused_beside_several() {
        let key = "(guild_id, date_key)";
        assert!(
            model(
                key,
                FIELDS,
                "relations: { belongs_to: guild via guild_id [cascade] }"
            )
            .is_ok()
        );
        for (fields, relations, name) in [
            (
                FIELDS,
                "relations: { has_many: hit via stat_id as all_hits }",
                "all_hits",
            ),
            (
                FIELDS,
                "relations: { has_one: hit via stat_id as last_hit }",
                "last_hit",
            ),
            (
                FIELDS,
                "relations: { many_to_many: tag through stat_tag linked tag_id }",
                "tag",
            ),
            (
                "guild_id: Pk [required], date_key: date [required], kinds: checkbox [enum(Kind)]",
                "",
                "kinds",
            ),
        ] {
            assert_eq!(
                refusal(key, fields, relations),
                say(error::PK_SEVERAL_FIELDS_POINTED_AT, &[&name])
            );
        }
    }
}
