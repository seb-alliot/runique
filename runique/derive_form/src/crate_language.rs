//! The language of the errors of the macros.
use proc_macro::TokenStream;

#[cfg(test)]
#[path = "tests/crate_language.rs"]
mod tests;

/// The language of the macros' errors: the one of the crate being compiled
/// (`CARGO_MANIFEST_DIR`, never the workspace's, see [`crate_language`]),
/// then the `LANG` of the environment. Neither set, or a language nobody
/// has: English.
///
/// Gives back, for the first macro of a compilation only, an `include_bytes!`
/// of every file read: cargo does not know a macro read a file, and would not
/// compile again when it changes. The constant is never used, so nothing of
/// the `.env` reaches the program.
fn machine_language() -> proc_macro2::TokenStream {
    use runique_i18n::{Lang, set_default_lang};
    static ONCE: std::sync::Once = std::sync::Once::new();
    let mut tracked = proc_macro2::TokenStream::new();
    ONCE.call_once(|| {
        let Some(root) = std::env::var_os("CARGO_MANIFEST_DIR") else {
            return;
        };
        let (lang, read) = crate_language(std::path::Path::new(&root));
        if let Some(lang) = lang.or_else(Lang::from_env) {
            set_default_lang(lang);
        }
        for file in read {
            if let Some(path) = file.to_str() {
                tracked.extend(quote::quote! { const _: &[u8] = include_bytes!(#path); });
            }
        }
    });
    tracked
}

/// What the crate at `root` says of its language: the `LANG` of its own
/// `.env` (then `LC_ALL`, `LC_MESSAGES`), among Runique's languages and those
/// of its `locales/`, and every file read for it.
fn crate_language(root: &std::path::Path) -> (Option<runique_i18n::Lang>, Vec<std::path::PathBuf>) {
    use runique_i18n::{Lang, load_project, project_dir};
    // The crate's languages first: `Lang::from` must know them.
    let mut read: Vec<std::path::PathBuf> = load_project(&root.join(project_dir()))
        .map(|report| report.languages.into_iter().flat_map(|l| l.files).collect())
        .unwrap_or_default();
    // Read at its own path: searching up the folders would find the
    // workspace's `.env` for a crate that has none.
    let env_file = root.join(".env");
    let vars: Vec<(String, String)> = dotenvy::from_path_iter(&env_file)
        .map(|vars| vars.filter_map(Result::ok).collect())
        .unwrap_or_default();
    let lang = ["LANG", "LC_ALL", "LC_MESSAGES"]
        .iter()
        .find_map(|key| vars.iter().find(|(name, _)| name == key))
        .map(|(_, value)| Lang::from(value.as_str()));
    if env_file.is_file() {
        read.push(env_file);
    }
    (lang, read)
}

/// The output of a macro, behind the files [`machine_language`] tracks. The
/// macro runs after the language is set: its errors are written in it.
pub(super) fn tracked(macro_output: impl FnOnce() -> TokenStream) -> TokenStream {
    let tracked = machine_language();
    let output = proc_macro2::TokenStream::from(macro_output());
    quote::quote! { #tracked #output }.into()
}
