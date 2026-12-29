//! The action of a foreign key, as SeaORM writes it.
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;

use crate::model::FkAction;

/// The SeaORM `ForeignKeyAction` of the ON DELETE / ON UPDATE action `action`.
pub(crate) fn fk_action_tokens(action: FkAction) -> TokenStream2 {
    match action {
        FkAction::NoAction => quote! { ::runique::sea_orm::sea_query::ForeignKeyAction::NoAction },
        FkAction::Cascade => quote! { ::runique::sea_orm::sea_query::ForeignKeyAction::Cascade },
        FkAction::SetNull => quote! { ::runique::sea_orm::sea_query::ForeignKeyAction::SetNull },
        FkAction::Restrict => quote! { ::runique::sea_orm::sea_query::ForeignKeyAction::Restrict },
        FkAction::SetDefault => {
            quote! { ::runique::sea_orm::sea_query::ForeignKeyAction::SetDefault }
        }
    }
}
