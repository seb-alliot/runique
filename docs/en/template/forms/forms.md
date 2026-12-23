# Forms, context & pitfalls

## Form error handling

### Automatic display (via `{% form.xxx %}`)

When using `{% form.signup_form %}`, validation errors are **automatically rendered** under each relevant field. To change their HTML or the fields', see [Form components](/docs/en/formulaire/component).

### Manual display of global errors

```html
{% if signup_form.errors %}
    <div class="alert alert-warning">
        <ul>
            {% for field_name, error_msg in signup_form.errors %}
                <li><strong>{{ field_name }}:</strong> {{ error_msg }}</li>
            {% endfor %}
        </ul>
    </div>
{% endif %}
```

---

## Complete example: page with a form

```rust
// Rust handler
pub async fn signup(mut request: Request) -> AppResult<Response> {
    let form: SignupForm = request.form("signup");

    let validated = match ValidationForm::try_form(form, &request).await {
        Ok(validated) => validated,
        Err(form) => {
            // Not sent (first display): blank form, no flash.
            // Sent but invalid: re-render with the error flash.
            if !form.is_submitted() {
                context_update!(request => {
                    "title" => "Sign Up",
                    "signup_form" => &form,
                });
            } else {
                context_update!(request => {
                    "title" => "Validation Error",
                    "signup_form" => &form,
                    "messages" => flash_now!(error => "Please fix the errors"),
                });
            }
            return request.render("signup.html");
        }
    };

    match validated.save(&request.engine.db).await {
        Ok(_) => {
            success!(request.notices => "Welcome!");
            Ok(Redirect::to("/").into_response())
        }
        Err(form) => {
            context_update!(request => {
                "title" => "Validation Error",
                "signup_form" => &form,
                "messages" => flash_now!(error => "Please fix the errors"),
            });
            request.render("signup.html")
        }
    }
}
```

```html
{% extends "base.html" %}

{% block title %}{{ title }}{% endblock %}

{% block content %}
    <h1>{{ title }}</h1>
    {% messages %}
    <form method="post" action="/signup">
        {% form.signup_form %}
        <button type="submit" class="btn btn-primary">Sign up</button>
    </form>
{% endblock %}
```

---

## Auto-injected variables

These variables are automatically available in all templates:

| Variable | Type | Description |
|----------|------|-------------|
| `csrf_token` | `String` | Session CSRF token |
| `csp_nonce` | `String` | CSP nonce for inline scripts/styles |
| `messages` | `Vec<FlashMessage>` | Flash messages from the previous session |
| `debug` | `bool` | Debug mode status |
| `dev` | `bool` | `true` with `RUNIQUE_ENV=dev` |
| `current_user` | object | Signed-in account (`username`, `id`, rank…), absent for an anonymous visitor |
| `current_path` | `String` | Path of the current URL, without the query string |

---

## Common pitfall: variable name collision

When using `{% form.user %}`, the variable `user` **must be a form** (extracted via `request.form("name")`):

```rust
// ❌ ERROR: "user" is a SeaORM Model, not a form
context_update!(request => {
    "user" => &db_user,  // the form filter will crash!
});

// ✅ CORRECT: separate form and DB entity
context_update!(request => {
    "user" => &form,           // form → {% form.user %} works
    "found_user" => &db_user,  // Model → {{ found_user.email }}
});
```

---

## See also

| Section | Description |
| --- | --- |
| [Django-like tags](/docs/en/template/tags) | `{% form.xxx %}`, `{% csrf %}` |
| [Filters & functions](/docs/en/template/filters) | Low-level filters |

## Back to summary

- [Templates](/docs/en/template)
