use image::Rgb;

use super::*;

fn folder() -> PathBuf {
    let folder = std::env::temp_dir().join(format!("rq_captcha_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

#[test]
fn the_images_of_the_folder_become_scenes() {
    let folder = folder();
    RgbImage::from_pixel(50, 90, Rgb([10, 20, 30]))
        .save(folder.join("a.png"))
        .unwrap();
    std::fs::write(folder.join(".hidden"), "x").unwrap();
    let backgrounds = Backgrounds::load(&folder);
    std::fs::remove_dir_all(&folder).unwrap();
    let scene = backgrounds
        .unwrap_or_else(|e| panic!("{e}"))
        .scene(&mut rand::rng())
        .unwrap();
    assert_eq!(scene.dimensions(), (WIDTH, HEIGHT));
    assert_eq!(*scene.get_pixel(5, 5), Rgb([10, 20, 30]));
}

#[test]
fn a_folder_that_gives_no_image_stops_the_start() {
    let folder = folder();
    assert!(Backgrounds::load(&folder).is_err(), "empty");
    std::fs::write(folder.join("note.txt"), "x").unwrap();
    let refused = Backgrounds::load(&folder).err().map(|e| e.to_string());
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(refused.unwrap().contains("note.txt"));
    assert!(Backgrounds::load(&folder).is_err(), "missing");
}

#[test]
fn without_images_the_scene_is_left_to_runique() {
    assert!(Backgrounds::default().scene(&mut rand::rng()).is_none());
}
