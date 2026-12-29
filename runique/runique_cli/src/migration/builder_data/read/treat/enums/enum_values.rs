use crate::migration::builder_data::read::treat::*;

/// Name and stored values of a string-backed enum column, for the snapshot;
/// `(None, [])` otherwise. The name `as` gives comes in quotes: it is the
/// exact one, and the models that give it share the enum.
pub(in crate::migration::builder_data::read::treat) fn enum_values(
    ty: &FieldType,
    enums: &[EnumDef],
) -> (Option<String>, Vec<String>) {
    match ty {
        FieldType::Enum(id) | FieldType::EnumArray(id) => match find_enum(enums, id) {
            Some(e) if matches!(e.backing_type, EnumBackingType::Auto) => (
                Some(
                    e.given_name
                        .as_ref()
                        .map_or_else(|| e.name.to_string(), |given| format!("\"{given}\"")),
                ),
                e.variants.iter().map(|v| v.db_str()).collect(),
            ),
            _ => (None, Vec::new()),
        },
        _ => (None, Vec::new()),
    }
}

/// The `changed_from` of the values of a string-backed enum column, from the
/// former stored value to the value; none otherwise.
pub(in crate::migration::builder_data::read::treat) fn enum_changes(
    ty: &FieldType,
    enums: &[EnumDef],
) -> Vec<NameChange> {
    let (FieldType::Enum(id) | FieldType::EnumArray(id)) = ty else {
        return Vec::new();
    };
    match find_enum(enums, id) {
        Some(e) if matches!(e.backing_type, EnumBackingType::Auto) => e
            .variants
            .iter()
            .filter_map(|v| {
                v.changed_from.as_ref().map(|old| NameChange {
                    from: old.clone(),
                    to: v.db_str(),
                })
            })
            .collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use runique_dsl::ast::EnumVariant;

    use super::*;

    fn ident(name: &str) -> syn::Ident {
        syn::Ident::new(name, proc_macro2::Span::call_site())
    }

    fn variant(name: &str, changed_from: Option<&str>) -> EnumVariant {
        EnumVariant {
            name: ident(name),
            value: None,
            label: None,
            changed_from: changed_from.map(ToString::to_string),
        }
    }

    fn mood(backing_type: EnumBackingType) -> Vec<EnumDef> {
        vec![EnumDef {
            name: ident("Mood"),
            given_name: None,
            backing_type,
            variants: vec![variant("Happy", Some("Glad")), variant("Sad", None)],
        }]
    }

    fn of(name: &str) -> FieldType {
        FieldType::Enum(ident(name))
    }

    fn change(from: &str, to: &str) -> NameChange {
        NameChange {
            from: from.into(),
            to: to.into(),
        }
    }

    #[test]
    fn a_string_backed_enum_carries_its_values_and_its_changes() {
        let enums = mood(EnumBackingType::Auto);
        assert_eq!(
            enum_values(&of("Mood"), &enums),
            (Some("Mood".into()), vec!["Happy".into(), "Sad".into()])
        );
        assert_eq!(enum_changes(&of("Mood"), &enums), [change("Glad", "Happy")]);
    }

    #[test]
    fn a_given_name_is_the_exact_one_for_a_value_and_for_an_array() {
        let mut enums = mood(EnumBackingType::Auto);
        enums[0].given_name = Some("UserMood".into());
        for ty in [of("Mood"), FieldType::EnumArray(ident("Mood"))] {
            assert_eq!(
                enum_values(&ty, &enums),
                (
                    Some("\"UserMood\"".into()),
                    vec!["Happy".into(), "Sad".into()]
                )
            );
            assert_eq!(enum_changes(&ty, &enums), [change("Glad", "Happy")]);
        }
    }

    // `matches!(.., Auto)`: an integer-backed enum carries neither, though a
    // variant says `changed_from` (the DSL refuses it, the function must not
    // rely on that).
    #[test]
    fn an_integer_backed_enum_carries_neither_values_nor_changes() {
        for backing in [
            EnumBackingType::I8,
            EnumBackingType::I16,
            EnumBackingType::I32,
            EnumBackingType::I64,
        ] {
            let enums = mood(backing);
            assert_eq!(enum_values(&of("Mood"), &enums), (None, Vec::new()));
            assert!(enum_changes(&of("Mood"), &enums).is_empty());
        }
    }

    #[test]
    fn what_is_no_known_enum_carries_nothing() {
        let enums = mood(EnumBackingType::Auto);
        assert_eq!(enum_values(&of("Other"), &enums), (None, Vec::new()));
        assert!(enum_changes(&of("Other"), &enums).is_empty());
        assert_eq!(enum_values(&FieldType::String, &enums), (None, Vec::new()));
        assert!(enum_changes(&FieldType::String, &enums).is_empty());
    }

    #[test]
    fn an_enum_without_a_changed_from_has_no_change() {
        let enums = vec![EnumDef {
            name: ident("Mood"),
            given_name: None,
            backing_type: EnumBackingType::Auto,
            variants: vec![variant("Happy", None)],
        }];
        assert!(enum_changes(&of("Mood"), &enums).is_empty());
    }
}
