//! The language in use: the one of the request, else the one of the application.
use std::sync::atomic::{AtomicUsize, Ordering};

use super::{lang::Lang, loaded_languages::registry};

/// No language chosen yet: English until one is.
const UNSET: usize = usize::MAX;

static GLOBAL_LANG: AtomicUsize = AtomicUsize::new(UNSET);

tokio::task_local! {
    /// The language of the request being answered (see [`with_lang`]).
    static REQUEST_LANG: Lang;
}

/// Sets the language of the application: the one asked for comes before any
/// default (see [`set_default_lang`]).
pub fn set_lang(lang: Lang) {
    GLOBAL_LANG.store(lang.index(), Ordering::Relaxed);
}

/// Sets the language unless one was already chosen with [`set_lang`]: for a
/// default read from the environment, which must not undo a choice made in
/// the code.
pub fn set_default_lang(lang: Lang) {
    let _ = GLOBAL_LANG.compare_exchange(UNSET, lang.index(), Ordering::Relaxed, Ordering::Relaxed);
}

/// Whether a language was chosen, for the application or for the request being
/// answered: until then, messages are in English.
#[must_use]
pub fn is_lang_set() -> bool {
    current_index() != UNSET
}

/// Runs `work` in `lang`: inside it, [`current_lang`], [`t`] and [`tf`] answer
/// in that language, whatever the application's own. For one request: a task
/// spawned from `work` is another task, and is back to the application's.
pub async fn with_lang<F: Future>(lang: Lang, work: F) -> F::Output {
    REQUEST_LANG.scope(lang, work).await
}

/// Returns the language in use: the one of the request being answered (see
/// [`with_lang`]), else the application's (default: `En`). A language of the
/// project that is no longer loaded counts as English.
pub fn current_lang() -> Lang {
    let at = current_index();
    if at < registry().languages.len() {
        Lang::from_index(at)
    } else {
        Lang::En
    }
}

/// The place of the language in use among the ones loaded, as it was set: it
/// may no longer be one of them.
pub(super) fn current_index() -> usize {
    REQUEST_LANG
        .try_with(|lang| lang.index())
        .unwrap_or_else(|_| GLOBAL_LANG.load(Ordering::Relaxed))
}
