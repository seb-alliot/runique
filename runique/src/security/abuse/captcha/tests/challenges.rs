use super::*;

const AT: Point = Point { x: 100.0, y: 50.0 };

fn at(x: f64, y: f64) -> Point {
    Point { x, y }
}

fn position(x: f64, y: f64) -> Solution {
    Solution::Position(at(x, y))
}

fn code(code: &str) -> Solution {
    Solution::Code { code: code.into() }
}

#[test]
fn a_solved_challenge_lets_one_form_through() {
    let challenges = Challenges::default();
    let id = challenges
        .open(CaptchaKind::Slide, Solution::Position(AT))
        .unwrap();
    assert!(!challenges.is_solved(&id, CaptchaKind::Slide));
    assert!(challenges.answer(&id, &position(103.0, 0.0)));
    assert!(challenges.is_solved(&id, CaptchaKind::Slide));
    assert!(challenges.take(&id, CaptchaKind::Slide));
    assert!(!challenges.take(&id, CaptchaKind::Slide));
}

#[test]
fn an_unsolved_challenge_lets_nothing_through() {
    let challenges = Challenges::default();
    let id = challenges
        .open(CaptchaKind::Slide, Solution::Position(AT))
        .unwrap();
    assert!(!challenges.take(&id, CaptchaKind::Slide));
    assert!(!challenges.take("unknown", CaptchaKind::Slide));
}

#[test]
fn a_wrong_answer_closes_the_challenge() {
    let challenges = Challenges::default();
    let id = challenges
        .open(CaptchaKind::Place, Solution::Position(AT))
        .unwrap();
    assert!(!challenges.answer(&id, &position(100.0, 80.0)));
    assert!(
        !challenges.answer(&id, &Solution::Position(AT)),
        "no second try"
    );
}

#[test]
fn a_challenge_only_counts_for_its_own_kind() {
    let challenges = Challenges::default();
    let id = challenges
        .open(CaptchaKind::Slide, Solution::Position(AT))
        .unwrap();
    assert!(challenges.answer(&id, &Solution::Position(AT)));
    assert!(!challenges.is_solved(&id, CaptchaKind::Place));
}

#[test]
fn an_angle_is_compared_around_the_circle() {
    let solution = at(358.0, 0.0);
    assert!(is_close(CaptchaKind::Rotate, solution, at(2.0, 0.0)));
    assert!(is_close(CaptchaKind::Rotate, solution, at(-2.0, 0.0)));
    assert!(!is_close(CaptchaKind::Rotate, solution, at(20.0, 0.0)));
}

#[test]
fn an_expired_challenge_is_refused_then_removed() {
    let challenges = Challenges::default();
    let id = challenges
        .open(CaptchaKind::Slide, Solution::Position(AT))
        .unwrap();
    assert!(challenges.answer(&id, &Solution::Position(AT)));
    // A machine started less than fifteen minutes ago has no such instant.
    let Some(past) = Instant::now().checked_sub(LIFETIME) else {
        return;
    };
    challenges.lock().get_mut(&id).unwrap().opened_at = past;
    assert!(!challenges.is_solved(&id, CaptchaKind::Slide));
    challenges.remove_expired();
    assert!(challenges.lock().is_empty());
}

#[test]
fn a_sound_is_solved_by_its_code_and_counts_for_the_field() {
    let challenges = Challenges::default();
    let id = challenges.open(CaptchaKind::Place, code("3142")).unwrap();
    assert!(challenges.answer(&id, &code(" 3142 ")));
    assert!(challenges.take(&id, CaptchaKind::Place));
    for wrong in [code("3141"), code(""), Solution::Position(AT)] {
        let id = challenges.open(CaptchaKind::Place, code("3142")).unwrap();
        assert!(!challenges.answer(&id, &wrong));
    }
}
