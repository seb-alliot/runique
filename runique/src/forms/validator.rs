//! Form validation: `ValidationError` and `FormValidator` with error accumulation.
use std::{error::Error, fmt};

use crate::{
    translation::t,
    utils::aliases::{FieldsMap, StrMap},
};

/// Error returned when form validation fails to complete or produces errors.
#[derive(Debug, Clone)]
pub enum ValidationError {
    /// Validation recursed past the maximum allowed depth (re-entrant
    /// `Forms::validate` calls) and was aborted as a safety guard.
    StackOverflow,
    /// Per-field validation errors, keyed by field name.
    FieldValidation(StrMap),
    /// Errors that apply to the form as a whole rather than a specific field.
    GlobalErrors(Vec<String>),
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValidationError::StackOverflow => {
                write!(
                    f,
                    "{}",
                    t(runique_i18n::keys::framework::forms::error::VALIDATION_OVERFLOW)
                )
            }
            ValidationError::FieldValidation(errors) => f.write_str(&crate::translation::tf(
                runique_i18n::keys::framework::forms::error::VALIDATION_ERRORS,
                &[format!("{errors:?}")],
            )),
            ValidationError::GlobalErrors(errors) => f.write_str(&crate::translation::tf(
                runique_i18n::keys::framework::forms::error::GLOBAL_ERRORS,
                &[errors.join(", ")],
            )),
        }
    }
}

impl Error for ValidationError {}

/// Stateless helper that validates a form's fields and reports resulting errors.
pub struct FormValidator;

impl FormValidator {
    pub(crate) async fn validate_fields(
        fields: &mut FieldsMap,
        global_errors: &[String],
    ) -> Result<bool, ValidationError> {
        let log_validate = crate::log::log_level!(forms.validate);
        let mut is_all_valid = true;

        for field in fields.values_mut() {
            // Each field checks `required` itself, with its own message.
            let valid = field.validate().await;
            if let Some(level) = log_validate {
                crate::runique_log!(
                    level,
                    field = %field.name(),
                    valid = valid,
                    error = ?field.error(),
                    "{}", crate::translation::t(runique_i18n::keys::framework::forms::log::VALIDATE));
            }
            if !valid {
                is_all_valid = false;
            }
        }

        let result = is_all_valid && global_errors.is_empty();
        if let Some(level) = log_validate {
            crate::runique_log!(
                level,
                ok = result,
                global_errors = global_errors.len(),
                "{}",
                crate::translation::t(
                    runique_i18n::keys::framework::forms::log::VALIDATE_FIELDS_RESULT
                )
            );
        }

        if !result {
            if !global_errors.is_empty() {
                return Err(ValidationError::GlobalErrors(global_errors.to_vec()));
            } else {
                let errors: StrMap = fields
                    .iter()
                    .filter_map(|(name, field)| {
                        field.error().map(|err| (name.clone(), err.clone()))
                    })
                    .collect();
                return Err(ValidationError::FieldValidation(errors));
            }
        }

        Ok(true)
    }

    /// Returns whether any global error is present or any field currently has an error set.
    pub fn has_errors(fields: &FieldsMap, global_errors: &[String]) -> bool {
        !global_errors.is_empty() || fields.values().any(|f| f.error().is_some())
    }

    /// Collects all field errors into a map keyed by field name, plus a
    /// `"global"` entry joining `global_errors` with `" | "` if any are present.
    pub fn collect_errors(fields: &FieldsMap, global_errors: &[String]) -> StrMap {
        let mut errs: StrMap = fields
            .iter()
            .filter_map(|(name, field)| field.error().map(|err| (name.clone(), err.clone())))
            .collect();

        if !global_errors.is_empty() {
            errs.insert("global".to_string(), global_errors.join(" | "));
        }
        errs
    }
}
