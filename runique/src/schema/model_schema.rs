//! `ModelSchema`: the table of a model, as declared.
use crate::schema::ColumnDef;
use crate::schema::ForeignKeyDef;
use crate::schema::HooksDef;
use crate::schema::IndexDef;
use crate::schema::PrimaryKeyDef;
use std::{borrow::Cow, collections::HashSet};

use runique_dsl::snake_case;

use super::schema_diff::SchemaDiff;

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
    pub(crate) fn given_key(&self) -> Option<ColumnDef> {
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
    pub(crate) fn columns_to_fill(&self) -> Vec<Cow<'_, ColumnDef>> {
        self.given_key()
            .map(Cow::Owned)
            .into_iter()
            .chain(self.columns.iter().map(Cow::Borrowed))
            .collect()
    }

    // ── Migration generation ─────────────────────────────────────────────────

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
