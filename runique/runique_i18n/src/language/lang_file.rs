//! `lang.json`: the name of a language, its variants, the one it falls back on.
use serde_json::Value;

use super::{
    loaded_languages::normalize,
    translate::{t, tf},
};
use crate::keys;

/// What a `lang.json` says of its language.
pub(crate) struct Fiche {
    pub(crate) name: Option<String>,
    /// Other ways to write the language (`fr-ca`), lowercase.
    pub(crate) aliases: Vec<String>,
    /// The language to look in when a message is missing; English when unsaid.
    pub(crate) fallback: Option<String>,
}

/// Why a `lang.json` was refused. Its text is only made when a project's file
/// is the cause: Runique's own are embedded, and are read while the languages
/// are being built, when no message can be looked up yet.
#[derive(Debug)]
pub(crate) enum FicheError {
    Json(String),
    NotObject,
    NotString(&'static str),
    AliasesNotStrings,
}

impl FicheError {
    pub(crate) fn message(&self) -> String {
        match self {
            Self::Json(reason) => reason.clone(),
            Self::NotObject => t(keys::crates::locales::error::EXPECTED_OBJECT).into_owned(),
            Self::NotString(field) => tf(keys::crates::locales::error::MUST_BE_STRING, &[field]),
            Self::AliasesNotStrings => {
                t(keys::crates::locales::error::ALIASES_NOT_STRINGS).into_owned()
            }
        }
    }
}

impl Fiche {
    /// Reads a `lang.json`. A field of the wrong type is an error, never a
    /// value quietly dropped.
    pub(crate) fn parse(text: &str) -> Result<Self, FicheError> {
        let json: Value =
            serde_json::from_str(text).map_err(|e| FicheError::Json(e.to_string()))?;
        let Some(fields) = json.as_object() else {
            return Err(FicheError::NotObject);
        };
        let text_of = |field: &'static str| match fields.get(field) {
            None => Ok(None),
            Some(Value::String(value)) => Ok(Some(value.clone())),
            Some(_) => Err(FicheError::NotString(field)),
        };
        let aliases = match fields.get("aliases") {
            None => Vec::new(),
            Some(Value::Array(values)) => values
                .iter()
                .map(|value| {
                    value
                        .as_str()
                        .map(normalize)
                        .ok_or(FicheError::AliasesNotStrings)
                })
                .collect::<Result<_, _>>()?,
            Some(_) => return Err(FicheError::AliasesNotStrings),
        };
        Ok(Self {
            name: text_of("name")?,
            aliases,
            fallback: text_of("fallback")?.map(|code| normalize(&code)),
        })
    }
}
