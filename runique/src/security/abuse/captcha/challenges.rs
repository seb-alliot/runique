//! The challenges handed out, until they are solved, used or too old.
use std::{
    collections::HashMap,
    sync::{Mutex, MutexGuard},
    time::{Duration, Instant},
};

use tokio::time::interval;

use super::{CaptchaKind, Point, Solution};

/// How long a challenge lasts, solving it and sending the form included.
const LIFETIME: Duration = Duration::from_secs(15 * 60);
/// How many challenges are held at once: past it, none is opened until some
/// expire.
const MAX_CHALLENGES: usize = 100_000;
/// How far from the solution an answer may be, in pixels.
const POSITION_TOLERANCE: f64 = 6.0;
/// The same for a rotation, in degrees.
const ANGLE_TOLERANCE: f64 = 8.0;

struct Challenge {
    /// The kind of the field it is for, solved by image or by sound.
    kind: CaptchaKind,
    solution: Solution,
    opened_at: Instant,
    solved: bool,
}

impl Challenge {
    fn is_expired(&self) -> bool {
        self.opened_at.elapsed() >= LIFETIME
    }
}

#[derive(Default)]
pub(crate) struct Challenges(Mutex<HashMap<String, Challenge>>);

impl Challenges {
    /// The challenges, also after a thread panicked while holding them: each
    /// entry is written in one go.
    fn lock(&self) -> MutexGuard<'_, HashMap<String, Challenge>> {
        self.0.lock().unwrap_or_else(|poison| poison.into_inner())
    }

    /// Opens a challenge and gives its id, 128 random bits; `None` when too
    /// many are open.
    pub(super) fn open(&self, kind: CaptchaKind, solution: Solution) -> Option<String> {
        let id = hex::encode(rand::random::<[u8; 16]>());
        let mut challenges = self.lock();
        if challenges.len() >= MAX_CHALLENGES {
            return None;
        }
        challenges.insert(
            id.clone(),
            Challenge {
                kind,
                solution,
                opened_at: Instant::now(),
                solved: false,
            },
        );
        Some(id)
    }

    /// Whether `answer` solves the challenge. A wrong one closes it: a
    /// challenge can't be searched by trying every position.
    pub(super) fn answer(&self, id: &str, answer: &Solution) -> bool {
        let mut challenges = self.lock();
        let Some(challenge) = challenges.get_mut(id) else {
            return false;
        };
        if challenge.solved && !challenge.is_expired() {
            return true;
        }
        if !challenge.is_expired() && is_right(challenge.kind, &challenge.solution, answer) {
            challenge.solved = true;
            return true;
        }
        challenges.remove(id);
        false
    }

    /// Whether the challenge is solved and still lets a form through.
    pub(crate) fn is_solved(&self, id: &str, kind: CaptchaKind) -> bool {
        self.lock()
            .get(id)
            .is_some_and(|c| c.solved && c.kind == kind && !c.is_expired())
    }

    /// Uses a solved challenge up: `true` for one caller only.
    pub(crate) fn take(&self, id: &str, kind: CaptchaKind) -> bool {
        self.lock()
            .remove(id)
            .is_some_and(|c| c.solved && c.kind == kind && !c.is_expired())
    }

    fn remove_expired(&self) {
        self.lock().retain(|_, challenge| !challenge.is_expired());
    }

    /// Spawns a Tokio task that removes the expired challenges every minute.
    pub(super) fn spawn_cleanup(&'static self) {
        tokio::spawn(async move {
            let mut ticker = interval(Duration::from_secs(60));
            loop {
                ticker.tick().await;
                self.remove_expired();
            }
        });
    }
}

fn is_right(kind: CaptchaKind, solution: &Solution, answer: &Solution) -> bool {
    match (solution, answer) {
        (Solution::Position(solution), Solution::Position(answer)) => {
            is_close(kind, *solution, *answer)
        }
        (Solution::Code { code }, Solution::Code { code: heard }) => code == heard.trim(),
        _ => false,
    }
}

fn is_close(kind: CaptchaKind, solution: Point, answer: Point) -> bool {
    let near = |a: f64, b: f64| (a - b).abs() <= POSITION_TOLERANCE;
    match kind {
        CaptchaKind::Slide => near(solution.x, answer.x),
        CaptchaKind::Place => near(solution.x, answer.x) && near(solution.y, answer.y),
        CaptchaKind::Rotate => {
            let gap = (solution.x - answer.x).rem_euclid(360.0);
            gap.min(360.0 - gap) <= ANGLE_TOLERANCE
        }
    }
}

#[cfg(test)]
#[path = "tests/challenges.rs"]
mod tests;
