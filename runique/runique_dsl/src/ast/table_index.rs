//! An index of `meta:`: its columns, the rows it holds, the searches it
//! serves.

/// The columns of one index of `meta:`, and its name when the model gives one:
/// `(slug, lang) as "articles_slug_key"`. Without it, the name is built from
/// the table and the columns.
pub struct IndexGroup {
    pub columns: Vec<syn::Ident>,
    /// `where (guild_id isnull, hits ne 0)`: only the rows that pass every
    /// test are in the index. Empty: all of them are.
    pub condition: Vec<IndexCondition>,
    /// `using contains`: what the index is for, when it isn't to sort and
    /// compare.
    pub method: Option<IndexMethod>,
    pub name: Option<String>,
}

/// One test of a `where (...)`, on a field of the model.
pub struct IndexCondition {
    pub field: syn::Ident,
    pub test: IndexTest,
}

/// What a row must pass, in the words of `search!`.
#[derive(Clone, Debug, PartialEq)]
pub enum IndexTest {
    IsNull,
    NotNull,
    Eq(IndexValue),
    Ne(IndexValue),
}

/// The value a field is compared with. A decimal number is kept as it is
/// written.
#[derive(Clone, Debug, PartialEq)]
pub enum IndexValue {
    Text(String),
    Integer(i64),
    Float(String),
    Bool(bool),
}

/// The search an index serves, by the word `search!` has for it.
#[derive(Clone, Debug, PartialEq)]
pub enum IndexMethod {
    /// `contains` and `like`.
    Contains,
    /// `icontains` and `ilike`.
    IContains,
    /// A full-text search, with the configuration of PostgreSQL that cuts
    /// the text into words (`simple`, `french`).
    FullText(String),
}

impl IndexMethod {
    /// The word that follows `using`.
    pub fn word(&self) -> &'static str {
        match self {
            Self::Contains => "contains",
            Self::IContains => "icontains",
            Self::FullText(_) => "full_text",
        }
    }

    /// The extension of PostgreSQL it needs.
    pub fn extension(&self) -> Option<&'static str> {
        match self {
            Self::Contains | Self::IContains => Some("pg_trgm"),
            Self::FullText(_) => None,
        }
    }
}
