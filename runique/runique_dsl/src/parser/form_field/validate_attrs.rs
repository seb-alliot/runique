//! Cross-checks a `FormFieldDecl`'s parsed attributes against its kind
//! (e.g. `max_length` only makes sense on textual types).
use std::fmt::Display;

use runique_i18n::keys::crates::dsl::error;
use syn::{Ident, Result};

use super::attr_name::attr_name_str;
use crate::{
    ast::{FormFieldAttr, FormFieldType},
    message::say,
};

pub(super) fn validate_form_field_attrs(
    name: &Ident,
    kind_ident: &Ident,
    kind: &FormFieldType,
    attrs: &[FormFieldAttr],
) -> Result<()> {
    use FormFieldAttr::*;
    use FormFieldType::*;

    let kind_name = kind_ident.to_string();

    if let Some(attr) = attrs.iter().find(|attr| !fits(attr, kind)) {
        let attr_name = attr_name_str(attr);
        return Err(syn::Error::new(
            kind_ident.span(),
            say(
                error::ATTRIBUTE_INVALID_FOR_TYPE,
                &[&attr_name, &kind_name, name],
            ),
        ));
    }

    // upload_to required for image / document / file
    if matches!(kind, Image | Audio | Video | Document | File)
        && !attrs.iter().any(|a| matches!(a, UploadTo(_)))
    {
        return Err(syn::Error::new(
            name.span(),
            say(error::UPLOAD_TO_REQUIRED, &[&kind_name, name]),
        ));
    }

    if matches!(kind, Decimal) {
        validate_decimal_len(name, attrs)?;
    }
    if matches!(kind, Bool) {
        validate_consent(name, attrs)?;
    }

    // min < max for int, min_f < max_f for float/decimal
    let find = |wanted: fn(&FormFieldAttr) -> Option<i64>| attrs.iter().find_map(wanted);
    validate_order(
        name,
        find(|a| if let Min(v) = a { Some(*v) } else { None }),
        find(|a| if let Max(v) = a { Some(*v) } else { None }),
    )?;
    let find = |wanted: fn(&FormFieldAttr) -> Option<f64>| attrs.iter().find_map(wanted);
    validate_order(
        name,
        find(|a| if let MinF(v) = a { Some(*v) } else { None }),
        find(|a| if let MaxF(v) = a { Some(*v) } else { None }),
    )?;

    validate_default(name, &kind_name, kind, attrs)
}

/// Whether `attr` makes sense on a field of type `kind`.
fn fits(attr: &FormFieldAttr, kind: &FormFieldType) -> bool {
    use FormFieldAttr::*;
    use FormFieldType::*;

    match (attr, kind) {
        // required / nullable / readonly / label — universal
        (Required, _) => true,
        (Nullable, _) => true,
        (Readonly, _) => true,
        (Label(_), _) => true,
        (
            EnumRef(_),
            FormFieldType::Choice
            | FormFieldType::Radio
            | FormFieldType::Checkbox
            | FormFieldType::Multichoice,
        ) => true,
        (EnumRef(_), _) => false,

        // no_hash — password only
        (NoHash, Password) => true,
        (NoHash, _) => false,

        // max_length / min_length — textual types (also byte length for binary/var_binary)
        (
            MaxLength(_),
            Text | Email | Password | Richtext | Textarea | Plaintext | Url | Phone | Char | Binary
            | VarBinary,
        ) => true,
        (MaxLength(_), _) => false,
        (
            MinLength(_),
            Text | Email | Password | Richtext | Textarea | Plaintext | Url | Phone | Char | Binary
            | VarBinary,
        ) => true,
        (MinLength(_), _) => false,

        // min / max integer — integer types only
        (Min(_), Int | Bigint | I8 | I16 | U32 | U64) => true,
        (Min(_), _) => false,
        (Max(_), Int | Bigint | I8 | I16 | U32 | U64) => true,
        (Max(_), _) => false,

        // min_f / max_f float — float, decimal
        (MinF(_), Float | Decimal | F32) => true,
        (MinF(_), _) => false,
        (MaxF(_), Float | Decimal | F32) => true,
        (MaxF(_), _) => false,

        // max_digits / decimal_places — decimal only
        (MaxDigits(_), Decimal) => true,
        (MaxDigits(_), _) => false,
        (DecimalPlaces(_), Decimal) => true,
        (DecimalPlaces(_), _) => false,

        // default — all except files
        (Default(_), Image | Audio | Video | Document | File) => false,
        (Default(_), _) => true,

        // upload_to / max_size - files only
        (UploadTo(_), Image | Audio | Video | Document | File) => true,
        (UploadTo(_), _) => false,
        (MaxSize(_), Image | Audio | Video | Document | File) => true,
        (MaxSize(_), _) => false,

        // rows — multiline types
        (Rows(_), Richtext | Textarea | Plaintext | Json) => true,
        (Rows(_), _) => false,

        // auto_now / auto_now_update — temporal types
        (AutoNow, Datetime | Timestamp | TimestampTz) => true,
        (AutoNow, _) => false,
        (AutoNowUpdate, Datetime | Timestamp | TimestampTz) => true,
        (AutoNowUpdate, _) => false,

        // unique — all types except files/bool
        (Unique, Image | Audio | Video | Document | File | Bool) => false,
        (Unique, _) => true,

        // skip / changed_from / column — all types
        (FormFieldAttr::Skip, _) => true,
        (ChangedFrom(_), _) => true,
        (Column(_), _) => true,
    }
}

/// `required` on a box means "must be checked": checked in advance, it would
/// be met without the user doing anything — consent has to be a gesture.
fn validate_consent(name: &Ident, attrs: &[FormFieldAttr]) -> Result<()> {
    let is_required = attrs.iter().any(|a| matches!(a, FormFieldAttr::Required));
    let is_checked = attrs
        .iter()
        .any(|a| matches!(a, FormFieldAttr::Default(syn::Lit::Bool(checked)) if checked.value));
    if is_required && is_checked {
        return Err(syn::Error::new(
            name.span(),
            say(error::BOOL_REQUIRED_DEFAULT_TRUE, &[name]),
        ));
    }
    Ok(())
}

/// The lowest value a field accepts is under the highest, when it has both.
fn validate_order<N: PartialOrd + Display>(
    name: &Ident,
    min: Option<N>,
    max: Option<N>,
) -> Result<()> {
    if let (Some(min), Some(max)) = (min, max)
        && min >= max
    {
        return Err(syn::Error::new(
            name.span(),
            say(error::MIN_NOT_LESS_THAN_MAX, &[name, &min, &max]),
        ));
    }
    Ok(())
}

/// `default` literal must roughly match the field's kind — catches copy/paste
/// mistakes like `age: int [default: "abc"]` at parse time instead of a much
/// later, cryptic SeaORM/SQL type error.
fn validate_default(
    name: &Ident,
    kind_name: &str,
    kind: &FormFieldType,
    attrs: &[FormFieldAttr],
) -> Result<()> {
    use FormFieldType::*;

    let Some(lit) = attrs.iter().find_map(|a| match a {
        FormFieldAttr::Default(lit) => Some(lit),
        _ => None,
    }) else {
        return Ok(());
    };
    let matches_kind = match kind {
        Bool => matches!(lit, syn::Lit::Bool(_)),
        Int | Bigint | I8 | I16 | U32 | U64 => matches!(lit, syn::Lit::Int(_)),
        Float | Decimal | Percent | F32 => {
            matches!(lit, syn::Lit::Int(_) | syn::Lit::Float(_))
        }
        _ => matches!(lit, syn::Lit::Str(_)),
    };
    if !matches_kind {
        return Err(syn::Error::new(
            name.span(),
            say(error::DEFAULT_TYPE_MISMATCH, &[&kind_name, name]),
        ));
    }
    Ok(())
}

/// Largest precision and scale MySQL accept, the lowest of the three
/// engines: a model valid here creates the same column everywhere.
const MAX_DIGITS: u32 = 65;
const MAX_DECIMAL_PLACES: u32 = 30;

/// A decimal states both its precision and its scale: left out, MySQL
/// create `DECIMAL(10, 0)` and round every value to an integer.
fn validate_decimal_len(name: &Ident, attrs: &[FormFieldAttr]) -> Result<()> {
    use FormFieldAttr::*;

    let max_digits = attrs.iter().find_map(|a| match a {
        MaxDigits(n) => Some(*n),
        _ => None,
    });
    let decimal_places = attrs.iter().find_map(|a| match a {
        DecimalPlaces(n) => Some(*n),
        _ => None,
    });
    let (Some(max_digits), Some(decimal_places)) = (max_digits, decimal_places) else {
        return Err(syn::Error::new(
            name.span(),
            say(error::DECIMAL_NEEDS_DIGITS, &[name]),
        ));
    };
    if !(1..=MAX_DIGITS).contains(&max_digits) {
        return Err(syn::Error::new(
            name.span(),
            say(
                error::MAX_DIGITS_OUT_OF_RANGE,
                &[name, &MAX_DIGITS, &max_digits],
            ),
        ));
    }
    if decimal_places > MAX_DECIMAL_PLACES {
        return Err(syn::Error::new(
            name.span(),
            say(
                error::DECIMAL_PLACES_TOO_MANY,
                &[name, &MAX_DECIMAL_PLACES, &decimal_places],
            ),
        ));
    }
    if decimal_places > max_digits {
        return Err(syn::Error::new(
            name.span(),
            say(
                error::DECIMAL_PLACES_EXCEED_DIGITS,
                &[name, &decimal_places, &max_digits],
            ),
        ));
    }
    Ok(())
}
