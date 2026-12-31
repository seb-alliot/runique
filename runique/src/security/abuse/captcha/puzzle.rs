//! Draws a puzzle: a scene (random shapes, or an image of the project), a hole
//! in it, and the piece that was there.
use image::{Rgb, RgbImage, Rgba, RgbaImage};
use rand::RngExt;

use super::{Backgrounds, CaptchaKind, Point};

pub(super) const WIDTH: u32 = 320;
pub(super) const HEIGHT: u32 = 160;
/// The band under the scene where the piece to drop waits.
const TRAY_HEIGHT: u32 = 64;
const TRAY_COLOR: Rgb<u8> = Rgb([226, 229, 234]);
/// The side of the square that holds a piece, its two tabs included.
const PIECE_SIZE: u32 = 52;
const DISC_RADIUS: u32 = 60;
const SHAPES: usize = 26;

pub(super) struct Puzzle {
    pub(super) image: RgbImage,
    pub(super) piece: RgbaImage,
    /// Where the piece is shown at first.
    pub(super) start: Point,
    pub(super) solution: Point,
}

impl Puzzle {
    pub(super) fn draw(kind: CaptchaKind, backgrounds: &Backgrounds) -> Self {
        let mut rng = rand::rng();
        let mut scene = backgrounds
            .scene(&mut rng)
            .unwrap_or_else(|| scene(&mut rng));
        grain(&mut scene, &mut rng);
        match kind {
            CaptchaKind::Slide => {
                let x = rng.random_range(PIECE_SIZE + 20..=WIDTH - PIECE_SIZE - 8);
                let y = rng.random_range(8..=HEIGHT - PIECE_SIZE - 8);
                let (image, piece) = cut_piece(scene, x, y);
                Self {
                    image,
                    piece,
                    start: point(0, y),
                    solution: point(x, y),
                }
            }
            CaptchaKind::Place => {
                let x = rng.random_range(8..=WIDTH - PIECE_SIZE - 8);
                let y = rng.random_range(8..=HEIGHT - PIECE_SIZE - 8);
                let (cut, piece) = cut_piece(scene, x, y);
                let mut image = RgbImage::from_pixel(WIDTH, HEIGHT + TRAY_HEIGHT, TRAY_COLOR);
                image::imageops::replace(&mut image, &cut, 0, 0);
                Self {
                    image,
                    piece,
                    start: point(
                        (WIDTH - PIECE_SIZE) / 2,
                        HEIGHT + (TRAY_HEIGHT - PIECE_SIZE) / 2,
                    ),
                    solution: point(x, y),
                }
            }
            CaptchaKind::Rotate => {
                let angle = rng.random_range(40..=320);
                let (image, piece) = cut_disc(scene, f64::from(angle));
                Self {
                    image,
                    piece,
                    start: point(WIDTH / 2 - DISC_RADIUS, HEIGHT / 2 - DISC_RADIUS),
                    solution: point(angle, 0),
                }
            }
        }
    }
}

fn point(x: u32, y: u32) -> Point {
    Point {
        x: f64::from(x),
        y: f64::from(y),
    }
}

/// A gradient under discs and rectangles.
fn scene(rng: &mut impl RngExt) -> RgbImage {
    let (from, to) = (color(rng), color(rng));
    let mut image = RgbImage::from_fn(WIDTH, HEIGHT, |x, y| {
        mix(from, to, f64::from(x + y) / f64::from(WIDTH + HEIGHT))
    });
    for _ in 0..SHAPES {
        let (left, top) = (rng.random_range(0..WIDTH), rng.random_range(0..HEIGHT));
        let (half_width, half_height) = (rng.random_range(8..46_u32), rng.random_range(8..34_u32));
        let (paint, round) = (color(rng), rng.random_bool(0.5));
        for (x, y, pixel) in image.enumerate_pixels_mut() {
            let (dx, dy) = (x.abs_diff(left), y.abs_diff(top));
            let inside = if round {
                dx * dx + dy * dy <= half_height * half_height
            } else {
                dx <= half_width && dy <= half_height
            };
            if inside {
                *pixel = mix(*pixel, paint, 0.6);
            }
        }
    }
    image
}

/// Grains the scene: no area is flat, and an image used twice differs.
fn grain(image: &mut RgbImage, rng: &mut impl RngExt) {
    for pixel in image.pixels_mut() {
        let grain = rng.random_range(-9..=9_i8);
        pixel.0 = pixel.0.map(|channel| channel.saturating_add_signed(grain));
    }
}

fn color(rng: &mut impl RngExt) -> Rgb<u8> {
    Rgb([
        rng.random_range(30..=235),
        rng.random_range(30..=235),
        rng.random_range(30..=235),
    ])
}

/// `share` of `over` on `under`, from 0 to 1.
fn mix(under: Rgb<u8>, over: Rgb<u8>, share: f64) -> Rgb<u8> {
    let channel = |i: usize| {
        let mixed = f64::from(under[i]) * (1.0 - share) + f64::from(over[i]) * share;
        mixed.round().clamp(0.0, 255.0) as u8
    };
    Rgb([channel(0), channel(1), channel(2)])
}

/// What shows the hole: the scene, darkened.
fn hollow(pixel: Rgb<u8>) -> Rgb<u8> {
    mix(pixel, Rgb([0, 0, 0]), 0.6)
}

/// Whether the pixel is in the piece: a square with a tab on its top and one
/// on its right side.
fn in_piece(x: u32, y: u32) -> bool {
    let body = x < 40 && (12..PIECE_SIZE).contains(&y);
    let tab = |center_x: u32, center_y: u32| {
        let (dx, dy) = (x.abs_diff(center_x), y.abs_diff(center_y));
        dx * dx + dy * dy <= 81
    };
    body || tab(20, 10) || tab(42, 32)
}

/// Cuts the piece at (`left`, `top`) out of the scene.
fn cut_piece(mut scene: RgbImage, left: u32, top: u32) -> (RgbImage, RgbaImage) {
    let mut piece = RgbaImage::new(PIECE_SIZE, PIECE_SIZE);
    for (x, y, pixel) in piece.enumerate_pixels_mut() {
        if in_piece(x, y) {
            let source = scene.get_pixel_mut(left + x, top + y);
            *pixel = opaque(*source);
            *source = hollow(*source);
        }
    }
    (scene, piece)
}

/// Cuts the central disc out of the scene, turned so that `angle` degrees
/// clockwise put it back.
fn cut_disc(scene: RgbImage, angle: f64) -> (RgbImage, RgbaImage) {
    let radius = f64::from(DISC_RADIUS);
    let (center_x, center_y) = (f64::from(WIDTH) / 2.0, f64::from(HEIGHT) / 2.0);
    let (sin, cos) = angle.to_radians().sin_cos();
    let mut image = scene.clone();
    let mut piece = RgbaImage::new(DISC_RADIUS * 2, DISC_RADIUS * 2);
    for (x, y, pixel) in piece.enumerate_pixels_mut() {
        // From the center of the disc to the center of the pixel.
        let (dx, dy) = (f64::from(x) + 0.5 - radius, f64::from(y) + 0.5 - radius);
        if dx.hypot(dy) > radius - 1.0 {
            continue;
        }
        let source_x = center_x + dx * cos - dy * sin;
        let source_y = center_y + dx * sin + dy * cos;
        *pixel = opaque(*scene.get_pixel(source_x as u32, source_y as u32));

        let hole = image.get_pixel_mut(WIDTH / 2 - DISC_RADIUS + x, HEIGHT / 2 - DISC_RADIUS + y);
        *hole = hollow(*hole);
    }
    (image, piece)
}

fn opaque(pixel: Rgb<u8>) -> Rgba<u8> {
    let [red, green, blue] = pixel.0;
    Rgba([red, green, blue, 255])
}

#[cfg(test)]
#[path = "tests/puzzle.rs"]
mod tests;
