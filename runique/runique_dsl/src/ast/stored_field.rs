//! A field as the database stores it: its type and its options.
use super::form_field::FormFieldType;

pub struct FieldDef {
    pub name: syn::Ident,
    /// Its column in the database; see [`FormFieldDecl::column`].
    pub column: String,
    /// The DSL type the field was declared with; see [`crate::field_type_rules`].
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
