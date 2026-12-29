//! `MediaField`: images, audio and video, each checked by its content.
use image::{ImageFormat, ImageReader};
use tokio::{fs::File, io::AsyncReadExt};

use super::upload::{AllowedExtensions, Upload, cleanup_files, upload_builder, upload_form_field};
use crate::{
    aliases::ATera,
    component::keys::form::Field,
    forms::config::field_config::FieldConfig,
    translation::{t, tf},
};

/// The first 12 bytes of a file and how many were read, enough for every
/// signature checked here. `None` when it can't be opened or holds less than 4.
async fn first_bytes(path: &str) -> Option<([u8; 12], usize)> {
    let mut file = File::open(path).await.ok()?;
    let mut bytes = [0u8; 12];
    let read = file.read(&mut bytes).await.unwrap_or(0);
    (read >= 4).then_some((bytes, read))
}

/// Checks if the file is a valid image using magic bytes.
/// Covers JPEG, PNG, GIF, WebP, and ISO BMFF containers (AVIF, HEIC, HEIF).
pub(crate) async fn is_valid_image_content(path: &str) -> bool {
    if path.to_lowercase().ends_with(".svg") {
        return false;
    }
    let Some((buf, n)) = first_bytes(path).await else {
        return false;
    };
    // JPEG
    if buf[..3] == [0xFF, 0xD8, 0xFF] {
        return true;
    }
    // PNG
    if buf[..4] == [0x89, 0x50, 0x4E, 0x47] {
        return true;
    }
    // GIF
    if buf[..4] == [0x47, 0x49, 0x46, 0x38] {
        return true;
    }
    // WebP (RIFF....WEBP)
    if n >= 12 && &buf[..4] == b"RIFF" && &buf[8..12] == b"WEBP" {
        return true;
    }
    // AVIF / HEIC / HEIF — ISO Base Media File Format: ftyp box at offset 4
    if n >= 8 && &buf[4..8] == b"ftyp" {
        return true;
    }
    false
}

/// Width and height, or why the crate could not measure the file.
/// The text stays in the log: the form shows `forms.file_invalid_image`.
pub(crate) fn read_image_dimensions(path: &str) -> Result<(u32, u32), String> {
    let reader = ImageReader::open(path).map_err(|e| e.to_string())?;
    // `image` only reads AVIF through the system library dav1d: its header alone
    // holds the size, and a project shouldn't have to install anything for it.
    if reader.format() == Some(ImageFormat::Avif) {
        let size = imagesize::size(path).map_err(|e| e.to_string())?;
        let side = |n: usize| u32::try_from(n).map_err(|e| e.to_string());
        return Ok((side(size.width)?, side(size.height)?));
    }
    reader.into_dimensions().map_err(|e| e.to_string())
}

/// What a [`MediaField`] takes. Each kind checks the file's content (its
/// signature), not only its extension: a file renamed `.mp4` is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum MediaType {
    Image,
    Audio,
    Video,
}

/// Upload field for images, audio and video: [`MediaField::image`],
/// [`::audio`](MediaField::audio), [`::video`](MediaField::video). Shares the
/// upload mechanism of every file field ([`Upload`]); on top, checks the
/// content of each file: an image's signature and dimensions, an audio or
/// video file's signature. Documents and other files: [`FileField`](super::FileField).
#[derive(Clone, Debug)]
pub struct MediaField {
    pub base: FieldConfig,
    pub media_type: MediaType,
    pub upload: Upload,
    pub max_width: Option<u32>,
    pub max_height: Option<u32>,
}

impl MediaField {
    fn create(name: &str, kind: MediaType) -> Self {
        let extensions = match kind {
            MediaType::Image => AllowedExtensions::images(),
            MediaType::Audio => AllowedExtensions::audio(),
            MediaType::Video => AllowedExtensions::video(),
        };
        Self {
            base: FieldConfig::new(name, "file", Field::File),
            media_type: kind,
            upload: Upload::new(extensions),
            max_width: None,
            max_height: None,
        }
    }

    /// Image: jpg, jpeg, png, gif, webp, avif. Checks the signature, and the
    /// dimensions with [`max_dimensions`](Self::max_dimensions). SVG refused.
    pub fn image(name: &str) -> Self {
        Self::create(name, MediaType::Image)
    }

    /// Audio: mp3, ogg, oga, wav, m4a, flac, aac. Checks the signature.
    pub fn audio(name: &str) -> Self {
        Self::create(name, MediaType::Audio)
    }

    /// Video: mp4, webm, mov, ogv. Checks the signature.
    pub fn video(name: &str) -> Self {
        Self::create(name, MediaType::Video)
    }

    /// Maximum image dimensions in pixels, for [`MediaField::image`] only.
    /// A file the `image` crate cannot measure is refused: without a
    /// measurement the limit would not apply.
    pub fn max_dimensions(mut self, width: u32, height: u32) -> Self {
        self.max_width = Some(width);
        self.max_height = Some(height);
        self
    }

    /// The image checks: signature, then dimensions when limited. `Err` holds
    /// the message to show.
    async fn check_image(&self, filename: &str) -> Result<(), String> {
        if !is_valid_image_content(filename).await {
            return Err(
                t(runique_i18n::keys::framework::forms::error::FILE_INVALID_IMAGE).into_owned(),
            );
        }
        // Refused when in doubt, for every format: an unreadable
        // measurement would skip the width and height limits.
        if self.max_width.is_none() && self.max_height.is_none() {
            return Ok(());
        }
        let path = filename.to_string();
        let read = tokio::task::spawn_blocking(move || read_image_dimensions(&path)).await;
        let dims = match read {
            Ok(Ok(dims)) => Some(dims),
            Ok(Err(error)) => {
                crate::log::forms::image_dimensions_unreadable(&self.base.name, filename, &error);
                None
            }
            Err(error) => {
                crate::log::forms::image_dimensions_task_failed(&self.base.name, &error);
                None
            }
        };
        let Some((w, h)) = dims else {
            return Err(
                t(runique_i18n::keys::framework::forms::error::FILE_INVALID_IMAGE).into_owned(),
            );
        };
        if let Some(max_w) = self.max_width
            && w > max_w
        {
            return Err(tf(
                runique_i18n::keys::framework::forms::error::IMAGE_TOO_WIDE,
                &[max_w],
            ));
        }
        if let Some(max_h) = self.max_height
            && h > max_h
        {
            return Err(tf(
                runique_i18n::keys::framework::forms::error::IMAGE_TOO_TALL,
                &[max_h],
            ));
        }
        Ok(())
    }
}

upload_builder!(MediaField);

/// Whether `path` starts with the signature of an audio (`Audio`) or video
/// (`Video`) container. MP3 (ID3 tag or MPEG frame, which also covers ADTS
/// AAC), Ogg, WAV, FLAC, and ISO BMFF (`ftyp`: M4A, MP4, MOV) for audio;
/// ISO BMFF, WebM/Matroska (EBML) and Ogg for video.
pub(crate) async fn has_audio_or_video_signature(path: &str, kind: MediaType) -> bool {
    let Some((buf, n)) = first_bytes(path).await else {
        return false;
    };
    let iso_bmff = n >= 8 && &buf[4..8] == b"ftyp";
    let ogg = &buf[..4] == b"OggS";
    match kind {
        MediaType::Audio => {
            &buf[..3] == b"ID3"
                || (buf[0] == 0xFF && buf[1] & 0xE0 == 0xE0)
                || ogg
                || (n >= 12 && &buf[..4] == b"RIFF" && &buf[8..12] == b"WAVE")
                || &buf[..4] == b"fLaC"
                || iso_bmff
        }
        MediaType::Video => iso_bmff || buf[..4] == [0x1A, 0x45, 0xDF, 0xA3] || ogg,
        MediaType::Image => false,
    }
}

upload_form_field!(
    MediaField,
    crate::log::forms::media_field_value_not_staged,
    {
        async fn validate(&mut self) -> bool {
            let check = self.upload.check(&self.base).await;
            let files = match crate::forms::fields::upload::files_or_answer(self, check) {
                Ok(files) => files,
                Err(answer) => return answer,
            };

            for filename in &files {
                let refused = match self.media_type {
                    MediaType::Image => self.check_image(filename).await.err(),
                    MediaType::Audio => (!has_audio_or_video_signature(filename, MediaType::Audio)
                        .await)
                        .then(|| {
                            t(runique_i18n::keys::framework::forms::error::FILE_INVALID_AUDIO)
                                .into_owned()
                        }),
                    MediaType::Video => (!has_audio_or_video_signature(filename, MediaType::Video)
                        .await)
                        .then(|| {
                            t(runique_i18n::keys::framework::forms::error::FILE_INVALID_VIDEO)
                                .into_owned()
                        }),
                };
                if let Some(msg) = refused {
                    cleanup_files(&files).await;
                    self.base.value.clear();
                    self.set_error(msg);
                    return false;
                }
            }

            self.clear_error();
            true
        }

        fn render(&self, tera: &ATera) -> Result<String, String> {
            let mut context = self.base_context();
            self.upload.insert_context(&mut context);
            context.insert("is_image", &(self.media_type == MediaType::Image));
            if let Some(w) = self.max_width {
                context.insert("max_width", &w);
            }
            if let Some(h) = self.max_height {
                context.insert("max_height", &h);
            }
            if let (Some(w), Some(h)) = (self.max_width, self.max_height) {
                context.insert(
                    "dimensions_hint",
                    &tf(
                        runique_i18n::keys::framework::forms::hint::DIMENSIONS_MAX,
                        &[w, h],
                    ),
                );
            }
            self.render_template(tera, &context)
        }
    }
);

#[cfg(test)]
#[path = "tests/media.rs"]
mod tests;
