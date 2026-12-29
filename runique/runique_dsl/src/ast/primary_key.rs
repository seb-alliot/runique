//! The primary key: one column of its own, or several fields.

/// The primary key of a model.
pub enum KeyDef {
    /// `pk: id => Pk`: a column of its own, declared here.
    One(PkDef),
    /// `pk: (guild_id, date_key)`: declared fields that make the key together.
    Several(Vec<syn::Ident>),
}

impl KeyDef {
    /// The key's own column, unless the key is made of several fields.
    pub fn one(&self) -> Option<&PkDef> {
        match self {
            KeyDef::One(pk) => Some(pk),
            KeyDef::Several(_) => None,
        }
    }

    /// The names of the fields that make the key, none when it has a column
    /// of its own.
    pub fn several(&self) -> &[syn::Ident] {
        match self {
            KeyDef::One(_) => &[],
            KeyDef::Several(fields) => fields,
        }
    }
}

pub struct PkDef {
    pub name: syn::Ident,
    /// Its column in the database: `name`, unless `columns:` writes it otherwise.
    pub column: String,
    pub ty: PkType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PkType {
    I32,
    I64,
    Uuid,
    /// `Pk` under `pk-string`: no spelling of its own in a model.
    String,
}

impl PkType {
    /// The database counts this key itself; any other comes with the row.
    pub fn auto_increments(self) -> bool {
        matches!(self, PkType::I32 | PkType::I64)
    }
}
