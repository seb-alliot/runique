//! Structures representing the parsed `model!{}` / `extend!{}` DSL.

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

// ── form_fields: block — semantic types ──────────────────────

/// Declares `FormFieldType` and its `ALL` list from one list of variants:
/// a kind added here is in `ALL` too, it can't be left out of either.
macro_rules! form_field_types {
    ($($(#[$doc:meta])* $variant:ident,)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum FormFieldType {
            $($(#[$doc])* $variant,)*
        }

        impl FormFieldType {
            /// Every kind, in declaration order.
            pub const ALL: &[FormFieldType] = &[$(FormFieldType::$variant,)*];
        }
    };
}

form_field_types! {
    Text,
    Email,
    Password,
    Richtext,
    Textarea,
    /// Multi-line text kept as typed, never read as HTML.
    Plaintext,
    Url,
    Int,
    Float,
    Decimal,
    Percent,
    Bool,
    Date,
    Time,
    Datetime,
    Image,
    Audio,
    Video,
    Document,
    File,
    Color,
    Slug,
    Uuid,
    Json,
    Ip,
    Choice,
    Radio,
    /// A list of enum values, edited as checkboxes.
    Checkbox,
    /// A list of enum values, edited as a multiple select.
    Multichoice,
    Bigint,
    Phone,
    Char,
    I8,
    I16,
    U32,
    U64,
    F32,
    Timestamp,
    TimestampTz,
    JsonBinary,
    Binary,
    VarBinary,
    Blob,
    Cidr,
    MacAddress,
    Interval,
    /// `array(text)`: several texts in one column. PostgreSQL only.
    TextArray,
    /// `array(i32)`: several whole numbers in one column. PostgreSQL only.
    IntArray,
    /// `array(timestamp)`: several dates with their time in one column.
    /// PostgreSQL only.
    TimestampArray,
    /// `array(Name)`: several values of an enum of the model, as a list.
    EnumArray,
}

pub enum FormFieldAttr {
    Required,
    Nullable,
    NoHash,
    MaxLength(u32),
    MinLength(u32),
    Min(i64),
    Max(i64),
    MinF(f64),
    MaxF(f64),
    /// `max_digits: n`: a decimal's total number of digits (SQL precision).
    MaxDigits(u32),
    /// `decimal_places: n`: a decimal's digits after the point (SQL scale).
    DecimalPlaces(u32),
    /// `default: value`. The list of an array is kept as the text PostgreSQL
    /// reads it from: `["a", "b"]` is `{"a","b"}`.
    Default(syn::Lit),
    UploadTo(String),
    MaxSize(u64),
    Rows(u32),
    /// Reference to an enum declared in `enums:`, used with `choice` and `radio`.
    EnumRef(syn::Ident),
    /// Automatically filled on creation; excludes the field from the form.
    AutoNow,
    /// Automatically filled on every update; excludes the field from the form.
    AutoNowUpdate,
    /// UNIQUE constraint on the SQL column.
    Unique,
    /// Excludes the column from generated migrations (Rust field exists, `derive_form`
    /// doesn't manage it). Distinct from `#[form]`'s `field_readonly()`, which only
    /// affects HTML rendering of a specific form instance.
    Readonly,
    /// Overrides the default auto-generated form label for this field.
    Label(String),
    /// Field present in SQL schema but excluded from generated forms.
    Skip,
    /// `changed_from: "old"`, migration-only: the column used to be called
    /// `old`, so `makemigrations` renames it instead of dropping and re-adding it.
    ChangedFrom(String),
    /// `column: "accessType"`: the exact name of the SQL column, when it isn't
    /// the field's. Under `columns: camelCase`, the parser adds it to each
    /// field that doesn't write its own.
    Column(String),
}

pub struct FormFieldDecl {
    pub name: syn::Ident,
    pub field_type: FormFieldType,
    pub attrs: Vec<FormFieldAttr>,
}

impl FormFieldDecl {
    /// The field's column in the database: the one its `column:` gives, else
    /// the field's own name.
    pub fn column(&self) -> String {
        self.attrs
            .iter()
            .find_map(|a| match a {
                FormFieldAttr::Column(column) => Some(column.clone()),
                _ => None,
            })
            .unwrap_or_else(|| self.name.to_string())
    }
}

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

pub struct FieldDef {
    pub name: syn::Ident,
    /// Its column in the database; see [`FormFieldDecl::column`].
    pub column: String,
    /// The DSL type the field was declared with; see [`crate::types`].
    pub field_type: FormFieldType,
    /// The enum a `choice` / `radio` / `checkbox` field draws from (`[enum(X)]`).
    pub enum_ref: Option<syn::Ident>,
    pub options: Vec<FieldOption>,
}

pub enum FieldType {
    String,
    Text,
    Char,
    Varchar(u32),
    I8,
    I16,
    I32,
    I64,
    U32,
    U64,
    F32,
    F64,
    Decimal(Option<(u32, u32)>),
    Bool,
    Date,
    Time,
    Datetime,
    Timestamp,
    TimestampTz,
    Uuid,
    Json,
    JsonBinary,
    Binary(Option<u32>),
    VarBinary(u32),
    Blob,
    Enum(syn::Ident),
    Inet,
    Cidr,
    MacAddress,
    Interval,
    TextArray,
    IntArray,
    TimestampArray,
    EnumArray(syn::Ident),
}

pub enum FieldOption {
    Required,
    Nullable,
    Unique,
    Default(syn::Lit),
    MaxLen(u32),
    MinLen(u32),
    Max(i64),
    Min(i64),
    MaxF(f64),
    MinF(f64),
    /// A decimal's precision and scale: `DECIMAL(max_digits, decimal_places)`.
    DecimalLen {
        max_digits: u32,
        decimal_places: u32,
    },
    AutoNow,
    AutoNowUpdate,
    Readonly,
    Label(String),
    File {
        upload_type: UploadType,
        upload_to: Option<String>,
    },
    MaxSize(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UploadType {
    Image,
    Audio,
    Video,
    Document,
    Any,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FkAction {
    NoAction,
    Cascade,
    SetNull,
    Restrict,
    SetDefault,
}

pub enum RelationDef {
    /// `belongs_to: Model via column [on_delete, on_update] as "name"`; both
    /// actions default to `NoAction`. `name`: the constraint's in the
    /// database; without it, the name is built from the tables and the column.
    ///
    /// `via (a, b) to (c, d)` joins on several columns: `a` refers to `c` of
    /// `Model`, `b` to `d`. `to` is empty for one column, which refers to the
    /// primary key, and as long as `via` for several.
    BelongsTo {
        model: syn::Ident,
        via: Vec<syn::Ident>,
        to: Vec<syn::Ident>,
        on_delete: FkAction,
        on_update: FkAction,
        name: Option<String>,
    },
    /// `has_many: Model via column as name`: `via` is the column of `Model`
    /// that points back at this model.
    HasMany {
        model: syn::Ident,
        via: syn::Ident,
        as_name: syn::Ident,
    },
    /// `has_one: Model via column as name`: `via` is the column of `Model`
    /// that points back at this model.
    HasOne {
        model: syn::Ident,
        via: syn::Ident,
        as_name: syn::Ident,
    },
    /// `many_to_many: Model through junction [via column] linked column`:
    /// `linked` is the column of `through` that points at `Model`; `via` the
    /// one that points at this model, written only when `through` has more
    /// than one `belongs_to` toward it.
    ManyToMany {
        model: syn::Ident,
        through: syn::Ident,
        via: Option<syn::Ident>,
        linked: syn::Ident,
    },
}

impl RelationDef {
    /// The name of the relation's variant in `Relation`: its column for a
    /// `belongs_to` (`guild_id_user_id` for `via (guild_id, user_id)`), its
    /// `as` for a `has_many` or a `has_one`. Each one of a model has its own.
    /// A `many_to_many` has no variant: it is reached by its `Linked`, named
    /// after its path.
    pub fn name(&self) -> Option<syn::Ident> {
        match self {
            RelationDef::BelongsTo { via, .. } => {
                let joined: Vec<String> = via.iter().map(ToString::to_string).collect();
                let first = via.first()?;
                Some(syn::Ident::new(&joined.join("_"), first.span()))
            }
            RelationDef::HasMany { as_name, .. } | RelationDef::HasOne { as_name, .. } => {
                Some(as_name.clone())
            }
            RelationDef::ManyToMany { .. } => None,
        }
    }
}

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
