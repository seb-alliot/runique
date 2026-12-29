//! A field as the model declares it: its kind and its attributes.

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
