//! Gives the memory of purged sessions back to the system.
//!
//! Dropping a session hands its memory to the allocator, which keeps it for
//! later: after a burst of visitors the process would stay at the size of its
//! largest purge for good. The allocator only returns it when asked to.

/// Asks the allocator to return the memory it holds and no longer uses. It
/// walks its whole heap under its own locks: call it away from the requests
/// ([`return_soon`]). Does nothing where the allocator has no such call.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
fn return_to_system() {
    // Safety: `malloc_trim` takes no pointer and only releases pages glibc's
    // allocator holds free; it is safe to call from any thread at any time.
    unsafe {
        libc::malloc_trim(0);
    }
}

#[cfg(windows)]
fn return_to_system() {
    use std::ffi::c_void;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetProcessHeap() -> *mut c_void;
        fn HeapCompact(heap: *mut c_void, flags: u32) -> usize;
    }

    // Safety: the process heap, the one Rust allocates from, lives as long as
    // the process; `HeapCompact` merges its free blocks and decommits them
    // under the heap's own lock.
    unsafe {
        let heap = GetProcessHeap();
        if !heap.is_null() {
            HeapCompact(heap, 0);
        }
    }
}

#[cfg(not(any(all(target_os = "linux", target_env = "gnu"), windows)))]
fn return_to_system() {}

/// Returns the freed memory on a blocking thread, so that no request waits
/// for it. Outside of a Tokio runtime nothing is done: there is no burst to
/// recover from.
pub(super) fn return_soon() {
    if let Ok(runtime) = tokio::runtime::Handle::try_current() {
        runtime.spawn_blocking(return_to_system);
    }
}
