//! The type of a column in the database: the closed list of what Runique
//! writes in a migration and reads back from one. A type that is not in
//! this list has no name to be given under.
//!
//! These are columns, not fields, and their names are sea-query's, so that
//! what a field of a model is stored in is what SeaORM reads and writes. A
//! field and its column don't always share a name, and several fields share
//! a column:
//!
//! | field of a model                              | column     |
//! |-----------------------------------------------|------------|
//! | `text`, `email`, `url`, `slug`, `password`... | `String`   |
//! | `textarea`, `richtext`, `plaintext`           | `Text`     |
//! | `float`, `percent`                            | `Double`   |
//! | `f32`                                         | `Float`    |
//! | `timestamp`, `datetime`                       | `DateTime` |
//!
//! The list of fields is [`FieldType`]; [`ColumnType::of_field`] goes from
//! one to the other.
use std::fmt;

use crate::ast::{EnumBackingType, FieldType, PkType};

/// Declares `ColumnType` from one line per type: its variant and the call a
/// migration writes for it. A type added here is in `ALL`, in `as_str` and in
/// `method`; it can't be left out of one of them.
macro_rules! column_types {
    ($($(#[$attribute:meta])* $variant:ident => $method:literal,)*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
        pub enum ColumnType {
            $($(#[$attribute])* $variant,)*
        }

        impl ColumnType {
            /// Every type, once.
            pub const ALL: &[ColumnType] = &[$(ColumnType::$variant,)*];

            /// The name of the type, as it is shown to the developer.
            pub fn as_str(self) -> &'static str {
                match self {
                    $(ColumnType::$variant => stringify!($variant),)*
                }
            }

            /// The `ColumnDef` call a migration writes for this type, as sea-query
            /// takes it, without a length or a precision of the model's:
            /// `integer()`, `date_time()`.
            ///
            /// Three types have no call without an argument in sea-query:
            /// `var_binary` takes a length (255, the default of the column),
            /// `interval` takes its fields and its precision (none), and an enum
            /// column is never written by a method: its type is chosen when the
            /// migration runs, the Postgres enum type there, a string elsewhere.
            /// Asked here, it is the string it is stored as. The array of an enum has
            /// no method either: what it gives here only names it, for
            /// [`ColumnType::from_methods`].
            pub const fn method(self) -> &'static str {
                match self {
                    $(ColumnType::$variant => $method,)*
                }
            }
        }
    };
}

column_types! {
    #[default]
    String => "string()",
    Text => "text()",
    Char => "char()",
    TinyInteger => "tiny_integer()",
    SmallInteger => "small_integer()",
    Integer => "integer()",
    BigInteger => "big_integer()",
    Unsigned => "unsigned()",
    BigUnsigned => "big_unsigned()",
    Float => "float()",
    Double => "double()",
    Decimal => "decimal()",
    Boolean => "boolean()",
    DateTime => "date_time()",
    Timestamp => "timestamp()",
    TimestampWithTimeZone => "timestamp_with_time_zone()",
    Date => "date()",
    Time => "time()",
    Uuid => "uuid()",
    Json => "json()",
    JsonBinary => "json_binary()",
    Binary => "binary()",
    VarBinary => "var_binary(255)",
    Blob => "blob()",
    Inet => "inet()",
    Cidr => "cidr()",
    MacAddr => "mac_address()",
    Interval => "interval(None, None)",
    /// `text[]`, PostgreSQL only.
    TextArray => "array(ColumnType::Text)",
    /// `integer[]`, PostgreSQL only.
    IntegerArray => "array(ColumnType::Integer)",
    /// `timestamp without time zone[]`, PostgreSQL only.
    DateTimeArray => "array(ColumnType::DateTime)",
    /// The array of an enum type, PostgreSQL only.
    EnumArray => "array(ColumnType::Enum)",
    Enum => "string()",
}

impl ColumnType {
    /// The type of that name; `None` for a name that is not one of them.
    pub fn from_name(name: &str) -> Option<ColumnType> {
        ColumnType::ALL
            .iter()
            .copied()
            .find(|column_type| column_type.as_str() == name)
    }

    /// The type a column definition of a migration file gives, from the names
    /// of the methods it calls: the reverse of [`ColumnType::method`], with
    /// the spellings that carry a length or a precision (`string_len`,
    /// `decimal_len`).
    ///
    /// A definition that calls no type method is a `String`: an enum column
    /// has none, its type being chosen when the migration runs. A method that
    /// is not in the list is read the same way.
    ///
    /// An array is given with what it holds, its name alone not saying it:
    /// `array(ColumnType::Text)`, as [`ColumnType::method`] writes it.
    ///
    /// Only the type is read here. What a field of a model bounds its values
    /// with (`min`, `max`, `min_length`) never reaches the column: of these,
    /// the column holds a length (`max_length`) and a decimal's precision.
    pub fn from_methods(methods: &[String]) -> ColumnType {
        /// The type each method makes, the most specific first: a column built
        /// with several of them takes the first of this list.
        const TYPES: &[(&[&str], ColumnType)] = &[
            // Arrays, before the type they hold
            (&[ColumnType::TextArray.method()], ColumnType::TextArray),
            (
                &[ColumnType::IntegerArray.method()],
                ColumnType::IntegerArray,
            ),
            (
                &[ColumnType::DateTimeArray.method()],
                ColumnType::DateTimeArray,
            ),
            (&[ColumnType::EnumArray.method()], ColumnType::EnumArray),
            (&["blob"], ColumnType::Blob),
            (&["binary", "binary_len"], ColumnType::Binary),
            (&["var_binary"], ColumnType::VarBinary),
            (&["text"], ColumnType::Text),
            (&["char", "char_len"], ColumnType::Char),
            (&["tiny_integer"], ColumnType::TinyInteger),
            (&["small_integer"], ColumnType::SmallInteger),
            (&["big_unsigned"], ColumnType::BigUnsigned),
            (&["unsigned"], ColumnType::Unsigned),
            (&["big_integer"], ColumnType::BigInteger),
            (&["integer"], ColumnType::Integer),
            (&["float"], ColumnType::Float),
            (&["double"], ColumnType::Double),
            (&["decimal", "decimal_len"], ColumnType::Decimal),
            (&["boolean"], ColumnType::Boolean),
            (
                &["timestamp_tz", "timestamp_with_time_zone"],
                ColumnType::TimestampWithTimeZone,
            ),
            (&["timestamp"], ColumnType::Timestamp),
            (
                &["date_time", "auto_now", "auto_now_update"],
                ColumnType::DateTime,
            ),
            (&["date"], ColumnType::Date),
            (&["time"], ColumnType::Time),
            (&["uuid"], ColumnType::Uuid),
            (&["json_binary"], ColumnType::JsonBinary),
            (&["json"], ColumnType::Json),
            // PostgreSQL specific
            (&["inet"], ColumnType::Inet),
            (&["cidr"], ColumnType::Cidr),
            (&["mac_address"], ColumnType::MacAddr),
            (&["interval"], ColumnType::Interval),
            // `enumeration` is sea-query's; `enum_type` is what older
            // snapshots hold, which are read and never compiled.
            (&["enum_type", "enumeration"], ColumnType::Enum),
        ];

        TYPES
            .iter()
            .find(|(names, _)| {
                methods
                    .iter()
                    .any(|method| names.contains(&method.as_str()))
            })
            // What is left is a string: by its own methods (`string`,
            // `string_len`), or with no type method at all, as an enum column,
            // which is a string off Postgres.
            .map_or(ColumnType::String, |(_, column_type)| *column_type)
    }

    /// The column a field of a model is stored in. `ip`/`cidr`/`mac_address`/
    /// `interval` are strings: their native types exist only on Postgres. An
    /// enum is a string, or the integer its values are declared with
    /// (`enum_backing`).
    pub fn of_field(field: &FieldType, enum_backing: Option<&EnumBackingType>) -> ColumnType {
        match field {
            FieldType::String | FieldType::Varchar(_) | FieldType::Char => ColumnType::String,
            FieldType::Text => ColumnType::Text,
            FieldType::I8 => ColumnType::TinyInteger,
            FieldType::I16 => ColumnType::SmallInteger,
            FieldType::I32 => ColumnType::Integer,
            FieldType::I64 => ColumnType::BigInteger,
            FieldType::U32 => ColumnType::Unsigned,
            FieldType::U64 => ColumnType::BigUnsigned,
            FieldType::F32 => ColumnType::Float,
            FieldType::F64 => ColumnType::Double,
            FieldType::Decimal(_) => ColumnType::Decimal,
            FieldType::Bool => ColumnType::Boolean,
            FieldType::Date => ColumnType::Date,
            FieldType::Time => ColumnType::Time,
            FieldType::Datetime | FieldType::Timestamp => ColumnType::DateTime,
            FieldType::TimestampTz => ColumnType::TimestampWithTimeZone,
            FieldType::Uuid => ColumnType::Uuid,
            FieldType::Json | FieldType::JsonBinary => ColumnType::Json,
            FieldType::Binary(_) => ColumnType::Binary,
            FieldType::VarBinary(_) => ColumnType::VarBinary,
            FieldType::Blob => ColumnType::Blob,
            FieldType::TextArray => ColumnType::TextArray,
            FieldType::IntArray => ColumnType::IntegerArray,
            FieldType::TimestampArray => ColumnType::DateTimeArray,
            FieldType::EnumArray(_) => ColumnType::EnumArray,
            FieldType::Inet | FieldType::Cidr | FieldType::MacAddress | FieldType::Interval => {
                ColumnType::String
            }
            FieldType::Enum(_) => match enum_backing {
                Some(EnumBackingType::I8) => ColumnType::TinyInteger,
                Some(EnumBackingType::I16) => ColumnType::SmallInteger,
                Some(EnumBackingType::I32) => ColumnType::Integer,
                Some(EnumBackingType::I64) => ColumnType::BigInteger,
                _ => ColumnType::String,
            },
        }
    }

    /// The column of a primary key.
    pub fn of_pk(pk: PkType) -> ColumnType {
        match pk {
            PkType::I32 => ColumnType::Integer,
            PkType::I64 => ColumnType::BigInteger,
            PkType::Uuid => ColumnType::Uuid,
            PkType::String => ColumnType::String,
        }
    }
}

impl fmt::Display for ColumnType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl PartialEq<str> for ColumnType {
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}

impl PartialEq<&str> for ColumnType {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}
