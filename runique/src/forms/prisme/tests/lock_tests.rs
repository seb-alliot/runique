use std::time::{Duration, SystemTime};

use super::*;
use uuid::Uuid;

fn root(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rq_{tag}_{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn staging(root: &Path) -> PathBuf {
    let dir = root.join(format!(".staging-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_free_directory_takes_the_try_lock_and_a_held_one_refuses_it() {
    let root = root("try_lock");
    let dir = staging(&root);
    let first = open_staging_lock(&dir).unwrap();
    let second = open_staging_lock(&dir).unwrap();
    assert!(try_lock_exclusive(&first), "nobody holds it");
    assert!(!try_lock_exclusive(&second), "the first handle holds it");
    drop(first);
    assert!(
        try_lock_exclusive(&second),
        "closing the handle releases it"
    );
    drop(second);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn lock_exclusive_holds_the_directory_until_its_handle_closes() {
    let root = root("lock_ex");
    let dir = staging(&root);
    let holder = open_staging_lock(&dir).unwrap();
    lock_exclusive(&holder).expect("a free directory is locked");
    let probe = open_staging_lock(&dir).unwrap();
    assert!(!try_lock_exclusive(&probe), "locked by the holder");
    drop(holder);
    assert!(
        try_lock_exclusive(&probe),
        "released when the holder closed"
    );
    drop(probe);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_lock_left_by_an_earlier_handle_opens_again() {
    let root = root("reopen");
    let dir = staging(&root);
    drop(open_staging_lock(&dir).unwrap());
    let again = open_staging_lock(&dir).expect("the lock object exists already");
    assert!(try_lock_exclusive(&again));
    drop(again);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn lock_dir_locks_a_real_directory_until_the_lease_drops() {
    let root = root("lease_lock");
    let dir = staging(&root);
    let mut lease = Lease::claim(dir.clone());
    lease.lock_dir().expect("a real directory is locked");
    assert!(lease._lock.is_some());
    lease.lock_dir().expect("locking twice is harmless");
    let probe = open_staging_lock(&dir).unwrap();
    assert!(!try_lock_exclusive(&probe), "held by the lease");
    drop(lease);
    assert!(try_lock_exclusive(&probe), "released with the lease");
    assert!(
        dir.exists(),
        "a lease nobody discarded leaves the directory"
    );
    drop(probe);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn lock_dir_leaves_what_is_not_a_real_directory_unlocked() {
    let root = root("lease_other");
    let file = root.join(".staging-file");
    std::fs::write(&file, b"x").unwrap();
    let mut lease = Lease::claim(file);
    assert!(lease.lock_dir().is_ok());
    assert!(lease._lock.is_none(), "a file is not locked");

    let mut missing = Lease::claim(root.join(".staging-missing"));
    assert!(missing.lock_dir().is_err(), "nothing to read");
    assert!(missing._lock.is_none());

    #[cfg(unix)]
    {
        let target = staging(&root);
        let link = root.join(".staging-link");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let mut lease = Lease::claim(link);
        assert!(lease.lock_dir().is_ok());
        assert!(lease._lock.is_none(), "a link is not opened");
        let probe = open_staging_lock(&target).unwrap();
        assert!(
            try_lock_exclusive(&probe),
            "its target is not locked either"
        );
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_discarded_lease_removes_its_directory_and_a_dropped_one_leaves_it() {
    let root = root("lease_discard");

    let kept = staging(&root);
    std::fs::write(kept.join("a.bin"), b"x").unwrap();
    let lease = Lease::claim(kept.clone());
    assert!(with_live(|live| live.contains(&kept)), "reserved");
    drop(lease);
    assert!(!with_live(|live| live.contains(&kept)), "released");
    assert!(kept.join("a.bin").exists(), "dropped, not discarded");

    let gone = staging(&root);
    std::fs::write(gone.join("a.bin"), b"x").unwrap();
    Lease::claim(gone.clone()).discard();
    assert!(!gone.exists(), "discarded");

    let other = root.join("not-staging");
    std::fs::create_dir_all(&other).unwrap();
    Lease::claim(other.clone()).discard();
    assert!(other.exists(), "only a staging name is ever removed");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn only_a_real_staging_directory_is_removed() {
    let root = root("remove");
    let real = staging(&root);
    std::fs::write(real.join("a.bin"), b"x").unwrap();
    remove_staging_dir(&real);
    assert!(!real.exists(), "a real staging directory goes, content too");

    let other = root.join("kept");
    std::fs::create_dir_all(&other).unwrap();
    remove_staging_dir(&other);
    assert!(other.exists(), "another name stays");

    let file = root.join(".staging-file");
    std::fs::write(&file, b"x").unwrap();
    remove_staging_dir(&file);
    assert!(file.exists(), "a file under that name stays");

    remove_staging_dir(&root.join(".staging-missing"));

    #[cfg(unix)]
    {
        let secret = root.join("secret");
        std::fs::create_dir_all(&secret).unwrap();
        std::fs::write(secret.join("k.txt"), b"k").unwrap();
        let link = root.join(".staging-link");
        std::os::unix::fs::symlink(&secret, &link).unwrap();
        remove_staging_dir(&link);
        assert!(secret.join("k.txt").exists(), "the target stays");
        assert!(link.symlink_metadata().is_ok(), "the link stays");
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[tokio::test]
async fn a_directory_another_holder_has_locked_survives_the_sweep() {
    let root = root("sweep_lock");
    let dir = staging(&root);
    let holder = open_staging_lock(&dir).unwrap();
    lock_exclusive(&holder).unwrap();
    sweep_stale_staging(&root).await;
    assert!(dir.exists(), "a live process holds it");
    drop(holder);
    sweep_stale_staging(&root).await;
    assert!(!dir.exists(), "nobody holds it any more");
    let _ = std::fs::remove_dir_all(&root);
}

#[tokio::test]
async fn a_file_wearing_a_staging_name_is_not_swept() {
    let root = root("sweep_file");
    let file = root.join(".staging-file");
    std::fs::write(&file, b"x").unwrap();
    sweep_stale_staging(&root).await;
    assert!(file.exists());
    let _ = std::fs::remove_dir_all(&root);
}

#[tokio::test]
async fn a_staged_file_counts_as_recent_for_an_hour() {
    let root = root("recent");
    let dir = staging(&root);
    let file = dir.join("a.bin");
    std::fs::write(&file, b"x").unwrap();
    let age = |secs: u64| {
        std::fs::OpenOptions::new()
            .write(true)
            .open(&file)
            .unwrap()
            .set_modified(SystemTime::now() - Duration::from_secs(secs))
            .unwrap();
    };

    age(0);
    assert!(has_recent_staged_file(&dir).await, "just written");
    age(3540);
    assert!(
        has_recent_staged_file(&dir).await,
        "a minute inside the hour"
    );
    age(3660);
    assert!(
        !has_recent_staged_file(&dir).await,
        "a minute past the hour"
    );
    age(7200);
    assert!(!has_recent_staged_file(&dir).await);

    std::fs::write(dir.join(".lock"), b"").unwrap();
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    assert!(
        !has_recent_staged_file(&dir).await,
        "the lock file and a folder are not uploads"
    );
    let _ = std::fs::remove_dir_all(&root);
}
