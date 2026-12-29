//! Binary field: a file upload whose bytes are stored in the database column
//! (`binary`, `var_binary`, `blob`), instead of a path to a file on disk.
//!
//! Form values travel as strings up to the conversion into the entity, and
//! arbitrary bytes aren't valid UTF-8: `finalize` reads the staged upload and
//! hands its content on as base64, which [`decode_binary`] turns back into bytes.
use async_trait::async_trait;
use base64::{Engine, engine::general_purpose::STANDARD};
use sea_orm::{Value, sea_query::ColumnType};
use serde::Serialize;

use crate::{
    aliases::ATera,
    component::keys::form::Field,
    forms::{
        config::field_config::FieldConfig,
        data::column_value::read_field,
        fields::upload::{file_too_large, insert_max_size, is_staged_upload},
        traits::form_field::FormField,
    },
    log::TraceResult,
    translation::t,
};

/// File input stored as bytes. Accepts one upload, up to `max_size` bytes.
#[derive(Clone, Serialize, Debug)]
pub struct BinaryField {
    pub base: FieldConfig,
    /// Largest accepted upload, in bytes: the column's length for
    /// `binary(n)` / `var_binary(n)`.
    pub max_size: Option<u64>,
}

impl BinaryField {
    /// Creates a binary upload field.
    pub fn new(name: &str) -> Self {
        Self {
            base: FieldConfig::new(name, "binary", Field::File),
            max_size: None,
        }
    }

    /// Largest accepted upload, in bytes.
    pub fn max_size(mut self, bytes: u64) -> Self {
        self.max_size = Some(bytes);
        self
    }
}

/// Bytes of a binary field's value, as `finalize` encoded them. `None` if the
/// value isn't valid base64.
pub fn decode_binary(value: &str) -> Option<Vec<u8>> {
    STANDARD.decode(value.trim()).ok()
}

field_base!(BinaryField, label, required);

#[async_trait]
impl FormField for BinaryField {
    fn to_value(&self) -> Result<Option<Value>, String> {
        read_field(&self.base, &self.base.value, ColumnType::Blob)
    }

    fn cap_max_size(&mut self, bytes: u64) {
        if self.max_size.is_none_or(|s| s > bytes) {
            self.max_size = Some(bytes);
        }
    }

    /// Only a file this request uploaded (one, staged by `parse_multipart`):
    /// a path sent as text would otherwise be read into the database.
    fn set_submitted_value(&mut self, value: &str) {
        let value = value.trim();
        if !value.is_empty() && !is_staged_upload(value) {
            tracing::warn!(field = %self.base.name, "{}", crate::translation::t(runique_i18n::keys::framework::forms::log::BINARY_FIELD_SUBMITTED_VALUE_NOT_STAGED));
            return;
        }
        self.set_value(value);
    }

    async fn validate(&mut self) -> bool {
        if self.fails_required(runique_i18n::keys::framework::forms::error::FILE_REQUIRED) {
            return false;
        }
        let val = self.base.value.trim().to_string();

        if val.is_empty() {
            self.clear_error();
            return true;
        }

        // Refused when in doubt: an upload that can't be recognised or sized
        // would otherwise skip the column's limit and still be read by
        // `finalize`.
        if !is_staged_upload(&val) {
            tracing::warn!(field = %self.base.name, "{}", crate::translation::t(runique_i18n::keys::framework::forms::log::BINARY_FIELD_VALUE_NO_LONGER_STAGED));
            self.base.value.clear();
            self.set_error(
                t(runique_i18n::keys::framework::forms::error::FILE_UNREADABLE).to_string(),
            );
            return false;
        }
        let size = match tokio::fs::metadata(&val).await {
            Ok(meta) => meta.len(),
            Err(e) => {
                tracing::warn!(field = %self.base.name, error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::forms::log::BINARY_FIELD_STAGED_UPLOAD_SIZE_UNREADABLE));
                self.base.value.clear();
                self.set_error(
                    t(runique_i18n::keys::framework::forms::error::FILE_UNREADABLE).to_string(),
                );
                return false;
            }
        };

        if let Some(max) = self.max_size
            && size > max
        {
            tokio::fs::remove_file(&val).await.trace(
                crate::log::log_level!(forms.finalize),
                runique_i18n::keys::framework::forms::log::REMOVE_OVERSIZED,
            );
            self.base.value.clear();
            self.set_error(file_too_large(max));
            return false;
        }

        self.clear_error();
        true
    }

    /// Replaces the staged upload by its content, base64-encoded, and removes
    /// the staged file. A value that isn't a staged upload is left as it is.
    async fn finalize(&mut self) -> Result<(), String> {
        let val = self.base.value.trim().to_string();
        if !is_staged_upload(&val) {
            return Ok(());
        }
        let bytes = tokio::fs::read(&val).await.map_err(|e| {
            crate::forms::fields::upload::upload_failed(crate::translation::tf(
                runique_i18n::keys::framework::forms::error::READ_UPLOAD_FAILED,
                &[val.to_string(), e.to_string()],
            ))
        })?;
        if let Err(e) = tokio::fs::remove_file(&val).await {
            tracing::warn!(path = %val, error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::forms::log::BINARY_FIELD_STAGED_UPLOAD_REMOVAL_FAILED));
        }
        self.base.value = STANDARD.encode(bytes);
        Ok(())
    }

    fn render(&self, tera: &ATera) -> Result<String, String> {
        let mut context = self.base_context();
        // Bytes are never sent back into the page.
        let mut field = self.base.clone();
        field.value.clear();
        context.insert("field", &field);
        context.insert("is_file", &true);
        if let Some(size) = self.max_size {
            insert_max_size(&mut context, size);
        }
        self.render_template(tera, &context)
    }
}

/// Written from cargo-mutants survivors (2026-10-02).
#[cfg(test)]
#[path = "tests/binary_guarantees.rs"]
mod guarantees;

/// `binary`, `var_binary` and `blob` fields: an upload stored as bytes.
/// The whole chain is exercised: `parse_multipart` stages the upload, the
/// admin form takes it, `finalize` encodes it, the generated conversion
/// decodes it into the entity's `Vec<u8>`.
/// Moved from `tests/forms/test_binary_field.rs` when `parse_multipart`
/// became `pub(crate)`.
#[cfg(test)]
#[path = "tests/upload_tests.rs"]
mod upload_tests;
