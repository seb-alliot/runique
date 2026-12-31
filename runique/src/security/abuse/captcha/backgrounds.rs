//! The images a project gives for its puzzles, read once at startup.
use std::path::{Path, PathBuf};

use image::{ImageReader, RgbImage, imageops::FilterType};
use rand::RngExt;
use runique_i18n::keys::framework::build::error;

use super::puzzle::{HEIGHT, WIDTH};
use crate::{errors::types::build_error::BuildError, translation::tf};

/// Kept a quarter larger than a scene, which is then cut anywhere in it: the
/// same image rarely gives the same pixels twice.
const KEPT_WIDTH: u32 = WIDTH + WIDTH / 4;
const KEPT_HEIGHT: u32 = HEIGHT + HEIGHT / 4;

/// Empty: Runique draws its scenes itself.
#[derive(Default)]
pub(crate) struct Backgrounds(Vec<RgbImage>);

impl Backgrounds {
    /// Reads every file of `folder`, the hidden ones aside. A file that is no
    /// JPEG, PNG, GIF or WebP image stops the start, and so does an empty folder.
    pub(crate) fn load(folder: &Path) -> Result<Self, BuildError> {
        let mut images = Vec::new();
        for path in files(folder).map_err(|e| unreadable(folder, &e))? {
            images.push(read(&path).map_err(|e| unreadable(&path, &e))?);
        }
        if images.is_empty() {
            return Err(BuildError::validation(tf(
                error::CAPTCHA_IMAGES_EMPTY,
                &[folder.display()],
            )));
        }
        Ok(Self(images))
    }

    /// A scene cut at random in one of the images, mirrored half of the time;
    /// `None` when the project gave none.
    pub(super) fn scene(&self, rng: &mut impl RngExt) -> Option<RgbImage> {
        if self.0.is_empty() {
            return None;
        }
        let image = &self.0[rng.random_range(0..self.0.len())];
        let left = rng.random_range(0..=KEPT_WIDTH - WIDTH);
        let top = rng.random_range(0..=KEPT_HEIGHT - HEIGHT);
        let scene = image::imageops::crop_imm(image, left, top, WIDTH, HEIGHT).to_image();
        Some(if rng.random_bool(0.5) {
            image::imageops::flip_horizontal(&scene)
        } else {
            scene
        })
    }
}

fn files(folder: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        let hidden = entry.file_name().to_string_lossy().starts_with('.');
        if !hidden && entry.path().is_file() {
            paths.push(entry.path());
        }
    }
    Ok(paths)
}

/// The image, cropped to the shape of a scene.
fn read(path: &Path) -> image::ImageResult<RgbImage> {
    let image = ImageReader::open(path)?.with_guessed_format()?.decode()?;
    Ok(image
        .resize_to_fill(KEPT_WIDTH, KEPT_HEIGHT, FilterType::Triangle)
        .to_rgb8())
}

fn unreadable(path: &Path, reason: &dyn std::fmt::Display) -> BuildError {
    BuildError::validation(tf(
        error::CAPTCHA_IMAGE_UNREADABLE,
        &[path.display().to_string(), reason.to_string()],
    ))
}

#[cfg(test)]
#[path = "tests/backgrounds.rs"]
mod tests;
