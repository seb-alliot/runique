//! A column to the field that suits its type.
use runique_dsl::ast::UploadType;
use sea_query::ColumnType;

use crate::{
    forms::{
        fields::{
            BinaryField, FileSize,
            boolean::BooleanField,
            choice::ChoiceField,
            datetime::{DateField, DateTimeField, TimeField},
            file::FileField,
            generic::GenericField,
            media::MediaField,
            number::NumericField,
            special::{ColorField, IPAddressField, JSONField, SlugField, UUIDField},
            text::TextField,
        },
        traits::form_field::FormField,
    },
    schema::ColumnDef,
    translation::t,
};

impl ColumnDef {
    /// Converts the column to a GenericField.
    /// Returns `None` if the column is auto-excluded.
    pub fn to_form_field(&self) -> Option<GenericField> {
        if self.ignored {
            return None;
        }
        let label = self.label.clone().unwrap_or_else(|| self.format_label());
        // Declared in the DSL: its type decides, never the column's name. A
        // file column is stored as String at the SQL level, so the file marker
        // is checked before the column type would route it to a TextField.
        let mut field = if let Some(field_type) = self.field_type {
            self.widget_field(field_type.widget())
        } else if self.is_file {
            self.file_field()
        } else {
            self.field_by_column_type()
        };
        field.set_label(&label);
        if self.is_required() && !self.auto_now && !self.auto_now_update {
            field.set_required(true, None);
        }
        Some(field)
    }

    /// A checkbox always answers: NOT NULL alone doesn't make it required,
    /// only a declared `required` does ("must be checked").
    fn is_required(&self) -> bool {
        let is_box = self.field_type == Some(runique_dsl::ast::FormFieldType::Bool)
            || matches!(self.col_type, ColumnType::Boolean);
        if is_box {
            self.required_declared
        } else {
            !self.nullable
        }
    }

    /// An upload field of the column's kind. `max_size` sets the model
    /// ceiling, which later bounds any form-level override via
    /// `set_max_size_bounded`.
    fn file_field(&self) -> GenericField {
        let name = self.name.as_str();
        let size = self.max_size.map(FileSize::bytes);
        match self.upload_type {
            Some(UploadType::Image) => {
                let mf = MediaField::image(name);
                size.map_or(mf.clone(), |s| mf.max_size(s)).into()
            }
            Some(UploadType::Audio) => {
                let mf = MediaField::audio(name);
                size.map_or(mf.clone(), |s| mf.max_size(s)).into()
            }
            Some(UploadType::Video) => {
                let mf = MediaField::video(name);
                size.map_or(mf.clone(), |s| mf.max_size(s)).into()
            }
            Some(UploadType::Document) => {
                let ff = FileField::document(name);
                size.map_or(ff.clone(), |s| ff.max_size(s)).into()
            }
            Some(UploadType::Any) | None => {
                let ff = FileField::any(name);
                size.map_or(ff.clone(), |s| ff.max_size(s)).into()
            }
        }
    }

    /// The field a column type calls for, when the DSL declared none.
    fn field_by_column_type(&self) -> GenericField {
        let name = self.name.as_str();
        match &self.col_type {
            ColumnType::String(_) => self.string_field(),
            ColumnType::Text => {
                let tf = if name.contains("description")
                    || name.contains("bio")
                    || name.contains("content")
                    || name.contains("message")
                    || name.contains("summary")
                    || name.contains("richtext")
                {
                    TextField::richtext(name)
                } else {
                    TextField::textarea(name)
                };
                self.capped(tf).into()
            }
            ColumnType::Integer
            | ColumnType::BigInteger
            | ColumnType::TinyInteger
            | ColumnType::SmallInteger
            | ColumnType::Unsigned
            | ColumnType::BigUnsigned => NumericField::integer(name).into(),
            ColumnType::Float | ColumnType::Double => NumericField::float(name).into(),
            ColumnType::Decimal(len) => {
                let nf = NumericField::decimal(name);
                match len {
                    Some((p, s)) => nf.decimal_len(*p, *s).into(),
                    None => nf.into(),
                }
            }
            ColumnType::Boolean => BooleanField::new(name).into(),
            ColumnType::Date => DateField::new(name).into(),
            ColumnType::Time => TimeField::new(name).into(),
            ColumnType::DateTime | ColumnType::Timestamp | ColumnType::TimestampWithTimeZone => {
                DateTimeField::new(name).into()
            }
            ColumnType::Uuid => UUIDField::new(name).into(),
            ColumnType::Enum { .. } => {
                let mut f = ChoiceField::new(name);
                for (value, label) in self.labeled_choices() {
                    f = f.add_choice(value, label);
                }
                f.into()
            }
            ColumnType::Json | ColumnType::JsonBinary | ColumnType::Array(_) => {
                JSONField::new(name).into()
            }
            ColumnType::Char(_) => TextField::text(name).into(),
            // Unsupported type (binary/blob/inet/cidr/interval…): falls back to a text field.
            // Logged so it stays visible (silent fallback otherwise), not a fatal error.
            other => {
                tracing::debug!(
                    field = %name,
                    col_type = ?other,
                    "{}",
                    t(runique_i18n::keys::framework::forms::log::UNSUPPORTED_COLUMN)
                );
                TextField::text(name).into()
            }
        }
    }

    /// A text column, read by its name: email, password, URL, slug, color,
    /// IP address, or plain text.
    fn string_field(&self) -> GenericField {
        let name = self.name.as_str();
        if name == "email" || name.ends_with("_email") {
            self.capped(TextField::email(name)).into()
        } else if name == "password" || name.ends_with("_password") || name.ends_with("_pwd") {
            self.capped(TextField::password(name)).into()
        } else if name == "url"
            || name.ends_with("_url")
            || name == "website"
            || name.ends_with("_website")
            || name.contains("http")
        {
            self.capped(TextField::url(name)).into()
        } else if name == "slug" || name.ends_with("_slug") {
            SlugField::new(name).into()
        } else if name == "color"
            || name.ends_with("_color")
            || name == "colour"
            || name.ends_with("_colour")
        {
            ColorField::new(name).into()
        } else if name == "ip" || name.ends_with("_ip") || name.contains("ip_address") {
            IPAddressField::new(name).into()
        } else {
            self.capped(TextField::text(name)).into()
        }
    }

    /// `tf` held to the column's `max_length`, never above what it already
    /// allowed. Its message is the field's default one, translated.
    fn capped(&self, tf: TextField) -> TextField {
        let Some(max_model) = self.max_length else {
            return tf;
        };
        let current = tf.config.max_length.as_ref().map(|c| c.value);
        tf.max_length(current.map_or(max_model, |f| max_model.min(f)), "")
    }

    /// The form field for a DSL type (`runique_dsl::field_type_rules`), with the bounds
    /// declared on the column.
    fn widget_field(&self, widget: runique_dsl::field_type_rules::Widget) -> GenericField {
        use runique_dsl::field_type_rules::Widget;

        use crate::forms::{
            config::field_config::NumericConfig,
            fields::choice::{CheckboxField, RadioField},
        };

        let name = self.name.as_str();
        let text = |tf: TextField| -> crate::forms::fields::generic::GenericField {
            let mut tf = self.capped(tf);
            if let Some(min) = self.min_length {
                tf = tf.min_length(min, "");
            }
            tf.into()
        };
        let float = |nf: NumericField| -> crate::forms::fields::generic::GenericField {
            let mut nf = nf;
            if let Some(min) = self.min_float {
                nf = nf.min(min, "");
            }
            if let Some(max) = self.max_float {
                nf = nf.max(max, "");
            }
            nf.into()
        };
        let choices = |mut f: ChoiceField| {
            for (value, label) in self.labeled_choices() {
                f = f.add_choice(value, label);
            }
            f
        };

        match widget {
            Widget::Text => text(TextField::text(name)),
            Widget::Textarea => text(TextField::textarea(name)),
            Widget::Richtext => text(TextField::richtext(name)),
            Widget::Plaintext => text(TextField::plaintext(name)),
            Widget::Email => text(TextField::email(name)),
            Widget::Url => text(TextField::url(name)),
            Widget::Phone => text(TextField::phone(name)),
            Widget::Password => text(TextField::password(name)),
            Widget::Integer { min, max } => {
                let mut nf = NumericField::integer_in(name, min, max);
                nf.config = NumericConfig::Integer {
                    min: self.min_value,
                    max: self.max_value,
                };
                nf.into()
            }
            Widget::Float => float(NumericField::float(name)),
            Widget::Decimal => {
                let mut nf = NumericField::decimal(name);
                if let ColumnType::Decimal(Some((p, s))) = self.col_type {
                    nf = nf.decimal_len(p, s);
                }
                float(nf)
            }
            Widget::Percent => NumericField::percent(name).into(),
            Widget::Bool => BooleanField::new(name).into(),
            Widget::Date => DateField::new(name).into(),
            Widget::Time => TimeField::new(name).into(),
            Widget::DateTime => DateTimeField::new(name).into(),
            Widget::File(kind) => {
                let size = self.max_size.map(FileSize::bytes);
                match kind {
                    runique_dsl::ast::UploadType::Image => {
                        let mf = MediaField::image(name);
                        size.map_or(mf.clone(), |s| mf.max_size(s)).into()
                    }
                    runique_dsl::ast::UploadType::Audio => {
                        let mf = MediaField::audio(name);
                        size.map_or(mf.clone(), |s| mf.max_size(s)).into()
                    }
                    runique_dsl::ast::UploadType::Video => {
                        let mf = MediaField::video(name);
                        size.map_or(mf.clone(), |s| mf.max_size(s)).into()
                    }
                    runique_dsl::ast::UploadType::Document => {
                        let ff = FileField::document(name);
                        size.map_or(ff.clone(), |s| ff.max_size(s)).into()
                    }
                    runique_dsl::ast::UploadType::Any => {
                        let ff = FileField::any(name);
                        size.map_or(ff.clone(), |s| ff.max_size(s)).into()
                    }
                }
            }
            Widget::Binary => {
                let mut bf = BinaryField::new(name);
                if let Some(limit) = self.field_type.and_then(|k| k.byte_limit(self.max_length)) {
                    bf = bf.max_size(limit.into());
                }
                bf.into()
            }
            Widget::Choice => choices(ChoiceField::new(name)).into(),
            Widget::Radio => {
                let mut f = RadioField::new(name);
                for (value, label) in self.labeled_choices() {
                    f = f.add_choice(value, label);
                }
                f.into()
            }
            Widget::Checkbox => {
                let mut f = CheckboxField::new(name);
                for (value, label) in self.labeled_choices() {
                    f = f.add_choice(value, label);
                }
                f.into()
            }
            Widget::MultiChoice => choices(ChoiceField::new(name).multiple()).into(),
            Widget::Color => ColorField::new(name).into(),
            Widget::Slug => SlugField::new(name).into(),
            Widget::Uuid => UUIDField::new(name).into(),
            Widget::Json => JSONField::new(name).into(),
            Widget::Ip => IPAddressField::new(name).into(),
        }
    }

    fn format_label(&self) -> String {
        self.name
            .split('_')
            .map(|word| {
                let mut chars = word.chars();
                match chars.next() {
                    None => String::new(),
                    Some(f) => f.to_uppercase().collect::<String>() + chars.as_str(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}
