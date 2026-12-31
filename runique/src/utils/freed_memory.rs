//! Gives freed memory back to the system.
//!
//! What is dropped goes to the allocator, which keeps it for later: after a
//! burst of visitors, or a start that read every template, the process would
//! stay at its largest size for good. The allocator only returns it when asked
//! to.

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

/// Returns the freed memory on a thread of its own, so that no request waits
/// for it. To call once something large is dropped: a purge of the sessions, the
/// start of the application. A thread the system refuses leaves the memory to the allocator:
/// Tokio's blocking pool would panic there, in the middle of a purge. Outside
/// of a Tokio runtime nothing is done: there is no burst to recover from.
pub(crate) fn return_soon() {
    if tokio::runtime::Handle::try_current().is_ok() {
        let _ = std::thread::Builder::new().spawn(return_to_system);
    }
}
