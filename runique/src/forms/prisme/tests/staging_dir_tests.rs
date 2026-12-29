#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::sync::Arc;

use super::{Lease, StagingDir, sweep_stale_staging};

fn request_dir(path: std::path::PathBuf) -> Arc<StagingDir> {
    let mut lease = Lease::claim(path);
    let _ = lease.lock_dir();
    Arc::new(StagingDir::from_lease(lease))
}

#[test]
fn dropping_the_guard_removes_the_staging_directory_and_nothing_else() {
    let root = std::env::temp_dir().join(format!("rq_hold_{}", uuid::Uuid::new_v4()));
    let staging = root.join(format!(".staging-{}", uuid::Uuid::new_v4()));
    let kept = root.join(format!("kept-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&staging).unwrap();
    std::fs::create_dir_all(&kept).unwrap();
    std::fs::write(staging.join("a.txt"), b"x").unwrap();
    std::fs::write(kept.join("b.txt"), b"y").unwrap();
    let hold = request_dir(staging.clone());
    let cloned = std::sync::Arc::clone(&hold);
    drop(hold);
    assert!(
        staging.join("a.txt").exists(),
        "a copied request still owns the directory"
    );
    drop(cloned);
    {
        let _kept = request_dir(kept.clone());
    }
    assert!(!staging.exists(), "the request's directory is gone");
    assert!(kept.join("b.txt").exists(), "another directory stays");
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn a_symlink_wearing_a_staging_name_is_not_removed() {
    let root = std::env::temp_dir().join(format!("rq_link_{}", uuid::Uuid::new_v4()));
    let secret = root.join("secret");
    std::fs::create_dir_all(&secret).unwrap();
    std::fs::write(secret.join("k.txt"), b"k").unwrap();
    let link = root.join(format!(".staging-{}", uuid::Uuid::new_v4()));
    symlink(&secret, &link).unwrap();
    {
        let _guard = request_dir(link);
    }
    assert!(secret.join("k.txt").exists(), "the target stays");
    let _ = std::fs::remove_dir_all(&root);
}

#[tokio::test]
async fn a_directory_this_process_holds_survives_the_sweep() {
    let root = std::env::temp_dir().join(format!("rq_live_{}", uuid::Uuid::new_v4()));
    let staging = root.join(format!(".staging-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&staging).unwrap();
    std::fs::write(staging.join("a.txt"), b"x").unwrap();
    let hold = request_dir(staging.clone());
    sweep_stale_staging(&root).await;
    assert!(
        staging.join("a.txt").exists(),
        "the upload is still arriving"
    );
    drop(hold);
    assert!(!staging.exists(), "the request ended");
    let _ = std::fs::remove_dir_all(&root);
}

#[tokio::test]
async fn a_stale_directory_no_process_holds_is_removed() {
    let root = std::env::temp_dir().join(format!("rq_dead_{}", uuid::Uuid::new_v4()));
    let staging = root.join(format!(".staging-{}", uuid::Uuid::new_v4()));
    let kept = root.join("kept");
    std::fs::create_dir_all(&staging).unwrap();
    std::fs::create_dir_all(&kept).unwrap();
    let staged_file = staging.join("a.txt");
    std::fs::write(&staged_file, b"x").unwrap();
    std::fs::File::options()
        .write(true)
        .open(&staged_file)
        .unwrap()
        .set_times(std::fs::FileTimes::new().set_modified(std::time::UNIX_EPOCH))
        .unwrap();
    sweep_stale_staging(&root).await;
    assert!(!staging.exists(), "a dead process left this");
    assert!(kept.exists(), "anything else stays");
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[tokio::test]
async fn a_symlink_is_not_swept() {
    let root = std::env::temp_dir().join(format!("rq_sweep_link_{}", uuid::Uuid::new_v4()));
    let secret = root.join("secret");
    std::fs::create_dir_all(&secret).unwrap();
    std::fs::write(secret.join("k.txt"), b"k").unwrap();
    let link = root.join(format!(".staging-{}", uuid::Uuid::new_v4()));
    symlink(&secret, &link).unwrap();
    sweep_stale_staging(&root).await;
    assert!(secret.join("k.txt").exists(), "the target stays");
    let _ = std::fs::remove_dir_all(&root);
}
