//! `{ name: type [attr1, attr2, ...], ... }` field declaration parsing:
//! the anonymous-block v2 grammar.
use runique_i18n::keys::crates::dsl::error;
use syn::{
    Ident, LitFloat, LitInt, LitStr, Result, Token,
    parse::{Parse, ParseStream},
    token,
};

use super::{
    size::parse_size, suggest_type::suggest_form_field_type,
    validate_attrs::validate_form_field_attrs,
};
use crate::{
    array_literal,
    ast::{FormFieldAttr, FormFieldDecl, FormFieldType, PkType},
    message::say,
    parser::sql_identifier::{validate_changed_from, validate_column_name},
};

impl Parse for FormFieldDecl {
    fn parse(input: ParseStream) -> Result<Self> {
        let name: Ident = input.parse()?;
        input.parse::<Token![:]>()?;

        let kind_ident: Ident = input.parse()?;
        let mut array_enum = None;
        let kind = match kind_ident.to_string().as_str() {
            "text" => FormFieldType::Text,
            "email" => FormFieldType::Email,
            "password" => FormFieldType::Password,
            "richtext" => FormFieldType::Richtext,
            "textarea" => FormFieldType::Textarea,
            "plaintext" => FormFieldType::Plaintext,
            "url" => FormFieldType::Url,
            "int" => FormFieldType::Int,
            "float" => FormFieldType::Float,
            "decimal" => FormFieldType::Decimal,
            "percent" => FormFieldType::Percent,
            "bool" => FormFieldType::Bool,
            "date" => FormFieldType::Date,
            "time" => FormFieldType::Time,
            "datetime" => FormFieldType::Datetime,
            "image" => FormFieldType::Image,
            "audio" => FormFieldType::Audio,
            "video" => FormFieldType::Video,
            "document" => FormFieldType::Document,
            "file" => FormFieldType::File,
            "color" => FormFieldType::Color,
            "slug" => FormFieldType::Slug,
            "uuid" => FormFieldType::Uuid,
            "json" => FormFieldType::Json,
            "ip" => FormFieldType::Ip,
            "choice" => FormFieldType::Choice,
            "radio" => FormFieldType::Radio,
            "checkbox" => FormFieldType::Checkbox,
            "multichoice" => FormFieldType::Multichoice,
            "bigint" => FormFieldType::Bigint,
            "phone" => FormFieldType::Phone,
            "char" => FormFieldType::Char,
            "i8" => FormFieldType::I8,
            "i16" => FormFieldType::I16,
            "u32" => FormFieldType::U32,
            "u64" => FormFieldType::U64,
            "f32" => FormFieldType::F32,
            "timestamp" => FormFieldType::Timestamp,
            "timestamp_tz" => FormFieldType::TimestampTz,
            "json_binary" => FormFieldType::JsonBinary,
            "binary" => FormFieldType::Binary,
            "var_binary" => FormFieldType::VarBinary,
            "blob" => FormFieldType::Blob,
            "cidr" => FormFieldType::Cidr,
            "mac_address" => FormFieldType::MacAddress,
            "interval" => FormFieldType::Interval,
            "array" => {
                let (kind, item) = parse_array_type(&name, input)?;
                array_enum = item;
                kind
            }
            // Defers to the global `Pk` alias — resolved immediately to the concrete
            // kind so no downstream consumer needs to know "Pk" was ever written; same
            // principle as the `pk: id => Pk` keyword for the primary key itself.
            "Pk" => match crate::parser::pk::pk_alias() {
                PkType::Uuid => FormFieldType::Uuid,
                PkType::String => FormFieldType::Text,
                PkType::I64 => FormFieldType::Bigint,
                PkType::I32 => FormFieldType::Int,
            },
            other => {
                let suggestion = suggest_form_field_type(other);
                return Err(syn::Error::new(
                    kind_ident.span(),
                    say(error::UNKNOWN_FIELD_TYPE, &[&other, &name, &suggestion]),
                ));
            }
        };

        // Optional attributes [ ... ]
        let mut attrs = Vec::new();
        if input.peek(token::Bracket) {
            let attrs_content;
            syn::bracketed!(attrs_content in input);
            while !attrs_content.is_empty() {
                // `enum` is a Rust keyword — separate treatment before matching on Ident
                if attrs_content.peek(Token![enum]) {
                    attrs_content.parse::<Token![enum]>()?;
                    let content;
                    syn::parenthesized!(content in attrs_content);
                    let ident: Ident = content.parse()?;
                    attrs.push(FormFieldAttr::EnumRef(ident));
                    let _ = attrs_content.parse::<Token![,]>();
                    continue;
                }

                let attr_ident: Ident = attrs_content.parse()?;

                let attr = match attr_ident.to_string().as_str() {
                    "required" => FormFieldAttr::Required,
                    "nullable" => FormFieldAttr::Nullable,
                    "no_hash" => FormFieldAttr::NoHash,
                    "max_length" => {
                        attrs_content.parse::<Token![:]>()?;
                        let n: LitInt = attrs_content.parse()?;
                        let val: u32 = n.base10_parse()?;
                        if val == 0 {
                            return Err(syn::Error::new(
                                n.span(),
                                say(error::MAX_LENGTH_ZERO, &[]),
                            ));
                        }
                        FormFieldAttr::MaxLength(val)
                    }
                    "min_length" => {
                        attrs_content.parse::<Token![:]>()?;
                        let n: LitInt = attrs_content.parse()?;
                        FormFieldAttr::MinLength(n.base10_parse()?)
                    }
                    "min" => {
                        attrs_content.parse::<Token![:]>()?;
                        if attrs_content.peek(LitFloat) {
                            let n: LitFloat = attrs_content.parse()?;
                            FormFieldAttr::MinF(n.base10_parse()?)
                        } else {
                            let n: LitInt = attrs_content.parse()?;
                            FormFieldAttr::Min(n.base10_parse()?)
                        }
                    }
                    "max" => {
                        attrs_content.parse::<Token![:]>()?;
                        if attrs_content.peek(LitFloat) {
                            let n: LitFloat = attrs_content.parse()?;
                            FormFieldAttr::MaxF(n.base10_parse()?)
                        } else {
                            let n: LitInt = attrs_content.parse()?;
                            FormFieldAttr::Max(n.base10_parse()?)
                        }
                    }
                    "max_digits" => {
                        attrs_content.parse::<Token![:]>()?;
                        let n: LitInt = attrs_content.parse()?;
                        FormFieldAttr::MaxDigits(n.base10_parse()?)
                    }
                    "decimal_places" => {
                        attrs_content.parse::<Token![:]>()?;
                        let n: LitInt = attrs_content.parse()?;
                        FormFieldAttr::DecimalPlaces(n.base10_parse()?)
                    }
                    "default" => {
                        attrs_content.parse::<Token![:]>()?;
                        FormFieldAttr::Default(if kind.is_array() {
                            parse_array_default(&name, kind, &attrs_content)?
                        } else {
                            attrs_content.parse()?
                        })
                    }
                    "upload_to" => {
                        attrs_content.parse::<Token![:]>()?;
                        let s: LitStr = attrs_content.parse()?;
                        FormFieldAttr::UploadTo(s.value())
                    }
                    "max_size" | "max_size_mb" => {
                        attrs_content.parse::<Token![:]>()?;
                        let n = parse_size(&attrs_content)?;
                        FormFieldAttr::MaxSize(n)
                    }
                    "rows" => {
                        attrs_content.parse::<Token![:]>()?;
                        let n: LitInt = attrs_content.parse()?;
                        FormFieldAttr::Rows(n.base10_parse()?)
                    }
                    "auto_now" => FormFieldAttr::AutoNow,
                    "auto_now_update" => FormFieldAttr::AutoNowUpdate,
                    "unique" => FormFieldAttr::Unique,
                    "readonly" => FormFieldAttr::Readonly,
                    "label" => {
                        attrs_content.parse::<Token![:]>()?;
                        let s: LitStr = attrs_content.parse()?;
                        FormFieldAttr::Label(s.value())
                    }
                    "fk" => {
                        return Err(syn::Error::new(
                            attr_ident.span(),
                            say(error::FK_REMOVED, &[&name, &name]),
                        ));
                    }
                    "skip" => FormFieldAttr::Skip,
                    "renamed_from" => {
                        return Err(syn::Error::new(
                            attr_ident.span(),
                            say(error::RENAMED_FROM_REPLACED, &[]),
                        ));
                    }
                    "changed_from" => {
                        attrs_content.parse::<Token![:]>()?;
                        let s: LitStr = attrs_content.parse()?;
                        validate_changed_from(&s)?;
                        FormFieldAttr::ChangedFrom(s.value())
                    }
                    "column" => {
                        attrs_content.parse::<Token![:]>()?;
                        let s: LitStr = attrs_content.parse()?;
                        validate_column_name(&s)?;
                        FormFieldAttr::Column(s.value())
                    }
                    other => {
                        return Err(syn::Error::new(
                            attr_ident.span(),
                            say(error::UNKNOWN_ATTRIBUTE, &[&other, &name]),
                        ));
                    }
                };
                attrs.push(attr);
                let _ = attrs_content.parse::<Token![,]>();
            }
        }

        // Validate attributes vs type
        validate_form_field_attrs(&name, &kind_ident, &kind, &attrs)?;
        // The enum an array holds is the one of its type: `enum(…)` is refused
        // there like on any other type.
        attrs.extend(array_enum.map(FormFieldAttr::EnumRef));
        let has = |wanted: fn(&FormFieldAttr) -> bool| attrs.iter().any(wanted);
        if has(|a| matches!(a, FormFieldAttr::Required))
            && has(|a| matches!(a, FormFieldAttr::Nullable))
        {
            return Err(syn::Error::new(
                name.span(),
                say(error::REQUIRED_AND_NULLABLE, &[&name]),
            ));
        }

        if kind.is_list() {
            validate_list(&name, &kind_ident, &attrs)?;
        } else {
            validate_nullability(&name, &kind_ident, &kind, &attrs)?;
        }

        let _ = input.parse::<Token![,]>();
        Ok(FormFieldDecl {
            name,
            field_type: kind,
            attrs,
        })
    }
}

/// `(text)`, `(i32)`, `(timestamp)` or `(Name)`, after `array`, with the enum
/// it names. An enum is told from a type by its capital letter, as Rust writes
/// them.
fn parse_array_type(name: &Ident, input: ParseStream) -> Result<(FormFieldType, Option<Ident>)> {
    let content;
    syn::parenthesized!(content in input);
    let item: Ident = content.parse()?;
    if !content.is_empty() {
        return Err(content.error(say(error::UNKNOWN_ARRAY_TYPE, &[&content, name])));
    }
    match item.to_string().as_str() {
        "text" => Ok((FormFieldType::TextArray, None)),
        "i32" => Ok((FormFieldType::IntArray, None)),
        "timestamp" => Ok((FormFieldType::TimestampArray, None)),
        other if other.starts_with(char::is_uppercase) => {
            Ok((FormFieldType::EnumArray, Some(item)))
        }
        other => Err(syn::Error::new(
            item.span(),
            say(error::UNKNOWN_ARRAY_TYPE, &[&other, name]),
        )),
    }
}

/// `["a", "b"]` or `[1, 2]`, after `default:`, as the text PostgreSQL reads an
/// array from: `{"a","b"}`, `{1,2}`. A date is given as a text, as in the
/// default of a `timestamp`.
fn parse_array_default(name: &Ident, kind: FormFieldType, input: ParseStream) -> Result<syn::Lit> {
    let content;
    let brackets = syn::bracketed!(content in input);
    let values = content.parse_terminated(syn::Lit::parse, Token![,])?;
    let written = values
        .iter()
        .map(|value| match (kind, value) {
            (
                FormFieldType::TextArray | FormFieldType::TimestampArray | FormFieldType::EnumArray,
                syn::Lit::Str(text),
            ) => Ok(array_literal::quoted(&text.value())),
            (FormFieldType::IntArray, syn::Lit::Int(number)) => {
                Ok(number.base10_parse::<i32>()?.to_string())
            }
            _ => Err(syn::Error::new(
                value.span(),
                say(error::DEFAULT_TYPE_MISMATCH, &[&"array", name]),
            )),
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(syn::Lit::Str(LitStr::new(
        &format!("{{{}}}", written.join(",")),
        brackets.span.join(),
    )))
}

/// A list field draws from an enum and has no column of its own: an empty
/// list already says "none", so column attributes don't apply. `changed_from`
/// does: it names the field's table, for the migrations.
fn validate_list(name: &Ident, kind_ident: &Ident, attrs: &[FormFieldAttr]) -> Result<()> {
    if !attrs.iter().any(|a| matches!(a, FormFieldAttr::EnumRef(_))) {
        return Err(syn::Error::new(
            name.span(),
            say(error::LIST_NEEDS_ENUM, &[name, kind_ident]),
        ));
    }
    for attr in attrs {
        if !matches!(
            attr,
            FormFieldAttr::Required
                | FormFieldAttr::EnumRef(_)
                | FormFieldAttr::Label(_)
                | FormFieldAttr::ChangedFrom(_)
        ) {
            return Err(syn::Error::new(
                name.span(),
                say(
                    error::LIST_ATTRIBUTE_INVALID,
                    &[name, &super::attr_name::attr_name_str(attr), kind_ident],
                ),
            ));
        }
    }
    Ok(())
}

/// Types whose form field always submits something storable in a NOT NULL
/// column: an empty text, no file, no bytes, an unchecked box (`false`).
fn has_empty_value(kind: &FormFieldType) -> bool {
    use FormFieldType::*;
    matches!(
        kind,
        Text | Email
            | Password
            | Richtext
            | Textarea
            | Plaintext
            | Url
            | Color
            | Slug
            | Phone
            | Char
            | Image
            | Audio
            | Video
            | Document
            | File
            | Binary
            | VarBinary
            | Blob
            | Bool
    )
}

/// A column is NOT NULL unless declared `nullable`. Refuses `nullable` on a
/// column the framework always fills, and a NOT NULL column whose optional
/// form field can come back empty with nothing to store.
fn validate_nullability(
    name: &Ident,
    kind_ident: &Ident,
    kind: &FormFieldType,
    attrs: &[FormFieldAttr],
) -> Result<()> {
    let has = |wanted: fn(&FormFieldAttr) -> bool| attrs.iter().any(wanted);
    let nullable = has(|a| matches!(a, FormFieldAttr::Nullable));
    let auto = has(|a| matches!(a, FormFieldAttr::AutoNow | FormFieldAttr::AutoNowUpdate));

    if nullable && auto {
        return Err(syn::Error::new(
            name.span(),
            say(error::AUTO_NOW_NULLABLE, &[name]),
        ));
    }

    let filled = nullable
        || auto
        || has(|a| {
            matches!(
                a,
                FormFieldAttr::Required
                    | FormFieldAttr::Default(_)
                    | FormFieldAttr::Skip
                    | FormFieldAttr::Readonly
            )
        });
    if !filled && !has_empty_value(kind) {
        return Err(syn::Error::new(
            name.span(),
            say(
                error::NOT_NULL_WITHOUT_VALUE,
                &[name, kind_ident, kind_ident],
            ),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parses a `FormFieldDecl` from a DSL string.
    /// Format: `name: type [attr1, attr2, ...]`
    fn parse_field(src: &str) -> syn::Result<FormFieldDecl> {
        syn::parse_str::<FormFieldDecl>(src)
    }

    // ── list fields ───────────────────────────────────────────────

    #[test]
    fn list_fields_draw_from_an_enum() {
        crate::utils::assert_parses::<FormFieldDecl>("tags: checkbox [enum(Tag)]", true);
        crate::utils::assert_parses::<FormFieldDecl>(
            "tags: multichoice [enum(Tag), required, label: \"Tags\"]",
            true,
        );
        crate::utils::assert_parses::<FormFieldDecl>("tags: checkbox", false);
        crate::utils::assert_parses::<FormFieldDecl>("tags: multichoice [required]", false);
    }

    #[test]
    fn list_fields_refuse_column_attributes() {
        for attr in ["nullable", "unique", "default: \"a\"", "readonly", "skip"] {
            crate::utils::assert_parses::<FormFieldDecl>(
                &format!("tags: checkbox [enum(Tag), {attr}]"),
                false,
            );
        }
    }

    // ── arrays ────────────────────────────────────────────────────

    #[test]
    fn an_array_says_what_it_holds() {
        for (src, kind) in [
            ("tags: array(text) [nullable]", FormFieldType::TextArray),
            ("days: array(i32) [required]", FormFieldType::IntArray),
            (
                "dates: array(timestamp) [nullable]",
                FormFieldType::TimestampArray,
            ),
            (
                "actions: array(Sanction) [nullable]",
                FormFieldType::EnumArray,
            ),
        ] {
            assert_eq!(parse_field(src).unwrap().field_type, kind, "{src}");
        }
        for src in [
            "tags: array [nullable]",
            "tags: array() [nullable]",
            "tags: array(bool) [nullable]",
            "tags: array(text, i32) [nullable]",
            "dates: array(timestamp(3)) [nullable]",
            "dates: array(timestamp)",
            // NOT NULL, and nothing says what fills it.
            "tags: array(text)",
            "tags: array(text) [nullable, max_length: 3]",
            "tags: array(text) [nullable, enum(Tag)]",
            "tags: array(Tag) [nullable, enum(Tag)]",
            "tags: array(Tag)",
        ] {
            crate::utils::assert_parses::<FormFieldDecl>(src, false);
        }
    }

    #[test]
    fn the_default_of_an_array_is_a_list_of_what_it_holds() {
        let default = |src: &str| {
            let decl = parse_field(src).unwrap();
            decl.attrs
                .iter()
                .find_map(|a| match a {
                    FormFieldAttr::Default(syn::Lit::Str(text)) => Some(text.value()),
                    _ => None,
                })
                .unwrap()
        };
        for (src, expected) in [
            ("v: array(text) [default: []]", "{}"),
            (
                r#"v: array(text) [default: ["a", "b c",]]"#,
                r#"{"a","b c"}"#,
            ),
            // What means something in the text of an array is kept as a value.
            (
                r#"v: array(text) [default: ["a\"b", "c\\d", "{,}"]]"#,
                r#"{"a\"b","c\\d","{,}"}"#,
            ),
            (r#"v: array(Tag) [default: ["Red"]]"#, r#"{"Red"}"#),
            ("v: array(i32) [default: []]", "{}"),
            (
                "v: array(i32) [default: [150, -100, 0x10]]",
                "{150,-100,16}",
            ),
            ("v: array(timestamp) [default: []]", "{}"),
            (
                r#"v: array(timestamp) [default: ["2026-01-31T14:30:00", "2026-02-01T08:00:00.5"]]"#,
                r#"{"2026-01-31T14:30:00","2026-02-01T08:00:00.5"}"#,
            ),
        ] {
            assert_eq!(default(src), expected, "{src}");
        }
        for src in [
            r#"v: array(text) [default: "a"]"#,
            "v: array(text) [default: [1]]",
            r#"v: array(i32) [default: ["1"]]"#,
            "v: array(i32) [default: [3000000000]]",
            "v: array(timestamp) [default: [1]]",
            r#"v: array(timestamp) [default: "2026-01-31T14:30:00"]"#,
            "v: text [default: []]",
            "v: json [default: []]",
        ] {
            crate::utils::assert_parses::<FormFieldDecl>(src, false);
        }
    }

    // ── nullability ───────────────────────────────────────────────

    #[test]
    fn a_column_without_an_empty_value_must_say_how_it_is_filled() {
        crate::utils::assert_parses::<FormFieldDecl>("age: int", false);
        crate::utils::assert_parses::<FormFieldDecl>("born: date", false);
        crate::utils::assert_parses::<FormFieldDecl>("status: choice [enum(Status)]", false);
        crate::utils::assert_parses::<FormFieldDecl>("meta: json", false);
        crate::utils::assert_parses::<FormFieldDecl>("age: int [required]", true);
        crate::utils::assert_parses::<FormFieldDecl>("age: int [nullable]", true);
        crate::utils::assert_parses::<FormFieldDecl>("age: int [default: 0]", true);
        crate::utils::assert_parses::<FormFieldDecl>("age: int [skip]", true);
        crate::utils::assert_parses::<FormFieldDecl>("age: int [readonly]", true);
    }

    #[test]
    fn a_column_with_an_empty_value_may_stay_optional() {
        crate::utils::assert_parses::<FormFieldDecl>("name: text", true);
        crate::utils::assert_parses::<FormFieldDecl>("bio: textarea", true);
        crate::utils::assert_parses::<FormFieldDecl>("active: bool", true);
        crate::utils::assert_parses::<FormFieldDecl>(r#"avatar: image [upload_to: "a/"]"#, true);
        crate::utils::assert_parses::<FormFieldDecl>("raw: blob", true);
    }

    #[test]
    fn auto_filled_columns_refuse_nullable() {
        crate::utils::assert_parses::<FormFieldDecl>(
            "created: datetime [auto_now, nullable]",
            false,
        );
        crate::utils::assert_parses::<FormFieldDecl>(
            "updated: datetime [auto_now_update, nullable]",
            false,
        );
        crate::utils::assert_parses::<FormFieldDecl>("created: datetime [auto_now]", true);
    }

    // ── max_length ────────────────────────────────────────────────

    #[test]
    fn max_length_valid_on_text() {
        crate::utils::assert_parses::<FormFieldDecl>("name: text [max_length: 100]", true);
    }

    #[test]
    fn max_length_valid_on_email() {
        crate::utils::assert_parses::<FormFieldDecl>("email: email [max_length: 254]", true);
    }

    #[test]
    fn max_length_valid_on_password() {
        crate::utils::assert_parses::<FormFieldDecl>("pwd: password [max_length: 128]", true);
    }

    #[test]
    fn max_length_valid_on_url() {
        crate::utils::assert_parses::<FormFieldDecl>("site: url [max_length: 200]", true);
    }

    #[test]
    fn max_length_invalid_on_int() {
        crate::utils::assert_parses::<FormFieldDecl>("age: int [max_length: 50]", false);
    }

    #[test]
    fn max_length_invalid_on_float() {
        crate::utils::assert_parses::<FormFieldDecl>("price: float [max_length: 10]", false);
    }

    #[test]
    fn max_length_invalid_on_bool() {
        crate::utils::assert_parses::<FormFieldDecl>("active: bool [max_length: 5]", false);
    }

    #[test]
    fn max_length_invalid_on_date() {
        crate::utils::assert_parses::<FormFieldDecl>("birth: date [max_length: 10]", false);
    }

    #[test]
    fn max_length_invalid_on_uuid() {
        crate::utils::assert_parses::<FormFieldDecl>("uid: uuid [max_length: 36]", false);
    }

    // ── min / max (integer) ────────────────────────────────────────

    #[test]
    fn min_max_valid_on_int() {
        crate::utils::assert_parses::<FormFieldDecl>("age: int [required, min: 0, max: 150]", true);
    }

    #[test]
    fn min_invalid_on_text() {
        crate::utils::assert_parses::<FormFieldDecl>("name: text [min: 0]", false);
    }

    #[test]
    fn max_invalid_on_float() {
        // integer max (i64) is not valid on float — must use floating max
        crate::utils::assert_parses::<FormFieldDecl>("price: float [max: 100]", false);
    }

    #[test]
    fn min_invalid_on_bool() {
        crate::utils::assert_parses::<FormFieldDecl>("flag: bool [min: 0]", false);
    }

    #[test]
    fn min_invalid_on_date() {
        crate::utils::assert_parses::<FormFieldDecl>("day: date [min: 0]", false);
    }

    #[test]
    fn min_equal_max_rejected() {
        crate::utils::assert_parses::<FormFieldDecl>("age: int [min: 5, max: 5]", false);
    }

    #[test]
    fn min_greater_than_max_rejected() {
        crate::utils::assert_parses::<FormFieldDecl>("age: int [min: 10, max: 5]", false);
    }

    #[test]
    fn min_less_than_max_accepted() {
        crate::utils::assert_parses::<FormFieldDecl>("age: int [required, min: 0, max: 120]", true);
    }

    // ── min / max (float) ──────────────────────────────────────

    #[test]
    fn min_f_max_f_valid_on_float() {
        crate::utils::assert_parses::<FormFieldDecl>(
            "score: float [required, min: 0.0, max: 20.0]",
            true,
        );
    }

    #[test]
    fn min_f_max_f_valid_on_decimal() {
        crate::utils::assert_parses::<FormFieldDecl>(
            "price: decimal [required, min: 0.0, max: 9999.99, max_digits: 6, decimal_places: 2]",
            true,
        );
    }

    // ── max_digits / decimal_places ────────────────────────────

    #[test]
    fn a_decimal_without_its_precision_is_refused() {
        crate::utils::assert_parses::<FormFieldDecl>("price: decimal [required]", false);
        crate::utils::assert_parses::<FormFieldDecl>(
            "price: decimal [required, max_digits: 10]",
            false,
        );
        crate::utils::assert_parses::<FormFieldDecl>(
            "price: decimal [required, decimal_places: 2]",
            false,
        );
    }

    #[test]
    fn a_decimal_at_the_engine_limits_is_accepted() {
        crate::utils::assert_parses::<FormFieldDecl>(
            "price: decimal [required, max_digits: 65, decimal_places: 30]",
            true,
        );
        crate::utils::assert_parses::<FormFieldDecl>(
            "price: decimal [required, max_digits: 1, decimal_places: 0]",
            true,
        );
        crate::utils::assert_parses::<FormFieldDecl>(
            "price: decimal [required, max_digits: 2, decimal_places: 2]",
            true,
        );
    }

    #[test]
    fn a_decimal_beyond_the_engine_limits_is_refused() {
        crate::utils::assert_parses::<FormFieldDecl>(
            "price: decimal [required, max_digits: 66, decimal_places: 2]",
            false,
        );
        crate::utils::assert_parses::<FormFieldDecl>(
            "price: decimal [required, max_digits: 0, decimal_places: 0]",
            false,
        );
        crate::utils::assert_parses::<FormFieldDecl>(
            "price: decimal [required, max_digits: 40, decimal_places: 31]",
            false,
        );
    }

    #[test]
    fn the_precision_reaches_the_column_type() {
        let decl = parse_field("price: decimal [required, max_digits: 10, decimal_places: 2]")
            .expect("a valid decimal");
        assert!(matches!(
            crate::form_field_to_field_def(&decl).column_type(),
            crate::ast::FieldType::Decimal(Some((10, 2)))
        ));
    }

    #[test]
    fn more_decimal_places_than_digits_is_refused() {
        crate::utils::assert_parses::<FormFieldDecl>(
            "price: decimal [required, max_digits: 2, decimal_places: 3]",
            false,
        );
    }

    #[test]
    fn max_digits_is_refused_outside_a_decimal() {
        crate::utils::assert_parses::<FormFieldDecl>(
            "score: float [required, max_digits: 10, decimal_places: 2]",
            false,
        );
    }

    #[test]
    fn min_f_invalid_on_int() {
        // float min on an int field -> invalid
        crate::utils::assert_parses::<FormFieldDecl>("age: int [min: 0.0]", false);
    }

    #[test]
    fn min_f_equal_max_f_rejected() {
        crate::utils::assert_parses::<FormFieldDecl>("score: float [min: 5.0, max: 5.0]", false);
    }

    // ── upload_to ─────────────────────────────────────────────────

    #[test]
    fn upload_to_valid_on_image() {
        crate::utils::assert_parses::<FormFieldDecl>(
            r#"avatar: image [upload_to: "avatars/"]"#,
            true,
        );
    }

    #[test]
    fn upload_to_valid_on_document() {
        crate::utils::assert_parses::<FormFieldDecl>(r#"cv: document [upload_to: "docs/"]"#, true);
    }

    #[test]
    fn upload_to_valid_on_file() {
        crate::utils::assert_parses::<FormFieldDecl>(r#"piece: file [upload_to: "files/"]"#, true);
    }

    #[test]
    fn upload_to_required_on_image_without_it() {
        crate::utils::assert_parses::<FormFieldDecl>("avatar: image []", false);
    }

    #[test]
    fn upload_to_required_on_document_without_it() {
        crate::utils::assert_parses::<FormFieldDecl>("cv: document []", false);
    }

    #[test]
    fn upload_to_invalid_on_text() {
        crate::utils::assert_parses::<FormFieldDecl>(r#"name: text [upload_to: "path/"]"#, false);
    }

    #[test]
    fn upload_to_invalid_on_int() {
        crate::utils::assert_parses::<FormFieldDecl>(r#"age: int [upload_to: "path/"]"#, false);
    }

    #[test]
    fn upload_to_invalid_on_email() {
        crate::utils::assert_parses::<FormFieldDecl>(r#"mail: email [upload_to: "path/"]"#, false);
    }

    // ── general cases ──────────────────────────────────────────────

    #[test]
    fn field_without_attrs() {
        crate::utils::assert_parses::<FormFieldDecl>("name: text", true);
    }

    #[test]
    fn required_universal() {
        crate::utils::assert_parses::<FormFieldDecl>("age: int [required]", true);
        crate::utils::assert_parses::<FormFieldDecl>("name: text [required]", true);
        crate::utils::assert_parses::<FormFieldDecl>("flag: bool [required]", true);
    }

    #[test]
    fn a_required_box_cant_be_checked_in_advance() {
        crate::utils::assert_parses::<FormFieldDecl>("cgu: bool [required, default: true]", false);
        crate::utils::assert_parses::<FormFieldDecl>("cgu: bool [required, default: false]", true);
        crate::utils::assert_parses::<FormFieldDecl>("actif: bool [default: true]", true);
    }

    #[test]
    fn nullable_universal() {
        crate::utils::assert_parses::<FormFieldDecl>("age: int [nullable]", true);
        crate::utils::assert_parses::<FormFieldDecl>("name: text [nullable]", true);
    }

    // ── field-level regressions fixed 2026-09-19 ────────────────────

    #[test]
    fn max_length_zero_rejected() {
        crate::utils::assert_parses::<FormFieldDecl>("name: text [max_length: 0]", false);
    }

    #[test]
    fn max_length_nonzero_still_accepted() {
        crate::utils::assert_parses::<FormFieldDecl>("name: text [max_length: 1]", true);
    }

    #[test]
    fn default_str_on_text_accepted() {
        crate::utils::assert_parses::<FormFieldDecl>(r#"name: text [default: "hello"]"#, true);
    }

    #[test]
    fn default_str_on_int_rejected() {
        crate::utils::assert_parses::<FormFieldDecl>(r#"age: int [default: "abc"]"#, false);
    }

    #[test]
    fn default_int_on_int_accepted() {
        crate::utils::assert_parses::<FormFieldDecl>("age: int [default: 0]", true);
    }

    #[test]
    fn default_bool_on_int_rejected() {
        crate::utils::assert_parses::<FormFieldDecl>("age: int [default: true]", false);
    }

    #[test]
    fn default_bool_on_bool_accepted() {
        crate::utils::assert_parses::<FormFieldDecl>("active: bool [default: true]", true);
    }

    #[test]
    fn default_str_on_bool_rejected() {
        crate::utils::assert_parses::<FormFieldDecl>(r#"active: bool [default: "true"]"#, false);
    }

    #[test]
    fn default_int_on_float_accepted() {
        // an integer literal is a valid default for a float/decimal field
        crate::utils::assert_parses::<FormFieldDecl>(
            "price: decimal [default: 0, max_digits: 10, decimal_places: 2]",
            true,
        );
    }

    #[test]
    fn default_float_on_float_accepted() {
        crate::utils::assert_parses::<FormFieldDecl>(
            "price: decimal [default: 0.59, max_digits: 10, decimal_places: 2]",
            true,
        );
    }

    #[test]
    fn min_length_now_valid_on_email() {
        crate::utils::assert_parses::<FormFieldDecl>("mail: email [min_length: 5]", true);
    }

    #[test]
    fn min_length_now_valid_on_password() {
        crate::utils::assert_parses::<FormFieldDecl>("pwd: password [min_length: 8]", true);
    }

    #[test]
    fn min_length_now_valid_on_richtext() {
        crate::utils::assert_parses::<FormFieldDecl>("body: richtext [min_length: 10]", true);
    }

    #[test]
    fn plaintext_takes_the_attributes_of_a_textarea() {
        let field: FormFieldDecl = syn::parse_str("body: plaintext").expect("parses");
        assert_eq!(field.field_type, FormFieldType::Plaintext);
        crate::utils::assert_parses::<FormFieldDecl>(
            "body: plaintext [required, rows: 6, min_length: 2, max_length: 2000]",
            true,
        );
        crate::utils::assert_parses::<FormFieldDecl>("body: plaintext [nullable]", true);
        crate::utils::assert_parses::<FormFieldDecl>("body: plaintext [no_hash]", false);
    }

    #[test]
    fn min_length_now_valid_on_url() {
        crate::utils::assert_parses::<FormFieldDecl>("site: url [min_length: 5]", true);
    }

    #[test]
    fn min_length_now_valid_on_binary() {
        crate::utils::assert_parses::<FormFieldDecl>("blob: binary [min_length: 1]", true);
    }

    #[test]
    fn min_length_still_invalid_on_int() {
        crate::utils::assert_parses::<FormFieldDecl>("age: int [min_length: 1]", false);
    }

    #[test]
    fn step_is_not_an_attribute() {
        crate::utils::assert_parses::<FormFieldDecl>("rate: percent [required, step: 0.5]", false);
    }

    #[test]
    fn auto_now_now_valid_on_timestamp() {
        crate::utils::assert_parses::<FormFieldDecl>("created_at: timestamp [auto_now]", true);
    }

    #[test]
    fn auto_now_now_valid_on_timestamp_tz() {
        crate::utils::assert_parses::<FormFieldDecl>("created_at: timestamp_tz [auto_now]", true);
    }

    #[test]
    fn auto_now_update_now_valid_on_timestamp() {
        crate::utils::assert_parses::<FormFieldDecl>(
            "updated_at: timestamp [auto_now_update]",
            true,
        );
    }

    #[test]
    fn auto_now_still_invalid_on_date() {
        crate::utils::assert_parses::<FormFieldDecl>("created_at: date [auto_now]", false);
    }

    #[test]
    fn fk_attribute_points_to_belongs_to() {
        let Err(err) = parse_field("category_id: int [required, fk(categories.id, cascade)]")
        else {
            panic!("fk(...) is refused");
        };
        assert!(err.to_string().contains("belongs_to"), "{err}");
    }

    #[test]
    fn a_refused_attribute_is_named_in_the_error() {
        let Err(err) = parse_field("flag: bool [max_length: 3]") else {
            panic!("max_length is refused on bool");
        };
        let err = err.to_string();
        assert!(err.contains("max_length"), "{err}");
    }

    #[test]
    fn required_and_nullable_together_are_refused() {
        crate::utils::assert_parses::<FormFieldDecl>("name: text [required, nullable]", false);
        crate::utils::assert_parses::<FormFieldDecl>("name: text [required]", true);
        crate::utils::assert_parses::<FormFieldDecl>("name: text [nullable]", true);
    }
}
