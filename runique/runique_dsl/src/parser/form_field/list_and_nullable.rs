//! What a list field and a nullable field accept.
use runique_i18n::keys::crates::dsl::error;
use syn::{Ident, Result};

use crate::{
    ast::{FormFieldAttr, FormFieldType},
    message::say,
};

/// A list field draws from an enum and has no column of its own: an empty
/// list already says "none", so column attributes don't apply. `changed_from`
/// does: it names the field's table, for the migrations.
pub(super) fn validate_list(
    name: &Ident,
    kind_ident: &Ident,
    attrs: &[FormFieldAttr],
) -> Result<()> {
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
pub(super) fn validate_nullability(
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
