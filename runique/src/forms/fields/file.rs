//! File Field: `FileField` with type, size, and upload path validation.
use async_trait::async_trait;
use sea_orm::Value;
use serde::Serialize;

use super::{
    media::MediaField,
    upload::{AllowedExtensions, FileSize, IntoUploadPath, Upload},
};
use crate::{
    aliases::ATera,
    component::keys::form::Field,
    forms::{config::field_config::FieldConfig, traits::form_field::FormField},
};

/// Determines which validation rules and allowed extensions apply to a [`FileField`].
#[derive(Debug, Clone, Serialize)]
pub enum FileType {
    None,
    Document,
    Any,
}

/// File upload field for documents and other files: [`::document`](FileField::document),
/// [`::any`](FileField::any). Validates extension, size and count; the content
/// is not inspected. Images, audio and video are [`MediaField`](super::MediaField)s.
#[derive(Clone, Debug)]
pub struct FileField {
    pub base: FieldConfig,
    pub field_type: FileType,
    pub upload: Upload,
}

field_base!(FileField, label, required);

impl FileField {
    /// Low-level constructor. Prefer [`MediaField::image`](crate::forms::fields::MediaField::image) for images, [`document`](FileField::document), or [`any`](FileField::any).
    pub fn create(name: &str, type_field: &str, format: FileType) -> Self {
        let extensions = match format {
            FileType::Document => AllowedExtensions::documents(),
            FileType::Any => AllowedExtensions::any(),
            FileType::None => AllowedExtensions::new(vec![]),
        };

        Self {
            base: FieldConfig::new(name, type_field, Field::File),
            field_type: format,
            upload: Upload::new(extensions),
        }
    }

    /// Document upload field. Accepts pdf, doc, docx, txt, odt.
    pub fn document(name: &str) -> Self {
        Self::create(name, "file", FileType::Document)
    }

    /// Generic upload field. Every extension is accepted except those a browser
    /// runs as a page ([`ACTIVE_CONTENT`]: `.svg`, `.html`, `.js`…).
    /// The framework does not inspect the content: what the file is, and how
    /// it is served, is the application's responsibility. Use [`MediaField::image`](crate::forms::fields::MediaField::image),
    /// [`document`](Self::document), or [`allowed_extensions`](Self::allowed_extensions)
    /// for a closed list.
    pub fn any(name: &str) -> Self {
        Self::create(name, "file", FileType::Any)
    }

    /// Destination directory, relative to `MEDIA_ROOT` (`"avatars"` →
    /// `{MEDIA_ROOT}/avatars/`). Accepts `&str`, `String`, or `&StaticConfig`
    /// for the root of `MEDIA_ROOT`.
    pub fn upload_to(mut self, path: impl IntoUploadPath) -> Self {
        self.upload.set_upload_to(path);
        self
    }

    /// A subdirectory named after the field, under `MEDIA_ROOT`
    /// (`"avatar"` → `{MEDIA_ROOT}/avatar/`).
    pub fn upload_to_env(mut self) -> Self {
        self.upload.upload_to_field_name();
        self
    }

    /// Maximum upload size. Use `FileSize::mb(5)`, `::kb(512)`, etc. Default: 10 MB.
    pub fn max_size(mut self, size: FileSize) -> Self {
        self.upload.set_max_size(size);
        self
    }

    /// Maximum number of files. Values > 1 automatically add the `multiple` HTML attribute.
    pub fn max_files(mut self, count: usize) -> Self {
        self.upload.set_max_files(&mut self.base, count);
        self
    }

    /// Once a new upload is saved, removes the stored file it takes the place
    /// of. Without it that file stays on disk, and removing it is your call.
    /// No effect on a field taking several files (`max_files` above 1).
    pub fn replace(mut self) -> Self {
        self.upload.replace = true;
        self
    }

    /// Overrides the extension whitelist. Pass lowercase extensions without dots: `vec!["jpg", "png"]`.
    pub fn allowed_extensions(mut self, exts: Vec<&str>) -> Self {
        self.upload.allowed_extensions = AllowedExtensions::new(exts);
        self
    }
}

#[async_trait]
impl FormField for FileField {
    fn to_value(&self) -> Result<Option<Value>, String> {
        Upload::value_of(&self.base)
    }

    fn keeps_when_empty(&self) -> bool {
        true
    }

    fn cap_max_size(&mut self, bytes: u64) {
        self.upload.cap_max_size(bytes);
    }

    fn model_max_size(&self) -> Option<u64> {
        self.upload.model_max_size
    }

    fn set_max_size_bounded(&mut self, size: FileSize) -> Result<(), String> {
        self.upload.apply_max_size_bounded(size)
    }

    fn set_submitted_value(&mut self, value: &str) {
        if Upload::submitted_is_staged(
            &self.base,
            value,
            runique_i18n::keys::framework::forms::log::FILE_FIELD_SUBMITTED_VALUE_NOT_STAGED,
        ) {
            self.set_value(value);
        }
    }

    fn set_value(&mut self, value: &str) {
        self.upload.track_value(&mut self.base, value);
    }

    async fn validate(&mut self) -> bool {
        // A document or any file: extension, size and count only — the
        // content is the application's to judge (see `MediaField` for one
        // checked by its content).
        let check = self.upload.check(&self.base).await;
        if let Err(answer) = crate::forms::fields::upload::files_or_answer(self, check) {
            return answer;
        }

        self.clear_error();
        true
    }

    async fn finalize(&mut self) -> Result<(), String> {
        self.upload
            .finalize(&mut self.base)
            .await
            .map_err(crate::forms::fields::upload_failed)
    }

    fn awaits_replaced_file(&self) -> bool {
        self.upload.awaits_replaced_file()
    }

    fn replaced_file(&mut self, stored: &str) {
        self.upload.replaced_file(stored);
    }

    async fn publish_uploads(&mut self) -> Result<(), String> {
        self.upload
            .publish()
            .await
            .map_err(crate::forms::fields::upload_failed)
    }

    async fn rollback_uploads(&mut self) {
        self.upload.rollback(&mut self.base).await;
    }

    async fn complete_uploads(&mut self) {
        self.upload.complete().await;
    }

    fn render(&self, tera: &ATera) -> Result<String, String> {
        let mut context = self.base_context();
        self.upload.insert_context(&mut context);
        context.insert("is_image", &false);
        self.render_template(tera, &context)
    }
}

#[cfg(test)]
#[path = "tests/finalize_tests.rs"]
mod finalize_tests;

/// Written from cargo-mutants survivors (2026-10-02): each test fails when
/// the matching check is altered, not only when the field misbehaves today.
#[cfg(test)]
#[path = "tests/file_guarantees.rs"]
mod guarantees;

field_base!(MediaField, label, required);
