//! Selection field: `ChoiceField` with groups, multi-select, and dynamic options.
use async_trait::async_trait;
use serde::Serialize;
use serde_json::{Value, json};

use crate::{
    aliases::ATera,
    component::keys::form::Field,
    forms::{config::field_config::FieldConfig, traits::form_field::FormField},
    translation::{t, tf},
};

/// Option for choice fields
#[derive(Clone, Debug, Serialize)]
pub struct ChoiceOption {
    pub value: String,
    pub label: String,
    pub selected: bool,
}

impl ChoiceOption {
    /// Creates a new option with the given submitted value and display label.
    pub fn new(value: &str, label: &str) -> Self {
        Self {
            value: value.to_string(),
            label: label.to_string(),
            selected: false,
        }
    }

    /// Marks this option as pre-selected.
    pub fn selected(mut self) -> Self {
        self.selected = true;
        self
    }
}

/// Marks the options holding one of `values`, and no other: an option declared
/// `selected()` is only the initial choice.
fn select_only(choices: &mut [ChoiceOption], values: &[&str]) {
    for choice in choices {
        choice.selected = values.contains(&choice.value.as_str());
    }
}

/// Dropdown `<select>` field. Use [`ChoiceField::multiple`] for multi-select.
#[derive(Clone, Serialize, Debug)]
pub struct ChoiceField {
    pub base: FieldConfig,
    pub choices: Vec<ChoiceOption>,
    pub multiple: bool,
}

impl ChoiceField {
    /// Creates an empty dropdown. Add options with [`choices`](ChoiceField::choices) or [`add_choice`](ChoiceField::add_choice).
    pub fn new(name: &str) -> Self {
        Self {
            base: FieldConfig::new(name, "select", Field::Select),
            choices: Vec::new(),
            multiple: false,
        }
    }

    /// Enables `<select multiple>`. Submitted value is a comma-separated string.
    pub fn multiple(mut self) -> Self {
        self.multiple = true;
        self.base.type_field = "select-multiple".to_string();
        self
    }

    /// Replaces all options at once.
    pub fn choices(mut self, choices: Vec<ChoiceOption>) -> Self {
        self.choices = choices;
        self
    }

    /// Appends a single option.
    pub fn add_choice(mut self, value: &str, label: &str) -> Self {
        self.choices.push(ChoiceOption::new(value, label));
        self
    }
}

field_base!(ChoiceField, label, required);

#[async_trait]
impl FormField for ChoiceField {
    fn to_value(&self) -> Result<Option<sea_orm::Value>, String> {
        crate::forms::fields::read_text_field(&self.base)
    }

    /// A `multiple()` select sends one value per selected option, which reach
    /// the field joined as `"a,b"`: each one is marked selected for re-display.
    fn set_value(&mut self, value: &str) {
        self.base.value = value.to_string();
        let selected: Vec<&str> = if self.multiple {
            value.split(',').map(str::trim).collect()
        } else {
            vec![value.trim()]
        };
        select_only(&mut self.choices, &selected);
    }

    async fn validate(&mut self) -> bool {
        if self.fails_required(runique_i18n::keys::framework::forms::error::SELECT_REQUIRED) {
            return false;
        }
        let val = self.base.value.trim();

        if !val.is_empty() && self.multiple {
            // Every selected value must be one of the choices, not the joined string.
            for selected in val.split(',').map(str::trim) {
                if !self.choices.iter().any(|c| c.value == selected) {
                    self.set_error(tf(
                        runique_i18n::keys::framework::forms::error::CHOICE_INVALID_VALUE,
                        &[selected],
                    ));
                    return false;
                }
            }
        } else if !val.is_empty() {
            // Check that the value exists in the choices
            let valid = self.choices.iter().any(|c| c.value == val);
            if !valid {
                self.set_error(
                    t(runique_i18n::keys::framework::forms::error::CHOICE_INVALID).to_string(),
                );
                return false;
            }
        }

        self.clear_error();
        true
    }

    fn render(&self, tera: &ATera) -> Result<String, String> {
        let mut context = self.base_context();
        context.insert("choices", &self.choices);
        context.insert("multiple", &self.multiple);

        self.render_template(tera, &context)
    }
}

/// A group of `<input type="radio">` buttons where one option can be selected.
#[derive(Clone, Serialize, Debug)]
pub struct RadioField {
    pub base: FieldConfig,
    pub choices: Vec<ChoiceOption>,
}

impl RadioField {
    /// Creates an empty radio group. Add options with [`choices`](RadioField::choices) or [`add_choice`](RadioField::add_choice).
    pub fn new(name: &str) -> Self {
        Self {
            base: FieldConfig::new(name, "radio", Field::Radio),
            choices: Vec::new(),
        }
    }

    /// Replaces all options at once.
    pub fn choices(mut self, choices: Vec<ChoiceOption>) -> Self {
        self.choices = choices;
        self
    }

    /// Appends a single option.
    pub fn add_choice(mut self, value: &str, label: &str) -> Self {
        self.choices.push(ChoiceOption::new(value, label));
        self
    }
}

field_base!(RadioField, label, required);

#[async_trait]
impl FormField for RadioField {
    fn to_value(&self) -> Result<Option<sea_orm::Value>, String> {
        crate::forms::fields::read_text_field(&self.base)
    }

    fn set_value(&mut self, value: &str) {
        self.base.value = value.to_string();
        select_only(&mut self.choices, &[value.trim()]);
    }

    async fn validate(&mut self) -> bool {
        if self.fails_required(runique_i18n::keys::framework::forms::error::SELECT_REQUIRED) {
            return false;
        }
        let val = self.base.value.trim();

        if !val.is_empty() {
            let valid = self.choices.iter().any(|c| c.value == val);
            if !valid {
                self.set_error(
                    t(runique_i18n::keys::framework::forms::error::CHOICE_INVALID).to_string(),
                );
                return false;
            }
        }

        self.clear_error();
        true
    }

    fn render(&self, tera: &ATera) -> Result<String, String> {
        render_group(self, &self.choices, tera)
    }

    fn to_json_value(&self) -> Value {
        json!(self.base.value)
    }

    fn to_json_required(&self) -> Value {
        json!(self.base.is_required)
    }

    fn to_json_attributes(&self) -> Value {
        json!(self.base.html_attributes)
    }
}

/// A group of checkboxes where multiple options can be selected simultaneously. Submitted value is a comma-separated string.
#[derive(Clone, Serialize, Debug)]
pub struct CheckboxField {
    pub base: FieldConfig,
    pub choices: Vec<ChoiceOption>,
}

impl CheckboxField {
    /// Creates an empty checkbox group. Add options with [`choices`](CheckboxField::choices) or [`add_choice`](CheckboxField::add_choice).
    pub fn new(name: &str) -> Self {
        Self {
            base: FieldConfig::new(name, "checkbox", Field::Checkbox),
            choices: Vec::new(),
        }
    }

    /// Replaces all options at once.
    pub fn choices(mut self, choices: Vec<ChoiceOption>) -> Self {
        self.choices = choices;
        self
    }

    /// Appends a single option.
    pub fn add_choice(mut self, value: &str, label: &str) -> Self {
        self.choices.push(ChoiceOption::new(value, label));
        self
    }
}
field_base!(CheckboxField, label, required);

#[async_trait]
impl FormField for CheckboxField {
    /// A list of choices lives in a table of its own, not in a column.
    fn to_value(&self) -> Result<Option<sea_orm::Value>, String> {
        Ok(None)
    }

    fn set_value(&mut self, value: &str) {
        // Expected format: "value1,value2,value3"
        self.base.value = value.to_string();
        let selected: Vec<&str> = value.split(',').map(str::trim).collect();
        select_only(&mut self.choices, &selected);
    }

    async fn validate(&mut self) -> bool {
        if self.fails_required(runique_i18n::keys::framework::forms::error::CHECKBOX_REQUIRED) {
            return false;
        }
        let val = self.base.value.trim();

        if !val.is_empty() {
            // Check that all selected values exist
            let selected_values: Vec<&str> = val.split(',').map(|s| s.trim()).collect();
            for sel_val in selected_values {
                if !self.choices.iter().any(|c| c.value == sel_val) {
                    self.set_error(tf(
                        runique_i18n::keys::framework::forms::error::CHOICE_INVALID_VALUE,
                        &[sel_val],
                    ));
                    return false;
                }
            }
        }

        self.set_error("".into());
        true
    }

    fn render(&self, tera: &ATera) -> Result<String, String> {
        render_group(self, &self.choices, tera)
    }
}

/// The group of options `choices` of `field` (radio buttons or checkboxes),
/// rendered with its meta.
fn render_group(
    field: &impl FormField,
    choices: &[ChoiceOption],
    tera: &ATera,
) -> Result<String, String> {
    let mut context = field.base_context();
    context.insert("choices", choices);
    context.insert("meta", &field.to_json_meta());
    field.render_template(tera, &context)
}
