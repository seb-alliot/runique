use std::sync::Arc;

use runique_i18n::keys::framework::{build::error, forms::hint};
use tera::{Kwargs, State, Tera};

use crate::component::{
    ComponentKey, Replacements, all,
    keys::form::{Field, FieldKey},
};
use crate::{
    aliases::ATera,
    config::RuniqueConfig,
    forms::{
        fields::{
            BinaryField, BooleanField, CheckboxField, ChoiceField, ColorField, DateField,
            DurationField, FileField, FileSize, HiddenField, HoneypotField, JSONField,
            NumericField, RadioField, SlugField, TextField, hidden::FormNameField,
        },
        form::{Forms, renderer::FormRenderer},
        traits::form_field::FormField,
    },
    templates::loader::TemplateLoader,
    translation::{t, tf},
};

/// What the application loads with `replaced`, and no file of a project.
fn load(replaced: &Replacements) -> Tera {
    let config = RuniqueConfig {
        dev: true,
        components: replaced.clone(),
        ..Default::default()
    };
    let mut tera = TemplateLoader::init(&config, Default::default()).unwrap();
    // The address carries a version that changes with the files.
    tera.register_filter("runique_static", |path: &str, _: Kwargs, _: &State| {
        format!("/r/{path}")
    });
    tera
}

fn runique() -> ATera {
    Arc::new(load(&Replacements::default()))
}

fn replaced(contents: &[(Field, &str)]) -> Replacements {
    let mut replaced = Replacements::default();
    for (key, content) in contents {
        replaced.add(key.component(), content);
    }
    replaced
}

/// `field` as a page shows it, its runs of spaces reduced to one.
fn html(mut field: impl FormField, label: &str, value: &str) -> String {
    let config = field.get_field_config_mut();
    config.form_name = Some("f");
    config.label = label.to_string();
    field.set_value(value);
    one_line(&field.render(&runique()).unwrap())
}

fn one_line(html: &str) -> String {
    html.split_whitespace().collect::<Vec<_>>().join(" ")
}

// ── Runique's own components: the HTML they had as templates ────────────────

#[test]
fn the_text_component_keeps_its_html() {
    let mut text = TextField::text("t").max_length(9, "");
    text.set_required(true, None);
    text.set_placeholder("p");
    text.set_error("bad".to_string());
    text.set_html_attribute("data-k", "v");
    assert_eq!(html(text, "T", "a\"b"), TEXT);
    assert_eq!(html(TextField::textarea("t"), "", "a\"b"), TEXTAREA);
    assert_eq!(html(TextField::password("t"), "", "secret"), PASSWORD);
}

#[test]
fn the_number_component_keeps_its_html() {
    let integer = NumericField::integer("n").min(1.0, "").max(9.0, "");
    assert_eq!(html(integer, "N", "5"), INTEGER);
    assert_eq!(
        html(NumericField::percent("n"), "", "5"),
        PERCENT.replace("HINT", &tf(hint::PERCENT, &[0, 100]))
    );
}

#[test]
fn the_choice_components_keep_their_html() {
    assert_eq!(html(BooleanField::new("b"), "B", "true"), BOOLEAN);
    let boxes = CheckboxField::new("c")
        .add_choice("a", "A")
        .add_choice("b", "B");
    assert_eq!(html(boxes, "C", "b"), CHECKBOX);
    let radio = RadioField::new("r")
        .add_choice("a", "A")
        .add_choice("b", "B");
    assert_eq!(html(radio, "R", "a"), RADIO);
    let mut select = ChoiceField::new("s")
        .add_choice("a", "A")
        .add_choice("b", "B");
    select.set_placeholder("-");
    assert_eq!(html(select, "S", "b"), SELECT);
}

#[test]
fn the_datetime_component_keeps_its_html() {
    let day = chrono::NaiveDate::from_ymd_opt(2026, 1, 2).unwrap();
    let mut date = DateField::new("d").min(day, "");
    date.set_readonly(true, None);
    assert_eq!(html(date, "D", "2026-10-02"), DATE);
    let duration = DurationField::new("d").min_seconds(60, "");
    assert_eq!(
        html(duration, "", "90"),
        DURATION.replace("HINT", &t(hint::DURATION))
    );
}

#[test]
fn the_file_component_keeps_its_html() {
    let file = FileField::any("u")
        .allowed_extensions(vec!["pdf", "txt"])
        .max_size(FileSize::bytes(1_572_864));
    let expected = FILE
        .replace("EXTENSIONS", &tf(hint::EXTENSIONS, &["pdf, txt"]))
        .replace("SIZE", &tf(hint::SIZE_MAX, &["1.5"]));
    assert_eq!(html(file, "U", ""), expected);
}

#[test]
fn the_color_component_keeps_its_html() {
    let mut color = ColorField::new("c");
    color.set_disabled(true, None);
    assert_eq!(html(color, "C", "#112233"), COLOR);
}

#[test]
fn the_special_component_keeps_its_html() {
    assert_eq!(
        html(SlugField::new("s"), "S", "x"),
        SLUG.replace("HINT", &t(hint::SLUG))
    );
    assert_eq!(
        html(JSONField::new("s"), "", "{}"),
        JSON.replace("HINT", &t(hint::JSON))
    );
}

#[test]
fn the_closed_components_keep_their_html() {
    assert_eq!(html(HiddenField::new("h"), "", "v"), HIDDEN);
    assert_eq!(html(HoneypotField::new("h"), "", ""), HONEYPOT);
    assert_eq!(html(FormNameField::new(), "", "f"), FORM_NAME);
}

#[test]
fn the_errors_component_keeps_its_html() {
    let errors = FormRenderer::new(runique())
        .render(&Default::default(), &["<x>".to_string()])
        .unwrap();
    assert_eq!(one_line(&errors), ERRORS);
}

// ── What each state writes ─────────────────────────────────────────────────

/// `field` readonly, then disabled.
fn locked(field: impl FormField + Clone) -> [String; 2] {
    let (mut readonly, mut disabled) = (field.clone(), field);
    readonly.set_readonly(true, None);
    disabled.set_disabled(true, None);
    [html(readonly, "L", ""), html(disabled, "L", "")]
}

/// HTML ignores `readonly` on these controls: left as such, they would look
/// editable while the server ignores what they send.
#[test]
fn a_locked_control_that_ignores_readonly_is_disabled() {
    let shown = [
        locked(BooleanField::new("x")),
        locked(CheckboxField::new("x").add_choice("a", "A")),
        locked(RadioField::new("x").add_choice("a", "A")),
        locked(ChoiceField::new("x").add_choice("a", "A")),
        locked(FileField::any("x")),
        locked(NumericField::range("x", 0.0, 9.0, 1.0)),
    ];
    for html in shown.iter().flatten() {
        assert!(html.contains(" disabled "), "{html}");
        assert!(!html.contains("readonly"), "{html}");
    }
}

#[test]
fn a_locked_json_textarea_says_so() {
    let [readonly, disabled] = locked(JSONField::new("x"));
    assert!(readonly.contains(r#"rows="10" readonly "#), "{readonly}");
    assert!(disabled.contains(r#"rows="10" disabled "#), "{disabled}");
}

#[test]
fn a_locked_color_locks_the_picker_and_its_text() {
    let [readonly, disabled] = locked(ColorField::new("x"));
    assert_eq!(readonly.matches(" disabled ").count(), 1, "{readonly}");
    assert_eq!(readonly.matches(" readonly ").count(), 1, "{readonly}");
    assert_eq!(disabled.matches(" disabled ").count(), 2, "{disabled}");
}

#[test]
fn a_bound_of_zero_is_written() {
    let integer = NumericField::integer("n").min_i64(0, "").max_i64(0, "");
    let integer = html(integer, "", "");
    assert!(integer.contains(r#"min="0" max="0""#), "{integer}");
    let duration = DurationField::new("n")
        .min_seconds(0, "")
        .max_seconds(0, "");
    let duration = html(duration, "", "");
    assert!(duration.contains(r#"min="0" max="0""#), "{duration}");
    assert!(duration.contains(&*t(hint::DURATION)), "{duration}");
}

#[test]
fn a_bound_nobody_declared_is_not_written() {
    for field in [NumericField::float("n"), NumericField::decimal("n")] {
        let min_only = html(field.clone().min(0.0, ""), "", "");
        assert!(min_only.contains(r#"min="0.0""#), "{min_only}");
        assert!(!min_only.contains("max="), "{min_only}");
        let max_only = html(field.max(0.0, ""), "", "");
        assert!(max_only.contains(r#"max="0.0""#), "{max_only}");
        assert!(!max_only.contains("min="), "{max_only}");
    }
    let mut column = NumericField::float("n");
    column.apply_column_type(&sea_orm::sea_query::ColumnType::Float);
    let column = html(column, "", "");
    assert!(
        !column.contains("min=") && !column.contains("max="),
        "the width of an f32 column: {column}"
    );
}

#[test]
fn a_text_writes_both_its_lengths() {
    for field in [TextField::text("t"), TextField::textarea("t")] {
        let html = html(field.min_length(2, "").max_length(9, ""), "", "");
        assert!(html.contains(r#"minlength="2" maxlength="9""#), "{html}");
    }
}

#[test]
fn a_locked_text_shows_its_message() {
    for field in [
        TextField::text("t").readonly("why"),
        TextField::text("t").disabled("why"),
    ] {
        let html = html(field, "", "");
        assert_eq!(html.matches("why").count(), 1, "{html}");
    }
}

/// `required` on each box of a group would ask for all of them.
#[test]
fn a_required_box_is_required_and_a_required_group_says_so_once() {
    let single = html(BooleanField::new("x").required(), "L", "");
    assert!(single.contains(" required "), "{single}");
    let group = CheckboxField::new("x")
        .add_choice("a", "A")
        .add_choice("b", "B")
        .required();
    let group = html(group, "L", "");
    assert!(
        group.contains(r#"<fieldset class="checkbox-fieldset" aria-required="true">"#),
        "{group}"
    );
    assert!(!group.contains(" required "), "{group}");
}

#[test]
fn a_required_field_is_marked_once_in_its_label_whatever_its_component() {
    const MARK: &str = r#"<span class="field-required text-danger" aria-hidden="true">*</span>"#;
    /// Required, required without a label, optional.
    fn marks(field: impl FormField + Clone) -> [usize; 3] {
        let mut required = field.clone();
        required.set_required(true, None);
        [
            html(required.clone(), "L", ""),
            html(required, "", ""),
            html(field, "L", ""),
        ]
        .map(|html| html.matches(MARK).count())
    }
    for (component, marks) in [
        ("text", marks(TextField::text("x"))),
        ("number", marks(NumericField::integer("x"))),
        ("boolean", marks(BooleanField::new("x"))),
        (
            "checkbox",
            marks(CheckboxField::new("x").add_choice("a", "A")),
        ),
        ("radio", marks(RadioField::new("x").add_choice("a", "A"))),
        ("select", marks(ChoiceField::new("x").add_choice("a", "A"))),
        ("datetime", marks(DateField::new("x"))),
        ("file", marks(FileField::any("x"))),
        ("color", marks(ColorField::new("x"))),
        ("special", marks(SlugField::new("x"))),
    ] {
        assert_eq!(marks, [1, 0, 0], "{component}");
    }
    let css = include_str!("../../../static/css/forms.css");
    let rule = ":where(.field-required) {\n    color: var(--runique-form-error-color, #ef4444);\n}";
    assert!(css.contains(rule), "the mark has the color of the errors");
}

/// The dot only separates two hints: none before the first one.
#[test]
fn the_hints_of_a_file_are_separated_and_nothing_else() {
    let size = tf(hint::SIZE_MAX_KB, &["300.0"]);
    let files = tf(hint::FILES_MAX, &[3]);
    let extensions = tf(hint::EXTENSIONS, &["pdf"]);
    let any = FileField::any("x").max_size(FileSize::kb(300));
    let pdf = any.clone().allowed_extensions(vec!["pdf"]);
    for (field, hints) in [
        (any.clone(), size.clone()),
        (any.max_files(3), format!("{size} · {files}")),
        (pdf.clone(), format!("{extensions} · {size}")),
        (pdf.max_files(3), format!("{extensions} · {size} · {files}")),
    ] {
        let html = html(field, "L", "");
        let expected = format!(r#"<div class="field-hints"> {hints} </div>"#);
        assert!(html.contains(&expected), "{html}");
    }
}

#[test]
fn a_file_field_without_extensions_writes_no_accept() {
    let any = html(FileField::any("x"), "L", "");
    assert!(!any.contains("accept"), "{any}");
    let binary = html(BinaryField::new("x"), "L", "");
    assert!(!binary.contains("accept"), "{binary}");
}

#[test]
fn every_file_field_shows_its_translated_size_limit() {
    let limit = tf(hint::SIZE_MAX, &["2.0"]);
    let two_mb = FileSize::mb(2);
    for html in [
        html(FileField::any("x").max_size(two_mb), "L", ""),
        html(BinaryField::new("x").max_size(two_mb.as_bytes()), "L", ""),
    ] {
        assert!(html.contains(&limit), "{html}");
    }
}

#[test]
fn a_percentage_says_its_own_bounds() {
    let percent = NumericField::percent("x").min(-2.5, "").max(50.0, "");
    let html = html(percent, "", "");
    assert!(html.contains(&tf(hint::PERCENT, &["-2.5", "50"])), "{html}");
}

#[test]
fn a_duration_says_its_unit_without_any_bound() {
    let html = html(DurationField::new("x"), "", "");
    assert!(html.contains(&*t(hint::DURATION)), "{html}");
}

/// The code shown is the value sent, and the only one: the picker has no name.
#[test]
fn the_text_of_a_color_is_the_control_sent() {
    let mut color = ColorField::new("c").required();
    color.set_html_attribute("data-k", "v");
    let html = html(color, "", "#abc");
    let (picker, text) = html.split_once(r#"<input type="text""#).unwrap();
    for sent in [r#" name="c" "#, " required ", r#" data-k="v" "#] {
        assert!(!picker.contains(sent), "{sent}: {picker}");
        assert!(text.contains(sent), "{sent}: {text}");
    }
    assert!(text.contains(r##" value="#abc" "##), "{text}");
}

/// A handler adds and replaces fields once `request.form(…)` named the form.
#[test]
fn a_field_added_or_replaced_in_a_named_form_renders_like_the_others() {
    let mut form = Forms::new("token");
    form.set_renderer(FormRenderer::new(runique()));
    form.field(&TextField::text("country").placeholder("pick").required());
    form.set_name("f");
    form.set_csp_nonce("n1");

    form.field(&TextField::text("late"));
    form.field_boxed(ColorField::new("color").into());
    form.field_choices("country", "Country", vec![("fr".into(), "France".into())]);

    form.render().unwrap();
    let fields = serde_json::to_value(&form).unwrap()["rendered_fields"].clone();
    let shown = |name: &str| one_line(fields[name].as_str().unwrap());
    assert!(shown("late").contains(r#" id="id_f-late" "#));
    assert!(shown("color").contains(r#"<script nonce="n1" "#));
    let country = shown("country");
    assert!(
        country.contains(r#"<select name="country" id="id_f-country" required >"#),
        "{country}"
    );
    assert!(country.contains(">pick</option>"), "{country}");
}

#[test]
fn every_error_has_the_same_class() {
    fn error(mut field: impl FormField) -> String {
        field.set_error("bad".to_string());
        html(field, "L", "")
    }
    for html in [
        error(TextField::text("x")),
        error(NumericField::integer("x")),
        error(BooleanField::new("x")),
        error(CheckboxField::new("x")),
        error(RadioField::new("x")),
        error(ChoiceField::new("x")),
        error(DateField::new("x")),
        error(FileField::any("x")),
        error(ColorField::new("x")),
        error(SlugField::new("x")),
    ] {
        assert!(html.contains("field-error-message"), "{html}");
    }
}

#[test]
fn the_script_of_a_color_carries_the_nonce_in_every_rendering() {
    const SCRIPT: &str = r#"<script nonce="n1" src="/r/js/color_picker.js" defer>"#;
    let mut form = Forms::new("token");
    form.set_renderer(FormRenderer::new(runique()));
    form.field(&ColorField::new("c"));
    form.set_name("f");
    form.set_csp_nonce("n1");
    assert!(form.render().unwrap().contains(SCRIPT), "full form");
    let fields = serde_json::to_value(&form).unwrap()["rendered_fields"].clone();
    assert!(
        fields["c"].as_str().unwrap().contains(SCRIPT),
        "field by field"
    );

    // Called by a page, which has the nonce in its own context.
    let mut color = ColorField::new("c");
    color.base.form_name = Some("f");
    let mut page = tera::Context::new();
    page.insert("csp_nonce", "n1");
    let html = runique()
        .render_component_with_implicits(
            "form.component.color",
            &color.base_context().unwrap(),
            &page,
            None,
            true,
        )
        .unwrap();
    assert!(html.contains(SCRIPT), "{html}");
}

/// Every color field brings the script: run again, it must leave alone the
/// pickers already set up.
#[test]
fn the_script_of_a_color_sets_up_a_picker_only_once() {
    let script = include_str!("../../../static/js/color_picker.js");
    let setup = script.split_once("function initColorPicker").unwrap().1;
    let (before_listening, _) = setup.split_once("addEventListener").unwrap();
    let (check, mark) = before_listening
        .split_once("if (container.runiqueColorPicker) return;")
        .expect("a picker already set up is skipped");
    assert!(mark.contains("container.runiqueColorPicker = true;"));
    assert!(!check.contains("container.runiqueColorPicker = true;"));
}

// ── The registry ────────────────────────────────────────────────────────────

#[test]
fn every_component_is_defined_under_its_name_and_only_once() {
    let tera = runique();
    let mut names: Vec<&str> = all().map(|c| c.name).collect();
    assert!(names.iter().all(|name| tera.contains_component(name)));
    names.sort_unstable();
    names.dedup();
    let forms = names.iter().filter(|name| name.starts_with("form."));
    assert_eq!(forms.count(), 15);
    assert_eq!(names.len(), all().count());
    let closed: Vec<&str> = all()
        .filter(|c| c.key.is_none() && c.name.starts_with("form."))
        .map(|c| c.name)
        .collect();
    assert_eq!(
        closed,
        [
            "form.internal.hidden",
            "form.internal.honeypot",
            "form.internal.form_name"
        ]
    );
}

/// A template without its key would never be loaded.
#[test]
fn every_template_of_a_component_has_its_key() {
    let known: Vec<&str> = all().map(|c| c.name).collect();
    let themes: &[&str] = if cfg!(feature = "admin") {
        &["form", "admin"]
    } else {
        &["form"]
    };
    for theme in themes {
        for folder in ["component", "block", "internal"] {
            let path = format!("{}/templates/{theme}/{folder}", env!("CARGO_MANIFEST_DIR"));
            let Ok(files) = std::fs::read_dir(path) else {
                continue;
            };
            for file in files {
                let file = file.unwrap().path();
                let name = format!("{theme}.{folder}.{}", file.file_stem().unwrap().display());
                assert!(known.contains(&name.as_str()), "{name} has no key");
            }
        }
    }
}

#[test]
fn a_field_key_is_read_back_from_its_name_and_from_no_other() {
    for key in FieldKey::all() {
        let name = serde_json::to_value(key).unwrap();
        assert_eq!(name, key.name());
        assert_eq!(serde_json::from_value::<FieldKey>(name).unwrap(), key);
    }
    assert!(serde_json::from_value::<FieldKey>("mine.html".into()).is_err());
}

#[test]
fn a_failed_render_names_the_component_and_the_argument() {
    // Never named: `form` is missing.
    let error = TextField::text("t").render(&runique()).unwrap_err();
    assert!(
        error.contains("form.component.text") && error.contains("`form`"),
        "{error}"
    );
}

// ── The replacements ────────────────────────────────────────────────────────

const MINE: &str = "{% component form.component.text(field: map, input_type, ...rest) %}\
                    <mine {{ input_type }}>{{ field.value }}</mine>\
                    {% endcomponent form.component.text %}";

/// The startup's checks on `contents`.
fn check(contents: &[(Field, &str)]) -> Result<(), String> {
    let replaced = replaced(contents);
    replaced.check_contents()?;
    replaced.check_signatures(&load(&Replacements::default()), &load(&replaced))
}

#[test]
fn a_replacement_is_served_escaped_and_the_others_stay_runiques() {
    check(&[(Field::Text, MINE)]).unwrap();
    let tera = Arc::new(load(&replaced(&[(Field::Text, MINE)])));
    let mut field = TextField::text("t");
    // A tag would be stripped by the field before the render: a quote is kept.
    field.set_value("a\"b");
    assert_eq!(field.render(&tera).unwrap(), "<mine text>a&quot;b</mine>");
    let mut secret = TextField::password("p");
    secret.set_value("secret");
    assert_eq!(secret.render(&tera).unwrap(), "<mine password></mine>");
    let mut hidden = HiddenField::new("h");
    hidden.set_value("v");
    assert_eq!(one_line(&hidden.render(&tera).unwrap()), HIDDEN);
}

#[test]
fn a_replacement_goes_through_runiques_tags() {
    let source = r#"{% component form.component.errors(errors) %}<link href="{% runique_static "css/a.css" %}">{% endcomponent %}"#;
    check(&[(Field::Errors, source)]).unwrap();
    let tera = Arc::new(load(&replaced(&[(Field::Errors, source)])));
    let html = FormRenderer::new(tera)
        .render(&Default::default(), &["x".to_string()])
        .unwrap();
    assert_eq!(html, r#"<link href="/r/css/a.css">"#);
}

/// Runique's own components, given back as replacements, are all accepted.
#[test]
fn runiques_signatures_fit_themselves() {
    for field in Field::ALL.iter().copied() {
        check(&[(field, field.component().content)]).unwrap();
    }
}

#[test]
fn the_same_component_twice_is_refused() {
    assert_eq!(
        check(&[(Field::Text, MINE), (Field::Text, MINE)]),
        Err(tf(
            error::COMPONENT_REPLACED_TWICE,
            &["component::keys::form::Field::Text"]
        ))
    );
}

#[test]
fn a_content_that_does_not_define_its_component_is_refused() {
    for (key, content) in [
        (Field::Text, "<input>"),
        (Field::Number, MINE),
        (
            Field::Text,
            "{# {% component form.component.text(...rest) %} #}<input>",
        ),
    ] {
        let component = key.component();
        assert_eq!(
            check(&[(key, content)]),
            Err(tf(
                error::COMPONENT_NOT_DEFINED,
                &[component.key.unwrap(), component.name]
            )),
            "{content}"
        );
    }
}

/// The refusal of a `form.component.errors` with these parameters.
fn refused(params: &str) -> String {
    let content = format!("{{% component form.component.errors({params}) %}}{{% endcomponent %}}");
    check(&[(Field::Errors, &content)]).unwrap_err()
}

#[test]
fn an_incompatible_signature_is_refused() {
    let key = "component::keys::form::Field::Errors";
    assert_eq!(
        refused(""),
        tf(error::COMPONENT_PARAM_NOT_DECLARED, &[key, "`errors`"])
    );
    for params in ["errors, title", "errors, @title", "title, ...rest"] {
        assert_eq!(
            refused(params),
            tf(error::COMPONENT_PARAM_NOT_PASSED, &[key, "`title`"]),
            "{params}"
        );
    }
    assert_eq!(
        refused("errors: string"),
        tf(
            error::COMPONENT_PARAM_TYPE,
            &[key, "errors", "string", "array"]
        )
    );
}

#[test]
fn a_parameter_runique_only_sometimes_passes_needs_a_default() {
    let content = "{% component form.component.text(field, rows, ...rest) %}{% endcomponent %}";
    assert_eq!(
        check(&[(Field::Text, content)]),
        Err(tf(
            error::COMPONENT_PARAM_NOT_PASSED,
            &["component::keys::form::Field::Text", "`rows`"]
        ))
    );
    let content =
        "{% component form.component.text(rows: number = 3, ...rest) %}{% endcomponent %}";
    assert_eq!(check(&[(Field::Text, content)]), Ok(()));
}

// ── The files of the project ────────────────────────────────────────────────

/// What loading a project whose only template is `name` answers.
fn load_file(name: &str) -> Result<(), String> {
    let dir = std::env::temp_dir().join(format!("rq_component_{}", uuid::Uuid::new_v4()));
    let path = dir.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "x").unwrap();
    let mut config = RuniqueConfig {
        dev: true,
        ..Default::default()
    };
    config.static_files.templates_dir = vec![dir.to_string_lossy().into_owned()];
    let loaded = TemplateLoader::init(&config, Default::default());
    let _ = std::fs::remove_dir_all(&dir);
    loaded.map(|_| ()).map_err(|e| {
        let message = e.to_string();
        assert!(message.contains(&path.display().to_string()), "{message}");
        message
    })
}

#[test]
fn a_file_with_the_old_name_of_a_component_is_refused() {
    for component in all().filter(|component| component.file.is_some()) {
        let message = load_file(component.file.unwrap()).unwrap_err();
        assert!(message.contains(component.name), "{message}");
        match component.key {
            Some(key) => assert!(
                message.contains(&format!(".with_component({key}")),
                "{message}"
            ),
            None => assert!(!message.contains("with_component"), "{message}"),
        }
    }
}

/// A component of Runique defined by a file of the project: Tera refuses the
/// second definition, `.with_component(…)` being the only way.
#[test]
fn a_file_cannot_define_a_component_of_runique() {
    let dir = std::env::temp_dir().join(format!("rq_component_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("mine.html"), MINE).unwrap();
    let mut config = RuniqueConfig {
        dev: true,
        ..Default::default()
    };
    config.static_files.templates_dir = vec![dir.to_string_lossy().into_owned()];
    let loaded = TemplateLoader::init(&config, Default::default());
    let _ = std::fs::remove_dir_all(&dir);
    let message = loaded.map(|_| ()).unwrap_err().to_string();
    assert!(message.contains("form.component.text"), "{message}");
}

#[test]
fn a_file_of_that_name_in_a_subfolder_is_the_projects() {
    assert_eq!(load_file("blog/base_string.html"), Ok(()));
    assert_eq!(load_file("base_text.html"), Ok(()));
}

// ── The HTML expected above ─────────────────────────────────────────────────

const TEXT: &str = r##"<div class="form-group mb-3" id="container_f-t"> <label for="id_f-t" class="form-label"> T <span class="field-required text-danger" aria-hidden="true">*</span> </label> <input type="text" id="id_f-t" name="t" value="a&quot;b" placeholder="p" maxlength="9" class="form-control is-invalid" required data-k="v" > <div class="invalid-feedback d-block field-error-message"> bad </div> </div>"##;
const TEXTAREA: &str = r##"<div class="form-group mb-3" id="container_f-t"> <textarea id="id_f-t" name="t" placeholder="" class="form-control " rows="10" >a&quot;b</textarea> </div>"##;
const PASSWORD: &str = r##"<div class="form-group mb-3" id="container_f-t"> <input type="password" id="id_f-t" name="t" autocomplete="new-password" placeholder="" class="form-control " > </div>"##;
const INTEGER: &str = r##"<div class="form-field number-field"> <label for="id_f-n" class="field-label"> N </label> <input type="number" name="n" id="id_f-n" value="5" min="1" max="9" step="1" > </div>"##;
const PERCENT: &str = r##"<div class="form-field number-field"> <input type="number" name="n" id="id_f-n" value="5" min="0.0" max="100.0" step="0.01" > <span class="field-helper-text">HINT</span> </div>"##;
const BOOLEAN: &str = r##"<div class="form-field boolean-field"> <label class="field-label"> <input type="checkbox" name="b" id="id_f-b" value="true" checked > <span class="checkbox-label"> B </span> </label> </div>"##;
const CHECKBOX: &str = r##"<div class="form-field checkbox-field"> <fieldset class="checkbox-fieldset"> <legend class="field-label"> C </legend> <label class="checkbox-option"> <input type="checkbox" name="c" id="id_f-c_0" value="a" > <span class="checkbox-label">A</span> </label> <label class="checkbox-option"> <input type="checkbox" name="c" id="id_f-c_1" value="b" checked > <span class="checkbox-label">B</span> </label> </fieldset> </div>"##;
const RADIO: &str = r##"<div class="form-field radio-field"> <fieldset class="radio-fieldset"> <legend class="field-label"> R </legend> <label class="radio-option"> <input type="radio" name="r" id="id_f-r_0" value="a" checked > <span class="radio-label">A</span> </label> <label class="radio-option"> <input type="radio" name="r" id="id_f-r_1" value="b" > <span class="radio-label">B</span> </label> </fieldset> </div>"##;
const SELECT: &str = r##"<div class="form-field select-field"> <label for="id_f-s" class="field-label"> S </label> <select name="s" id="id_f-s" > <option value="" >-</option> <option value="a" > A </option> <option value="b" selected> B </option> </select> </div>"##;
const DATE: &str = r##"<div class="form-field datetime-field"> <label for="id_f-d" class="field-label"> D </label> <input type="date" name="d" id="id_f-d" value="2026-10-02" min="2026-01-02" readonly > </div>"##;
const DURATION: &str = r##"<div class="form-field datetime-field"> <input type="number" name="d" id="id_f-d" value="90" min="60" step="1" > <span class="field-helper-text">HINT</span> </div>"##;
const FILE: &str = r##"<div> <label for="id_f-u" class="field-label"> U </label> <input type="file" name="u" id="id_f-u" accept=".pdf,.txt" > <div class="field-hints"> EXTENSIONS · SIZE </div> </div>"##;
const COLOR: &str = r##"<div class="form-field color-field"> <label for="id_f-c" class="field-label"> C </label> <div class="color-picker-container" data-color-picker> <input type="color" id="id_f-c" value="#112233" disabled class="color-picker" data-color-input > <input type="text" name="c" id="id_f-c_text" value="#112233" placeholder="#RRGGBB" maxlength="7" pattern="^#([0-9A-Fa-f]{3}){1,2}$" class="color-text-input" data-color-text disabled > </div> <script src="/r/js/color_picker.js" defer></script> </div>"##;
const SLUG: &str = r##"<div class="form-field special-field"> <label for="id_f-s" class="field-label"> S </label> <input type="text" name="s" id="id_f-s" value="x" class="special-input" > <span class="field-helper-text">HINT</span> </div>"##;
const JSON: &str = r##"<div class="form-field special-field"> <textarea name="s" id="id_f-s" placeholder="" rows="10" class="special-textarea" >{}</textarea> <span class="field-helper-text">HINT</span> </div>"##;
const HIDDEN: &str = r##"<input type="hidden" name="h" value="v">"##;
const HONEYPOT: &str = r##"<link rel="stylesheet" href="/r/css/hp.css"> <div class="hp-field" aria-hidden="true"><input type="text" name="h" tabindex="-1" autocomplete="off"></div>"##;
const FORM_NAME: &str = r##"<input type="hidden" name="runique_form" value="f">"##;
const ERRORS: &str =
    r##"<link rel="stylesheet" href="/r/css/forms.css"> <div class="form-error">&lt;x&gt;</div>"##;

/// A field that counts its renderings, and fails them all when `broken`.
#[derive(Clone, Debug)]
struct Counted {
    base: crate::forms::config::FieldConfig,
    rendered: Arc<std::sync::atomic::AtomicUsize>,
    broken: bool,
}

impl crate::forms::traits::form_field::FieldAccess for Counted {
    fn get_field_config(&self) -> &crate::forms::config::FieldConfig {
        &self.base
    }
    fn get_field_config_mut(&mut self) -> &mut crate::forms::config::FieldConfig {
        &mut self.base
    }
}

#[async_trait::async_trait]
impl FormField for Counted {
    fn accepts_column(&self, _column: &sea_orm::sea_query::ColumnType) -> bool {
        false
    }

    fn to_value(&self) -> Result<Option<sea_orm::Value>, String> {
        Ok(None)
    }

    async fn check(&mut self) -> Result<(), String> {
        Ok(())
    }

    fn render(&self, _tera: &ATera) -> Result<String, String> {
        self.rendered
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        match self.broken {
            true => Err("<broken>".to_string()),
            false => Ok("<i>counted</i>".to_string()),
        }
    }
}

/// What a page gets of a form holding a text field and a counted one, and how
/// many times the counted one was rendered.
fn shown_and_counted(broken: bool) -> (serde_json::Value, Forms, usize) {
    let rendered = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let mut form = Forms::new("token");
    form.set_renderer(FormRenderer::new(runique()));
    form.field(&TextField::text("counted"));
    form.field(&TextField::text("after"));
    *form.field_mut("counted").unwrap() = Box::new(Counted {
        base: crate::forms::config::FieldConfig::new("counted", "text", Field::Text),
        rendered: Arc::clone(&rendered),
        broken,
    });
    // As `Request::form` does: without a name, its hidden field cannot render.
    form.set_name("f");
    let shown = serde_json::to_value(&form).unwrap();
    let count = rendered.load(std::sync::atomic::Ordering::SeqCst);
    (shown, form, count)
}

#[test]
fn a_page_renders_each_field_once_for_the_full_form_and_its_own_tag() {
    let (shown, form, count) = shown_and_counted(false);
    assert_eq!(count, 1);
    assert_eq!(shown["rendered_fields"]["counted"], "<i>counted</i>");
    let full = shown["html"].as_str().unwrap();
    assert_eq!(full, form.render().unwrap(), "as rendered on its own");
    let (counted, after) = (full.find("counted</i>"), full.find(r#"name="after""#));
    assert!(counted.is_some() && counted < after, "{full}");
}

/// The full form stops at the field that fails; alone, the others still show.
#[test]
fn a_field_that_fails_is_shown_in_its_place_and_leaves_the_others() {
    let (shown, form, count) = shown_and_counted(true);
    assert_eq!(count, 1);
    assert!(form.render().is_err());
    let full = shown["html"].as_str().unwrap();
    assert!(
        full.starts_with("<p style='color:red'>Render error:"),
        "{full}"
    );
    assert!(full.contains("&lt;broken&gt;"), "{full}");
    let alone = |name: &str| shown["rendered_fields"][name].as_str().unwrap().to_string();
    assert!(alone("counted").contains("&lt;broken&gt;"));
    assert!(alone("after").contains(r#"name="after""#));
}
