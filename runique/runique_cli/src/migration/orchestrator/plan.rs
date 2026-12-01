/// A fully-computed migration plan: everything to create/write/register, no side effects.
/// Built before any IO so the destructive guard and a single atomic commit can run on it.
#[derive(Default)]
pub(crate) struct Plan {
    /// (path, content) files to write
    pub(crate) files: Vec<(String, String)>,
    /// migration modules to register in `lib.rs`, in order
    pub(crate) lib_modules: Vec<String>,
    /// waiting migrations this run replaces: their file is removed and their
    /// module taken out of `lib.rs`
    pub(crate) dropped_modules: Vec<String>,
}
