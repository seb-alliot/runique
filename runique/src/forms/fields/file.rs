//! File Field: `FileField` with type, size, and upload path validation.
use serde::Serialize;

use super::{
    media::MediaField,
    upload::{AllowedExtensions, Upload, upload_builder, upload_form_field},
};
use crate::{
    aliases::ATera, component::keys::form::Field, forms::config::field_config::FieldConfig,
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
}

upload_builder!(FileField);

upload_form_field!(FileField, crate::log::forms::file_field_value_not_staged, {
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

    fn render(&self, tera: &ATera) -> Result<String, String> {
        let mut context = self.base_context();
        self.upload.insert_context(&mut context);
        context.insert("is_image", &false);
        self.render_template(tera, &context)
    }
});

#[cfg(test)]
#[path = "tests/finalize_tests.rs"]
mod finalize_tests;

/// Written from cargo-mutants survivors (2026-10-02): each test fails when
/// the matching check is altered, not only when the field misbehaves today.
#[cfg(test)]
#[path = "tests/file_guarantees.rs"]
mod guarantees;

field_base!(MediaField, label, required);
