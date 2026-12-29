//! The upload mechanism shared by every field taking files: what it accepts, the
//! staged files waiting to move, the ones moved, and the value they replace.
mod field_methods;
mod files_or_answer;
pub(crate) mod transaction;
mod upload_failed;
pub(in crate::forms::fields) use field_methods::{upload_builder, upload_form_field};
pub(crate) use files_or_answer::files_or_answer;
pub(crate) use upload_failed::upload_failed;
mod config;
mod discard;
mod path;
pub(in crate::forms::fields) mod size;
pub use config::{ACTIVE_CONTENT, AllowedExtensions, FileUploadConfig, UploadPathFn};
pub(crate) use discard::{cleanup_files, discard_staged_uploads, is_staged_upload};
pub use path::IntoUploadPath;
pub(crate) use path::{checked_upload_relative, ensure_safe_upload_dir, parse_file_list};
pub use size::FileSize;
pub(crate) use size::{file_too_large, insert_max_size};

use std::{
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::Arc,
};

use discard::remove_replaced;
use sea_orm::{
    Value,
    sea_query::{ColumnType, StringLen},
};

use crate::{
    atomic::{AtomicBuilder, SourceItems},
    config::static_files::resolve_media_root,
    forms::{config::field_config::FieldConfig, data::column_value::read_field},
    translation::{t, tf},
};

/// A staged upload and where `publish` moves it.
#[derive(Clone, Debug)]
struct PendingUpload {
    staged: PathBuf,
    destination: PathBuf,
}

impl PendingUpload {
    /// Where the file goes, under `root`, once it is still a staged regular
    /// file and its folder a safe one.
    async fn checked_destination(&self, root: &Path) -> Result<PathBuf, String> {
        if !is_staged_upload(&self.staged.to_string_lossy()) {
            return Err(crate::translation::tf(
                runique_i18n::keys::framework::forms::error::UPLOAD_NO_LONGER_STAGED,
                &[self.staged.display()],
            ));
        }
        let metadata = tokio::fs::symlink_metadata(&self.staged)
            .await
            .map_err(|e| {
                crate::translation::tf(
                    runique_i18n::keys::framework::forms::error::STAGED_UPLOAD_FAILED,
                    &[self.staged.display().to_string(), e.to_string()],
                )
            })?;
        if !metadata.file_type().is_file() {
            return Err(crate::translation::tf(
                runique_i18n::keys::framework::forms::error::UPLOAD_NOT_REGULAR_FILE,
                &[self.staged.display()],
            ));
        }
        let parent = self.destination.parent().ok_or_else(|| {
            crate::translation::tf(
                runique_i18n::keys::framework::forms::error::UPLOAD_DESTINATION_INVALID,
                &[self.destination.display()],
            )
        })?;
        let safe_parent = ensure_safe_upload_dir(root, parent).await?;
        let filename = self.destination.file_name().ok_or_else(|| {
            crate::translation::tf(
                runique_i18n::keys::framework::forms::error::UPLOAD_DESTINATION_INVALID,
                &[self.destination.display()],
            )
        })?;
        Ok(safe_parent.join(filename))
    }
}

/// The upload mechanism shared by every field that takes files: what it
/// accepts (extensions, size, count), the staged files waiting to move, the
/// ones moved, and the value they replace. Moving a file happens between the
/// row's write and its commit (`publish`), and is taken back if that write
/// doesn't commit (`rollback`).
#[derive(Clone, Debug)]
pub struct Upload {
    pub allowed_extensions: AllowedExtensions,
    pub upload_config: FileUploadConfig,
    pub model_max_size: Option<u64>,
    pub max_files: Option<usize>,
    pub prev_value: Option<String>,
    /// Whether the stored file a new upload takes the place of is removed once
    /// the write is committed. Off by default: that file then stays on disk.
    pub replace: bool,
    pending_uploads: Vec<PendingUpload>,
    published_uploads: Vec<PathBuf>,
}

/// What [`Upload::check`] found in a field's value.
pub(crate) enum UploadCheck {
    /// Required and empty: the message to show.
    Required(String),
    /// Nothing sent, and nothing required.
    Empty,
    /// Refused (count, extension, size): the staged files are removed, the
    /// message to show.
    Refused(String),
    /// Every file passed: their paths.
    Files(Vec<String>),
}

impl Upload {
    pub fn new(allowed_extensions: AllowedExtensions) -> Self {
        Self {
            allowed_extensions,
            upload_config: FileUploadConfig::default(),
            model_max_size: None,
            max_files: None,
            prev_value: None,
            replace: false,
            pending_uploads: Vec::new(),
            published_uploads: Vec::new(),
        }
    }

    pub(crate) fn set_max_size(&mut self, size: FileSize) {
        self.model_max_size = Some(size.as_bytes());
        self.upload_config = std::mem::take(&mut self.upload_config).max_size(size);
    }

    /// Overrides the effective max_size at the form level.
    /// Returns Err if the requested size exceeds the model-defined ceiling.
    pub(crate) fn apply_max_size_bounded(&mut self, size: FileSize) -> Result<(), String> {
        let bytes = size.as_bytes();
        if let Some(limit) = self.model_max_size
            && bytes > limit
        {
            let req_mb = bytes as f64 / (1024.0 * 1024.0);
            let lim_mb = limit as f64 / (1024.0 * 1024.0);
            return Err(crate::translation::tf(
                runique_i18n::keys::framework::forms::error::MAX_SIZE_ABOVE_MODEL,
                &[format!("{req_mb:.1}"), format!("{lim_mb:.1}")],
            ));
        }
        self.upload_config.max_size = Some(bytes);
        Ok(())
    }

    pub(crate) fn cap_max_size(&mut self, bytes: u64) {
        if self.upload_config.max_size.is_none_or(|s| s > bytes) {
            self.upload_config.max_size = Some(bytes);
        }
    }

    /// The value of the field `base`: the paths of its files, as text unless
    /// a column was given to it.
    pub(crate) fn value_of(base: &FieldConfig) -> Result<Option<Value>, String> {
        read_field(base, &base.value, ColumnType::String(StringLen::None))
    }

    /// The folder the files go to, relative to `MEDIA_ROOT`.
    pub(crate) fn set_upload_to(&mut self, path: impl IntoUploadPath) {
        self.upload_config =
            std::mem::take(&mut self.upload_config).upload_to(path.into_upload_path());
    }

    /// A folder named after the field, under `MEDIA_ROOT`.
    pub(crate) fn upload_to_field_name(&mut self) {
        let f = Arc::new(|field_name: &str| field_name.to_string());
        self.upload_config.upload_to = Some(f);
    }

    /// At most `count` files; more than one makes the input of `base`
    /// `multiple`.
    pub(crate) fn set_max_files(&mut self, base: &mut FieldConfig, count: usize) {
        self.max_files = Some(count);
        if count > 1 {
            base.html_attributes
                .insert("multiple".to_string(), "multiple".to_string());
        }
    }

    /// Whether `value`, submitted to the field `base`, names only files this
    /// request staged. A path the client sent as text is not an upload: it is
    /// given to `tell`, which logs it, and refused.
    pub(crate) fn submitted_is_staged(
        base: &FieldConfig,
        value: &str,
        tell: impl FnOnce(&str),
    ) -> bool {
        let staged = parse_file_list(value).iter().all(|p| is_staged_upload(p));
        if !staged {
            tell(&base.name);
        }
        staged
    }

    /// What the template of a field taking files reads about its upload.
    pub(crate) fn insert_context(&self, context: &mut tera::Context) {
        context.insert("allowed_extensions", &self.allowed_extensions);
        if !self.allowed_extensions.extensions.is_empty() {
            context.insert(
                "extensions_hint",
                &tf(
                    runique_i18n::keys::framework::forms::hint::EXTENSIONS,
                    &[self.allowed_extensions.extensions.join(", ")],
                ),
            );
        }
        context.insert("multiple", &(self.max_files.unwrap_or(1) > 1));
        context.insert("is_file", &true);
        if let Some(size) = self.upload_config.max_size {
            insert_max_size(context, size);
        }
        if let Some(count) = self.max_files {
            context.insert("max_files", &count);
            context.insert(
                "max_files_hint",
                &tf(
                    runique_i18n::keys::framework::forms::hint::FILES_MAX,
                    &[count],
                ),
            );
        }
    }

    /// Sets `value` on `base`, remembering the stored value it replaces.
    pub(crate) fn track_value(&mut self, base: &mut FieldConfig, value: &str) {
        let current = base.value.trim().to_string();
        // A staged path is not a file already stored. Remembering it would make
        // a later `finalize` try to delete it as the previous media file.
        let stored = parse_file_list(&current)
            .iter()
            .any(|p| !is_staged_upload(p));
        if !current.is_empty() && current != value.trim() && stored {
            self.prev_value = Some(current);
        }
        base.value = value.to_string();
    }

    /// Saving an upload, on a field that removes the file it replaces.
    pub(crate) fn awaits_replaced_file(&self) -> bool {
        self.replace && !self.pending_uploads.is_empty()
    }

    /// Remembers `stored`, the file the row held before this update, as the
    /// one the pending upload replaces. A request builds its form empty, then
    /// fills it with the upload: without this, the field never learns what
    /// the row held, and `complete` has nothing to remove.
    pub(crate) fn replaced_file(&mut self, stored: &str) {
        let stored = stored.trim();
        if self.awaits_replaced_file() && !stored.is_empty() {
            self.prev_value = Some(stored.to_string());
        }
    }

    /// Presence, count, extension and size of the files in `base`'s value.
    pub(crate) async fn check(&self, base: &FieldConfig) -> UploadCheck {
        let val = base.value.trim();

        // 1. Presence validation
        if base.is_required.choice && val.is_empty() {
            let msg = base.is_required.message.clone().unwrap_or_else(|| {
                t(runique_i18n::keys::framework::forms::error::FILE_REQUIRED).to_string()
            });
            return UploadCheck::Required(msg);
        }

        if val.is_empty() {
            return UploadCheck::Empty;
        }

        let files: Vec<String> = parse_file_list(val)
            .into_iter()
            .map(|s| s.to_string())
            .collect();

        // 2. File count validation
        if let Some(max) = self.max_files
            && files.len() > max
        {
            cleanup_files(&files).await;
            return UploadCheck::Refused(tf(
                runique_i18n::keys::framework::forms::error::FILE_MAX_COUNT,
                &[&max],
            ));
        }

        // 3. Extensions + size validation
        for filename in &files {
            if !self.allowed_extensions.is_allowed(filename) {
                let exts = self.allowed_extensions.extensions.join(", ");
                cleanup_files(&files).await;
                return UploadCheck::Refused(tf(
                    runique_i18n::keys::framework::forms::error::FILE_EXTENSION_BLOCKED,
                    &[exts.as_str()],
                ));
            }
            // A path already stored (`plats/x.png`, no file at that path, kept
            // as is by `finalize`) has nothing to measure; a real file or an
            // upload in staging always does.
            let to_measure =
                Path::new(filename.as_str()).exists() || filename.contains(".staging-");
            if let Some(max_bytes) = self.upload_config.max_size
                && to_measure
            {
                // Refused when in doubt: an unreadable size would skip the limit.
                let file_size = match tokio::fs::metadata(filename).await {
                    Ok(metadata) => metadata.len(),
                    Err(e) => {
                        crate::log::forms::file_field_size_unreadable(&base.name, &e);
                        cleanup_files(&files).await;
                        return UploadCheck::Refused(
                            t(runique_i18n::keys::framework::forms::error::FILE_UNREADABLE)
                                .to_string(),
                        );
                    }
                };
                if file_size > max_bytes {
                    cleanup_files(&files).await;
                    return UploadCheck::Refused(file_too_large(max_bytes));
                }
            }
        }

        UploadCheck::Files(files)
    }

    pub(crate) async fn finalize(&mut self, base: &mut FieldConfig) -> Result<(), String> {
        let val = base.value.trim().to_string();
        if val.is_empty() {
            return Ok(());
        }

        self.pending_uploads.clear();
        let upload_rel_clean = match &self.upload_config.upload_to {
            Some(f) => checked_upload_relative(&f(&base.name))?,
            None => String::new(),
        };
        let media_root = PathBuf::from(resolve_media_root());
        let dest_dir = media_root.join(&upload_rel_clean);

        // Builds the stored relative path ("filename" at the root, "rel/filename" otherwise).
        let to_rel = |filename: &str| -> String {
            if upload_rel_clean.is_empty() {
                filename.to_string()
            } else {
                format!("{}/{}", upload_rel_clean, filename)
            }
        };

        let files: Vec<String> = val
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let mut new_paths = Vec::new();
        for file_path in &files {
            let src = Path::new(file_path.as_str());

            if src.parent() == Some(dest_dir.as_path()) {
                let filename = src
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(file_path.as_str());
                new_paths.push(to_rel(filename));
                continue;
            }

            // Value is already a relative stored path (no physical file at that path) — keep as-is
            if !src.exists() {
                new_paths.push(file_path.clone());
                continue;
            }

            // Only an upload is ever moved: any other existing file stays where it is.
            if !is_staged_upload(file_path) {
                return Err(crate::translation::tf(
                    runique_i18n::keys::framework::forms::error::UPLOAD_NOT_STAGED,
                    &[file_path],
                ));
            }

            let filename = src
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(file_path.as_str());
            let canonical_root = tokio::fs::canonicalize(&media_root).await.map_err(|e| {
                crate::translation::tf(
                    runique_i18n::keys::framework::forms::error::MEDIA_ROOT_FAILED,
                    &[media_root.display().to_string(), e.to_string()],
                )
            })?;
            self.pending_uploads.push(PendingUpload {
                staged: src.to_path_buf(),
                destination: canonical_root.join(&upload_rel_clean).join(filename),
            });

            new_paths.push(to_rel(filename));
        }

        base.value = new_paths.join(",");
        Ok(())
    }

    pub(crate) async fn publish(&mut self) -> Result<(), String> {
        if self.pending_uploads.is_empty() {
            return Ok(());
        }

        let media_root = PathBuf::from(resolve_media_root());
        let canonical_root = tokio::fs::canonicalize(&media_root).await.map_err(|e| {
            crate::translation::tf(
                runique_i18n::keys::framework::forms::error::MEDIA_ROOT_FAILED,
                &[media_root.display().to_string(), e.to_string()],
            )
        })?;

        let mut batch = AtomicBuilder::create();
        let mut destinations = Vec::with_capacity(self.pending_uploads.len());
        for upload in &self.pending_uploads {
            let destination = upload.checked_destination(&canonical_root).await?;
            batch = batch
                .add(
                    destination.clone(),
                    SourceItems::File(upload.staged.clone()),
                    false,
                )
                .map_err(|e| {
                    crate::translation::tf(
                        runique_i18n::keys::framework::forms::error::PUBLISH_FAILED_AT,
                        &[destination.display().to_string(), e.to_string()],
                    )
                })?;
            destinations.push(destination);
        }

        // Staging is under MEDIA_ROOT, so each file is hard-linked: published
        // whole, and never over an existing file. One batch for the field:
        // every file, or none. The batch does blocking IO, hence the thread.
        tokio::task::spawn_blocking(move || batch.start())
            .await
            .map_err(|e| {
                crate::translation::tf(
                    runique_i18n::keys::framework::forms::error::PUBLISH_FAILED,
                    &[e],
                )
            })?
            .map_err(|e| {
                crate::translation::tf(
                    runique_i18n::keys::framework::forms::error::PUBLISH_FAILED,
                    &[e],
                )
            })?;
        self.published_uploads.extend(destinations);

        for upload in &self.pending_uploads {
            if let Err(error) = tokio::fs::remove_file(&upload.staged).await {
                return Err(crate::translation::tf(
                    runique_i18n::keys::framework::forms::error::REMOVE_STAGED_FAILED,
                    &[upload.staged.display().to_string(), error.to_string()],
                ));
            }
        }

        Ok(())
    }

    pub(crate) async fn rollback(&mut self, base: &mut FieldConfig) {
        for path in self.published_uploads.drain(..) {
            if let Err(error) = tokio::fs::remove_file(&path).await
                && error.kind() != ErrorKind::NotFound
            {
                crate::log::forms::published_upload_rollback_failed(path.display(), &error);
            }
        }
        if !self.pending_uploads.is_empty() {
            base.value = self.prev_value.clone().unwrap_or_default();
            self.pending_uploads.clear();
        }
    }

    /// The write is committed: forgets the pending uploads and, for a field
    /// declared with `replace`, removes the file the new upload took the place
    /// of. Never on a field taking several files: which one a new file
    /// replaces can't be told.
    pub(crate) async fn complete(&mut self) {
        if self.replace
            && self.max_files.unwrap_or(1) <= 1
            && !self.published_uploads.is_empty()
            && let Some(previous) = self.prev_value.take()
        {
            remove_replaced(&previous).await;
        }
        self.published_uploads.clear();
        self.pending_uploads.clear();
        self.prev_value = None;
    }
}
