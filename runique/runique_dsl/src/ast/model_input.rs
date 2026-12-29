//! `ModelInput`: a `model!{}` once read.
use super::{
    enum_def::EnumDef, form_field::FormFieldDecl, primary_key::KeyDef, relation_def::RelationDef,
    stored_field::FieldDef, table_meta::MetaDef,
};

pub struct ModelInput {
    pub name: syn::Ident,
    pub table: String,
    /// `changed_from: "old"` after `table:`, migration-only: the table used
    /// to be called that. The macro ignores it.
    pub changed_from: Option<String>,
    pub pk: KeyDef,
    pub enums: Vec<EnumDef>,
    pub fields: Vec<FieldDef>,
    pub relations: Vec<RelationDef>,
    pub meta: Option<MetaDef>,
    pub form_fields: Vec<FormFieldDecl>,
    /// `multichoice` / `checkbox` fields: a list of enum values, stored in
    /// their own table, never a column of this one, so they are kept out of `fields`
    /// and `form_fields`.
    pub lists: Vec<FormFieldDecl>,
}

impl ModelInput {
    /// The database column of the field `field`, primary key included.
    /// `relations:` and `meta:` name fields; the migrations need their columns.
    pub fn column_of(&self, field: &syn::Ident) -> String {
        if let Some(pk) = self.pk.one()
            && pk.name == *field
        {
            return pk.column.clone();
        }
        self.fields
            .iter()
            .find(|f| f.name == *field)
            .map_or_else(|| field.to_string(), |f| f.column.clone())
    }

    /// Whether whoever creates the row gives its primary key, never one the
    /// database counts or Runique makes up: a `belongs_to` goes through it,
    /// so it is the key of a row that already exists; or it is made of
    /// several fields of the row.
    pub fn key_is_given(&self) -> bool {
        let Some(pk) = self.pk.one() else {
            return true;
        };
        self.relations
            .iter()
            .any(|r| matches!(r, RelationDef::BelongsTo { via, .. } if via.contains(&pk.name)))
    }

    /// The fields the primary key is made of when there are several, in the
    /// order of `pk:`; none for a key of its own column.
    pub fn key_fields(&self) -> impl Iterator<Item = &FieldDef> {
        self.pk
            .several()
            .iter()
            .filter_map(|name| self.fields.iter().find(|f| f.name == *name))
    }

    /// Whether `field` is one of the fields of a key of several.
    pub fn is_key_field(&self, field: &FieldDef) -> bool {
        self.pk.several().contains(&field.name)
    }
}
