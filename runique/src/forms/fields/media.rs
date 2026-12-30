//! `MediaField`: images, audio and video, each checked by its content.
use image::{ImageFormat, ImageReader};
use serde::Serialize;
use tera::{Context, TeraResult};
use tokio::{fs::File, io::AsyncReadExt};

use super::upload::{
    AllowedExtensions, Upload, UploadContext, refuse_files, upload_builder, upload_form_field,
};
use crate::{
    component::keys::form::Field,
    forms::config::field_config::FieldConfig,
    translation::{t, tf},
};

/// What the file component reads besides the field; what is not set is left out.
#[derive(Serialize)]
struct MediaContext<'a> {
    #[serde(flatten)]
    upload: UploadContext<'a>,
    is_image: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_width: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_height: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    dimensions_hint: Option<String>,
}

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

    /// Whether the file is what the field takes, read from its bytes.
    async fn check_content(&self, filename: &str) -> Result<(), String> {
        let refusal = match self.media_type {
            MediaType::Image => return self.check_image(filename).await,
            MediaType::Audio => runique_i18n::keys::framework::forms::error::FILE_INVALID_AUDIO,
            MediaType::Video => runique_i18n::keys::framework::forms::error::FILE_INVALID_VIDEO,
        };
        match has_audio_or_video_signature(filename, self.media_type).await {
            true => Ok(()),
            false => Err(t(refusal).into_owned()),
        }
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
        async fn check(&mut self) -> Result<(), String> {
            let files = self.upload.check(&mut self.base).await?;
            for filename in &files {
                if let Err(message) = self.check_content(filename).await {
                    refuse_files(&mut self.base, &files).await;
                    return Err(message);
                }
            }
            Ok(())
        }

        fn own_context(&self) -> TeraResult<Context> {
            let dimensions_hint = self.max_width.zip(self.max_height).map(|(w, h)| {
                tf(
                    runique_i18n::keys::framework::forms::hint::DIMENSIONS_MAX,
                    &[w, h],
                )
            });
            Context::from_serialize(&MediaContext {
                upload: self.upload.context(),
                is_image: self.media_type == MediaType::Image,
                max_width: self.max_width,
                max_height: self.max_height,
                dimensions_hint,
            })
        }
    }
);

#[cfg(test)]
#[path = "tests/media.rs"]
mod tests;
