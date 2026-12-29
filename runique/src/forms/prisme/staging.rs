//! The staging directory of an upload: its lock, its removal, and the sweep of the
//! ones a stopped process left behind.
use std::{
    collections::HashSet,
    fs::File,
    io::Error,
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex},
    time::Duration,
};

use tracing::warn;

/// Directories this process is still uploading into. A sweep skips them, however
/// old they are: a slow body must not lose its folder to the next request.
/// The set dies with the process, so a directory left by a dead process is not
/// in it and the next multipart removes that directory.
static LIVE_STAGING: LazyLock<Mutex<HashSet<PathBuf>>> =
    LazyLock::new(|| Mutex::new(HashSet::new()));

const DIRECT_UPLOAD_GRACE_PERIOD: Duration = Duration::from_secs(60 * 60);

fn with_live<T>(f: impl FnOnce(&mut HashSet<PathBuf>) -> T) -> T {
    let mut guard = LIVE_STAGING
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    f(&mut guard)
}

/// Owns one `.staging-*` directory from the moment it is reserved until the
/// request drops it. `delete_on_drop` is set only once the request holds it:
/// a parser that merely returns the paths leaves the directory for that holder.
pub(crate) struct Lease {
    path: PathBuf,
    /// Exclusive lock, held for the life of this lease. On Unix this is the
    /// directory itself (`flock`). On Windows it is the `.lock` file inside it
    /// (`LockFileEx`): a directory has no byte range to lock. Another process's
    /// sweep fails to take it and leaves the directory alone. The kernel drops
    /// the lock when this process dies, or when this handle closes.
    _lock: Option<File>,
    delete_on_drop: bool,
}

impl Lease {
    /// Reserves `path` before the directory exists, so a sweep cannot see it
    /// unclaimed.
    pub(crate) fn claim(path: PathBuf) -> Self {
        with_live(|live| {
            live.insert(path.clone());
        });
        Self {
            path,
            _lock: None,
            delete_on_drop: false,
        }
    }

    pub(super) fn path(&self) -> &Path {
        &self.path
    }

    /// Locks the real directory. A symlink is not opened: locking it would lock
    /// the folder it points at. On Windows the lock is the `.lock` file inside
    /// the directory, and that name is not followed either.
    pub(crate) fn lock_dir(&mut self) -> std::io::Result<()> {
        if self._lock.is_some() {
            return Ok(());
        }
        let meta = std::fs::symlink_metadata(&self.path)?;
        if !meta.is_dir() || meta.file_type().is_symlink() {
            return Ok(());
        }
        let file = open_staging_lock(&self.path)?;
        lock_exclusive(&file)?;
        self._lock = Some(file);
        Ok(())
    }

    /// The request is over, whatever its result: the directory goes with the lease.
    pub(super) fn discard(mut self) {
        self.delete_on_drop = true;
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        with_live(|live| {
            live.remove(&self.path);
        });
        // Close the handle before removing the directory. On Windows the lock
        // file lives inside it, and an open file there makes `remove_dir_all`
        // fail. Closing also releases the kernel lock.
        self._lock.take();
        if self.delete_on_drop {
            remove_staging_dir(&self.path);
        }
    }
}

/// The `.staging-*` directory one request created. The last clone removes it,
/// and only it: the name has to be the directory `parse_multipart` made, and a
/// symlink is left untouched so the removal can't be pointed at another folder.
/// Published files have already been linked out of staging by the form save.
pub(crate) struct StagingDir {
    lease: Lease,
}

impl StagingDir {
    pub(crate) fn from_lease(mut lease: Lease) -> Self {
        lease.delete_on_drop = true;
        Self { lease }
    }
}

impl Drop for StagingDir {
    fn drop(&mut self) {
        // The request is finished. `Lease` removes the directory as it drops.
        self.lease.delete_on_drop = true;
    }
}

/// Removes a real `.staging-*` directory. A symlink under that name is left
/// in place so the removal cannot be aimed at the folder it points at.
fn remove_staging_dir(path: &Path) {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return;
    };
    if !name.starts_with(".staging-") {
        return;
    }
    // `symlink_metadata` does not follow a link.
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return;
    };
    if !meta.is_dir() || meta.file_type().is_symlink() {
        return;
    }
    if let Err(e) = std::fs::remove_dir_all(path) {
        warn!(
            dir = %path.display(),
            error = %e,
            "{}", crate::translation::t(runique_i18n::keys::framework::forms::log::STAGED_UPLOAD_DIRECTORY_NOT_REMOVED));
    }
}

/// Opens the object both sides lock. Unix locks the directory. Windows locks
/// `.lock` inside it, creating that file when it is absent. A symlink at that
/// name is refused: opening it would lock whatever it points at.
fn open_staging_lock(dir: &Path) -> std::io::Result<File> {
    #[cfg(unix)]
    {
        File::open(dir)
    }
    #[cfg(windows)]
    {
        let path = dir.join(".lock");
        match std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => Ok(file),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                open_existing_lock(&path)
            }
            Err(error) => Err(error),
        }
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = dir;
        compile_error!("staging directory locks are implemented for Unix and Windows");
    }
}

#[cfg(windows)]
fn open_existing_lock(path: &Path) -> std::io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    // `FILE_FLAG_OPEN_REPARSE_POINT`: the handle is the directory entry itself,
    // not the target of a symlink planted under the name `.lock`.
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    if std::fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink()) {
        return Err(Error::new(
            std::io::ErrorKind::AlreadyExists,
            crate::translation::t(
                runique_i18n::keys::framework::forms::error::STAGING_LOCK_SYMLINK,
            )
            .into_owned(),
        ));
    }
    Ok(file)
}

#[cfg(unix)]
fn lock_exclusive(file: &File) -> std::io::Result<()> {
    use std::os::unix::io::AsRawFd;
    // Safety: `file` is an open descriptor. `LOCK_EX` blocks until this process
    // is the only holder; the kernel releases it when the descriptor closes.
    let rc = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) };
    if rc == 0 {
        Ok(())
    } else {
        Err(Error::last_os_error())
    }
}

#[cfg(windows)]
fn lock_exclusive(file: &File) -> std::io::Result<()> {
    lock_file(file, LOCKFILE_EXCLUSIVE_LOCK)
}

/// `false` when another live process already holds the directory.
#[cfg(unix)]
fn try_lock_exclusive(file: &File) -> bool {
    use std::os::unix::io::AsRawFd;
    // Safety: same descriptor rules as `lock_exclusive`. `LOCK_NB` returns at once.
    unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) == 0 }
}

#[cfg(windows)]
fn try_lock_exclusive(file: &File) -> bool {
    lock_file(file, LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY).is_ok()
}

#[cfg(windows)]
const LOCKFILE_FAIL_IMMEDIATELY: u32 = 0x0000_0001;
#[cfg(windows)]
const LOCKFILE_EXCLUSIVE_LOCK: u32 = 0x0000_0002;

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn LockFileEx(
        file: *mut std::ffi::c_void,
        flags: u32,
        reserved: u32,
        bytes_low: u32,
        bytes_high: u32,
        overlapped: *mut std::ffi::c_void,
    ) -> i32;
}

#[cfg(windows)]
fn lock_file(file: &File, flags: u32) -> std::io::Result<()> {
    use std::os::windows::io::AsRawHandle;
    // Synchronous handle: a zeroed `OVERLAPPED` locks from offset 0. One byte is
    // enough, provided every caller locks that same byte. The buffer is larger
    // than `OVERLAPPED` on both 32-bit and 64-bit so the stack slot stays valid
    // for the call.
    let mut overlapped = [0u64; 4];
    // Safety: `file` is an open handle. `overlapped` is live and aligned for the
    // duration of the call. The kernel releases the lock when the handle closes.
    let rc = unsafe {
        LockFileEx(
            file.as_raw_handle(),
            flags,
            0,
            1,
            0,
            overlapped.as_mut_ptr().cast(),
        )
    };
    if rc != 0 {
        Ok(())
    } else {
        Err(Error::last_os_error())
    }
}

/// Removes abandoned `.staging-*` directories. Active leases are protected by
/// their lock; direct parser callers keep recent files for a bounded grace
/// period. A symlink is not followed.
pub(super) async fn sweep_stale_staging(upload_dir: &Path) {
    let mut entries = match tokio::fs::read_dir(upload_dir).await {
        Ok(e) => e,
        Err(_) => return, // upload_dir not created yet: nothing to purge
    };
    loop {
        let entry = match entries.next_entry().await {
            Ok(Some(e)) => e,
            Ok(None) => break,
            Err(err) => {
                warn!(dir = %upload_dir.display(), error = %err, "staging sweep: read_dir failed");
                break;
            }
        };
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if !name.starts_with(".staging-") {
            continue;
        }
        let path = entry.path();
        if with_live(|live| live.contains(&path)) {
            continue;
        }
        let Ok(meta) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.is_dir() || meta.file_type().is_symlink() {
            continue;
        }
        let Ok(file) = open_staging_lock(&path) else {
            continue;
        };
        if !try_lock_exclusive(&file) {
            continue;
        }
        // Reserved while we waited for the lock.
        if with_live(|live| live.contains(&path)) {
            continue;
        }
        if has_recent_staged_file(&path).await {
            continue;
        }
        // The handle has to close before the directory goes. On Windows it is
        // `.lock`, which sits inside the directory.
        drop(file);
        if let Err(err) = tokio::fs::remove_dir_all(&path).await {
            warn!(dir = %path.display(), error = %err, "staging sweep: remove failed");
        }
    }
}

async fn has_recent_staged_file(dir: &Path) -> bool {
    let mut entries = match tokio::fs::read_dir(dir).await {
        Ok(entries) => entries,
        Err(_) => return true,
    };
    loop {
        let entry = match entries.next_entry().await {
            Ok(Some(entry)) => entry,
            Ok(None) => return false,
            Err(_) => return true,
        };
        if entry.file_name() == ".lock" {
            continue;
        }
        let Ok(file_type) = entry.file_type().await else {
            return true;
        };
        if !file_type.is_file() {
            continue;
        }
        let Ok(metadata) = entry.metadata().await else {
            return true;
        };
        match metadata.modified() {
            Ok(modified)
                if modified
                    .elapsed()
                    .is_ok_and(|age| age < DIRECT_UPLOAD_GRACE_PERIOD) =>
            {
                return true;
            }
            Ok(_) => {}
            Err(_) => return true,
        }
    }
}

#[cfg(test)]
#[path = "tests/staging_tests.rs"]
mod staging_tests;

#[cfg(test)]
#[path = "tests/staging_dir_tests.rs"]
mod staging_dir_tests;

/// The staging directory's lock, and what holds or removes it. The tests that
/// open two handles on one directory work on both systems: Unix locks the
/// directory, Windows the `.lock` file inside it.
#[cfg(test)]
#[path = "tests/lock_tests.rs"]
mod lock_tests;
