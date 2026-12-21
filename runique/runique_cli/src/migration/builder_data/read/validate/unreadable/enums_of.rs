use crate::migration::types::ParsedSchema;

/// An enum as one model declares it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DeclaredEnum {
    /// The model, or the `extend!{}` block.
    pub(crate) model: String,
    /// The name of the enum, or the one of `as` in quotes.
    pub(crate) name: String,
    /// The values it stores, in their order.
    pub(crate) values: Vec<String>,
}

impl DeclaredEnum {
    /// Whether the two are one type of the database: both say so with the
    /// same `as "Name"`, and they have the same values in the same order.
    pub(crate) fn shares_its_type(&self, other: &DeclaredEnum) -> bool {
        self.name.starts_with('"') && self.name == other.name && self.values == other.values
    }
}

/// The database enums `model` declares: the ones the columns of its table
/// and its list fields use, each once.
pub(crate) fn enums_of(
    model: &str,
    schema: &ParsedSchema,
    lists: &[ParsedSchema],
) -> Vec<DeclaredEnum> {
    let mut declared: Vec<DeclaredEnum> = std::iter::once(schema)
        .chain(lists)
        .flat_map(|table| &table.columns)
        .filter_map(|column| {
            Some(DeclaredEnum {
                model: model.to_string(),
                name: column.enum_name.clone()?,
                values: column.enum_string_values.clone(),
            })
        })
        .collect();
    declared.sort_by(|a, b| a.name.cmp(&b.name));
    declared.dedup();
    declared
}
