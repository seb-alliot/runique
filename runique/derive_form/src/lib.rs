use crate::{crate_language::tracked, extend_table::extend_output::extend_output};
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

mod crate_language;
pub(crate) mod extend_table;
mod model;
mod schema_form;

/// Derives a validated HTML form bound to a SeaORM entity schema.
///
/// # Required attribute
///
/// `schema = path::to::entity`: the SeaORM entity module (e.g. `crate::entities::contact`).
/// The macro reads the entity's column list to generate field accessors and validation.
///
/// # Optional attributes
///
/// - `fields = [field1, field2, ...]`: include only these fields (allowlist)
/// - `exclude = [field1, field2, ...]`: exclude these fields (denylist)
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

/// Declares a framework table extension, used by `makemigrations` to generate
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
