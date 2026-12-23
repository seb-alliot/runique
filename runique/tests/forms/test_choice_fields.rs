// Tests — ChoiceField, RadioField, CheckboxField

use std::sync::Arc;

use runique::forms::{
    fields::choice::{CheckboxField, ChoiceField, ChoiceOption, RadioField},
    traits::form_field::FormField,
};
use tera::Tera;

use crate::helpers::tera::component;

fn minimal_tera() -> Arc<Tera> {
    let mut tera = Tera::default();
    for name in &[
        "form.component.select",
        "form.component.radio",
        "form.component.checkbox",
    ] {
        tera.add_raw_template(name, &component(name, "", ""))
            .unwrap();
    }
    Arc::new(tera)
}

fn options() -> Vec<ChoiceOption> {
    vec![
        ChoiceOption::new("a", "Option A"),
        ChoiceOption::new("b", "Option B"),
        ChoiceOption::new("c", "Option C"),
    ]
}

// ═══════════════════════════════════════════════════════════════
// ChoiceOption
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_choice_option_new() {
    let opt = ChoiceOption::new("val", "Label");
    assert_eq!(opt.value, "val");
    assert_eq!(opt.label, "Label");
    assert!(!opt.selected);
}

#[test]
fn test_choice_option_selected() {
    let opt = ChoiceOption::new("val", "Label").selected();
    assert!(opt.selected);
}

// ═══════════════════════════════════════════════════════════════
// ChoiceField (select)
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_choice_field_new() {
    let field = ChoiceField::new("pays");
    assert_eq!(field.base.name, "pays");
    assert_eq!(field.base.type_field, "select");
    assert!(!field.multiple);
}

#[test]
fn test_choice_field_multiple() {
    let field = ChoiceField::new("pays").multiple();
    assert!(field.multiple);
    assert_eq!(field.base.type_field, "select-multiple");
}

#[tokio::test]
async fn test_choice_field_vide_non_requis() {
    let mut field = ChoiceField::new("pays").choices(options());
    field.set_value("");
    assert!(field.validate().await);
}

#[tokio::test]
async fn test_choice_field_vide_requis() {
    let mut field = ChoiceField::new("pays").choices(options()).required();
    field.set_value("");
    assert!(!field.validate().await);
    assert!(field.error().is_some());
}

#[tokio::test]
async fn test_choice_field_requis_message_custom() {
    let mut field = ChoiceField::new("pays").choices(options());
    field.set_required(true, Some("Veuillez choisir"));
    field.set_value("");
    assert!(!field.validate().await);
    assert_eq!(field.error().unwrap(), "Veuillez choisir");
}

#[tokio::test]
async fn test_choice_field_valide() {
    let mut field = ChoiceField::new("pays").choices(options());
    field.set_value("a");
    assert!(field.validate().await);
    assert!(field.error().is_none());
}

#[tokio::test]
async fn test_choice_field_choix_invalide() {
    let mut field = ChoiceField::new("pays").choices(options());
    field.set_value("z");
    assert!(!field.validate().await);
    assert!(field.error().is_some());
}

#[test]
fn test_choice_field_add_choice() {
    let field = ChoiceField::new("pays")
        .add_choice("fr", "France")
        .add_choice("en", "Angleterre");
    assert_eq!(field.choices.len(), 2);
}

#[test]
fn test_choice_field_label() {
    let field = ChoiceField::new("pays").label("Pays");
    assert_eq!(field.base.label, "Pays");
}

// ═══════════════════════════════════════════════════════════════
// RadioField
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_radio_field_new() {
    let field = RadioField::new("genre");
    assert_eq!(field.base.name, "genre");
    assert_eq!(field.base.type_field, "radio");
}

#[tokio::test]
async fn test_radio_field_vide_non_requis() {
    let mut field = RadioField::new("genre").choices(options());
    field.set_value("");
    assert!(field.validate().await);
}

#[tokio::test]
async fn test_radio_field_vide_requis() {
    let mut field = RadioField::new("genre").choices(options()).required();
    field.set_value("");
    assert!(!field.validate().await);
    assert!(field.error().is_some());
}

#[tokio::test]
async fn test_radio_field_requis_message_custom() {
    let mut field = RadioField::new("genre").choices(options());
    field.set_required(true, Some("Choix requis"));
    field.set_value("");
    assert!(!field.validate().await);
    assert_eq!(field.error().unwrap(), "Choix requis");
}

#[tokio::test]
async fn test_radio_field_valide() {
    let mut field = RadioField::new("genre").choices(options());
    field.set_value("b");
    assert!(field.validate().await);
    assert!(field.error().is_none());
}

#[tokio::test]
async fn test_radio_field_choix_invalide() {
    let mut field = RadioField::new("genre").choices(options());
    field.set_value("x");
    assert!(!field.validate().await);
    assert!(field.error().is_some());
}

#[test]
fn test_radio_field_add_choice() {
    let field = RadioField::new("genre")
        .add_choice("m", "Masculin")
        .add_choice("f", "Féminin");
    assert_eq!(field.choices.len(), 2);
}

#[test]
fn test_radio_field_label() {
    let field = RadioField::new("genre").label("Genre");
    assert_eq!(field.base.label, "Genre");
}

// ═══════════════════════════════════════════════════════════════
// CheckboxField
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_checkbox_field_new() {
    let field = CheckboxField::new("interets");
    assert_eq!(field.base.name, "interets");
    assert_eq!(field.base.type_field, "checkbox");
}

#[tokio::test]
async fn test_checkbox_field_vide_non_requis() {
    let mut field = CheckboxField::new("interets").choices(options());
    field.set_value("");
    assert!(field.validate().await);
}

#[tokio::test]
async fn test_checkbox_field_vide_requis() {
    let mut field = CheckboxField::new("interets").choices(options()).required();
    field.set_value("");
    assert!(!field.validate().await);
    assert!(field.error().is_some());
}

#[tokio::test]
async fn test_checkbox_field_requis_message_custom() {
    let mut field = CheckboxField::new("interets").choices(options());
    field.set_required(true, Some("Sélectionnez au moins un"));
    field.set_value("");
    assert!(!field.validate().await);
    assert_eq!(field.error().unwrap(), "Sélectionnez au moins un");
}

#[tokio::test]
async fn test_checkbox_field_une_valeur_valide() {
    let mut field = CheckboxField::new("interets").choices(options());
    field.set_value("a");
    assert!(field.validate().await);
    assert!(field.error().is_none());
}

#[tokio::test]
async fn test_checkbox_field_plusieurs_valides() {
    let mut field = CheckboxField::new("interets").choices(options());
    field.set_value("a,b,c");
    assert!(field.validate().await);
    assert!(field.error().is_none());
}

#[tokio::test]
async fn test_checkbox_field_valeur_invalide() {
    let mut field = CheckboxField::new("interets").choices(options());
    field.set_value("z");
    assert!(!field.validate().await);
    assert!(field.error().is_some());
}

#[tokio::test]
async fn test_checkbox_field_mix_valide_invalide() {
    let mut field = CheckboxField::new("interets").choices(options());
    field.set_value("a,z");
    assert!(!field.validate().await);
    assert!(field.error().is_some());
}

#[test]
fn test_checkbox_field_set_value_marque_selected() {
    let mut field = CheckboxField::new("interets").choices(options());
    field.set_value("a,c");
    let selected: Vec<_> = field.choices.iter().filter(|c| c.selected).collect();
    assert_eq!(selected.len(), 2);
    assert!(field.choices[0].selected); // "a"
    assert!(!field.choices[1].selected); // "b"
    assert!(field.choices[2].selected); // "c"
}

#[test]
fn test_checkbox_field_add_choice() {
    let field = CheckboxField::new("interets")
        .add_choice("sport", "Sport")
        .add_choice("musique", "Musique");
    assert_eq!(field.choices.len(), 2);
}

#[test]
fn test_checkbox_field_label() {
    let field = CheckboxField::new("interets").label("Centres d'intérêt");
    assert_eq!(field.base.label, "Centres d'intérêt");
}

// ═══════════════════════════════════════════════════════════════
// render() — couverture Tera
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_choice_field_render_ok() {
    let tera = minimal_tera();
    let field = ChoiceField::new("pays").add_choice("fr", "France");
    assert!(field.render(&tera).is_ok());
}

#[test]
fn test_choice_field_render_missing_template_err() {
    let tera = Arc::new(Tera::default());
    let field = ChoiceField::new("pays");
    assert!(field.render(&tera).is_err());
}

#[test]
fn test_radio_field_render_ok() {
    let tera = minimal_tera();
    let field = RadioField::new("genre").add_choice("m", "M");
    assert!(field.render(&tera).is_ok());
}

#[test]
fn test_checkbox_field_render_ok() {
    let tera = minimal_tera();
    let field = CheckboxField::new("tags").add_choice("a", "A");
    assert!(field.render(&tera).is_ok());
}

// Regression: a `multiple()` select with two options picked was refused — the
// joined value "fr,de" was compared whole to each choice.
#[tokio::test]
async fn test_choice_field_multiple_accepts_several_values() {
    use runique::forms::traits::form_field::FormField;
    let mut field = ChoiceField::new("pays")
        .multiple()
        .add_choice("fr", "France")
        .add_choice("de", "Allemagne")
        .add_choice("it", "Italie");
    field.set_value("fr,de");
    assert!(field.validate().await, "{:?}", field.error());
    let selected: Vec<&str> = field
        .choices
        .iter()
        .filter(|c| c.selected)
        .map(|c| c.value.as_str())
        .collect();
    assert_eq!(selected, ["fr", "de"], "marked for re-display");

    field.set_value("fr,xx");
    assert!(!field.validate().await, "an unknown value is still refused");
}

/// An option declared `selected()` is the initial choice: a value replaces it.
#[test]
fn test_a_value_replaces_the_option_selected_at_first() {
    fn chosen(choices: &[ChoiceOption]) -> Vec<&str> {
        choices
            .iter()
            .filter(|c| c.selected)
            .map(|c| c.value.as_str())
            .collect()
    }
    let initial = || {
        vec![
            ChoiceOption::new("a", "A").selected(),
            ChoiceOption::new("b", "B"),
        ]
    };
    let mut list = ChoiceField::new("x").choices(initial());
    let mut radio = RadioField::new("x").choices(initial());
    for (value, expected) in [("b", vec!["b"]), ("", vec![])] {
        list.set_value(value);
        radio.set_value(value);
        assert_eq!(chosen(&list.choices), expected, "list, {value:?}");
        assert_eq!(chosen(&radio.choices), expected, "radio, {value:?}");
    }
}
