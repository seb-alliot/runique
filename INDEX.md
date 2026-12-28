# Project Structure Guide

Navigate the Runique Framework codebase.

**Version**: 4.1.0-preview — **Updated**: 2026-12-24

---

## Documents

Every document exists in English and in French.

| Document | English | Français |
|---|---|---|
| Presentation | [README.md](README.md) | [README.fr.md](README.fr.md) |
| Changelog | [CHANGELOG.md](docs/en/CHANGELOG.md) | [CHANGELOG.fr.md](docs/fr/CHANGELOG.fr.md) |
| Upcoming version | [PREVIEW.md](PREVIEW.md) | [PREVIEW.fr.md](PREVIEW.fr.md) |
| Upgrading from 3.0 to 4.0 | [MIGRATION-4.0.md](docs/en/MIGRATION-4.0.md) | [MIGRATION-4.0.fr.md](docs/fr/MIGRATION-4.0.fr.md) |
| Roadmap | [ROADMAP.md](docs/en/ROADMAP.md) | [ROADMAP.fr.md](docs/fr/ROADMAP.fr.md) |
| Project status | [PROJECT_STATUS.en.md](docs/en/PROJECT_STATUS.en.md) | [PROJECT_STATUS.md](docs/fr/PROJECT_STATUS.md) |
| Known issues | [KNOWN_ISSUES.md](docs/en/KNOWN_ISSUES.md) | [KNOWN_ISSUES.fr.md](docs/fr/KNOWN_ISSUES.fr.md) |
| Compatibility | [COMPATIBILITY.en.md](docs/en/COMPATIBILITY.en.md) | [COMPATIBILITY.md](docs/fr/COMPATIBILITY.md) |
| Running the tests | [TESTING.md](docs/en/TESTING.md) | [TESTING.fr.md](docs/fr/TESTING.fr.md) |
| Use of AI | [AI_USAGE.md](docs/en/AI_USAGE.md) | [AI_USAGE.fr.md](docs/fr/AI_USAGE.fr.md) |
| Security policy | [SECURITY.md](SECURITY.md) | [SECURITY.fr.md](SECURITY.fr.md) |
| Contributing | [CONTRIBUTING.md](CONTRIBUTING.md) | [CONTRIBUTING.fr.md](CONTRIBUTING.fr.md) |
| User documentation | [docs/en/](docs/en/README.md) | [docs/fr/](docs/fr/README.fr.md) |

`README`, `SECURITY` and `CONTRIBUTING` stay at the root: GitHub only shows them from there.

## Root Level

```
runique/
├── README.md, SECURITY.md, CONTRIBUTING.md   # + their `.fr.md`
├── INDEX.md                  # This file
├── LICENSE                   # MIT License
├── Cargo.toml                # Workspace configuration
├── Cargo.lock                # Dependency lock file
├── audit.toml                # Cargo audit configuration
│
├── docs/                     # EN/FR documentation: the documents above, then one folder per section
├── runique/                  # The framework crate, and the other crates of the workspace inside it
├── demo-app/                 # Test/validation application
└── target/                   # Build output (git-ignored)
```

---

## Crates

| Crate | Role |
|---|---|
| `runique/` | The framework |
| `runique/runique_cli/` | The `runique` command (`new`, `makemigrations`, `migration`, `create-superuser`, `test`). It doesn't depend on `runique` outside its tests |
| `runique/runique_dsl/` | Reads `model!{}` and `extend!{}` into an AST, for the macros and the command |
| `runique/derive_form/` | The procedural macros (`model!`, `extend!`, `#[form]`) |
| `runique/runique_i18n/` | The languages, the message keys and their translations |
| `runique/runique_atomic/` | Batches of files written all or nothing, repaired after a power cut |

---

## Framework Crate (`runique/src/`)

### Entry Point
- **`lib.rs`** — public API, prelude, module exports

### `admin/` — Admin Panel (`admin` feature)
- **`builder/`** — typed `ModelAdmin` + `AdminSite`: `model_admin.rs`, `list.rs`, `form.rs`, `site.rs`, `registered.rs` (the bridge to the type-erased router), `bulk_form.rs`, `confirm_form.rs`
- **`router/`** — CRUD handlers and routing: `routes.rs`, `context.rs`, `history.rs`, `crud/`, `account/`, `path/`, `permission/`
- **`template/`** — the pages and what a project may change in them: `page.rs`, `keys.rs`, `calls.rs`, `closed.rs`, `stylesheet.rs`, `trial.rs` (every page rendered once at startup)
- **`config/`** — `settings.rs` (admin configuration struct)
- **`middleware/`** — `access.rs`: signed in, and allowed
- **`translation/`** — admin-specific i18n

### `acme/` — TLS certificates (`acme` feature)
- **`mod.rs`** — `obtain_certificate` (Let's Encrypt, ACME HTTP-01), `ChallengeStore`
- **`renewal.rs`** — when a certificate is renewed, where it is stored
- **`serve.rs`** — `RuniqueApp::run_with_acme`: port 80 for the challenge, port 443 for the application

### `app/` — Application Lifecycle
- **`builder/`** — `RuniqueApp::builder(config)` / `RuniqueAppBuilder<S>` (`mod.rs`: once-only settings tracked in the type; `build.rs`: the order of the steps, each in a file beside it — `start.rs`, `checks.rs`, `templates.rs`, `routes.rs`, `static_files.rs`)
- **`runique_app.rs`** — `RuniqueApp` struct, `.run()` entry point
- **`staging/`** — builder stages, one file each: `core.rs`, `middleware.rs` (its settings are in `middleware/config/`), `applicator.rs` (the slots, `SLOT_*`), `admin.rs`, `statics.rs`

### `auth/` — Authentication
- **`session.rs`** — `login`/`auth_login`/`logout`, the authenticated session's lifetime
- **`current_user.rs`** — `CurrentUser`: the signed-in account as one request sees it
- **`gate/`** — the typed gate: every guarded operation asks it for a proof, every write consumes one (`check.rs`, `decide.rs`, `proof.rs`, `write.rs`, `save.rs`, `rank.rs`, `rights_grid.rs`, `membership.rs`, `transfer.rs`)
- **`permissions/`** — `group`, `group_rights`, `user_groups` (SeaORM entities), `rank`, `rights`
- **`history.rs`** — the audit trail (`eihwaz_history`)
- **`meta.rs`** — `ModelMeta`: what the gate knows about a model
- **`migrations_table.rs`** — the framework's own tables
- **`guard.rs`** — `LoginGuard` brute-force protection, `login_required`
- **`password.rs`** — password reset: forgot, then reset through an emailed token
- **`user.rs`**, **`user_trait.rs`**, **`form.rs`** — the built-in account, the `RuniqueUser` trait, the login form

### `component/` — Tera components of the framework
- **`mod.rs`** — `ComponentKey`, the registry, what the project replaced (`Replacements`) and the checks at startup
- **`form.rs`** — `form::Field` (the keys of `form.component.*`), `FieldKey` (the closed `form.internal.*` included)
- **`admin.rs`**, **`block.rs`**, **`model.rs`** — the components and blocks of the admin, and what one model changes on its own pages
- **`source.rs`**, **`body.rs`** — the components a source defines, the variables their bodies read

Their HTML is in `runique/templates/form/`: `component/` for the ones a project may replace, `internal/` for the closed ones.

### `config/` — Configuration
- **`app.rs`** — `RuniqueConfig` struct
- **`server/`** — `ServerConfig`, one folder per theme: `listen`, `domains` (accepted and linked hosts, proxies), `session` (durations, memory, cookie), `csrf`, `headers` (CSP, permissions, CORS), `tls` (HTTPS, certificate, HSTS), `security` (secret key), `limits`, `delivery` (compression, cache, error pages); `mod.rs` works out what links two themes
- **`static_files.rs`** — static file paths
- **`env.rs`** — `RUNIQUE_ENV`, `DEBUG`

### `http/` — What a handler receives
- **`request.rs`** — `Request`: the extractor handlers take, and its rendering helpers
- **`context.rs`** — `RuniqueContext` (engine, session, CSRF, flash)
- **`extension.rs`** — `RequestExtensions` (injects the engine, which carries Tera and the config, CSRF, CSP nonce, current user)
- **`url_params.rs`**, **`og_image.rs`** — path and query parameters; absolute image addresses

### `templates/` — Template engine (Tera)
- **`loader.rs`** — Tera engine initialization & template loader (`TemplateLoader`, `preprocess`)
- **`form.rs`** — form rendering Tera functions
- **`static_tera.rs`** — `static_url` filter, `| markdown`
- **`url.rs`** — `url` reverse routing function
- **`integrity.rs`** — the SRI of the static files
- **`contrib.rs`** — the filters and functions Tera 1 shipped by itself

### `db/` — Database
- **`adb.rs`** — `ADb`, the framework's database handle (`ConnectionTrait` + `TransactionTrait`, wraps a test transaction with `test-utils`)
- **`config.rs`** — connection pool config, `DATABASE_URL` parsing, the slow queries said in the logs
- **`engine.rs`**, **`builder.rs`** — engine detection, `DatabaseConfig` builder
- **`write.rs`** — `DbWrite`: the connection or the transaction a form writes through
- **`sql_dialect.rs`** — what sea-query doesn't translate per engine
- **`test_db.rs`** — `RuniqueDb`, a real connection or a test transaction (`test-utils`)

### `engine/` — Core Engine
- **`core.rs`** — `RuniqueEngine` (config, `db: ADb`, Tera, `close_user_sessions`, `extension::<T>()`)
- **`security.rs`** — `SecurityPolicies` (`engine.security`: CSP and its prepared header, allowed hosts, CSRF-exempt paths, Permissions-Policy, trusted proxies)
- **`page_defaults.rs`** — `PageDefaults`: the values every page gets, converted for Tera once
- **`sessions.rs`** — `SessionStores` (`engine.sessions`: the memory store and the database store)

### `errors/` — Error Types
- **`build.rs`** — build-time error types (`BuildError`, `BuildFailure`, `CheckError`, `CheckReport`)
- **`app_error.rs`** — `AppError`: the error a handler returns, turned into the response
- **`context.rs`** — `ErrorContext`, `ErrorType`: what an error page is rendered from
- **`debug_page.rs`** — what the debug page reads from the project (template source, package name and version)
- **`error.rs`** — `RuniqueError`, `RuniqueResult`: what went wrong, by kind
- **`payload_too_large.rs`** — the 413 of Runique's own limits
- **`request_snapshot.rs`** — what an error page keeps of the request

### `flash/` — Flash Messages
- **`message.rs`** — `FlashMessage` data structure
- **`extractor.rs`** — `Message`, the extractor that reads and writes them in the session

### `forms/` — Form System
- **`config/`** — a field's configuration: `field_config` (`FieldConfig`, `TextConfig`, `NumericConfig`, `FieldBounds`), `limit` (`Limit<T>`), `bool_choice`
- **`form.rs`** — `Forms` struct, `RuniqueForm` trait, `impl_form_access!`
- **`validation_form/`** — `ValidationForm<F>` (validation proven by the type) in `mod.rs`, its `save` / `delete` in `write.rs`, their tests in `tests.rs`
- **`database_error.rs`** — a database error turned into a form error (`Forms::database_error`)
- **`generic.rs`** — generic field implementation
- **`renderer.rs`** — renders the whole form: its errors, its fields through their components, its scripts
- **`validator.rs`** — validation logic
- **`traits/`** — what a form implements: `runique_form` (`RuniqueForm`, `FormAccess`), `model_form` (`ModelForm`, form bound to a model), `form_entity` (`FormEntity`), `form_field` (`FormField`)
- **`data/`** — from a form's values to its model's: `column_value` (field text → column value), `form_data` (values → entity types, `FormDataError`), `save` (the row a write points at)
- **`fields/`** — field types: `text`, `number`, `boolean`, `choice`, `datetime`, `file`, `media`, `binary`, `special`, `hidden`
- **`prisme/`** — the request body: `extractor` (`Prisme`, `prisme_pipeline`: CSRF check + body parsing, consumed via `request.form::<T>("name")`), `aegis` (body extraction), `multipart` (multipart reading, uploaded files), `refusal`

### `log/` — Log channels
- **`mod.rs`** — `RuniqueLog`, one file per category beside it (`admin.rs`, `auth.rs`, `db.rs`, `errors.rs`, `forms.rs`, `subprocess.rs`…), the `log_level!` macro
- **`output.rs`** — `LogOutput`, `LogRotation`, `LogSink`: where the lines go
- **`file_format.rs`** — `LogFormat`: how a file writes them (text, JSON, Markdown)
- **`trace_ext.rs`** — `TraceResult`: logs a `Result` that is otherwise dropped
- **`init.rs`** — `init_logging()`

### `macros/` — Macros
- **`database/`** — `impl_objects!`, `search!` / `search_cond!` (`filter.rs`), `Objects` query builder (`objects.rs`, `query.rs`), list fields `HasLists` / `ListField` (`list.rs`)
- **`context/`** — `context!` / `context_update!` (`context_simplifier.rs`), flash macros `flash_now!` / `info!` / `success!` / `warning!` / `error!` (`flash.rs`), `impl_from_error!` (`impl_error.rs`)
- **`forms/`** — `impl_form_access!` (`impl_form.rs`), `enums.rs`, `repeat_use.rs`
- **`template/`** — `const_template.rs`

### `mailer/` — Email
- **`mod.rs`** — `Email`, `dispatch_email`, `MailerConfig`, `mailer_configured`

### `middleware/` — Middleware
The slots are in `app/staging/applicator.rs`.
- **`config/`** — what `.middleware(|m| …)` sets, one file each: `compression_config`, `cors_config`, `csp_config` with `csp_sources` (`with_images(|i| i.data(true))`…), `host_config`, `permissions_policy_config`, `trusted_proxies_config`
- **`config/extensions.rs`** — `extensions_middleware` (slot 0): puts the engine in the request's extensions
- **`dev/cache.rs`** — dev-mode cache control headers
- **`errors/error.rs`** — error handling middleware (500, 404, custom pages)
- **`lang/`** — the language of each visitor, the `/{lang}/…` routes
- **`security/allowed_hosts.rs`** — `HostPolicy` middleware (slot 15)
- **`security/anti_bot.rs`** — honeypot / anti-bot heuristics
- **`security/csp.rs`** — `SecurityPolicy` (`default`, `strict`, `permissive`), security headers (slot 30), HTTPS redirect behind a proxy (slot 17)
- **`security/csp_header.rs`** — the CSP header prepared once, only the nonce changes per request
- **`security/csrf.rs`** — CSRF middleware (slot 60, always active)
- **`security/open_redirect.rs`** — open-redirect guard for `next`/redirect params
- **`security/permissions_policy.rs`** — `Permissions-Policy` header (allow/deny per feature)
- **`security/rate_limit.rs`** — `RateLimiter` with 429 + `Retry-After`
- **`security/trusted_proxies.rs`** — trusted proxy / client-IP resolution (CIDR, private nets)
- **`session/cleaning_store.rs`** — `CleaningMemoryStore` (128MB/256MB watermarks)
- **`session/freed_memory.rs`** — gives the memory of purged sessions back to the system
- **`session/session_db.rs`** — DB-backed session store, content encrypted
- **`session/auth.rs`** — `auth_middleware` (slot 57): reads the signed-in account again on every request, `CurrentUser` or the session closed
- **`session/ttl_upgrade.rs`** — `session_ttl_upgrade` (slot 55): the authenticated session lifetime

### `router/` — Routing
- **`urlpatterns.rs`** — `urlpatterns!` macro
- **`get_post.rs`** — `view!` macro (GET and POST on one route)
- **`routes.rs`** — `Routes`, what `urlpatterns!` produces
- **`register_url.rs`** — registry of URL names: `register_name_url`, `reverse`, `reverse_with_parameters`
- **`router_ext.rs`** — `RouterExt`: rate limit and login guard on a route

### `runique_test/` — Testing business logic (`test-utils` feature)
- **`builder.rs`**, **`transaction.rs`**, **`outcome.rs`**, **`expect.rs`** — `runique_test`, its rolled-back transaction, what a run gives back, `expect_db_error`

### `schema/` — Description of a model
- **`mod.rs`** — `ModelSchema`, with `column.rs`, `primary_key.rs`, `foreign_key.rs`, `index.rs`, `hooks.rs`
- **`pk.rs`** — `Pk`, the primary key type chosen by feature

### `subprocess.rs`, `subprocess/` — A program beside the application (`subprocess` feature)
- **`subprocess.rs`** — `Upstream`: forwards a path prefix, with CSRF, identity and headers handled by Runique
- **`supervise.rs`** — starts, watches and restarts the process
- **`websocket.rs`** — joins a client's WebSocket to the upstream's

### `security/` — Security primitives
- **`password.rs`** — Argon2 / Bcrypt / Scrypt hashing and verification, `PasswordConfig`
- **`csrf.rs`** — `CsrfToken`, mask / unmask
- **`csp_nonce.rs`** — `CspNonce`
- **`session_cipher.rs`** — session encryption (`SessionKey`)
- **`escape.rs`**, **`sanitizer.rs`** — text escaped for HTML, rich text cleaned
- **`reset_token/`** — single-use, hashed tokens for password resets

### Root files
- **`lib.rs`** — module declarations, the prelude, and `translation` (re-export of `runique_i18n`: `t`, `tf`, `Lang`)
- **`versions.rs`** — the crate's version and SeaORM's, read by the `runique` command
- **`atomic.rs`** — re-export of `runique_atomic`

Every constant is in the `constants.rs` of its part (a `constants/` folder for the admin: `messages.rs`, `route_names.rs`, `form_names.rs`): `admin/`, `auth/`, `errors/`, `flash/`, `forms/`, `security/`, `templates/`. The anti-bot's session key (`HP_FIELD_KEY`) is in `middleware/security/anti_bot.rs`, its only user.

### `utils/` — Utilities
- **`aliases/`** — `ADb`, `AEngine`, `JsonMap`, `StrMap`… type aliases
- one file per helper beside it (`row_key.rs`, `free_port.rs`, `owned_port/`…)

---

## Command (`runique/runique_cli/src/`)

- **`main.rs`** — reads the arguments; each command's logic is in its own module
- **`new_project/`** — `runique new`: layout, `SECRET_KEY`, the project's `migration` crate; `starter/` holds the files it copies
- **`master/`** — what the commands on a database share: `collect_data/` (the `.env`, cargo's metadata), `treat/`, `validate/` (what is refused before connecting), `apply/` (the connection)
- **`migration/orchestrator/`** — `makemigrations`: collects, orders, checks, then writes the batch all or nothing
- **`migration/builder_data/`** — what changed between the models and the database: `read/`, `rename/`, `create/`, `update/`, `delete/`
- **`migration/data/`** — one folder per type a migration acts on: `table/`, `column/`, `key/`, `index/`, `primary_key/`, `enum_type/`, `enum_value/`, `enum_column/`
- **`migration/up/`**, **`down/`**, **`status/`** — `runique migration up | down | status`
- **`migration/runtime/`** — what a generated migration calls while it runs
- **`table_runique/`** — the command's copy of the framework's tables, compared with the original by the tests
- **`create_superuser.rs`**, **`test_runner.rs`** — `runique create-superuser`, `runique test`

---

## Tests (`runique/tests/`)

**6540 tests passing across the workspace** (demo-app aside), 0 failing. Package `runique`: **4150 passing** (1301 unit + 2775 integration + 74 documentation). Three integration tests are ignored (`render_admin_pages` + 2 `migration up` against a live database): run them with `-- --ignored`. The `subprocess` feature adds its own.

```
tests/
├── mod.rs                    # Root: declares all test modules
├── helpers/                  # Shared test infrastructure
│   ├── server.rs             # build_engine(), test server
│   ├── pk.rs                 # keys that fit every `Pk` type
│   ├── request.rs            # get(), post(), request helpers
│   ├── assert.rs             # assert_body_str(), assert_status()
│   ├── db.rs                 # fresh_db() (SQLite)
│   ├── db_isolation.rs       # per-test transaction isolation
│   ├── db_postgres.rs        # fresh_db_postgres()
│   └── db_mysql.rs           # fresh_db_mysql()
├── admin/                    # registry, form filter, renderer, URL registry
├── app/                      # robots.txt, runique_app
├── auth/                     # admin auth, current user, login form, middlewares, session
├── config/                   # app config, builder, router, security, server, static
├── context/                  # RuniqueContext
├── templates/                # Tera filters, URL function, autoescape
├── db/                       # SQLite, Postgres, MySQL config tests
├── errors/                   # error rendering
├── flash/                    # flash manager
├── forms/                    # all form tests (aegis, fields, prisme, validator, renderer…)
├── http/                     # Request in templates, RuniqueContext, request extensions
├── js/                       # the admin's scripts (Node)
├── log/                      # the subscriber, in development and in production
├── macros/                   # context helper, register URL
├── middleware/               # CSRF, CSP, hosts, rate limit, login guard, session, auth
├── migration/                # column, diff, foreign key, generators, parser, schema, list fields, belongs_to…
├── reset_modes/              # shared by the password reset tests
├── router/                   # URL names, RouterExt
├── security/                 # passwords, sanitizer
├── subprocess/               # a real Node process behind Runique (`subprocess` feature)
├── test_builder/             # runique_test builder
└── utils/                    # constants, flash message, logging, password, sanitizer
```

Run coverage (excluding admin):
```bash
cargo llvm-cov --tests --package runique --ignore-filename-regex "admin" --summary-only
```

---

## Example Application (`demo-app/src/`)

```
demo-app/src/
├── main.rs                   # App entry point (RuniqueApp::builder)
├── url.rs                    # Route declarations
├── views.rs                  # Top-level view handlers
├── admin.rs                  # ModelAdmin + AdminSite registration
├── entities/                 # Models (model!{} / extend!{})
├── forms/                    # Form structs (RuniqueForm impls)
├── backend/                  # Domain handlers (auth, blog, doc, pages…)
└── runique_test/             # Business logic tests (`runique test`)
```

---

## Documentation (`docs/`)

```
docs/
├── en/                       # English docs, one folder per section
│   ├── admin/
│   ├── architecture/
│   ├── auth/
│   ├── configuration/
│   ├── env/
│   ├── exemple/
│   ├── flash/
│   ├── formulaire/
│   ├── installation/
│   ├── mailer/
│   ├── middleware/
│   ├── model/
│   ├── orm/
│   ├── routing/
│   ├── session/
│   └── template/
└── fr/                       # French docs (same sections)
```

---

## Quick Navigation

### Framework development
1. Public API: `runique/src/lib.rs`
2. App builder: `runique/src/app/builder/mod.rs`
3. Forms: `runique/src/forms/form.rs`
4. Middleware: `runique/src/middleware/`
5. Tests: `runique/tests/mod.rs`

### Adding a feature to demo-app
1. Entity: `demo-app/src/entities/`
2. Form: `demo-app/src/forms/`
3. Handler: `demo-app/src/backend/`
4. Route: `demo-app/src/url.rs`
5. Admin: `demo-app/src/admin.rs`

### Running tests
```bash
cargo test --workspace                     # all tests
cargo test --package runique               # framework only
cargo test --tests                         # integration only (no inline)
```

---

## Cargo Features

| Feature          | Description                              |
|------------------|------------------------------------------|
| `orm`            | SeaORM integration (default)             |
| `sqlite`         | SQLite — pick exactly one engine          |
| `postgres`       | PostgreSQL                               |
| `mysql`          | MySQL                                    |
| `all-databases`  | All three engines, explicit opt-in only (multi-engine tooling, docs.rs) |
| `big-pk`         | `Pk = i64` instead of `i32`          |
| `pk-uuid`        | `Pk = Uuid` (`Uuid::now_v7()`), mutually exclusive with `big-pk` |
| `pk-string`      | `Pk = String`, mutually exclusive with the two above |
| `admin`          | The admin panel, off by default          |
| `subprocess`     | A program started and watched beside the application |
| `acme`           | Automatic TLS via Let's Encrypt (ACME)   |
| `test-utils`     | `runique_test` builder, `Prisme::for_test`, `Forms::mark_validated` |
