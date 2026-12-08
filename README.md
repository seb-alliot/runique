# Runique — the Django developer experience, in type-safe Rust

![Rust](https://img.shields.io/badge/rust-1.94%2B-orange)
![Tests passing](https://img.shields.io/badge/tests-3702%20passing-green)
![License](https://img.shields.io/badge/license-MIT-green)
![Version](https://img.shields.io/badge/version-4.1.0--preview-blue)
[![Crates.io](https://img.shields.io/crates/v/runique)](https://crates.io/crates/runique)
[![GitHub stars](https://img.shields.io/github/stars/seb-alliot/runique?style=social)](https://github.com/seb-alliot/runique)
[![Runique](https://img.shields.io/badge/Runique-brightgreen)](https://runique.io)

Declare a model once, and you get the database table, the migration, a type-safe form, and a full admin panel — no extra wiring. Runique brings Django's productivity to Rust without asking you to give up Rust's safety or performance. It's built on Axum, SeaORM and Tera, and it stays out of your way once the boilerplate is gone.

> **Status, plainly:** active development. The framework crate (`runique`) is the source of truth; `demo-app` is a real application exercised against it, not a toy. The admin panel is in **preview**. Nothing below is dressed up — see the [known limits](https://runique.io/docs/en/limites) for the unfiltered version.

🌍 **Languages**: English | [Français](https://runique.io/readme/fr)

Documentation, comments and tests written with an AI: [why](https://runique.io/ai-usage/en).

---

## Declarative macros, not boilerplate

```rust
model! {
    Article,
    table: "articles",
    pk: id => Pk,
    enums: { Status: [Draft="Draft", Published="Published"], },
    {
        title:  text [required],
        slug:   text [unique],
        body:   richtext [required],
        status: choice [enum(Status), default: "Draft"],
        views:  int [default: 0],
    }
}
```

`model!` generates the SeaORM entity (`article::Model`) and its SQL migration (`runique makemigrations`) from the same declaration. Pair it with `#[form]` and you get a matching type-safe form, validated server-side and derivable straight from the schema. Register the resource with the typed `ModelAdmin` builder and the CRUD panel is already there — list view, search, filters, permissions, all of it:

```rust
use runique::admin::ModelAdmin;
use crate::entities::article;

fn articles() -> ModelAdmin<article::Entity> {
    use article::Column::*;
    ModelAdmin::new()
        .title("Articles")
        .list(|l| {
            l.display([Title, Status, Views])
                .filter([Status])
        })
        .form(|f| f.fields([Title, Body, Status]))
}
```

![Runique admin panel](docs/assets/dashboard_admin.png)

---

## Why Runique

Rust already has fast, low-level building blocks for the web — what it doesn't have is a framework that gives you Django's day-to-day productivity out of the box. Wiring an ORM, a template engine, a forms layer and an admin together yourself is a project of its own before you've written a single feature. Runique does that wiring for you, following one set of conventions, so the time goes into your app instead of your plumbing — and you keep Rust's type safety and performance the whole way through.

| Django (Python) | Runique (Rust) |
|---|---|
| `models.py` | `model!` → SeaORM entity + migration |
| `forms.py` | `#[form]` type-safe forms |
| `admin.py` | typed `ModelAdmin` builder |
| `urls.py` | `urlpatterns!` routing macro |
| Django templates | Tera (auto-escaped) |
| QuerySet | SeaORM + `search!` query DSL |
| middleware | ordered middleware slots |

For the full picture: [Runique vs Django](https://runique.io/comparatif/runique-vs-django).

---

## Security by default

None of this is bolted on afterward — it's part of the base you start from:

- CSRF protection compares tokens in constant time (`ct_eq`), so timing can't leak a match, and a form sent from another site is refused before the handler
- CSP ships with a per-response nonce, configurable through the builder
- Login is timing-safe (no user enumeration through response time) and passwords are hashed with Argon2
- Sessions persist to the database, their content encrypted, with authenticated sessions protected first when memory runs low
- Password reset tokens live in the database hashed with SHA-256, single-use, and hardened against IDOR
- Output is sanitized (ammonia) on top of Tera's own auto-escaping, and host validation is enforced

[Security policy](https://runique.io/docs/en/middleware)

---

## Quick start

> **Installing the `runique` command, by version**
>
> | Version | Install |
> | --- | --- |
> | 4.0.0, published on crates.io | `cargo install runique --features sqlite --locked` (`postgres` or `mysql` for those databases) |
> | 4.1.0, in development (this repository) | `cargo install --path runique/runique_cli --locked`, from the root of a clone |
> | 4.1.0, once published | `cargo install runique-cli --locked` (the three engines included) |
>
> From 4.1.0 on, the command lives in its own crate, `runique-cli`: see the [Changelog](https://github.com/seb-alliot/runique/blob/main/docs/en/CHANGELOG.md).

```bash
runique new myapp
cd myapp
runique migration up # creates the framework's tables (accounts, sessions, rights)
cargo run            # your app is a normal Rust binary
```

> Prefer plain `cargo run`. Wire the admin with `.with_admin(...)` and the
> typed `ModelAdmin` builder in `src/admin.rs` — no code generation step
> (see [Admin (preview)](#admin-preview)).

A trimmed-down `main.rs` (the full version lives in `demo-app/src/main.rs`):

```rust,no_run
use runique::prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = RuniqueConfig::from_env();
    let db = DatabaseConfig::from_env()?.build().connect().await?;

    RuniqueApp::builder(config)
        .routes(url::routes())
        .with_database(db)
        .statics()
        .build()
        .await
        .map_err(|e| -> Box<dyn std::error::Error> { Box::new(e) })?
        .run()
        .await?;
    Ok(())
}
```

Routes go through the `urlpatterns!` macro and come out as `Routes`, which the builder mounts on Axum:

```rust
pub fn routes() -> Routes {
    urlpatterns! {
        "/"          => view!{ index },        name = "index",
        "/blog/{id}" => view!{ blog_detail },  name = "blog_detail",
    }
    .rate_limit("/login", "login", view!(login_user), 10, 60, vec![Method::POST])
}
```

For the full walkthrough: [Installation](https://runique.io/docs/en/installation)

---

## What's in this repository

- `runique/` — the framework crate itself, the product and the source of truth
- `demo-app/` — a real application built against the framework, used to validate it
- `docs/` — documentation in English and French

Workspace version (source of truth): **4.1.0-preview**, in development. Last version published on crates.io: **4.0.0**.

---

## CLI

`runique` gives you (see `runique/runique_cli/src/main.rs`):

- `runique new <name>`
- `runique create-superuser`
- `runique test [file] [test]`
- `runique makemigrations --entities src/entities --migrations migration/src [--force]`
- `runique migration up | down [-n N] | status` (runs the project's `migration/` crate with `cargo run`, no `sea-orm-cli` needed)

There is no `runique start`: the app is a normal Rust binary (`cargo run`). Admin is plain Rust (`ModelAdmin` + `.with_admin(...)`), with no generation step.

---

## Admin (preview)

Admin is a typed builder — no macro, no generated files under `src/admins/`.

1. declare each resource with `ModelAdmin::<Entity>::new()` in `src/admin.rs`
2. register them on `AdminSite` via `.with_admin(admin::config)` in `main`
3. run with plain `cargo run`

Columns are SeaORM enums (`article::Column::Title`), so a typo fails at compile time; a secret column (a password) put in a list or a form is refused at startup. Permissions, list filters, search and forms are configured on the same builder.

Admin docs: [Admin](https://runique.io/docs/en/admin)

---

## Features and database backends

Enabled by default: `orm`, which brings SeaORM (entities, queries, migrations, sessions) but **no database driver**: a build with `orm` alone compiles, but neither the app nor `makemigrations` can connect to anything.

Pick exactly one backend explicitly: `sqlite`, `postgres`, `mysql` (mutually exclusive — enabling two at once is a compile error). Each one enables `orm` too, so `features = ["postgres"]` is enough. The `all-databases` feature stays available for multi-engine tooling that needs to talk to every backend at once.

---

## Sessions

`CleaningMemoryStore` stands in for the default `MemoryStore`, adding automatic cleanup of expired sessions, a two-tier watermark (128 MB / 256 MB) to keep memory bounded, and priority for authenticated sessions — they're the last to be purged under pressure, and they survive restarts through an encrypted database fallback.

Full reference: [Sessions](https://runique.io/docs/en/session)

---

## Tests and coverage

- Tests reported: **3702 passing** (98 ignored) across the workspace, 3462 of them in `runique`
- Coverage snapshot (`2026-11-08`, package `runique`, admin module included): functions **92.93%**, lines **93.00%**, regions **92.23%**

```bash
cargo llvm-cov --package runique --features all-databases,admin,test-utils --summary-only
```

Full per-file breakdown: [docs/couverture_test.md](docs/couverture_test.md)

---

## Documentation

- [Installation](https://runique.io/docs/en/installation)
- [Architecture](https://runique.io/docs/en/architecture)
- [Configuration](https://runique.io/docs/en/configuration)
- [Routing](https://runique.io/docs/en/routing)
- [Forms](https://runique.io/docs/en/formulaire)
- [Model/Schema](https://runique.io/docs/en/model)
- [Templates](https://runique.io/docs/en/template)
- [ORM](https://runique.io/docs/en/orm)
- [Middlewares](https://runique.io/docs/en/middleware)
- [Flash Messages](https://runique.io/docs/en/flash)
- [Examples](https://runique.io/docs/en/exemple)
- [Admin preview](https://runique.io/docs/en/admin)
- [Sessions](https://runique.io/docs/en/session)
- [Environment variables](https://runique.io/docs/en/env)

---

## Project status & resources

- [Project status](https://github.com/seb-alliot/runique/blob/main/docs/en/PROJECT_STATUS.en.md) — progress of versions 4.1 and 4.2
- [Changelog](https://github.com/seb-alliot/runique/blob/main/docs/en/CHANGELOG.md)
- [Upgrading from 3.0 to 4.0](https://github.com/seb-alliot/runique/blob/main/docs/en/MIGRATION-4.0.md)
- [Runique vs Django — feature comparison](https://runique.io/comparatif/runique-vs-django)
- [Crates.io](https://crates.io/crates/runique)
- [Security policy](https://github.com/seb-alliot/runique/blob/main/SECURITY.md)

---

## License

MIT — see [LICENSE](https://github.com/seb-alliot/runique/blob/main/LICENSE)
