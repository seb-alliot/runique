use crate::migration::{builder_data::read::treat::NameChange, types::ColumnType};

/// A single parsed column, as extracted from either the `model!{}` DSL or a
/// generated SeaORM snapshot. Compared field-by-field between two schema
/// versions by the variants of the data builder.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ParsedColumn {
    pub name: String,
    pub col_type: ColumnType,
    pub nullable: bool,
    pub unique: bool,
    pub ignored: bool,
    /// Column with DEFAULT CURRENT_TIMESTAMP: declared `auto_now`/`auto_now_update`,
    /// or read back from a snapshot.
    pub has_default_now: bool,
    /// Literal default value (`[default: 0]`, `[default: true]`, `[default: "x"]`) rendered as
    /// the Rust expression placed inside `.default(...)`. `None` when no literal default.
    /// Distinct from `has_default_now` (timestamp default), which remains its own flag.
    pub default_value: Option<String>,
    /// Enum name for string enum columns (used in the snapshot).
    pub enum_name: Option<String>,
    /// Current DB values for string enum columns (e.g., ["Fix", "Feature", "Added"]).
    pub enum_string_values: Vec<String>,
    /// Explicit rename directive (`[changed_from: "old_name"]`). Transient: it lives in the
    /// source model only and is NEVER written to snapshots (the snapshot holds the new name).
    /// Consumed by the diff to emit `RENAME COLUMN` instead of DROP + ADD (no data loss).
    pub changed_from: Option<String>,
    /// The `changed_from` of the values of its enum (`Roman [changed_from:
    /// "Poesie"]`), from the former stored value to the value. Transient
    /// like `changed_from`: from the model only, never in a snapshot.
    pub enum_changes: Vec<NameChange>,
    /// The value the rows already there take when the column is added
    /// required, or becomes it, without a default, as the Rust expression the
    /// migration writes. Transient: given by the developer at the console,
    /// never in a model nor in a snapshot.
    pub fill: Option<String>,
    /// Declared column length: `VARCHAR(n)` for text, `BINARY(n)`/`VARBINARY(n)`
    /// for bytes. `None` leaves the engine's default length.
    pub max_length: Option<u32>,
    /// A decimal's `(max_digits, decimal_places)`: `DECIMAL(p, s)`.
    pub decimal_len: Option<(u32, u32)>,
}
