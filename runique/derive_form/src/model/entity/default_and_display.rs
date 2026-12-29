use quote::quote;

/// `Default` (the first variant) and `Display` (each variant's display text)
/// of the enum `name`, whatever it is stored as.
pub fn default_and_display(
    name: &syn::Ident,
    first: &syn::Ident,
    variant_names: &[&syn::Ident],
    display_values: &[String],
) -> proc_macro2::TokenStream {
    quote! {
        impl ::std::default::Default for #name {
            fn default() -> Self { #name::#first }
        }

        impl ::std::fmt::Display for #name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                let s = match self {
                    #(#name::#variant_names => #display_values,)*
                };
                f.write_str(s)
            }
        }
    }
}
