//! Converts a `FormFieldDecl` (anonymous block v2) into an equivalent SQL
//! `FieldDef`. SQL types are inferred from semantic types.
use crate::ast::{FieldDef, FieldOption, FormFieldAttr, FormFieldDecl, FormFieldType, UploadType};

/// The value of the first attribute `$variant` among `$attrs`.
macro_rules! value_of {
    ($attrs:expr, $variant:ident) => {
        $attrs.iter().find_map(|attr| match attr {
            FormFieldAttr::$variant(value) => Some(value.clone()),
            _ => None,
        })
    };
}

pub fn form_field_to_field_def(ff: &FormFieldDecl) -> FieldDef {
    FieldDef {
        name: ff.name.clone(),
        column: ff.column(),
        field_type: ff.field_type,
        enum_ref: value_of!(ff.attrs, EnumRef),
        options: options_of(ff),
    }
}

/// What the declared attributes say of the column, always in the same order.
fn options_of(ff: &FormFieldDecl) -> Vec<FieldOption> {
    let attrs = &ff.attrs;
    let has = |wanted: fn(&FormFieldAttr) -> bool| attrs.iter().any(wanted);

    let filled_by_itself = if has(|a| matches!(a, FormFieldAttr::AutoNow)) {
        Some(FieldOption::AutoNow)
    } else if has(|a| matches!(a, FormFieldAttr::AutoNowUpdate)) {
        Some(FieldOption::AutoNowUpdate)
    } else {
        None
    };
    let decimal_len = value_of!(attrs, MaxDigits)
        .zip(value_of!(attrs, DecimalPlaces))
        .map(|(max_digits, decimal_places)| FieldOption::DecimalLen {
            max_digits,
            decimal_places,
        });

    [
        filled_by_itself,
        // NOT NULL unless `[nullable]`; `required` only makes the form field mandatory.
        has(|a| matches!(a, FormFieldAttr::Required)).then_some(FieldOption::Required),
        has(|a| matches!(a, FormFieldAttr::Nullable)).then_some(FieldOption::Nullable),
        has(|a| matches!(a, FormFieldAttr::Unique)).then_some(FieldOption::Unique),
        value_of!(attrs, Default).map(FieldOption::Default),
        value_of!(attrs, UploadTo).map(|path| FieldOption::File {
            upload_type: upload_type_of(ff.field_type),
            upload_to: Some(path),
        }),
        value_of!(attrs, MaxLength).map(FieldOption::MaxLen),
        value_of!(attrs, MinLength).map(FieldOption::MinLen),
        value_of!(attrs, Min).map(FieldOption::Min),
        value_of!(attrs, Max).map(FieldOption::Max),
        value_of!(attrs, MinF).map(FieldOption::MinF),
        value_of!(attrs, MaxF).map(FieldOption::MaxF),
        decimal_len,
        value_of!(attrs, MaxSize).map(FieldOption::MaxSize),
        has(|a| matches!(a, FormFieldAttr::Readonly)).then_some(FieldOption::Readonly),
        value_of!(attrs, Label).map(FieldOption::Label),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The kind of file a field of this type takes.
fn upload_type_of(field_type: FormFieldType) -> UploadType {
    match field_type {
        FormFieldType::Image => UploadType::Image,
        FormFieldType::Audio => UploadType::Audio,
        FormFieldType::Video => UploadType::Video,
        FormFieldType::Document => UploadType::Document,
        _ => UploadType::Any,
    }
}

#[cfg(test)]
mod tests {
    use super::form_field_to_field_def;
    use crate::ast::{FieldType, FormFieldDecl, FormFieldType};

    fn field(src: &str) -> crate::ast::FieldDef {
        form_field_to_field_def(&syn::parse_str::<FormFieldDecl>(src).expect("parses"))
    }

    // The generated code hashes on the declared type, never on the field's name.
    #[test]
    fn password_keeps_its_own_type_whatever_the_name() {
        let secret = field("secret: password");
        assert_eq!(secret.field_type, FormFieldType::Password);
        assert!(matches!(secret.column_type(), FieldType::String));
        assert_eq!(field("password_hint: text").field_type, FormFieldType::Text);
    }

    #[test]
    fn column_type_follows_the_declared_lengths_and_enum() {
        assert!(matches!(
            field("t: text [max_length: 80]").column_type(),
            FieldType::Varchar(80)
        ));
        assert!(matches!(
            field("e: email").column_type(),
            FieldType::Varchar(254)
        ));
        assert!(matches!(
            field("p: phone").column_type(),
            FieldType::Varchar(20)
        ));
        assert!(matches!(
            field("b: var_binary").column_type(),
            FieldType::VarBinary(255)
        ));
        assert!(matches!(
            field("s: choice [enum(Status), required]").column_type(),
            FieldType::Enum(id) if id == "Status"
        ));
    }

    fn has(def: &crate::ast::FieldDef, wanted: fn(&crate::ast::FieldOption) -> bool) -> bool {
        def.options.iter().any(wanted)
    }

    #[test]
    fn required_nullable_and_auto_now_options() {
        use crate::ast::FieldOption::*;
        let plain = field("a: text");
        assert!(
            !has(&plain, |o| matches!(o, Nullable | Required)),
            "NOT NULL by default"
        );
        let null = field("a: int [nullable]");
        assert!(has(&null, |o| matches!(o, Nullable)) && !has(&null, |o| matches!(o, Required)));
        let req = field("a: int [required]");
        assert!(has(&req, |o| matches!(o, Required)) && !has(&req, |o| matches!(o, Nullable)));
        let created = field("a: datetime [auto_now]");
        assert!(has(&created, |o| matches!(o, AutoNow)));
        assert!(!has(&created, |o| matches!(o, Nullable | Required)));
        let updated = field("a: datetime [auto_now_update]");
        assert!(has(&updated, |o| matches!(o, AutoNowUpdate)));
    }

    #[test]
    fn upload_kind_follows_the_declared_type() {
        use crate::ast::{FieldOption, UploadType};
        let kind = |src: &str| {
            field(src).options.iter().find_map(|o| match o {
                FieldOption::File { upload_type, .. } => Some(*upload_type),
                _ => None,
            })
        };
        assert_eq!(
            kind(r#"a: image [upload_to: "x/"]"#),
            Some(UploadType::Image)
        );
        assert_eq!(
            kind(r#"a: document [upload_to: "x/"]"#),
            Some(UploadType::Document)
        );
        assert_eq!(kind(r#"a: file [upload_to: "x/"]"#), Some(UploadType::Any));
    }
}
