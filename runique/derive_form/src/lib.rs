use proc_macro::TokenStream;
use runique_i18n::keys::crates::derive_form::error;

// Same guards as `runique` (forwarded features) — see runique/src/lib.rs
// for the cfg(doc) / `all-databases` exemptions.
#[cfg(all(
    not(doc),
    not(feature = "all-databases"),
    feature = "postgres",
    feature = "mysql"
))]
compile_error!("features `postgres` and `mysql` are mutually exclusive");
#[cfg(all(
    not(doc),
    not(feature = "all-databases"),
    feature = "postgres",
    feature = "sqlite"
))]
compile_error!("features `postgres` and `sqlite` are mutually exclusive");
#[cfg(all(
    not(doc),
    not(feature = "all-databases"),
    feature = "mysql",
    feature = "sqlite"
))]
compile_error!("features `mysql` and `sqlite` are mutually exclusive");

mod extend_schema;
mod model;
mod registry;
mod schema_form;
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
fn tracked(macro_output: impl FnOnce() -> TokenStream) -> TokenStream {
    let tracked = machine_language();
    let output = proc_macro2::TokenStream::from(macro_output());
    quote::quote! { #tracked #output }.into()
}

/// Derives a validated HTML form bound to a SeaORM entity schema.
///
/// # Required attribute
///
/// `schema = path::to::entity` — the SeaORM entity module (e.g. `crate::entities::contact`).
/// The macro reads the entity's column list to generate field accessors and validation.
///
/// # Optional attributes
///
/// - `fields = [field1, field2, ...]` — include only these fields (allowlist)
/// - `exclude = [field1, field2, ...]` — exclude these fields (denylist)
///
/// # Example
///
/// ```rust,ignore
/// #[form(schema = crate::entities::contact, fields = [email, message])]
/// pub struct ContactForm;
/// impl RuniqueForm for ContactForm {}
/// ```
///
/// The struct must be a unit struct (`pub struct Foo;`). The macro generates
/// a `pub form: Forms` field and implements `FormAccess` and `ModelForm`.
///
/// # Field types available in templates
///
/// `TextField`, `DecimalField`, `IntField`, `BoolField`, `DateTimeField`,
/// `FileField`, `ChoiceField`, `FkField`, `TextAreaField`
#[proc_macro_attribute]
pub fn form(attr: TokenStream, item: TokenStream) -> TokenStream {
    tracked(|| {
        if attr.is_empty() {
            let msg = runique_dsl::message::say(error::FORM_REQUIRES_SCHEMA, &[]);
            return quote::quote! { compile_error!(#msg); }.into();
        }
        schema_form::model_schema(attr, item)
    })
}

#[proc_macro]
pub fn model(input: TokenStream) -> TokenStream {
    tracked(|| model::model_impl(input))
}

/// Declares a framework table extension — used by `makemigrations` to generate
/// the corresponding `ALTER TABLE ADD COLUMN` statements. Has no effect at compile time.
///
/// # Example
///
/// ```rust,ignore
/// extend! {
///     table: "eihwaz_users",
///     fields: {
///         avatar: image [upload_to: "avatars/"],
///         bio: textarea,
///         website: url [required],
///     }
/// }
/// ```
#[proc_macro]
pub fn extend(input: TokenStream) -> TokenStream {
    tracked(|| extend_output(input))
}

fn extend_output(input: TokenStream) -> TokenStream {
    // The framework tables an admin form can be generated for: a single `id`
    // primary key and columns a form can write.
    const FRAMEWORK_TABLES: &[&str] = &["eihwaz_users", "eihwaz_groupes"];

    let dsl = match syn::parse::<extend_schema::ExtendDsl>(input) {
        Ok(d) => d,
        Err(e) => return e.to_compile_error().into(),
    };

    if !FRAMEWORK_TABLES.contains(&dsl.table.as_str()) {
        let tables_list = FRAMEWORK_TABLES.join(", ");
        let msg =
            runique_dsl::message::say(error::EXTEND_UNKNOWN_TABLE, &[&dsl.table, &tables_list]);
        return quote::quote! { compile_error!(#msg); }.into();
    }

    let schema = extend_schema::generate_schema_fn(&dsl);
    let entity = extend_schema::generate_entity(&dsl);
    quote::quote! {
        #schema
        #entity
    }
    .into()
}
