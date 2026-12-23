# Form components

[← Template rendering](/docs/en/formulaire/templates)

---

Every form field is rendered by a Tera component, `form.component.*`. A project replaces one with `.with_component(key, content)` on the builder. The `{% form.x %}`, `{% form.x.field %}` and `{% form.x.js %}` tags don't change: they show the project's component as soon as it is given.

---

## List of components

The key is a variant of `component::form::Field`; `component` is in the prelude.

| Key | Component | Renders |
| --- | --- | --- |
| `Field::Text` | `form.component.text` | text, email, password, URL, phone, textarea, rich text |
| `Field::Number` | `form.component.number` | integer, float, decimal, percentage, range |
| `Field::Boolean` | `form.component.boolean` | a single checkbox, or a single radio button |
| `Field::Checkbox` | `form.component.checkbox` | a group of checkboxes |
| `Field::Radio` | `form.component.radio` | a group of radio buttons |
| `Field::Select` | `form.component.select` | a list, with one or several choices |
| `Field::Datetime` | `form.component.datetime` | date, time, date and time, duration |
| `Field::File` | `form.component.file` | file, media, binary |
| `Field::Color` | `form.component.color` | color |
| `Field::Special` | `form.component.special` | slug, UUID, JSON, IP address |
| `Field::Errors` | `form.component.errors` | the errors of the form itself, above its fields |

Replacing `Field::Text` therefore changes emails, passwords and textareas too.

The hidden field, the anti-bot trap field and the form's name (`form.internal.hidden`, `form.internal.honeypot`, `form.internal.form_name`) carry the security of the form: they have no key and can't be replaced.

demo-app's `/formulaires/composants` page shows every field with the default components.

---

## Replacing a component

Write the component in a file **outside the templates folder** (`TEMPLATES_DIR`), for example `components/form/text.html` at the root of the project. Inside the templates folder it would be loaded a second time, and Tera would refuse the double definition.

```html
{% component form.component.text(
    field: map,
    form: map,
    readonly: map,
    disabled: map,
    input_type: string,
    min_length: integer = none,
    max_length: integer = none,
    rows: integer = 10,
) %}
<div class="field{% if field.error %} field-invalid{% endif %}">
    {% if field.label %}
    <label for="id_{{ form.name }}-{{ field.name }}">
        {{ field.label }}{% if field.is_required.choice %} <span aria-hidden="true">*</span>{% endif %}
    </label>
    {% endif %}

    {% if input_type == "textarea" or input_type == "richtext" %}
    <textarea
        id="id_{{ form.name }}-{{ field.name }}"
        name="{{ field.name }}"
        rows="{{ rows }}"
        placeholder="{{ field.placeholder }}"
        {% if input_type == "richtext" %}class="richtext-editor"{% endif %}
        {% if min_length is not none %}minlength="{{ min_length }}"{% endif %}
        {% if max_length is not none %}maxlength="{{ max_length }}"{% endif %}
        {% if field.is_required.choice %}required{% endif %}
        {% if readonly.choice %}readonly{% endif %}
        {% if disabled.choice %}disabled{% endif %}
        {% for key, value in field.html_attributes %}{{ key }}="{{ value }}" {% endfor %}
    >{{ field.value }}</textarea>
    {% else %}
    <input
        type="{{ input_type }}"
        id="id_{{ form.name }}-{{ field.name }}"
        name="{{ field.name }}"
        value="{{ field.value }}"
        placeholder="{{ field.placeholder }}"
        {% if min_length is not none %}minlength="{{ min_length }}"{% endif %}
        {% if max_length is not none %}maxlength="{{ max_length }}"{% endif %}
        {% if field.is_required.choice %}required{% endif %}
        {% if readonly.choice %}readonly{% endif %}
        {% if disabled.choice %}disabled{% endif %}
        {% for key, value in field.html_attributes %}{{ key }}="{{ value }}" {% endfor %}
    >
    {% endif %}

    {% if field.error %}
    <p class="field-error">{{ field.error }}</p>
    {% endif %}
</div>
{% endcomponent form.component.text %}
```

Give it to the builder, in `src/main.rs`:

```rust
use runique::prelude::*;

let app = RuniqueApp::builder(config)
    .with_component(
        component::form::Field::Text,
        include_str!("../components/form/text.html"),
    )
    .routes(url::routes())
    .build()
    .await?;
```

Call `.with_component(…)` once for each component to replace. The content is compiled with the project, so a change needs a rebuild. `{% static %}`, `{% runique_static %}` and `{% link %}` work there as in a template, and values are escaped.

A component only sees its parameters: it has no access to the variables of the page. Don't write `{% csrf %}` in it: the form's first field already brings the token, and the start would be refused.

---

## Parameters

A parameter with a default value isn't always passed by Runique. Your signature must give it a default too. To ignore parameters, end the signature with `...rest`:

```html
{% component form.component.select(field: map, form: map, choices: array, ...rest) %}
```

### Shared by every field

Every component except `errors` receives these four parameters:

| Parameter | Content |
| --- | --- |
| `field: map` | the field's configuration (next table) |
| `form: map` | `form.name`, the form's name, which makes the `id` unique on the page |
| `readonly: map` | `readonly.choice` (boolean) and `readonly.message` |
| `disabled: map` | `disabled.choice` (boolean) and `disabled.message` |

| Key of `field` | Content |
| --- | --- |
| `name`, `label`, `placeholder` | the field's texts |
| `value` | current value; always empty for a password |
| `error` | error message, absent without an error |
| `is_required` | `choice` and `message` |
| `type_field` | the field's type (`text`, `number`, `date`, `select-multiple`…) |
| `html_attributes` | attributes set with `.attr(…)`, to write in a loop |

### Specific to each component

| Component | Parameters |
| --- | --- |
| `text` | `input_type: string`, `min_length: integer = none`, `max_length: integer = none`, `rows: integer = 10` |
| `number` | `config: map`, `field_hint: string = none` |
| `boolean` | `input_type: string`, `checked: bool`, `checked_value: string` |
| `checkbox`, `radio` | `choices: array`, `meta: map` |
| `select` | `choices: array`, `multiple: bool` |
| `datetime` | `min_date`, `max_date`, `min_time`, `max_time`, `min_datetime`, `max_datetime` (`string = none`), `min_seconds`, `max_seconds` (`integer = none`), `field_hint: string = none` |
| `file` | `is_file: bool`, `is_image: bool = false`, `multiple: bool = false`, `allowed_extensions: map = none`, `max_size: integer = none`, `max_size_mb: float = none`, `max_files: integer = none`, `max_width: integer = none`, `max_height: integer = none`, `extensions_hint`, `max_size_hint`, `max_files_hint`, `dimensions_hint` (`string = none`) |
| `color` | `@csp_nonce: string = none` |
| `special` | `field_hint: string`, `rows: integer = 10` |
| `errors` | `errors: array` (its only parameter) |

- Each item of `choices` has `value`, `label` and `selected`.
- `config` has a single key, the type of number: `Integer` (`min`, `max`), `Float`, `Decimal` and `Percent` (`value.min`, `value.max`), `Range` (`value.min`, `value.max`, `default`, `step`). A bound nobody declared is `none`: test it with `is not none`, since `{% if … %}` would also skip a bound of 0.
- The `*_hint` parameters are hints already translated into the visitor's language.
- `csp_nonce` is the request's nonce, to put on a `<script>` the component writes.

### Read-only

HTML ignores `readonly` on checkboxes, radio buttons, lists, files, ranges and the color picker. A component that replaces one of them writes `disabled` in both cases:

```html
{% if readonly.choice or disabled.choice %}disabled{% endif %}
```

On the server, a locked field is never read from the request, whatever HTML is shown.

---

## Checks at startup

`build()` checks the components, in development and in production. An error stops the start with a message, in the application's language, that names the component.

| Cause | Fix |
| --- | --- |
| two `.with_component(…)` for the same key | keep one |
| the content doesn't define the key's component | name the component `form.component.text` for `Field::Text`, and so on |
| the signature doesn't declare a parameter Runique passes | declare it, or end with `...rest` |
| the signature requires a parameter Runique doesn't always pass | give it a default value |
| a parameter is declared with another type | use the type from the tables above |
| the body reads a variable the signature doesn't declare | declare it; the message suggests the closest name when it looks like a typo |
| the body writes `{% csrf %}` | remove it |
| a project file has an old name, such as `base_string.html` | see below |

---

## Migrating from `base_*.html`

Before 4.1, a `base_string.html` file in the project's templates replaced Runique's. At the root of the templates folder, such a file now stops the start; in a subfolder, it is an ordinary template.

| Old file | Key |
| --- | --- |
| `base_string.html` | `Field::Text` |
| `base_number.html` | `Field::Number` |
| `base_boolean.html` | `Field::Boolean` |
| `base_checkbox.html` | `Field::Checkbox` |
| `base_radio.html` | `Field::Radio` |
| `base_select.html` | `Field::Select` |
| `base_datetime.html` | `Field::Datetime` |
| `base_file.html` | `Field::File` |
| `base_color.html` | `Field::Color` |
| `base_special.html` | `Field::Special` |
| `form_errors.html` | `Field::Errors` |
| `base_hidden.html`, `base_honeypot.html`, `base_form_name.html` | none: rename or delete the file |

1. Move the file out of the templates folder.
2. Wrap its content in `{% component … %}` and `{% endcomponent … %}`, with the component's parameters.
3. Give it to `.with_component(…)`.
4. Replace any remaining `{% include "base_string.html" %}` with `{% form.x.field %}`.

In Rust, `FieldConfig::new` takes a key in place of a template name:

```rust
// Before
FieldConfig::new("title", "text", "base_string.html");

// After
FieldConfig::new("title", "text", component::form::Field::Text);
```

`FieldConfig::template_name` is removed, and `FormField::template_name()` becomes `component_name()`, which returns the component's name (`form.component.text`). In a form's JSON, a field's `template_name` key becomes `component`.

---

← [**Template rendering**](/docs/en/formulaire/templates) | [**Full example**](/docs/en/formulaire/example) →
