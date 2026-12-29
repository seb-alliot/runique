//! Form pipeline tracing: each field covers one stage of `#[form]` processing.
use runique_i18n::keys;
use tracing::Level;

use crate::log::messages::messages;

const TARGET: &str = "runique::log::forms";

/// Form pipeline tracing: each field covers one stage of `#[form]` processing.
#[derive(Debug, Clone, Default)]
pub struct FormTracing {
    /// Field-level events: type resolution, conversion, missing/extra fields.
    pub field: Option<Level>,
    /// `set_value()` calls: raw input → typed value assignment.
    pub set_value: Option<Level>,
    /// `validate()` results: per-field errors, required/length/format checks.
    pub validate: Option<Level>,
    /// HTML render events: widget selection, context injection.
    pub render: Option<Level>,
    /// `finalize()` per field: password hashing, file move to MEDIA_ROOT.
    pub finalize: Option<Level>,
}

impl FormTracing {
    /// Creates a config with all form pipeline channels disabled.
    pub fn new() -> Self {
        Self::default()
    }
    /// Sets the level for field-level events (type resolution, conversion, missing/extra fields).
    #[must_use]
    pub fn field(mut self, level: Level) -> Self {
        self.field = Some(level);
        self
    }
    /// Sets the level for `set_value()` calls (raw input to typed value assignment).
    #[must_use]
    pub fn set_value(mut self, level: Level) -> Self {
        self.set_value = Some(level);
        self
    }
    /// Sets the level for `validate()` results (per-field errors, required/length/format checks).
    #[must_use]
    pub fn validate(mut self, level: Level) -> Self {
        self.validate = Some(level);
        self
    }
    /// Sets the level for HTML render events (widget selection, context injection).
    #[must_use]
    pub fn render(mut self, level: Level) -> Self {
        self.render = Some(level);
        self
    }
    /// Sets the level for `finalize()` per-field events (password hashing, file move to `MEDIA_ROOT`).
    #[must_use]
    pub fn finalize(mut self, level: Level) -> Self {
        self.finalize = Some(level);
        self
    }
    /// Enables every form pipeline channel at `Level::DEBUG`.
    pub fn dev(self) -> Self {
        self.field(Level::DEBUG)
            .set_value(Level::DEBUG)
            .validate(Level::DEBUG)
            .render(Level::DEBUG)
            .finalize(Level::DEBUG)
    }
}

messages! {
    fn binary_field_value_not_staged(%field) [WARN] => keys::framework::forms::log::BINARY_FIELD_SUBMITTED_VALUE_NOT_STAGED;
    fn binary_field_value_no_longer_staged(%field) [WARN] => keys::framework::forms::log::BINARY_FIELD_VALUE_NO_LONGER_STAGED;
    fn binary_field_size_unreadable(%field, %error) [WARN] => keys::framework::forms::log::BINARY_FIELD_STAGED_UPLOAD_SIZE_UNREADABLE;
    fn oversized_file_not_removed(?error) [forms.finalize] => keys::framework::forms::log::REMOVE_OVERSIZED;
    fn binary_field_file_not_removed(%path, %error) [WARN] => keys::framework::forms::log::BINARY_FIELD_STAGED_UPLOAD_REMOVAL_FAILED;
    fn boolean_field_refused(%field, %reason) [forms.validate] => keys::framework::forms::log::BOOLEAN_FIELD_REFUSED;
    fn image_dimensions_unreadable(%field, %file, %error) [WARN] => keys::framework::forms::log::IMAGE_FIELD_DIMENSIONS_UNREADABLE_REFUSED;
    fn image_dimensions_task_failed(%field, %error) [WARN] => keys::framework::forms::log::IMAGE_FIELD_DIMENSION_READ_TASK_FAILED;
    fn unexpected_file(%field) [WARN] => keys::framework::forms::log::FILE_SENT_FIELD_THAT_TAKES_NONE;
    fn text_not_finalized(%field, %error) [forms.finalize] => keys::framework::forms::log::FINALIZE_ERROR;
    fn file_not_removed(%path, %error) [WARN] => keys::framework::forms::log::CLEANUP_FILES_REMOVE_FAILED;
    fn replaced_file_not_removed(?error) [forms.finalize] => keys::framework::forms::log::REMOVE_REPLACED;
    fn file_field_size_unreadable(%field, %error) [WARN] => keys::framework::forms::log::FILE_FIELD_UPLOAD_SIZE_UNREADABLE_REFUSED;
    fn published_upload_rollback_failed(%path, %error) [ERROR] => keys::framework::forms::log::PUBLISHED_UPLOAD_ROLLBACK_FAILED;
    fn upload_not_written(%error) [WARN] => keys::framework::forms::log::UPLOAD_NOT_WRITTEN;
    fn form_database_error(%error) [WARN] => keys::framework::forms::log::FORM_DATABASE_ERROR;
    fn field_registered(%field, %kind, required) [forms.field] => keys::framework::forms::log::FIELD_REGISTERED;
    fn set_value_hidden(%field) [forms.set_value] => keys::framework::forms::log::SET_VALUE_HIDDEN;
    fn set_value_csrf_token(%field) [forms.set_value] => keys::framework::csrf::log::SET_VALUE;
    fn set_value(%field, %value) [forms.set_value] => keys::framework::forms::log::SET_VALUE;
    fn cleaned_conversion_failed(?error) [forms.set_value] => keys::framework::forms::log::CLEANED_CONVERSION_FAILED;
    fn field_finalized(%field, %kind) [forms.finalize] => keys::framework::forms::log::FINALIZE_OK;
    fn field_not_finalized(%field, %kind, %error) [forms.finalize] => keys::framework::forms::log::FINALIZE_ERROR;
    fn js_file_skipped(%file, %reason) [WARN] => keys::framework::forms::log::SKIPPING_JS_FILE;
    fn form_rendering(fields, global_errors) [forms.render] => keys::framework::forms::log::RENDER_START;
    fn field_rendered(%field) [forms.render] => keys::framework::forms::log::RENDERED_OK;
    fn field_not_rendered(%field, %error) [forms.render] => keys::framework::forms::log::RENDER_ERROR;
    fn form_render_failed(%error) [forms.render] => keys::framework::forms::log::FORM_RENDER_FAILED;
    fn field_render_failed(%field, %error) [forms.render] => keys::framework::forms::log::FIELD_RENDER_FAILED;
    fn honeypot_not_rendered(?error) [forms.render] => keys::framework::forms::log::HONEYPOT_RENDER;
    fn field_validated(%field, valid, ?error) [forms.validate] => keys::framework::forms::log::VALIDATE;
    fn form_validated(ok, global_errors) [forms.validate] => keys::framework::forms::log::VALIDATE_FIELDS_RESULT;
    fn staging_directory_not_created(%error) [WARN] => keys::framework::forms::log::STAGING_DIRECTORY_NOT_CREATED;
    fn staging_directory_not_locked(%error) [WARN] => keys::framework::forms::log::STAGING_DIRECTORY_NOT_LOCKED;
    fn staged_upload_directory_not_removed(%dir, %error) [WARN] => keys::framework::forms::log::STAGED_UPLOAD_DIRECTORY_NOT_REMOVED;
    fn upload_folder_not_swept(%dir, %error) [WARN] => keys::framework::forms::log::UPLOAD_FOLDER_NOT_SWEPT;
    fn abandoned_staging_directory_not_removed(%dir, %error) [WARN] => keys::framework::forms::log::ABANDONED_STAGING_DIRECTORY_NOT_REMOVED;
    fn unsupported_column(%field, ?col_type) [DEBUG] => keys::framework::forms::log::UNSUPPORTED_COLUMN;
    fn value_not_converted(%field, %raw, %error) [forms.field] => keys::framework::forms::log::CLEANED_CONVERSION_FAILED;
    fn validation_failed(?error) [forms.validate] => keys::framework::forms::log::VALIDATION_FAILED;
    fn form_write_failed(%error) [WARN] => keys::framework::forms::log::FORM_WRITE_FAILED;
    fn unchecked_box_set_to_false(%field, value) [forms.set_value] => keys::framework::forms::log::SET_VALUE_CHECKBOX_ABSENT_FALSE;
    fn file_field_value_not_staged(%field) [WARN] => keys::framework::forms::log::FILE_FIELD_SUBMITTED_VALUE_NOT_STAGED;
    fn media_field_value_not_staged(%field) [WARN] => keys::framework::forms::log::MEDIA_FIELD_SUBMITTED_VALUE_NOT_STAGED;
    fn query_not_read({error}) [WARN] => keys::framework::forms::error::AEGIS_QUERY;
    fn json_not_read({error}) [WARN] => keys::framework::forms::error::AEGIS_JSON;
}
