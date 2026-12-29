//! The `meta:` block: order, unique groups, indexes.

use super::table_index::IndexGroup;

pub struct MetaDef {
    pub ordering: Vec<(bool, syn::Ident)>, // (desc, field)
    pub unique_together: Vec<IndexGroup>,
    pub verbose_name: Option<String>,
    pub verbose_name_plural: Option<String>,
    pub indexes: Vec<IndexGroup>,
    /// `extensions: ["unaccent"]`: those of PostgreSQL the queries on this
    /// table need.
    pub extensions: Vec<String>,
    /// `owner: field`: the field that owns this entity, for admin permissions.
    pub owner: Option<syn::Ident>,
    /// `label: field` - the field a row is known by(history, list).
    pub label: Option<syn::Ident>,
    /// `managed: false` , `makemigrations` generates and drops nothing for this table
    pub managed: bool,
}
