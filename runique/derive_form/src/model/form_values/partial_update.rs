//! `admin_partial_update`: a row changed on the submitted fields alone.
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;

use super::{
    field_value::field_from_partial,
    from_form::{columns_but_key, key_names},
};
use crate::model::{ast::*, entity::entity_struct::key_rust_type};

/// Builds an `ActiveModel` for partial updates: only fields present in `data` are `Set`,
/// absent fields stay `NotSet` so SeaORM skips them entirely (no overwrite).
pub fn generate_partial_update(model: &ModelInput) -> TokenStream2 {
    let key_names = key_names(model);
    let pk_set = match key_names.as_slice() {
        [pk_name] => quote! { let #pk_name = __id; },
        names => quote! { let (#(#names),*) = __id; },
    };

    let pk_type = key_rust_type(model);

    let field_assignments: Vec<TokenStream2> = columns_but_key(model)
        .filter_map(field_from_partial)
        .collect();

    quote! {
        /// Builds an `ActiveModel` for partial updates: only fields present in `data` are set.
        /// Fields absent from the map stay `NotSet`: SeaORM won't touch them.
        #[allow(clippy::needless_update)]
        pub fn admin_partial_update(
            __data: &::std::collections::HashMap<::std::string::String, ::std::string::String>,
            __id: #pk_type,
        ) -> ::std::result::Result<ActiveModel, ::runique::forms::FormDataError> {
            #pk_set
            ::std::result::Result::Ok(ActiveModel {
                #(#key_names: ::runique::sea_orm::ActiveValue::Unchanged(#key_names),)*
                #(#field_assignments)*
                ..::std::default::Default::default()
            })
        }
    }
}
