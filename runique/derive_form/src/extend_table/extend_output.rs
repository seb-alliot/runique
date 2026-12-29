//! What `extend!{}` generates, and the tables it accepts.
use proc_macro::TokenStream;
use runique_dsl::extend::ExtendDsl;
use runique_i18n::keys::crates::derive_form::error;

use crate::extend_table::extended_entity::{generate_entity, generate_schema_fn};

// The framework tables an admin form can be generated for: a single `id`
// primary key and columns a form can write.
pub(crate) const FRAMEWORK_TABLES: &[&str] = &["eihwaz_users", "eihwaz_groupes"];

pub(crate) fn extend_output(input: TokenStream) -> TokenStream {
    let dsl = match syn::parse::<ExtendDsl>(input) {
        Ok(d) => d,
        Err(e) => return e.to_compile_error().into(),
    };

    if !FRAMEWORK_TABLES.contains(&dsl.table.as_str()) {
        let tables_list = FRAMEWORK_TABLES.join(", ");
        let msg =
            runique_dsl::message::say(error::EXTEND_UNKNOWN_TABLE, &[&dsl.table, &tables_list]);
        return quote::quote! { compile_error!(#msg); }.into();
    }

    let schema = generate_schema_fn(&dsl);
    let entity = generate_entity(&dsl);
    quote::quote! {
        #schema
        #entity
    }
    .into()
}
