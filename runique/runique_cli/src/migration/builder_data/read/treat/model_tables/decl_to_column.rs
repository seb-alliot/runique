use crate::migration::builder_data::read::treat::*;

/// One declared field as a migration column. Shared by `model!{}` and
/// `extend!{}`, which declare fields with the same grammar.
pub(crate) fn decl_to_column(decl: &FormFieldDecl, enums: &[EnumDef]) -> ParsedColumn {
    let field = form_field_to_field_def(decl);
    let has = |wanted: fn(&FieldOption) -> bool| field.options.iter().any(wanted);
    let auto_now = has(|o| matches!(o, FieldOption::AutoNow));
    let auto_now_update = has(|o| matches!(o, FieldOption::AutoNowUpdate));
    let name = field.column.clone();

    let ty = field.column_type();
    let max_length = match &ty {
        FieldType::Varchar(n) | FieldType::VarBinary(n) => Some(*n),
        FieldType::Binary(n) => field.field_type.byte_limit(*n),
        _ => None,
    };
    let decimal_len = match &ty {
        FieldType::Decimal(len) => *len,
        _ => None,
    };
    // Same rule as `ColumnDef::auto_now`: a date-time column, except that a
    // `timestamp_tz` keeps its time zone (its entity field is a `DateTime<Utc>`).
    let col_type = if (auto_now || auto_now_update) && !matches!(ty, FieldType::TimestampTz) {
        ColumnType::DateTime
    } else {
        col_type(&ty, enums)
    };

    // Only string-backed enums carry values (the generator emits CREATE TYPE for them on PG).
    let (enum_name, enum_string_values) = enum_values(&ty, enums);
    let enum_changes = enum_changes(&ty, enums);

    let default_value = field.options.iter().find_map(|o| match o {
        FieldOption::Default(lit) => Some(lit.to_token_stream().to_string()),
        _ => None,
    });
    let changed_from = decl.attrs.iter().find_map(|a| match a {
        FormFieldAttr::ChangedFrom(old) => Some(old.clone()),
        _ => None,
    });

    ParsedColumn {
        col_type,
        nullable: has(|o| matches!(o, FieldOption::Nullable)),
        unique: has(|o| matches!(o, FieldOption::Unique)),
        ignored: has(|o| matches!(o, FieldOption::Readonly)),
        has_default_now: auto_now || auto_now_update,
        default_value,
        enum_name,
        enum_string_values,
        changed_from,
        enum_changes,
        fill: None,
        max_length,
        decimal_len,
        name,
    }
}

#[cfg(test)]
mod tests {
    use runique_dsl::ast::FormFieldType;

    use super::*;

    // Built by hand: the DSL only lets `auto_now` on a date-time field,
    // which is a date-time column anyway, so no parsed field tells `||` from
    // `&&` here.
    fn column(field_type: FormFieldType, attrs: Vec<FormFieldAttr>) -> ParsedColumn {
        let decl = FormFieldDecl {
            name: syn::Ident::new("seen", proc_macro2::Span::call_site()),
            field_type,
            attrs,
        };
        decl_to_column(&decl, &[])
    }

    #[test]
    fn either_automatic_date_makes_a_date_time_column() {
        for (attrs, label) in [
            (vec![FormFieldAttr::AutoNow], "auto_now"),
            (vec![FormFieldAttr::AutoNowUpdate], "auto_now_update"),
            (
                vec![FormFieldAttr::AutoNow, FormFieldAttr::AutoNowUpdate],
                "both",
            ),
        ] {
            let found = column(FormFieldType::Text, attrs);
            assert_eq!(found.col_type, ColumnType::DateTime, "{label}");
            assert!(found.has_default_now, "{label}");
        }
    }

    #[test]
    fn without_an_automatic_date_the_column_keeps_its_type() {
        let found = column(FormFieldType::Text, Vec::new());
        assert_eq!(found.col_type, ColumnType::String);
        assert!(!found.has_default_now);
    }

    #[test]
    fn a_timestamp_with_a_time_zone_keeps_it_whichever_automatic_date() {
        for (attrs, automatic) in [
            (vec![FormFieldAttr::AutoNow], true),
            (vec![FormFieldAttr::AutoNowUpdate], true),
            (
                vec![FormFieldAttr::AutoNow, FormFieldAttr::AutoNowUpdate],
                true,
            ),
            (Vec::new(), false),
        ] {
            let found = column(FormFieldType::TimestampTz, attrs);
            assert_eq!(found.col_type, ColumnType::TimestampWithTimeZone);
            assert_eq!(found.has_default_now, automatic);
        }
    }
}
