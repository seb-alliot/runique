//! `{Model}ModelForm`: the form built from the model's declared fields.
use proc_macro2::{Ident, TokenStream as TokenStream2};
use quote::quote;

use super::form_field::generate_form_field_decl;
use crate::model::ast::*;

/// Generates `{ModelName}ModelForm`, the form registering each declared field.
pub fn generate_admin_form(model: &ModelInput) -> TokenStream2 {
    let model_name = &model.name;
    let form_name = quote::format_ident!("{}ModelForm", model_name);

    let field_registrations: Vec<TokenStream2> = model
        .form_fields
        .iter()
        .chain(&model.lists)
        .map(|ff| generate_form_field_decl(ff, &model.enums))
        .collect();

    // The key of the row this one belongs to: asked for like a column.
    let own_key = model.pk.one().filter(|_| model.key_is_given()).map(|pk| {
        let key = FormFieldDecl {
            name: pk.name.clone(),
            field_type: match pk.ty {
                PkType::I32 => FormFieldType::Int,
                PkType::I64 => FormFieldType::Bigint,
                PkType::Uuid => FormFieldType::Uuid,
                PkType::String => FormFieldType::Text,
            },
            attrs: vec![FormFieldAttr::Required],
        };
        let field = generate_form_field_decl(&key, &model.enums);
        let name = pk.name.to_string();
        quote! {
            #field
            form.given_key(#name);
        }
    });
    // Those of a key of several are among the fields already.
    let key_fields = model.pk.several().iter().map(|name| name.to_string());

    generate_form(
        &form_name,
        &quote! {
            #own_key
            #(#field_registrations)*
            #(form.given_key(#key_fields);)*
        },
    )
}

/// The form `form_name` of the module's `Entity`, for `model!{}` and
/// `extend!{}`: `registrations` puts its fields on `form`.
pub(crate) fn generate_form(form_name: &Ident, registrations: &TokenStream2) -> TokenStream2 {
    quote! {
        /// The model's form, always available as `{module}::Form`
        /// (`ModelMeta::Form`).
        pub type Form = #form_name;

        /// Form auto-generated from the model: the columns a form may write,
        /// so no auto_now/auto_now_update field.
        #[derive(::runique::serde::Serialize, Debug, Clone)]
        #[serde(crate = "::runique::serde")]
        pub struct #form_name {
            pub form: ::runique::forms::Forms,
        }

        impl ::runique::forms::traits::runique_form::FormAccess for #form_name {
            fn register_fields(form: &mut ::runique::forms::Forms) {
                #registrations
            }

            fn from_form(form: ::runique::forms::Forms) -> Self {
                Self { form }
            }

            fn forms(&self) -> &::runique::forms::Forms {
                &self.form
            }

            fn forms_mut(&mut self) -> &mut ::runique::forms::Forms {
                &mut self.form
            }
        }

        impl ::runique::forms::traits::runique_form::RuniqueForm for #form_name {}
        impl ::runique::forms::FormEntity for #form_name {
            type Entity = Entity;
        }

    }
}
