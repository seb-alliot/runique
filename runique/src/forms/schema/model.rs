//! A model's schema to its form: which columns become fields, in which order,
//! and the limits they are held to.

use crate::{forms::Forms, schema::ModelSchema};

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
        use runique_dsl::field_type_rules::Widget;

        let columns = self.columns_to_fill();
        for col in columns.iter().filter(|c| !c.ignored) {
            let Some(field) = form.field_mut(&col.name) else {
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
            if let Some(field) = form.field_mut(&col.name) {
                field.apply_column_type(&col.col_type);
            }
        }
    }
}
