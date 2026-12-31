//! Keeps the memory of the process small where Linux makes it larger.
//!
//! With `transparent_hugepage` at `always`, the kernel gathers memory into
//! pages of 2 MiB, and fills again the holes left by what
//! [`freed_memory`](super::freed_memory) gave back: a site at rest climbs back
//! to its largest size.
use crate::config::env::env_flag;

/// Refuses these pages for the whole process when the `.env` says
/// `RUNIQUE_DISABLE_HUGE_PAGES=true`; without it, the system decides. To call
/// before the templates are read: pages already gathered stay so. The
/// processes started afterwards inherit it. Does nothing outside Linux.
pub(crate) fn refuse_if_asked() {
    if env_flag("RUNIQUE_DISABLE_HUGE_PAGES", false) {
        refuse();
    }
}

#[cfg(target_os = "linux")]
fn refuse() {
    const YES: libc::c_ulong = 1;
    const UNUSED: libc::c_ulong = 0;

    // Safety: `PR_SET_THP_DISABLE` takes no pointer and only sets a flag of
    // the process. A kernel that doesn't know it answers an error and changes
    // nothing: the memory is larger, the site works the same.
    unsafe {
        libc::prctl(libc::PR_SET_THP_DISABLE, YES, UNUSED, UNUSED, UNUSED);
    }
}

#[cfg(not(target_os = "linux"))]
fn refuse() {}
