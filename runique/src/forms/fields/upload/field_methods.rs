//! What every field taking files does the same way: its builder methods, and
//! the part of `FormField` that only passes on to its [`Upload`](super::Upload).

/// The builder methods of `$field` that set its `upload`.
macro_rules! upload_builder {
    ($field:ident) => {
        impl $field {
            /// Destination directory, relative to `MEDIA_ROOT` (`"avatars"` →
            /// `{MEDIA_ROOT}/avatars/`). Accepts `&str`, `String`, or
            /// `&StaticConfig` for the root of `MEDIA_ROOT`.
            pub fn upload_to(
                mut self,
                path: impl $crate::forms::fields::upload::IntoUploadPath,
            ) -> Self {
                self.upload.set_upload_to(path);
                self
            }

            /// A subdirectory named after the field, under `MEDIA_ROOT`
            /// (`"avatar"` → `{MEDIA_ROOT}/avatar/`).
            pub fn upload_to_env(mut self) -> Self {
                self.upload.upload_to_field_name();
                self
            }

            /// Maximum size of each file. Use `FileSize::mb(5)`, `::kb(512)`,
            /// etc. Default: 10 MB.
            pub fn max_size(mut self, size: $crate::forms::fields::upload::FileSize) -> Self {
                self.upload.set_max_size(size);
                self
            }

            /// Maximum number of files. Values > 1 add the `multiple` HTML
            /// attribute.
            pub fn max_files(mut self, count: usize) -> Self {
                self.upload.set_max_files(&mut self.base, count);
                self
            }

            /// Once a new upload is saved, removes the stored file it takes the
            /// place of. Without it that file stays on disk, and removing it is
            /// your call. No effect on a field taking several files
            /// (`max_files` above 1).
            pub fn replace(mut self) -> Self {
                self.upload.replace = true;
                self
            }

            /// Overrides the extension whitelist. Pass lowercase extensions
            /// without dots: `vec!["jpg", "png"]`. What the field checks of the
            /// content still applies.
            pub fn allowed_extensions(mut self, exts: Vec<&str>) -> Self {
                self.upload.allowed_extensions =
                    $crate::forms::fields::upload::AllowedExtensions::new(exts);
                self
            }
        }
    };
}
pub(in crate::forms::fields) use upload_builder;

/// `FormField` for `$field`: what its `upload` answers, and the methods given
/// in the braces. `$not_staged` logs, for the field it is given, a submitted
/// value that names no file of the request.
macro_rules! upload_form_field {
    ($field:ident, $not_staged:path, { $($own:tt)* }) => {
        #[async_trait::async_trait]
        impl $crate::forms::traits::form_field::FormField for $field {
            /// A file is stored as its path.
            fn accepts_column(&self, column: &sea_orm::sea_query::ColumnType) -> bool {
                $crate::forms::data::column_family::is_text(column)
            }

            fn to_value(&self) -> Result<Option<sea_orm::Value>, String> {
                $crate::forms::fields::upload::Upload::value_of(&self.base)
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

            fn set_max_size_bounded(
                &mut self,
                size: $crate::forms::fields::upload::FileSize,
            ) -> Result<(), String> {
                self.upload.apply_max_size_bounded(size)
            }

            fn set_submitted_value(&mut self, value: &str) {
                if $crate::forms::fields::upload::Upload::submitted_is_staged(
                    &self.base,
                    value,
                    |field| $not_staged(field),
                ) {
                    self.set_value(value);
                }
            }

            fn set_value(&mut self, value: &str) {
                self.upload.track_value(&mut self.base, value);
            }

            async fn finalize(&mut self) -> Result<(), String> {
                self.upload
                    .finalize(&mut self.base)
                    .await
                    .map_err($crate::forms::fields::upload_failed)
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
                    .map_err($crate::forms::fields::upload_failed)
            }

            async fn rollback_uploads(&mut self) {
                self.upload.rollback(&mut self.base).await;
            }

            async fn complete_uploads(&mut self) {
                self.upload.complete().await;
            }

            $($own)*
        }
    };
}
pub(in crate::forms::fields) use upload_form_field;
