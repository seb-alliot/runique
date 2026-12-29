//! A field of the form, with its attributes.
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;

use crate::model::ast::*;

/// Generates `form.field(&...)` from a `FormFieldDecl` declaration (form_fields: block).
/// `model` is passed to allow resolution of enum variants for `Choice`/`Radio`.
pub(crate) fn generate_form_field_decl(ff: &FormFieldDecl, enums: &[EnumDef]) -> TokenStream2 {
    // auto_now / auto_now_update / skip fields: excluded from generated forms.
    if ff.attrs.iter().any(|a| {
        matches!(
            a,
            FormFieldAttr::AutoNow | FormFieldAttr::AutoNowUpdate | FormFieldAttr::Skip
        )
    }) {
        return quote! {};
    }

    // Common attribute suffixes (order: constructor → label → specific attrs → required)
    let constructor = constructor_tokens(ff);
    let label = label_of(ff);
    let specific = specific_attrs_tokens(ff, enums);
    let is_required = ff
        .attrs
        .iter()
        .any(|a| matches!(a, FormFieldAttr::Required));
    let required = is_required.then(|| quote! { .required() });

    quote! { form.field(&::runique::forms::fields::#constructor.label(#label) #specific #required); }
}

/// `[label: "…"]` if declared, otherwise derived from the snake_case name.
fn label_of(ff: &FormFieldDecl) -> String {
    let declared = ff.attrs.iter().find_map(|a| match a {
        FormFieldAttr::Label(s) => Some(s.clone()),
        _ => None,
    });
    if let Some(declared) = declared {
        return declared;
    }
    let name = ff.name.to_string().replace('_', " ");
    let mut chars = name.chars();
    match chars.next() {
        None => name,
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

/// The form field the declared type gets, built with its name:
/// `TextField::email("contact")`.
fn constructor_tokens(ff: &FormFieldDecl) -> TokenStream2 {
    use FormFieldType::*;

    let name = ff.name.to_string();
    match &ff.field_type {
        // No dedicated widget for network / duration types — a plain text
        // input (no format validation opinion) keeps the form usable rather than
        // refusing to generate one, or worse, applying the wrong validator (e.g. a MAC
        // address would fail IPAddressField's IPv4/IPv6 checks).
        Text | Char | Cidr | MacAddress | Interval => quote! { TextField::text(#name) },
        Email => quote! { TextField::email(#name) },
        Password => quote! { TextField::password(#name) },
        Richtext => quote! { TextField::richtext(#name) },
        Textarea => quote! { TextField::textarea(#name) },
        Plaintext => quote! { TextField::plaintext(#name) },
        Url => quote! { TextField::url(#name) },
        Phone => quote! { TextField::phone(#name) },

        Int | Bigint | I8 | I16 | U32 | U64 => {
            let runique_dsl::field_type_rules::Widget::Integer { min, max } =
                ff.field_type.widget()
            else {
                unreachable!("integer kinds map to Widget::Integer");
            };
            quote! { NumericField::integer_in(#name, #min, #max) }
        }
        Float | F32 => quote! { NumericField::float(#name) },
        Decimal => quote! { NumericField::decimal(#name) },
        Percent => quote! { NumericField::percent(#name) },

        Bool => quote! { BooleanField::new(#name) },
        Date => quote! { DateField::new(#name) },
        Time => quote! { TimeField::new(#name) },
        Datetime | Timestamp | TimestampTz => quote! { DateTimeField::new(#name) },

        Image => quote! { MediaField::image(#name) },
        Audio => quote! { MediaField::audio(#name) },
        Video => quote! { MediaField::video(#name) },
        Document => quote! { FileField::document(#name) },
        File => quote! { FileField::any(#name) },

        Choice | Multichoice => quote! { ChoiceField::new(#name) },
        Radio => quote! { RadioField::new(#name) },
        Checkbox => quote! { CheckboxField::new(#name) },

        Color => quote! { ColorField::new(#name) },
        Slug => quote! { SlugField::new(#name) },
        Uuid => quote! { UUIDField::new(#name) },
        // An array is typed as a JSON list: `["a", "b"]`.
        Json | JsonBinary | TextArray | IntArray | TimestampArray | EnumArray => {
            quote! { JSONField::new(#name) }
        }
        Ip => quote! { IPAddressField::new(#name) },
        Binary | VarBinary | Blob => quote! { BinaryField::new(#name) },
    }
}

/// The builder calls the declared attributes add to the field of their type.
fn specific_attrs_tokens(ff: &FormFieldDecl, enums: &[EnumDef]) -> TokenStream2 {
    use FormFieldType::*;

    let attrs = &ff.attrs;
    match &ff.field_type {
        Text | Email | Url | Char | Cidr | MacAddress | Interval | Phone => {
            text_attrs_tokens(attrs, false)
        }
        Password => {
            let clear = attrs.iter().any(|a| matches!(a, FormFieldAttr::NoHash));
            let no_hash = clear.then(|| quote! { .no_hash() });
            let extras = text_attrs_tokens(attrs, false);
            quote! { #no_hash #extras }
        }
        Richtext | Textarea | Plaintext => text_attrs_tokens(attrs, true),

        Int | Bigint | I8 | I16 | U32 | U64 | Float | F32 => numeric_attrs_tokens(attrs),
        Decimal => {
            let len = decimal_len_token(attrs);
            let extras = numeric_attrs_tokens(attrs);
            quote! { #len #extras }
        }

        Bool => checked_token(attrs),
        Image | Audio | Video | Document | File => file_attrs_tokens(attrs),

        Choice | Radio | Checkbox => choices_tokens(attrs, enums),
        Multichoice => {
            let choices = choices_tokens(attrs, enums);
            quote! { .multiple() #choices }
        }

        Json | JsonBinary => rows_token(attrs),
        Binary | VarBinary | Blob => byte_limit_token(ff).unwrap_or_default(),

        Percent | Date | Time | Datetime | Timestamp | TimestampTz | Color | Slug | Uuid
        | TextArray | IntArray | TimestampArray | EnumArray | Ip => quote! {},
    }
}

/// `.decimal_len(p, s)`: runique_dsl refuses a decimal missing either one.
fn decimal_len_token(attrs: &[FormFieldAttr]) -> Option<TokenStream2> {
    let max_digits = attrs.iter().find_map(|a| match a {
        FormFieldAttr::MaxDigits(n) => Some(*n),
        _ => None,
    });
    let decimal_places = attrs.iter().find_map(|a| match a {
        FormFieldAttr::DecimalPlaces(n) => Some(*n),
        _ => None,
    });
    max_digits
        .zip(decimal_places)
        .map(|(p, s)| quote! { .decimal_len(#p, #s) })
}

/// `.checked()` or `.unchecked()`, as the declared default says.
fn checked_token(attrs: &[FormFieldAttr]) -> TokenStream2 {
    attrs
        .iter()
        .find_map(|a| match a {
            FormFieldAttr::Default(syn::Lit::Bool(b)) if b.value => Some(quote! { .checked() }),
            FormFieldAttr::Default(syn::Lit::Bool(_)) => Some(quote! { .unchecked() }),
            _ => None,
        })
        .unwrap_or_default()
}

/// One `.add_choice(value, label)` per variant of the enum the field names.
fn choices_tokens(attrs: &[FormFieldAttr], enums: &[EnumDef]) -> TokenStream2 {
    let enum_def = attrs
        .iter()
        .find_map(|a| match a {
            FormFieldAttr::EnumRef(id) => Some(id),
            _ => None,
        })
        .and_then(|id| enums.iter().find(|e| e.name == *id));
    let variants = enum_def.map(|e| e.variants.as_slice()).unwrap_or_default();
    variants
        .iter()
        .map(|v| {
            let db_val = v.db_str();
            let display = v.display_str();
            quote! { .add_choice(#db_val, #display) }
        })
        .collect()
}

/// `.max_size(n)`, the bytes a binary column takes, when it has a limit.
fn byte_limit_token(ff: &FormFieldDecl) -> Option<TokenStream2> {
    let max_length = ff.attrs.iter().find_map(|a| match a {
        FormFieldAttr::MaxLength(n) => Some(*n),
        _ => None,
    });
    ff.field_type.byte_limit(max_length).map(|n| {
        let n = u64::from(n);
        quote! { .max_size(#n) }
    })
}

/// Generates builder suffixes for text fields (max_length, min_length, rows).
fn text_attrs_tokens(attrs: &[FormFieldAttr], with_rows: bool) -> TokenStream2 {
    let mut ts = quote! {};
    for attr in attrs {
        match attr {
            FormFieldAttr::MaxLength(n) => ts.extend(quote! { .max_length(#n, "") }),
            FormFieldAttr::MinLength(n) => ts.extend(quote! { .min_length(#n, "") }),
            FormFieldAttr::Rows(n) if with_rows => {
                let n_usize = *n as usize;
                ts.extend(quote! { .rows(#n_usize) });
            }
            _ => {}
        }
    }
    ts
}

/// Generates builder suffixes for numeric fields (min, max).
fn numeric_attrs_tokens(attrs: &[FormFieldAttr]) -> TokenStream2 {
    let mut ts = quote! {};
    for attr in attrs {
        match attr {
            FormFieldAttr::Min(n) => ts.extend(quote! { .min_i64(#n, "") }),
            FormFieldAttr::Max(n) => ts.extend(quote! { .max_i64(#n, "") }),
            FormFieldAttr::MinF(n) => ts.extend(quote! { .min(#n, "") }),
            FormFieldAttr::MaxF(n) => ts.extend(quote! { .max(#n, "") }),
            _ => {}
        }
    }
    ts
}

/// Generates builder suffixes for file fields (upload_to, max_size).
fn file_attrs_tokens(attrs: &[FormFieldAttr]) -> TokenStream2 {
    let mut ts = quote! {};
    for attr in attrs {
        match attr {
            FormFieldAttr::UploadTo(path) => ts.extend(quote! { .upload_to(#path) }),
            FormFieldAttr::MaxSize(n) => {
                ts.extend(quote! { .max_size(::runique::forms::fields::FileSize::bytes(#n)) })
            }
            _ => {}
        }
    }
    ts
}

/// Generates the `.rows(n)` suffix if present.
fn rows_token(attrs: &[FormFieldAttr]) -> TokenStream2 {
    attrs
        .iter()
        .find_map(|a| {
            if let FormFieldAttr::Rows(n) = a {
                let n_usize = *n as usize;
                Some(quote! { .rows(#n_usize) })
            } else {
                None
            }
        })
        .unwrap_or_default()
}
