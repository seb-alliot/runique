//! The captcha: a puzzle, or a sound for whoever can't see it, drawn by the server, solved in the browser, checked
//! by the server. The browser never receives the solution. A solved puzzle lets
//! one form through ([`CaptchaField`](crate::forms::fields::CaptchaField)).
mod backgrounds;
mod challenges;
mod puzzle;
mod routes;
mod sound;

use std::sync::{
    LazyLock,
    atomic::{AtomicBool, Ordering},
};

use serde::{Deserialize, Serialize};

pub(crate) use backgrounds::Backgrounds;
pub(crate) use challenges::Challenges;
pub(crate) use routes::{CAPTCHA_URL, captcha_router};

/// The challenges of this process. In memory: a challenge has to be taken once
/// even by two simultaneous requests, which a session can't guarantee.
pub(crate) static CHALLENGES: LazyLock<Challenges> = LazyLock::new(Challenges::default);

/// Whether the routes the field needs are served.
static SERVED: AtomicBool = AtomicBool::new(false);

pub(crate) fn is_served() -> bool {
    SERVED.load(Ordering::Relaxed)
}

pub(crate) fn mark_served() {
    SERVED.store(true, Ordering::Relaxed);
}

/// What the visitor does to solve the puzzle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptchaKind {
    /// Slides a piece along a line, to its hole.
    Slide,
    /// Drops a piece anywhere on the image, on its hole.
    Place,
    /// Turns a disc until the image is whole again.
    Rotate,
}

/// A position on the image, in pixels; for `Rotate`, `x` is the angle in
/// degrees and `y` is not read.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Point {
    pub(crate) x: f64,
    #[serde(default)]
    pub(crate) y: f64,
}

/// What solves a challenge, and what the browser answers.
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub(crate) enum Solution {
    /// The code heard in the sound.
    Code { code: String },
    /// Where the piece goes on the image.
    Position(Point),
}
