//! The `meta:` block: order, unique groups, indexes.

/// The columns of one index of `meta:`, and its name when the model gives one:
/// `(slug, lang) as "articles_slug_key"`. Without it, the name is built from
/// the table and the columns.
pub struct IndexGroup {
    pub columns: Vec<syn::Ident>,
    pub name: Option<String>,
}

pub struct MetaDef {
    pub ordering: Vec<(bool, syn::Ident)>, // (desc, field)
    pub unique_together: Vec<IndexGroup>,
    pub verbose_name: Option<String>,
    pub verbose_name_plural: Option<String>,
    pub indexes: Vec<IndexGroup>,
    /// `owner: field`: the field that owns this entity, for admin permissions.
    pub owner: Option<syn::Ident>,
    /// `label: field` - the field a row is known by(history, list).
    pub label: Option<syn::Ident>,
    /// `managed: false` , `makemigrations` generates and drops nothing for this table
    pub managed: bool,
}
