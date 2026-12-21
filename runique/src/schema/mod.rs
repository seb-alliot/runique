//! `ModelSchema`: single source of truth for a model (columns, primary keys, FKs, indexes, hooks).
use std::collections::HashSet;

use crate::forms::Forms;
pub mod column;
pub mod foreign_key;
pub mod hooks;
pub mod index;
pub mod pk;
pub mod primary_key;

pub use column::*;
pub use foreign_key::*;
pub use hooks::*;
pub use index::*;
pub use pk::Pk;
pub use primary_key::*;
use runique_dsl::snake_case;

/// Sort direction for `ModelSchema::order_by`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderDir {
    Asc,
    Desc,
}

/// The root struct, single source of truth for the model.
///
/// Its columns, keys, indexes and ordering are named after the model's fields,
/// as the forms and the admin name them. The database's own name of a column
/// (`column:`, `columns:`) is on the entity, `Column::X.as_str()`.
#[derive(Debug, Clone)]
pub struct ModelSchema {
    pub model_name: String,
    pub table_name: String,     // snake_case of model_name by default
    pub schema: Option<String>, // PostgreSQL schema (e.g. "public")
    pub primary_key: Option<PrimaryKeyDef>,
    /// The columns the primary key is made of when it has several, in its
    /// order; `primary_key` is then `None`.
    pub key_fields: Vec<String>,
    pub columns: Vec<ColumnDef>,
    pub foreign_keys: Vec<ForeignKeyDef>,
    pub indexes: Vec<IndexDef>,
    pub hooks: Option<HooksDef>,
    pub ordering: Vec<(String, OrderDir)>,
    pub unique_together: Vec<Vec<String>>,
    pub verbose_name: Option<String>,
    pub verbose_name_plural: Option<String>,
}

impl ModelSchema {
    /// Creates a schema for `model_name`, deriving its default table name via
    /// PascalCase → snake_case conversion. The primary key must still be set
    /// with [`ModelSchema::primary_key`] or [`ModelSchema::key_fields`] before [`ModelSchema::build`] succeeds.
    pub fn new(model_name: impl Into<String>) -> Self {
        let name: String = model_name.into();
        // PascalCase → snake_case conversion for table name
        let table_name = snake_case(&name);
        Self {
            model_name: name,
            table_name,
            schema: None,
            primary_key: None,
            key_fields: Vec::new(),
            columns: Vec::new(),
            foreign_keys: Vec::new(),
            indexes: Vec::new(),
            hooks: None,
            ordering: Vec::new(),
            unique_together: Vec::new(),
            verbose_name: None,
            verbose_name_plural: None,
        }
    }

    // ── Configuration ───────────────────────────────────────────────────────

    /// Overrides the default (auto-derived) table name.
    pub fn table_name(mut self, name: impl Into<String>) -> Self {
        self.table_name = name.into();
        self
    }

    /// Sets the PostgreSQL schema the table lives in (e.g. `"public"`).
    pub fn schema(mut self, schema: impl Into<String>) -> Self {
        self.schema = Some(schema.into());
        self
    }

    // ── Primary key ─────────────────────────────────────────────────────────

    /// Sets the model's primary key. [`ModelSchema::build`] fails without one,
    /// or without [`ModelSchema::key_fields`].
    pub fn primary_key(mut self, pk: PrimaryKeyDef) -> Self {
        self.primary_key = Some(pk);
        self
    }

    /// Makes the primary key of several of the model's columns, in this order.
    pub fn key_fields(mut self, fields: &[&str]) -> Self {
        self.key_fields = fields.iter().map(|field| field.to_string()).collect();
        self
    }

    // ── Columns ─────────────────────────────────────────────────────────────

    /// Appends a column to the schema.
    pub fn column(mut self, col: ColumnDef) -> Self {
        self.columns.push(col);
        self
    }

    // ── Foreign keys ────────────────────────────────────────────────────────

    /// Appends a foreign key constraint to the schema.
    pub fn foreign_key(mut self, fk: ForeignKeyDef) -> Self {
        self.foreign_keys.push(fk);
        self
    }

    // ── Index ───────────────────────────────────────────────────────────────

    /// Appends an index to the schema.
    pub fn index(mut self, idx: IndexDef) -> Self {
        self.indexes.push(idx);
        self
    }

    // ── Hooks ───────────────────────────────────────────────────────────────

    /// Attaches lifecycle hooks (before/after save/delete) to the model.
    pub fn hooks(mut self, hooks: HooksDef) -> Self {
        self.hooks = Some(hooks);
        self
    }

    // ── Meta ────────────────────────────────────────────────────────────────

    /// Appends a default ordering clause (`field`, direction). Multiple calls
    /// build a multi-column ordering, applied in call order.
    pub fn order_by(mut self, field: impl Into<String>, dir: OrderDir) -> Self {
        self.ordering.push((field.into(), dir));
        self
    }

    /// Adds a unique-together constraint over `fields`.
    pub fn unique_together(mut self, fields: Vec<String>) -> Self {
        self.unique_together.push(fields);
        self
    }

    /// Sets the model's singular display name (used in admin UI).
    pub fn verbose_name(mut self, name: impl Into<String>) -> Self {
        self.verbose_name = Some(name.into());
        self
    }

    /// Sets the model's plural display name (used in admin UI).
    pub fn verbose_name_plural(mut self, name: impl Into<String>) -> Self {
        self.verbose_name_plural = Some(name.into());
        self
    }

    // ── Build ───────────────────────────────────────────────────────────────

    /// Finalizes the schema, failing if no primary key was set.
    pub fn build(self) -> Result<ModelSchema, String> {
        if self.primary_key.is_none() && self.key_fields.is_empty() {
            return Err(crate::translation::tf(
                runique_i18n::keys::framework::build::error::SCHEMA_NO_PRIMARY_KEY,
                &[&self.model_name],
            ));
        }
        Ok(self)
    }

    // ── Primary key given with the row ───────────────────────────────────────

    /// The primary key as a required column, when a foreign key goes through
    /// it: it is then the key of a row that already exists, given on create.
    /// `None` when the database counts the key or Runique makes it.
    fn given_key(&self) -> Option<ColumnDef> {
        use runique_dsl::ast::FormFieldType;
        use sea_query::ColumnType;

        let pk = self.primary_key.as_ref()?;
        self.foreign_keys
            .iter()
            .any(|fk| fk.columns().any(|(from, _)| from == pk.name))
            .then(|| {
                ColumnDef::new(&pk.name)
                    .column_type(pk.col_type.clone())
                    .field_type(match pk.col_type {
                        ColumnType::Integer => FormFieldType::Int,
                        ColumnType::BigInteger => FormFieldType::Bigint,
                        ColumnType::Uuid => FormFieldType::Uuid,
                        _ => FormFieldType::Text,
                    })
                    .required()
            })
    }

    /// The columns a create fills: the primary key when it is given with the
    /// row, then `columns`.
    pub(crate) fn columns_to_fill(&self) -> Vec<ColumnDef> {
        self.given_key()
            .into_iter()
            .chain(self.columns.iter().cloned())
            .collect()
    }

    // ── Migration generation ─────────────────────────────────────────────────

    /// Fills a Forms with fields generated from the schema.
    /// - `fields`: whitelist (only these fields are included, in this order)
    /// - `exclude`: blacklist (these fields are excluded)
    ///
    /// If `fields` is provided, `exclude` is ignored.
    /// The PK is excluded, unless a foreign key goes through it or it is made
    /// of several columns.
    pub fn fill_form(&self, form: &mut Forms, fields: Option<&[&str]>, exclude: Option<&[&str]>) {
        // Columns auto-excluded: PK, unless it is given with the row
        let pk_name = self.primary_key.as_ref().map(|pk| pk.name.as_str());
        let given_key = self.given_key();
        let columns = self.columns_to_fill();
        if let Some(key) = &given_key {
            form.given_key(&key.name);
        }
        for key in &self.key_fields {
            form.given_key(key);
        }

        if let Some(field_names) = fields {
            // Whitelist: respect the order given by the developer
            for &field_name in field_names {
                let col = columns.iter().find(|c| c.name == field_name);
                match col {
                    None => panic!(
                        "{}",
                        crate::translation::tf(
                            runique_i18n::keys::framework::forms::error::MODEL_FORM_UNKNOWN_FIELD,
                            &[self.model_name.to_string(), field_name.to_string()],
                        )
                    ),
                    Some(col) => {
                        if let Some(generic) = col.to_form_field() {
                            form.field_generic(generic);
                        }
                    }
                }
            }
        } else {
            // No whitelist: all fields except excluded
            let excluded: &[&str] = exclude.unwrap_or(&[]);

            for col in &columns {
                // Skip PK
                if given_key.is_none() && pk_name == Some(col.name.as_str()) {
                    continue;
                }
                // Skip excluded
                if excluded.contains(&col.name.as_str()) {
                    continue;
                }
                if let Some(generic) = col.to_form_field() {
                    form.field_generic(generic);
                }
            }
        }
    }

    /// Checks, after `customize`, what each column's DSL declaration imposes
    /// on its form field: an integer keeps its Rust type's range, an upload
    /// its size limit, and the declared `min_length`/`max_length`/`min`/`max`
    /// may be tightened, never loosened. Breaking what the column needs is a
    /// programming error, refused the same way as an unknown field in
    /// `fill_form`: a `password` column must stay a password field (hashed,
    /// never sent back), an integer column an integer field. Every field of a
    /// column also gets that column's type.
    pub fn enforce_limits(&self, form: &mut Forms) {
        use runique_dsl::types::Widget;

        let columns = self.columns_to_fill();
        for col in columns.iter().filter(|c| !c.ignored) {
            let Some(field) = form.fields.get_mut(&col.name) else {
                continue;
            };
            let Some(kind) = col.field_type else { continue };
            match kind.widget() {
                Widget::Password if field.field_type() != "password" || !field.is_password() => {
                    panic!(
                        "{}",
                        crate::translation::tf(
                            runique_i18n::keys::framework::forms::error::MODEL_FORM_PASSWORD_REPLACED,
                            &[
                                self.model_name.to_string(),
                                col.name.to_string(),
                                field.field_type().to_string(),
                            ],
                        )
                    );
                }
                Widget::Integer { min, max } if !field.set_type_bounds(min, max) => {
                    panic!(
                        "{}",
                        crate::translation::tf(
                            runique_i18n::keys::framework::forms::error::MODEL_FORM_INTEGER_REPLACED,
                            &[
                                self.model_name.to_string(),
                                col.name.to_string(),
                                format!("{kind:?}"),
                                field.field_type().to_string(),
                            ],
                        )
                    );
                }
                _ => {}
            }
            let bounds = field.bounds();
            let loosened = |what: &str, model: String, form: String| -> ! {
                panic!(
                    "{}",
                    crate::translation::tf(
                        runique_i18n::keys::framework::forms::error::MODEL_FORM_LOOSENED,
                        &[
                            self.model_name.to_string(),
                            col.name.to_string(),
                            what.to_string(),
                            model,
                            form,
                        ],
                    )
                )
            };
            let shown = |v: Option<String>| {
                v.unwrap_or_else(|| {
                    crate::translation::t(runique_i18n::keys::framework::forms::label::NO_LIMIT)
                        .into_owned()
                })
            };
            if let Some(max) = col.max_length
                && !matches!(kind.widget(), Widget::Binary)
                && bounds.max_length.is_none_or(|f| f > max)
            {
                loosened(
                    "max_length",
                    max.to_string(),
                    shown(bounds.max_length.map(|v| v.to_string())),
                );
            }
            if let Some(min) = col.min_length
                && bounds.min_length.is_none_or(|f| f < min)
            {
                loosened(
                    "min_length",
                    min.to_string(),
                    shown(bounds.min_length.map(|v| v.to_string())),
                );
            }
            if let Some(max) = col.max_value
                && bounds.max_int.is_none_or(|f| f > max)
            {
                loosened(
                    "max",
                    max.to_string(),
                    shown(bounds.max_int.map(|v| v.to_string())),
                );
            }
            if let Some(min) = col.min_value
                && bounds.min_int.is_none_or(|f| f < min)
            {
                loosened(
                    "min",
                    min.to_string(),
                    shown(bounds.min_int.map(|v| v.to_string())),
                );
            }
            if let Some(max) = col.max_float
                && bounds.max_float.is_none_or(|f| f > max)
            {
                loosened(
                    "max",
                    max.to_string(),
                    shown(bounds.max_float.map(|v| v.to_string())),
                );
            }
            if let Some(min) = col.min_float
                && bounds.min_float.is_none_or(|f| f < min)
            {
                loosened(
                    "min",
                    min.to_string(),
                    shown(bounds.min_float.map(|v| v.to_string())),
                );
            }
            if let sea_query::ColumnType::Decimal(Some((digits, places))) = col.col_type {
                let places = places as usize;
                let integer_digits = digits.saturating_sub(places as u32) as usize;
                if bounds.max_decimal_places.is_none_or(|f| f > places) {
                    loosened(
                        "decimal_places",
                        places.to_string(),
                        shown(bounds.max_decimal_places.map(|v| v.to_string())),
                    );
                }
                if bounds.max_integer_digits.is_none_or(|f| f > integer_digits) {
                    loosened(
                        "max_digits",
                        crate::translation::tf(
                            runique_i18n::keys::framework::forms::label::DIGITS_BEFORE_POINT,
                            &[integer_digits],
                        ),
                        shown(bounds.max_integer_digits.map(|v| format!("{v}"))),
                    );
                }
            }
            let size = kind
                .byte_limit(col.max_length)
                .map(u64::from)
                .or(col.max_size);
            if let Some(bytes) = size {
                field.cap_max_size(bytes);
            }
        }
        // Last, once a loosened limit had its chance to be caught: typing a
        // text field to its column also caps its length. The field then reads
        // and writes as its column does — `is_valid` refuses a value the
        // column can't store, `to_value` converts to it.
        for col in columns.iter().filter(|c| !c.ignored) {
            if let Some(field) = form.fields.get_mut(&col.name) {
                field.apply_column_type(&col.col_type);
            }
        }
    }

    /// Diff between two ModelSchema: returns the changes to apply
    pub fn diff(&self, other: &ModelSchema) -> SchemaDiff {
        let mut diff = SchemaDiff::new(&self.table_name);

        // Added columns
        let self_cols: HashSet<&str> = self.columns.iter().map(|c| c.name.as_str()).collect();
        let other_cols: HashSet<&str> = other.columns.iter().map(|c| c.name.as_str()).collect();

        for name in other_cols.difference(&self_cols) {
            let col = other.columns.iter().find(|c| c.name == *name).unwrap();
            diff.added_columns.push(col.clone());
        }

        for name in self_cols.difference(&other_cols) {
            diff.dropped_columns.push(name.to_string());
        }

        diff
    }
}

/// Result of the diff between two ModelSchema
#[derive(Debug)]
pub struct SchemaDiff {
    pub table_name: String,
    pub added_columns: Vec<ColumnDef>,
    pub dropped_columns: Vec<String>,
    pub modified_columns: Vec<(ColumnDef, ColumnDef)>, // (before, after)
}

impl SchemaDiff {
    /// Creates an empty diff for `table_name`.
    pub fn new(table_name: &str) -> Self {
        Self {
            table_name: table_name.to_string(),
            added_columns: Vec::new(),
            dropped_columns: Vec::new(),
            modified_columns: Vec::new(),
        }
    }

    /// True if the diff carries no changes at all.
    pub fn is_empty(&self) -> bool {
        self.added_columns.is_empty()
            && self.dropped_columns.is_empty()
            && self.modified_columns.is_empty()
    }
}
