//! The values of an enum: no two variants share one.
use std::collections::{HashMap, HashSet};

use runique_i18n::keys::crates::dsl::error;
use syn::{Ident, Result};

use crate::{
    ast::{EnumBackingType, EnumVariant},
    message::say,
};

/// A string enum reads a submitted value back by its stored value, its name or
/// its label (`FromStr`, first match wins): no two variants may share one, or
/// a value the form offered for one variant is read back as another.
pub(in crate::parser) fn validate_string_aliases(
    name: &Ident,
    backing_type: &EnumBackingType,
    variants: &[EnumVariant],
) -> Result<()> {
    if !matches!(backing_type, EnumBackingType::Auto) {
        return Ok(());
    }
    let mut owners: HashMap<String, &Ident> = HashMap::new();
    for variant in variants {
        let v = &variant.name;
        let aliases: HashSet<String> = [variant.db_str(), v.to_string(), variant.display_str()]
            .into_iter()
            .collect();
        for alias in aliases {
            if let Some(other) = owners.insert(alias.clone(), v) {
                return Err(syn::Error::new(
                    v.span(),
                    say(
                        error::ENUM_ALIAS_CLASH,
                        &[&name, &alias, other, v, &alias, other],
                    ),
                ));
            }
        }
    }
    Ok(())
}

/// An `i32`/`i64` enum stores each variant as its number: every variant needs
/// one, within the type's range, and no two may share it; otherwise rows
/// written as one variant would be read back as another.
pub(in crate::parser) fn validate_int_values(
    name: &Ident,
    backing_type: &EnumBackingType,
    variants: &[EnumVariant],
) -> Result<()> {
    let (ty, min, max) = match backing_type {
        EnumBackingType::I8 => ("i8", i64::from(i8::MIN), i64::from(i8::MAX)),
        EnumBackingType::I16 => ("i16", i64::from(i16::MIN), i64::from(i16::MAX)),
        EnumBackingType::I32 => ("i32", i64::from(i32::MIN), i64::from(i32::MAX)),
        EnumBackingType::I64 => ("i64", i64::MIN, i64::MAX),
        EnumBackingType::Auto => return Ok(()),
    };
    let mut seen: HashSet<i64> = HashSet::new();
    for variant in variants {
        let v = &variant.name;
        let Some(value) = variant.int_value().filter(|n| (min..=max).contains(n)) else {
            return Err(syn::Error::new(
                v.span(),
                say(error::ENUM_INT_VALUE_MISSING, &[&name, &ty, v, &ty, v, v]),
            ));
        };
        if !seen.insert(value) {
            return Err(syn::Error::new(
                v.span(),
                say(error::ENUM_VALUE_REUSED, &[&name, v, &value]),
            ));
        }
    }
    Ok(())
}
