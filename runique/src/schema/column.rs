//! Table column definition: type, constraints, validation.
//!
//! [`ColumnDef`] is the entry point. It follows the builder pattern:
//! `ColumnDef::new("slug").varchar(200).unique().nullable()`.
//! The [`ColumnDef::to_form_field`] method automatically generates the appropriate form field.
/// What a file column takes. It drives the form widget and the allowed
/// extension whitelist when the schema rebuilds a `FileField`. The DSL's own
/// type: a model declares it, the schema carries it as it was read.
pub use runique_dsl::ast::UploadType;
use sea_query::{ColumnType, IntoIden};

/// Complete table column definition.
#[derive(Debug, Clone)]
pub struct ColumnDef {
    /// The model's field; its column can have another name in the database.
    pub name: String,
    pub col_type: ColumnType,
    pub nullable: bool,
    /// `required` was declared, not just implied by `NOT NULL`: on a checkbox,
    /// which always answers, it means "must be checked".
    pub required_declared: bool,
    pub unique: bool,
    pub default: Option<sea_query::Value>,
    pub select_as: Option<String>,
    pub save_as: Option<String>,
    pub ignored: bool,
    pub auto_now: bool,        // created_at: value at creation
    pub auto_now_update: bool, // updated_at: value at each update
    pub enum_variants: Vec<String>,
    /// Label shown for each of `enum_variants`, same order; the value itself
    /// when empty.
    pub enum_labels: Vec<String>,
    pub max_length: Option<u32>,
    pub min_length: Option<u32>,
    pub max_value: Option<i64>,
    pub min_value: Option<i64>,
    pub max_float: Option<f64>,
    pub min_float: Option<f64>,
    /// File upload metadata, a pure form concern.
    pub is_file: bool,
    pub upload_type: Option<UploadType>,
    pub max_size: Option<u64>, // bytes
    /// The DSL type the column was declared with, when it comes from `model!{}`
    /// or `extend!{}`. Decides the form field.
    pub field_type: Option<runique_dsl::ast::FormFieldType>,
    /// Form label declared in the DSL (`[label: "…"]`).
    pub label: Option<String>,
}

impl ColumnDef {
    /// Creates a column named `name`, defaulting to an unbounded, non-nullable
    /// `VARCHAR` with no constraints.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            col_type: ColumnType::String(sea_query::StringLen::None),
            nullable: false,
            required_declared: false,
            unique: false,
            default: None,
            select_as: None,
            save_as: None,
            ignored: false,
            auto_now: false,
            auto_now_update: false,
            enum_variants: Vec::new(),
            enum_labels: Vec::new(),
            max_length: None,
            min_length: None,
            max_value: None,
            min_value: None,
            max_float: None,
            min_float: None,
            is_file: false,
            upload_type: None,
            max_size: None,
            field_type: None,
            label: None,
        }
    }

    // __ size of size
    /// Sets the column type to a tiny (8-bit) integer.
    pub fn tiny_integer(mut self) -> Self {
        self.col_type = ColumnType::TinyInteger;
        self
    }

    /// Sets the column type to a small (16-bit) integer.
    pub fn small_integer(mut self) -> Self {
        self.col_type = ColumnType::SmallInteger;
        self
    }

    /// Sets the column type to an unsigned 32-bit integer.
    pub fn unsigned(mut self) -> Self {
        self.col_type = ColumnType::Unsigned;
        self
    }

    /// Sets the column type to an unsigned 64-bit integer.
    pub fn big_unsigned(mut self) -> Self {
        self.col_type = ColumnType::BigUnsigned;
        self
    }

    // ── Types ───────────────────────────────────────────────────────────────
    /// Binary field with default length of 255 bytes.
    #[doc = include_str!("../../doc-tests/migration/column_binary.md")]
    pub fn binary(mut self) -> Self {
        self.col_type = ColumnType::Binary(255);
        self
    }

    /// Binary field with custom length.
    ///
    /// # Examples
    ///
    /// ```rust, ignore
    /// use runique::schema::ColumnDef;
    /// ColumnDef::new("short_id").binary_len(16);
    /// ColumnDef::new("sha256_hash").binary_len(32);
    /// ColumnDef::new("sha512_hash").binary_len(64);
    /// ```
    pub fn binary_len(mut self, len: u32) -> Self {
        self.col_type = ColumnType::Binary(len);
        self
    }

    /// Sets the column type to a variable-length binary column of `len` bytes.
    pub fn var_binary(mut self, len: u32) -> Self {
        self.col_type = ColumnType::VarBinary(sea_query::StringLen::N(len));
        self
    }

    /// Sets the column type to an unbounded binary blob.
    pub fn blob(mut self) -> Self {
        self.col_type = ColumnType::Blob;
        self
    }

    /// Sets the column type to a fixed-length `CHAR` with no explicit length.
    pub fn char(mut self) -> Self {
        self.col_type = ColumnType::Char(None);
        self
    }

    /// Sets the column type to a fixed-length `CHAR(len)`.
    pub fn char_len(mut self, len: u32) -> Self {
        self.col_type = ColumnType::Char(Some(len));
        self
    }

    /// Sets the column type to an unbounded `VARCHAR` (the default).
    pub fn string(mut self) -> Self {
        self.col_type = ColumnType::String(sea_query::StringLen::None);
        self
    }

    /// Sets the column type to a `VARCHAR(len)`.
    pub fn varchar(self, len: u32) -> Self {
        self.column_type(ColumnType::String(sea_query::StringLen::N(len)))
    }

    /// Sets the column type as SeaORM states it. A `VARCHAR(n)` also bounds
    /// the form field to `n`: the column refuses longer text anyway, the
    /// field says so before the database does.
    pub fn column_type(mut self, col_type: ColumnType) -> Self {
        if let ColumnType::String(sea_query::StringLen::N(n)) = col_type {
            self.max_length = Some(self.max_length.map_or(n, |m| m.min(n)));
        }
        self.col_type = col_type;
        self
    }

    /// Sets the column type to an unbounded `TEXT`.
    pub fn text(mut self) -> Self {
        self.col_type = ColumnType::Text;
        self
    }

    /// Sets the column type to a 32-bit integer.
    pub fn integer(mut self) -> Self {
        self.col_type = ColumnType::Integer;
        self
    }

    /// Sets the column type to a 64-bit integer.
    pub fn big_integer(mut self) -> Self {
        self.col_type = ColumnType::BigInteger;
        self
    }

    /// Sets the column type to a single-precision float.
    pub fn float(mut self) -> Self {
        self.col_type = ColumnType::Float;
        self
    }

    /// Sets the column type to a double-precision float.
    pub fn double(mut self) -> Self {
        self.col_type = ColumnType::Double;
        self
    }

    /// Sets the column type to a boolean.
    pub fn boolean(mut self) -> Self {
        self.col_type = ColumnType::Boolean;
        self
    }

    /// Sets the column type to a timezone-less date-and-time value.
    pub fn datetime(mut self) -> Self {
        self.col_type = ColumnType::DateTime;
        self
    }

    /// Sets the column type to a SQL `TIMESTAMP`.
    pub fn timestamp(mut self) -> Self {
        self.col_type = ColumnType::Timestamp;
        self
    }

    /// Sets the column type to a `TIMESTAMP WITH TIME ZONE`.
    pub fn timestamp_tz(mut self) -> Self {
        self.col_type = ColumnType::TimestampWithTimeZone;
        self
    }

    /// Sets the column type to a date with no time component.
    pub fn date(mut self) -> Self {
        self.col_type = ColumnType::Date;
        self
    }

    /// Sets the column type to a time with no date component.
    pub fn time(mut self) -> Self {
        self.col_type = ColumnType::Time;
        self
    }

    /// Sets the column type to a UUID.
    pub fn uuid(mut self) -> Self {
        self.col_type = ColumnType::Uuid;
        self
    }

    /// Sets the column type to JSON stored as text.
    pub fn json(mut self) -> Self {
        self.col_type = ColumnType::Json;
        self
    }

    /// Sets the column type to JSON stored in a binary format (e.g. Postgres `JSONB`).
    pub fn json_binary(mut self) -> Self {
        self.col_type = ColumnType::JsonBinary;
        self
    }

    /// Sets the column type to a decimal with no explicit precision/scale.
    pub fn decimal(mut self) -> Self {
        self.col_type = ColumnType::Decimal(None);
        self
    }

    /// Sets the column type to a decimal with explicit `precision` (total digits)
    /// and `scale` (digits after the decimal point).
    pub fn decimal_len(mut self, precision: u32, scale: u32) -> Self {
        self.col_type = ColumnType::Decimal(Some((precision, scale)));
        self
    }

    /// Sets the column type to a native SQL enum named `name` with the given
    /// `variants`, and records the variant list on `enum_variants` for
    /// downstream form-field generation.
    pub fn enum_type(mut self, name: impl Into<String>, variants: Vec<String>) -> Self {
        use sea_query::DynIden;
        let name_str = name.into();
        let variants_iden: Vec<DynIden> = variants
            .iter()
            .map(|v| sea_query::Alias::new(v.clone()).into_iden())
            .collect();
        self.col_type = ColumnType::Enum {
            name: sea_query::Alias::new(&name_str).into_iden(),
            variants: variants_iden,
        };
        self.enum_variants = variants; // ← store as plain string
        self
    }

    // ── Modifiers ───────────────────────────────────────────────────────────
    /// Sets the maximum length validation used when rendering the corresponding form field.
    pub fn max_len(mut self, len: u32) -> Self {
        self.max_length = Some(len);
        self
    }

    /// Sets the minimum length validation used when rendering the corresponding form field.
    pub fn min_len(mut self, len: u32) -> Self {
        self.min_length = Some(len);
        self
    }

    /// Sets the maximum integer value validation used when rendering the corresponding form field.
    pub fn max_i64(mut self, val: i64) -> Self {
        self.max_value = Some(val);
        self
    }

    /// Sets the minimum integer value validation used when rendering the corresponding form field.
    pub fn min_i64(mut self, val: i64) -> Self {
        self.min_value = Some(val);
        self
    }

    /// Sets the maximum float value validation used when rendering the corresponding form field.
    pub fn max_f64(mut self, val: f64) -> Self {
        self.max_float = Some(val);
        self
    }

    /// Sets the minimum float value validation used when rendering the corresponding form field.
    pub fn min_f64(mut self, val: f64) -> Self {
        self.min_float = Some(val);
        self
    }

    /// Marks the column `NOT NULL` (the default).
    pub fn required(mut self) -> Self {
        self.nullable = false;
        self.required_declared = true;
        self
    }

    /// Marks the column nullable.
    pub fn nullable(mut self) -> Self {
        self.nullable = true;
        self
    }

    /// Adds a unique constraint on the column.
    pub fn unique(mut self) -> Self {
        self.unique = true;
        self
    }

    /// Sets a literal `DEFAULT` value for the column.
    pub fn default(mut self, value: sea_query::Value) -> Self {
        self.default = Some(value);
        self
    }

    /// Sets an alternate column name to read from when selecting (e.g. a
    /// legacy column name kept in the DB but exposed under a new field name).
    pub fn select_as(mut self, alias: impl Into<String>) -> Self {
        self.select_as = Some(alias.into());
        self
    }

    /// Sets an alternate column name to write to when saving.
    pub fn save_as(mut self, alias: impl Into<String>) -> Self {
        self.save_as = Some(alias.into());
        self
    }

    /// Excludes the column from generated form fields: it exists on the
    /// model but not in the schema.
    pub fn ignore(mut self) -> Self {
        self.ignored = true;
        self
    }

    /// Marks the column as a file upload of the given type. Drives the
    /// `FileField` widget and allowed extensions when rebuilt from the schema.
    pub fn file(mut self, upload_type: UploadType) -> Self {
        self.is_file = true;
        self.upload_type = Some(upload_type);
        self
    }

    /// Records the DSL type the column was declared with: the form built from
    /// the schema then gets that type's field (`runique_dsl::field_type_rules`), whatever
    /// the column's name.
    pub fn field_type(mut self, field_type: runique_dsl::ast::FormFieldType) -> Self {
        self.field_type = Some(field_type);
        self
    }

    /// Form label for this column, instead of the one derived from its name.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Choices of an enum column for its form field, as `(stored value,
    /// label shown)`, without touching the SQL type, which only Postgres
    /// makes a native enum.
    pub fn choices(mut self, choices: Vec<(String, String)>) -> Self {
        (self.enum_variants, self.enum_labels) = choices.into_iter().unzip();
        self
    }

    /// `(value, label)` pairs for the form, the value standing in for a
    /// missing label.
    pub(crate) fn labeled_choices(&self) -> impl Iterator<Item = (&str, &str)> {
        self.enum_variants.iter().enumerate().map(|(i, v)| {
            let label = self.enum_labels.get(i).unwrap_or(v);
            (v.as_str(), label.as_str())
        })
    }

    /// Model-defined upload ceiling in bytes. Bounds any form-level override.
    pub fn max_size_bytes(mut self, bytes: u64) -> Self {
        self.max_size = Some(bytes);
        self
    }

    /// Marks the column as a `created_at`-style timestamp: set once, at insertion.
    pub fn auto_now(mut self) -> Self {
        self.keep_or_set_date_time();
        self.auto_now = true;
        self
    }

    /// Marks the column as an `updated_at`-style timestamp: refreshed on every update.
    pub fn auto_now_update(mut self) -> Self {
        self.keep_or_set_date_time();
        self.auto_now_update = true;
        self
    }

    /// A `timestamp_tz` keeps its time zone: its entity field is a
    /// `DateTime<Utc>`, which Postgres can't read from a plain `TIMESTAMP`.
    fn keep_or_set_date_time(&mut self) {
        if !matches!(self.col_type, ColumnType::TimestampWithTimeZone) {
            self.col_type = ColumnType::DateTime;
        }
    }

    //__ variant of postgres
    /// Sets the column type to a PostgreSQL `INET` address.
    pub fn inet(mut self) -> Self {
        self.col_type = ColumnType::Inet;
        self
    }

    /// Sets the column type to a PostgreSQL `CIDR` network.
    pub fn cidr(mut self) -> Self {
        self.col_type = ColumnType::Cidr;
        self
    }

    /// Sets the column type to a PostgreSQL `MACADDR`.
    pub fn mac_address(mut self) -> Self {
        self.col_type = ColumnType::MacAddr;
        self
    }

    /// Sets the column type to a PostgreSQL `INTERVAL`.
    pub fn interval(mut self) -> Self {
        self.col_type = ColumnType::Interval(None, None);
        self
    }
}
