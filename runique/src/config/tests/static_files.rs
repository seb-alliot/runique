// std::env::set_var is not thread-safe — serialize all env-mutating tests
// (shared with the tests in file.rs through the module-level mutex).
use super::{MEDIA_ENV_LOCK as ENV_LOCK, *};

#[test]
fn current_dir_str_is_absolute() {
    let dir = current_dir_str();
    assert!(!dir.is_empty());
    assert!(
        std::path::Path::new(&dir).is_absolute(),
        "current_dir_str() returned a relative path: {dir}"
    );
}

#[test]
fn resolve_media_root_explicit_wins() {
    let _lock = ENV_LOCK.blocking_lock();
    unsafe {
        std::env::set_var("MEDIA_ROOT", "/custom/media");
        std::env::remove_var("BASE_DIR");
    }
    let result = resolve_media_root();
    restore_media_root();
    assert_eq!(result, "/custom/media");
}

#[test]
fn resolve_media_root_uses_base_dir() {
    let _lock = ENV_LOCK.blocking_lock();
    unsafe {
        std::env::remove_var("MEDIA_ROOT");
        std::env::set_var("BASE_DIR", "/var/www/app");
    }
    let result = resolve_media_root();
    unsafe { std::env::remove_var("BASE_DIR") };
    restore_media_root();
    assert_eq!(result, "/var/www/app/media");
}

#[test]
fn resolve_media_root_falls_back_to_cwd() {
    let _lock = ENV_LOCK.blocking_lock();
    unsafe {
        std::env::remove_var("MEDIA_ROOT");
        std::env::remove_var("BASE_DIR");
    }
    let result = resolve_media_root();
    restore_media_root();
    assert_eq!(result, format!("{}/media", current_dir_str()));
    assert!(
        std::path::Path::new(&result).is_absolute(),
        "fallback path should be absolute: {result}"
    );
}
