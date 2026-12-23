# Forms

## Table of Contents

- [Overview](#overview)
- [Form extraction: `request.form("name")`](/docs/en/formulaire/prisme)
- [RuniqueForm trait](/docs/en/formulaire/trait)
  - Base structure
  - Trait methods
  - `is_valid()` pipeline
- [Typed conversion helpers](/docs/en/formulaire/helpers)
  - Columns set by the code: `add_value`
  - Reading and changing fields: `fields`, `field_mut`, `fields_mut`
- [Field types](/docs/en/formulaire/fields)
  - TextField, NumericField, BooleanField, ChoiceField, RadioField…
  - Summary table
- [Database errors](/docs/en/formulaire/errors)
- [Template rendering](/docs/en/formulaire/templates)
- [Form components](/docs/en/formulaire/component)
  - List, parameters and replacement
  - Checks at startup
  - Migrating from `base_*.html`
- [Full example & common pitfalls](/docs/en/formulaire/example)

---

## Overview

Runique has a form system inspired by Django. There are **two approaches**:

1. **Manual**: define fields via the `RuniqueForm` trait.
2. **Automatic**: derive a form from a `model!` schema with `#[form(...)]`.

Forms are built from the request by `request.form("name")`, which names them and only fills (and CSRF-checks) the one the request sends back. `ValidationForm::try_form` validates it when it was submitted (formats through the `validator` crate, password hashing per the `PasswordConfig`); a validated entity form is then written with `save` / `delete`.

---

## Next steps

← [**Routing**](/docs/en/routing) | [**Templates**](/docs/en/template) →
