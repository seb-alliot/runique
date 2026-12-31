use super::*;

#[test]
fn the_piece_fits_where_the_solution_says() {
    for kind in [CaptchaKind::Slide, CaptchaKind::Place] {
        for _ in 0..20 {
            let puzzle = Puzzle::draw(kind, &Backgrounds::default());
            let (left, top) = (puzzle.solution.x as u32, puzzle.solution.y as u32);
            assert_ne!(puzzle.start, puzzle.solution);
            for (x, y, pixel) in puzzle.piece.enumerate_pixels() {
                let shown = *puzzle.image.get_pixel(left + x, top + y);
                if pixel[3] == 255 {
                    let [red, green, blue, _] = pixel.0;
                    assert_eq!(shown, hollow(Rgb([red, green, blue])), "{kind:?}");
                }
            }
        }
    }
}

/// Turned by the solution, the disc shows the scene again: each of its pixels
/// falls on the one it was taken from.
#[test]
fn the_disc_is_whole_again_once_turned_by_its_angle() {
    let mut scene = RgbImage::new(WIDTH, HEIGHT);
    // One mark, right of the center.
    for (x, y, pixel) in scene.enumerate_pixels_mut() {
        if x.abs_diff(WIDTH / 2 + 30) <= 3 && y.abs_diff(HEIGHT / 2) <= 3 {
            *pixel = Rgb([255, 255, 255]);
        }
    }
    let (_, piece) = cut_disc(scene, 90.0);
    // A quarter turn clockwise brings the top to the right.
    assert_eq!(piece.get_pixel(DISC_RADIUS, DISC_RADIUS - 30)[0], 255);
    assert_eq!(piece.get_pixel(DISC_RADIUS + 30, DISC_RADIUS)[0], 0);
}

#[test]
fn the_piece_stays_inside_its_square() {
    for i in 0..PIECE_SIZE {
        assert!(!in_piece(PIECE_SIZE, i) && !in_piece(i, PIECE_SIZE));
    }
}
