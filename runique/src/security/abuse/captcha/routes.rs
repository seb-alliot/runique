//! The addresses the captcha's script calls: a new puzzle, a new sound, an
//! answer. All are `POST`, so the CSRF middleware refuses them from another site.
use std::{io::Cursor, sync::Arc};

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    middleware::from_fn_with_state,
    response::{IntoResponse, Response},
    routing::post,
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use image::{DynamicImage, ImageFormat, ImageResult};
use serde::{Deserialize, Serialize};

use super::{
    Backgrounds, CHALLENGES, CaptchaKind, Point, Solution, mark_served, puzzle::Puzzle,
    sound::Sound,
};
use crate::security::abuse::rate_limit::{RateLimiter, rate_limit_middleware};

/// A new puzzle; a new sound is at `{CAPTCHA_URL}/sound`, and an answer goes to
/// `{CAPTCHA_URL}/answer`.
pub(crate) const CAPTCHA_URL: &str = "/runique/captcha";
/// Puzzles and sounds drawn for one address in a minute: drawing one costs processor time,
/// and each gives one try.
const PUZZLES_PER_MINUTE: u32 = 30;

#[derive(Deserialize)]
struct Wanted {
    kind: CaptchaKind,
}

/// A puzzle as the script receives it: the solution is not in it.
#[derive(Serialize)]
struct Drawn {
    id: String,
    width: u32,
    height: u32,
    /// PNG, in base64.
    image: String,
    piece: String,
    piece_size: u32,
    start: Point,
}

/// A sound as the script receives it: the code is not written in it.
#[derive(Serialize)]
struct Recorded {
    id: String,
    /// WAV, in base64.
    sound: String,
}

#[derive(Deserialize)]
struct Answer {
    id: String,
    #[serde(flatten)]
    given: Solution,
}

#[derive(Serialize)]
struct Verdict {
    solved: bool,
}

/// The captcha's routes, the drawing ones limited by address.
pub(crate) fn captcha_router(backgrounds: Backgrounds) -> Router {
    let limiter = Arc::new(
        RateLimiter::new()
            .max_requests(PUZZLES_PER_MINUTE)
            .retry_after(60),
    );
    limiter.spawn_cleanup(limiter.cleanup_interval());
    CHALLENGES.spawn_cleanup();
    mark_served();

    Router::new()
        .route(CAPTCHA_URL, post(new_puzzle))
        .route(&format!("{CAPTCHA_URL}/sound"), post(new_sound))
        .route_layer(from_fn_with_state(limiter, rate_limit_middleware))
        .route(&format!("{CAPTCHA_URL}/answer"), post(check_answer))
        .with_state(Arc::new(backgrounds))
}

async fn new_puzzle(
    State(backgrounds): State<Arc<Backgrounds>>,
    Json(wanted): Json<Wanted>,
) -> Response {
    // Drawing and compressing hold the processor: not on an async thread.
    let drawn = tokio::task::spawn_blocking(move || draw(wanted.kind, &backgrounds)).await;
    match drawn {
        Ok(Ok(Some(puzzle))) => Json(puzzle).into_response(),
        Ok(Ok(None)) => StatusCode::SERVICE_UNAVAILABLE.into_response(),
        Ok(Err(error)) => not_drawn(&error),
        Err(error) => not_drawn(&error),
    }
}

async fn new_sound(Json(wanted): Json<Wanted>) -> Response {
    let recorded = tokio::task::spawn_blocking(move || record(wanted.kind)).await;
    match recorded {
        Ok(Some(sound)) => Json(sound).into_response(),
        Ok(None) => StatusCode::SERVICE_UNAVAILABLE.into_response(),
        Err(error) => not_drawn(&error),
    }
}

/// `None` when too many challenges are open.
fn record(kind: CaptchaKind) -> Option<Recorded> {
    let sound = Sound::draw();
    let id = CHALLENGES.open(kind, Solution::Code { code: sound.code })?;
    Some(Recorded {
        id,
        sound: STANDARD.encode(sound.wav),
    })
}

fn not_drawn(error: &dyn std::fmt::Display) -> Response {
    crate::log::middleware::captcha_not_drawn(error);
    StatusCode::INTERNAL_SERVER_ERROR.into_response()
}

/// `None` when too many challenges are open.
fn draw(kind: CaptchaKind, backgrounds: &Backgrounds) -> ImageResult<Option<Drawn>> {
    let puzzle = Puzzle::draw(kind, backgrounds);
    let (width, height) = puzzle.image.dimensions();
    let piece_size = puzzle.piece.width();
    let image = png(puzzle.image.into())?;
    let piece = png(puzzle.piece.into())?;
    Ok(CHALLENGES
        .open(kind, Solution::Position(puzzle.solution))
        .map(|id| Drawn {
            id,
            width,
            height,
            image,
            piece,
            piece_size,
            start: puzzle.start,
        }))
}

fn png(image: DynamicImage) -> ImageResult<String> {
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, ImageFormat::Png)?;
    Ok(STANDARD.encode(bytes.into_inner()))
}

async fn check_answer(Json(answer): Json<Answer>) -> Json<Verdict> {
    Json(Verdict {
        solved: CHALLENGES.answer(&answer.id, &answer.given),
    })
}
