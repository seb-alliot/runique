//! What `Pk` stands for in the project being read.
use std::cell::Cell;

use crate::ast::PkType;

thread_local! {
    static PROJECT_PK: Cell<Option<PkType>> = const { Cell::new(None) };
}

/// What `Pk` stands for: the type given by [`with_project_pk`] while it runs,
/// else the one of this build's features (`pk-uuid`, `pk-string`, `big-pk`, or `i32`).
pub fn pk_alias() -> PkType {
    if let Some(ty) = PROJECT_PK.with(Cell::get) {
        return ty;
    }
    #[cfg(feature = "pk-uuid")]
    {
        PkType::Uuid
    }
    #[cfg(all(feature = "pk-string", not(feature = "pk-uuid")))]
    {
        PkType::String
    }
    #[cfg(all(
        feature = "big-pk",
        not(any(feature = "pk-uuid", feature = "pk-string"))
    ))]
    {
        PkType::I64
    }
    #[cfg(not(any(feature = "big-pk", feature = "pk-uuid", feature = "pk-string")))]
    {
        PkType::I32
    }
}

/// Reads models with `Pk` standing for `ty`, for as long as `read` runs.
///
/// For a reader that isn't compiled with the project it reads: the `runique`
/// command serves every project with one build, so its own features say
/// nothing of the project's. A macro never calls this: it is compiled with
/// the project, and its features are the project's.
///
/// Only the thread that calls it sees `ty`, and the former value is back when
/// `read` returns, or panics.
pub fn with_project_pk<T>(ty: PkType, read: impl FnOnce() -> T) -> T {
    struct Restore(Option<PkType>);
    impl Drop for Restore {
        fn drop(&mut self) {
            PROJECT_PK.with(|pk| pk.set(self.0));
        }
    }
    let _restore = Restore(PROJECT_PK.with(|pk| pk.replace(Some(ty))));
    read()
}
