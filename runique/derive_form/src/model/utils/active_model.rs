use proc_macro2::TokenStream as TokenStream2;
use quote::quote;

use crate::model::ast::{FieldDef, FieldOption, FieldType, ModelInput, PkDef, PkType};

// ── ActiveModel ───────────────────────────────────────────────
/// The value Runique gives the key of a row inserted without one: a UUID, or
/// its text for a `Pk` that is a `String`. `None` when the database counts the
/// key, and for a key written `String`, which only the row's author knows.
pub fn generated_key(pk: &PkDef) -> Option<TokenStream2> {
    match pk.ty {
        PkType::Uuid => Some(quote! { ::runique::uuid::Uuid::now_v7() }),
        PkType::String if pk.is_alias => {
            Some(quote! { ::runique::uuid::Uuid::now_v7().to_string() })
        }
        PkType::I32 | PkType::I64 | PkType::String => None,
    }
}

/// The ActiveModel side of a model: its `ActiveModelBehavior` (the primary key
/// filled in, or refused when missing) and `impl_objects!` on its `Entity`.
pub fn generate_active_model(model: &ModelInput) -> TokenStream2 {
    let behavior = generate_active_model_behavior(&model.fields, Some(&model.pk), None);
    quote! {
        #behavior
        ::runique::impl_objects!(Entity);
    }
}

/// `ActiveModelBehavior` for a model's entity: fills its `auto_now` columns on
/// insert (unless the row already sets them) and its `auto_now_update` columns
/// on every save: in SeaORM, the same on every engine, instead of a database
/// trigger only some engines had. `extra` runs in the same hook, for the
/// columns an `extend!{}` inherits instead of declaring.
///
/// `pk` is the primary key, unless `extra` takes care of it. No database
/// generates a UUID or a text: a row inserted without one gets it here,
/// whoever inserts it (the admin's gate, a form, a view), or is refused when
/// the key is the author's to give (`id => String`).
pub fn generate_active_model_behavior(
    fields: &[FieldDef],
    pk: Option<&PkDef>,
    extra: Option<TokenStream2>,
) -> TokenStream2 {
    let stamped = |field: &FieldDef, wanted: fn(&FieldOption) -> bool| {
        field
            .options
            .iter()
            .any(wanted)
            .then(|| now_value(&field.column_type()))?
    };
    let key = pk.filter(|pk| !pk.ty.auto_increments()).map(|pk| {
        let name = &pk.name;
        let when_missing = match generated_key(pk) {
            Some(value) => quote! { self.#name = ::sea_orm::ActiveValue::Set(#value); },
            None => {
                let name = name.to_string();
                quote! {
                    return ::std::result::Result::Err(
                        ::runique::forms::FormDataError::Required(#name.to_string()).into(),
                    );
                }
            }
        };
        quote! {
            if insert && ::sea_orm::ActiveValue::is_not_set(&self.#name) {
                #when_missing
            }
        }
    });
    let on_insert: Vec<TokenStream2> = key
        .into_iter()
        .chain(fields.iter().filter_map(|f| {
            let now = stamped(f, |o| matches!(o, FieldOption::AutoNow))?;
            let name = &f.name;
            Some(quote! {
                if insert && ::sea_orm::ActiveValue::is_not_set(&self.#name) {
                    self.#name = ::sea_orm::ActiveValue::Set(#now);
                }
            })
        }))
        .collect();
    let on_save: Vec<TokenStream2> = fields
        .iter()
        .filter_map(|f| {
            let now = stamped(f, |o| matches!(o, FieldOption::AutoNowUpdate))?;
            let name = &f.name;
            Some(quote! {
                self.#name = ::sea_orm::ActiveValue::Set(#now);
            })
        })
        .collect();

    if on_insert.is_empty() && on_save.is_empty() && extra.is_none() {
        return quote! { impl ::sea_orm::ActiveModelBehavior for ActiveModel {} };
    }
    quote! {
        #[::runique::prelude::async_trait]
        impl ::sea_orm::ActiveModelBehavior for ActiveModel {
            async fn before_save<C>(
                mut self,
                _db: &C,
                insert: bool,
            ) -> ::std::result::Result<Self, ::sea_orm::DbErr>
            where
                C: ::sea_orm::ConnectionTrait,
            {
                #(#on_insert)*
                #(#on_save)*
                #extra
                ::std::result::Result::Ok(self)
            }
        }
    }
}

/// The current time in the column's Rust type; `None` for a column that
/// can't hold a timestamp.
fn now_value(ty: &FieldType) -> Option<TokenStream2> {
    match ty {
        FieldType::Datetime | FieldType::Timestamp => {
            Some(quote! { ::chrono::Utc::now().naive_utc() })
        }
        FieldType::TimestampTz => Some(quote! { ::chrono::Utc::now() }),
        _ => None,
    }
}
