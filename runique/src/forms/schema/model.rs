//! A model's schema to its form: which columns become fields, in which order,
//! and the limits they are held to.

use std::fmt::Display;

use runique_dsl::{ast::FormFieldType, field_type_rules::Widget};
use runique_i18n::keys::framework::forms::{error, label};

use crate::{
    forms::{Forms, config::field_config::FieldBounds, traits::form_field::FormField},
    schema::{ColumnDef, ModelSchema},
    translation::{t, tf},
};

impl ModelSchema {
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
                        tf(
                            error::MODEL_FORM_UNKNOWN_FIELD,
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
        let columns = self.columns_to_fill();
        for col in columns.iter().filter(|c| !c.ignored) {
            let Some(field) = form.field_mut(&col.name) else {
                continue;
            };
            let Some(kind) = col.field_type else { continue };
            self.check_widget(col, kind, field.as_mut());
            self.check_bounds(col, kind, &field.bounds());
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
            if let Some(field) = form.field_mut(&col.name) {
                field.apply_column_type(&col.col_type);
            }
        }
    }

    /// A `password` column keeps a password field, an integer one an integer
    /// field, which gets the range of the column's type.
    fn check_widget(&self, col: &ColumnDef, kind: FormFieldType, field: &mut dyn FormField) {
        match kind.widget() {
            Widget::Password if field.field_type() != "password" || !field.is_password() => {
                panic!(
                    "{}",
                    tf(
                        error::MODEL_FORM_PASSWORD_REPLACED,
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
                    tf(
                        error::MODEL_FORM_INTEGER_REPLACED,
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
    }

    /// Each limit declared on the column is still held by the field.
    fn check_bounds(&self, col: &ColumnDef, kind: FormFieldType, bounds: &FieldBounds) {
        // The length of a binary column counts bytes: `cap_max_size` holds it.
        if !matches!(kind.widget(), Widget::Binary) {
            self.held_at_most(col, "max_length", col.max_length, bounds.max_length);
        }
        self.held_at_least(col, "min_length", col.min_length, bounds.min_length);
        self.held_at_most(col, "max", col.max_value, bounds.max_int);
        self.held_at_least(col, "min", col.min_value, bounds.min_int);
        self.held_at_most(col, "max", col.max_float, bounds.max_float);
        self.held_at_least(col, "min", col.min_float, bounds.min_float);

        if let sea_query::ColumnType::Decimal(Some((digits, places))) = col.col_type {
            let integer_digits = digits.saturating_sub(places) as usize;
            let places = places as usize;
            self.held_at_most(
                col,
                "decimal_places",
                Some(places),
                bounds.max_decimal_places,
            );
            if bounds.max_integer_digits.is_none_or(|f| f > integer_digits) {
                let declared = tf(label::DIGITS_BEFORE_POINT, &[integer_digits]);
                self.refuse_loosened(col, "max_digits", declared, bounds.max_integer_digits);
            }
        }
    }

    fn held_at_most<T: PartialOrd + Display>(
        &self,
        col: &ColumnDef,
        limit: &str,
        declared: Option<T>,
        held: Option<T>,
    ) {
        if let Some(max) = declared
            && held.as_ref().is_none_or(|held| *held > max)
        {
            self.refuse_loosened(col, limit, max.to_string(), held);
        }
    }

    fn held_at_least<T: PartialOrd + Display>(
        &self,
        col: &ColumnDef,
        limit: &str,
        declared: Option<T>,
        held: Option<T>,
    ) {
        if let Some(min) = declared
            && held.as_ref().is_none_or(|held| *held < min)
        {
            self.refuse_loosened(col, limit, min.to_string(), held);
        }
    }

    /// Stops on a field whose `limit` lets through more than its column.
    fn refuse_loosened<T: Display>(
        &self,
        col: &ColumnDef,
        limit: &str,
        declared: String,
        held: Option<T>,
    ) -> ! {
        let held = held.map_or_else(|| t(label::NO_LIMIT).into_owned(), |held| held.to_string());
        panic!(
            "{}",
            tf(
                error::MODEL_FORM_LOOSENED,
                &[
                    self.model_name.to_string(),
                    col.name.to_string(),
                    limit.to_string(),
                    declared,
                    held,
                ],
            )
        )
    }
}
