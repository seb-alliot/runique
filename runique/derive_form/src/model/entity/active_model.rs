use proc_macro2::{Ident, TokenStream as TokenStream2};
use quote::quote;

use crate::model::{
    ast::{FieldDef, FieldOption, FieldType, ModelInput, PkDef, PkType},
    pascal_ident::ident_pascal,
};

// ── ActiveModel ───────────────────────────────────────────────
/// The value Runique gives the key of a row inserted without one: a UUID, or
/// its text for a `String`. `None` when the database counts the key.
pub fn generated_key(ty: PkType) -> Option<TokenStream2> {
    match ty {
        PkType::Uuid => Some(quote! { ::runique::uuid::Uuid::now_v7() }),
        PkType::String => Some(quote! { ::runique::uuid::Uuid::now_v7().to_string() }),
        PkType::I32 | PkType::I64 => None,
    }
}

/// The ActiveModel side of a model: its `ActiveModelBehavior` (a primary key
/// the database doesn't count filled in) and `impl_objects!` on its `Entity`.
pub fn generate_active_model(model: &ModelInput) -> TokenStream2 {
    let given: Vec<&Ident> = match model.pk.one() {
        Some(pk) if model.key_is_given() => vec![&pk.name],
        Some(_) => Vec::new(),
        // One left out for the database to fill is no missing key.
        None => model
            .key_fields()
            .filter(|f| {
                !f.options
                    .iter()
                    .any(|o| matches!(o, FieldOption::Default(_)))
            })
            .map(|f| &f.name)
            .collect(),
    };
    let made = model.pk.one().filter(|_| !model.key_is_given());
    let behavior = generate_active_model_behavior(&model.fields, &given, made, key_defaults(model));
    quote! {
        #behavior
        ::runique::impl_objects!(Entity);
    }
}

/// The default of each field of a key of several, set on a row inserted
/// without it. The database would set the same one, but a row is read back by
/// its key, which an engine without `RETURNING` never gives.
fn key_defaults(model: &ModelInput) -> Option<TokenStream2> {
    if model.pk.one().is_some() {
        return None;
    }
    let defaults: Vec<TokenStream2> = model
        .key_fields()
        .filter_map(|field| {
            let text = field.options.iter().find_map(|option| match option {
                FieldOption::Default(syn::Lit::Str(text)) => Some(text.value()),
                FieldOption::Default(syn::Lit::Int(number)) => {
                    Some(number.base10_digits().to_string())
                }
                _ => None,
            })?;
            let name = &field.name;
            let column = ident_pascal(name);
            Some(quote! {
                if insert && ::runique::sea_orm::ActiveValue::is_not_set(&self.#name) {
                    let value = ::runique::forms::data::column_value::column_value(
                        ::runique::sea_orm::ColumnTrait::def(&Column::#column).get_column_type(),
                        #text,
                    )
                    .map_err(::runique::sea_orm::DbErr::Custom)?;
                    ::runique::sea_orm::ActiveModelTrait::try_set(&mut self, Column::#column, value)?;
                }
            })
        })
        .collect();
    (!defaults.is_empty()).then(|| quote! { #(#defaults)* })
}

/// `ActiveModelBehavior` for a model's entity: fills its `auto_now` columns on
/// insert (unless the row already sets them) and its `auto_now_update` columns
/// on every save: in SeaORM, the same on every engine, instead of a database
/// trigger only some engines had. `extra` runs in the same hook, for the
/// columns an `extend!{}` inherits instead of declaring.
///
/// `made` is the primary key Runique may make, unless `extra` takes care of
/// it. No database generates a UUID or a text: a row inserted without one gets
/// it here, whoever inserts it (the admin's gate, a form, a view). A key set
/// beforehand is kept. `given` is what comes with the row instead
/// (`ModelInput::key_is_given`): none is made up, an insert without one of
/// them is refused.
pub fn generate_active_model_behavior(
    fields: &[FieldDef],
    given: &[&Ident],
    made: Option<&PkDef>,
    extra: Option<TokenStream2>,
) -> TokenStream2 {
    let stamped = |field: &FieldDef, wanted: fn(&FieldOption) -> bool| {
        field
            .options
            .iter()
            .any(wanted)
            .then(|| now_value(&field.column_type()))?
    };
    let missing_key: Vec<TokenStream2> = given
        .iter()
        .map(|name| {
            let field = name.to_string();
            quote! {
                if insert && ::runique::sea_orm::ActiveValue::is_not_set(&self.#name) {
                    return ::std::result::Result::Err(
                        ::runique::sea_orm::DbErr::AttrNotSet(#field.to_string()),
                    );
                }
            }
        })
        .collect();
    let key = made.and_then(|pk| {
        let name = &pk.name;
        let value = generated_key(pk.ty)?;
        Some(quote! {
            if insert && ::runique::sea_orm::ActiveValue::is_not_set(&self.#name) {
                self.#name = ::runique::sea_orm::ActiveValue::Set(#value);
            }
        })
    });
    let on_insert: Vec<TokenStream2> = key
        .into_iter()
        .chain(fields.iter().filter_map(|f| {
            let now = stamped(f, |o| matches!(o, FieldOption::AutoNow))?;
            let name = &f.name;
            Some(quote! {
                if insert && ::runique::sea_orm::ActiveValue::is_not_set(&self.#name) {
                    self.#name = ::runique::sea_orm::ActiveValue::Set(#now);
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
                self.#name = ::runique::sea_orm::ActiveValue::Set(#now);
            })
        })
        .collect();

    let writes = !on_insert.is_empty() || !on_save.is_empty() || extra.is_some();
    if !writes && missing_key.is_empty() {
        return quote! { impl ::runique::sea_orm::ActiveModelBehavior for ActiveModel {} };
    }
    let this = if writes {
        quote! { mut self }
    } else {
        quote! { self }
    };
    quote! {
        #[::runique::prelude::async_trait]
        impl ::runique::sea_orm::ActiveModelBehavior for ActiveModel {
            async fn before_save<C>(
                #this,
                _db: &C,
                insert: bool,
            ) -> ::std::result::Result<Self, ::runique::sea_orm::DbErr>
            where
                C: ::runique::sea_orm::ConnectionTrait,
            {
                #(#missing_key)*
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
            Some(quote! { ::runique::chrono::Utc::now().naive_utc() })
        }
        FieldType::TimestampTz => Some(quote! { ::runique::chrono::Utc::now() }),
        _ => None,
    }
}
