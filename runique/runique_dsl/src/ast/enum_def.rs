//! An enum of the `enums:` block and its variants.

pub enum EnumBackingType {
    /// Detected from `.env`: native Postgres (`CREATE TYPE … AS ENUM`) if engine = Postgres,
    /// otherwise VARCHAR. This is the default behavior when no type is specified.
    Auto,
    I8,
    I16,
    I32,
    I64,
}

pub struct EnumVariant {
    pub name: syn::Ident,
    pub value: Option<syn::Lit>,
    pub label: Option<syn::Lit>,
    /// `[changed_from: "old"]`, migration-only: the stored value the rows
    /// held before. A value the enum no longer has is renamed into this
    /// one; a value it still had before is merged into it. The macro
    /// ignores it.
    pub changed_from: Option<String>,
}

impl EnumVariant {
    /// Value stored in database (String): explicit value or variant name.
    pub fn db_str(&self) -> String {
        match &self.value {
            Some(syn::Lit::Str(s)) => s.value(),
            Some(_) | None => self.name.to_string(),
        }
    }

    /// Stored value of a variant of an `i32`/`i64` enum. The parser refuses
    /// such an enum unless every variant has an integer value that fits.
    pub fn int_value(&self) -> Option<i64> {
        match &self.value {
            Some(syn::Lit::Int(n)) => n.base10_parse().ok(),
            _ => None,
        }
    }

    /// Displayed label (admin form): explicit label, otherwise db_str.
    pub fn display_str(&self) -> String {
        match &self.label {
            Some(syn::Lit::Str(s)) => s.value(),
            _ => self.db_str(),
        }
    }
}

pub struct EnumDef {
    pub name: syn::Ident,
    /// `as "Name"`: the name of its type in the database, upper case kept.
    pub given_name: Option<String>,
    pub backing_type: EnumBackingType,
    pub variants: Vec<EnumVariant>,
}

impl EnumDef {
    /// The name of its type in the database: the one given with `as`, or the
    /// name of the enum in lower case.
    pub fn type_name(&self) -> String {
        self.given_name
            .clone()
            .unwrap_or_else(|| self.name.to_string().to_lowercase())
    }
}

#[cfg(test)]
mod tests {
    use super::EnumDef;

    fn variants(src: &str) -> Vec<(String, String)> {
        syn::parse_str::<EnumDef>(src)
            .expect("parses")
            .variants
            .iter()
            .map(|v| (v.db_str(), v.display_str()))
            .collect()
    }

    #[test]
    fn stored_value_and_label_of_a_variant() {
        assert_eq!(
            variants(r#"Status: [Draft, Active: "Actif", Gone=("gone", "Parti")]"#),
            [
                ("Draft".to_string(), "Draft".to_string()),
                ("Active".to_string(), "Actif".to_string()),
                ("gone".to_string(), "Parti".to_string()),
            ]
        );
    }
}
