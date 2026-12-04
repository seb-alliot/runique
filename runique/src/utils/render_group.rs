use crate::{
    forms::{fields::choice::ChoiceOption, traits::form_field::FormField},
    utils::aliases::ATera,
};

/// The group of options `choices` of `field` (radio buttons or checkboxes),
/// rendered with its meta.
pub(crate) fn render_group(
    field: &impl FormField,
    choices: &[ChoiceOption],
    tera: &ATera,
) -> Result<String, String> {
    let mut context = field.base_context();
    context.insert("choices", choices);
    context.insert("meta", &field.to_json_meta());
    field.render_template(tera, &context)
}
