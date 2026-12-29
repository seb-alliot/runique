# Project Structure Guide

Navigate the Runique Framework codebase.

**Version**: 4.1.0-preview — **Updated**: 2026-12-29

---

## Documents

Every document exists in English and in French.

| Document | English | Français |
|---|---|---|
| Presentation | [README.md](README.md) | [README.fr.md](README.fr.md) |
| Changelog | [CHANGELOG.md](docs/en/CHANGELOG.md) | [CHANGELOG.fr.md](docs/fr/CHANGELOG.fr.md) |
| Upcoming version | [PREVIEW.md](PREVIEW.md) | [PREVIEW.fr.md](PREVIEW.fr.md) |
| Upgrading from 3.0 to 4.0 | [MIGRATION-4.0.md](docs/en/MIGRATION-4.0.md) | [MIGRATION-4.0.fr.md](docs/fr/MIGRATION-4.0.fr.md) |
| Upgrading from 4.0 to 4.1 | [MIGRATION-4.1.md](docs/en/MIGRATION-4.1.md) | [MIGRATION-4.1.fr.md](docs/fr/MIGRATION-4.1.fr.md) |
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

A `mod.rs` declares and re-exports; the code is in the files beside it, named after what they hold. A folder with `mod.rs` alone keeps its code there. The unit tests of a folder are in its `tests/`.

### Entry Point
- **`lib.rs`** — public API, prelude, module exports

### `admin/` — Admin Panel (`admin` feature)
- **`config/`** — `admin_staging.rs` (`AdminStaging`, what `.with_admin(…)` sets), `settings.rs` (`AdminConfig`), `declared_route.rs`
- **`builder/`** — typed `ModelAdmin` + `AdminSite`: `model_admin.rs`, `list.rs`, `form.rs`, `site.rs`, `registered.rs` (the bridge to the type-erased router), `bulk_form.rs`, `confirm_form.rs`
- **`router/`** — CRUD handlers and routing: `routes.rs`, `model_routes.rs`, `login.rs`, `dashboard.rs`, `history.rs`, `admin_view.rs`, `context/` (what each page is rendered from), `crud/`, `account/`, `path/`, `permission/`
- **`template/`** — the pages and the checks on what a project changes in them: `page.rs`, `keys.rs`, `calls.rs`, `closed.rs`, `stylesheet.rs`, `trial.rs` (the pages showing a changed component, rendered once at startup)
- **`middleware/`** — `access.rs`: signed in, and allowed; `cache.rs`
- **`translation/`** — admin-specific i18n

### `acme/` — TLS certificates (`acme` feature)
- **`mod.rs`** — `obtain_certificate` (Let's Encrypt, ACME HTTP-01), `ChallengeStore`
- **`renewal.rs`** — when a certificate is renewed, where it is stored
- **`serve.rs`** — `RuniqueApp::run_with_acme`: port 80 for the challenge, port 443 for the application

### `aliases/` — Type aliases
- **`types.rs`** — `ADb`, `AEngine`, `JsonMap`, `StrMap`…; **`constructors.rs`** — what builds them

### `app/` — Application Lifecycle
- **`builder/`** — `app_builder.rs`: `RuniqueApp::builder(config)` / `RuniqueAppBuilder<S>`; `state.rs`: the once-only settings tracked in the type; `build.rs`: the order of the steps, each in a file beside it (`start.rs`, `checks.rs`, `templates.rs`, `routes.rs`, `static_files.rs`, `subprocess.rs`)
- **`runique_app.rs`** — `RuniqueApp` struct, `.run()` entry point
- **`staging/`** — builder stages: `core_staging.rs`, `middleware_staging.rs` (`.middleware(|m| …)`, which writes in `ServerConfig`), `middleware_stack.rs` (the slots, `SLOT_*`), `static_staging.rs`

### `atomic/` — Files written all or nothing
- **`mod.rs`** — re-export of `runique_atomic`

### `auth/` — Authentication
- **`session/`** — `login.rs`, `logout.rs`, `protect.rs`, `lifetime.rs` (how long a signed-in session lives)
- **`session/store/`** — where sessions are kept: `cleaning_store.rs` (`CleaningMemoryStore`, 128 MB / 256 MB watermarks), `session_db.rs` (`RuniqueSessionStore`, content encrypted), `freed_memory.rs` (the memory of purged sessions given back to the system)
- **`user/`** — `model.rs` (the built-in account), `runique_user.rs` (the `RuniqueUser` trait), `current_user.rs` (`CurrentUser`: the signed-in account as one request sees it), `authenticate.rs`, `forms.rs` (the login form)
- **`gate/`** — the typed gate: every guarded operation asks it for a proof, every write consumes one. `decision/` (`check`, `decide`, `operation`, `proof`, `refusal`, `rights`), `write/` (`guarded_write`, `save`, `change`, `bulk`), `account/` (`rank`, `rights_grid`, `membership`, `handover`, `group_transfer`)
- **`permissions/`** — `group`, `group_rights`, `user_groups` (SeaORM entities), `rank`, `rights`, `permission`, `load`
- **`password/`** — password reset: forgot, then reset through an emailed token (`config`, `forms`, `handlers`, `mail`)
- **`reset_token/`** — the single-use, hashed tokens of these resets
- **`history.rs`** — the audit trail (`eihwaz_history`)
- **`model_meta.rs`** — `ModelMeta`: what the gate knows about a model
- **`login_guard.rs`** — `LoginGuard` brute-force protection; **`login_required.rs`** — a route for signed-in accounts only

### `component/` — Tera components of the framework
- **`keys/`** — `component_key.rs` (`ComponentKey`), `form.rs` (`form::Field`, the keys of `form.component.*`, and `FieldKey`, the closed `form.internal.*` included), `admin.rs` (the components and blocks of the admin)
- **`registry.rs`** — every component and block Runique has, and the file names it refuses
- **`replacements.rs`** — what the project replaced, for the whole site or one model, and its checks at startup; **`signature.rs`**, **`closest.rs`** — the parameters compared, the closest name suggested
- **`block.rs`** — a block composed of components
- **`parse/`** — `source.rs`, `body.rs`, `model.rs`: the components a source defines, the variables their bodies read

Their HTML is in `runique/templates/form/`: `component/` for the ones a project may replace, `internal/` for the closed ones.

### `config/` — Configuration
- **`app.rs`** — `RuniqueConfig` struct
- **`server/`** — `ServerConfig` (`server_config.rs`), one folder per theme: `listen` (address, public URL), `domains` (accepted and linked hosts, proxies), `session` (durations, memory, cookie), `csrf` (exempt paths), `headers` (CSP, permissions, CORS), `tls` (HTTPS, certificate, HSTS), `security` (secret key, anti-bot field), `request_size`, `delivery` (compression, cache, error pages). What `.middleware(|m| …)` sets is there too: `CspConfig`, `HostConfig`, `CorsConfig`…
- **`static_files.rs`** — static file paths; **`asset_token.rs`** — `css_token()`, the `?v=` of the static files
- **`env.rs`** — `RUNIQUE_ENV`, `DEBUG`; **`lang.rs`** — the language of the site

### `http/` — What a handler receives
- **`request.rs`** — `Request`: the extractor handlers take; **`render.rs`** — its rendering
- **`context.rs`** — `RuniqueContext` (engine, session, CSRF, flash)
- **`extension.rs`** — `RequestExtensions` (injects the engine, which carries Tera and the config, CSRF, CSP nonce, current user)
- **`url_params.rs`** — path and query parameters

### `templates/` — Template engine (Tera)
- **`loader.rs`** — Tera engine initialization & template loader (`TemplateLoader`); **`preprocess.rs`** — Runique's tags rewritten for Tera
- **`filters/`** — `assets.rs` (static and media files), `form.rs`, `text.rs`, `dates.rs`, `csrf_field.rs`, `contrib.rs` (the filters and functions Tera 1 shipped by itself)
- **`url.rs`** — reverse routing in a template
- **`integrity.rs`** — the SRI of the static files

### `db/` — Database
- **`adb.rs`** — `ADb`, the framework's database handle (`ConnectionTrait` + `TransactionTrait`, wraps a test transaction with `test-utils`)
- **`config.rs`** — connection pool config, the slow queries said in the logs; **`url.rs`** — `DATABASE_URL` parsing; **`error.rs`** — what a connection error says
- **`engine.rs`**, **`builder.rs`** — engine detection, `DatabaseConfig` builder
- **`write.rs`** — `DbWrite`: the connection or the transaction a form writes through
- **`sql_dialect.rs`** — what sea-query doesn't translate per engine
- **`test_db.rs`** — `RuniqueDb`, a real connection or a test transaction (`test-utils`)

### `engine/` — Core Engine
- **`runique_engine.rs`** — `RuniqueEngine` (config, `db: ADb`, Tera, `close_user_sessions`, `extension::<T>()`)
- **`security.rs`** — `SecurityPolicies` (`engine.security`: the hosts, the linked hosts and the CSP header, prepared once)
- **`page_defaults.rs`** — `PageDefaults`: the values every page gets, converted for Tera once
- **`sessions.rs`** — `SessionStores` (`engine.sessions`: the memory store and the database store)

### `errors/` — Error Types
- **`types/`** — `build_error.rs` (`BuildError`, `BuildFailure`, `CheckError`, `CheckReport`), `app_error.rs` (`AppError`: the error a handler returns, turned into the response), `runique_error.rs` (`RuniqueError`, `RuniqueResult`), `payload_too_large.rs` (the 413 of Runique's own limits)
- **`debug/`** — what an error page is rendered from: `error_context.rs` (`ErrorContext`, `ErrorType`), `request_snapshot.rs`, `page_source.rs` (template source, package name and version), `tera_error_template.rs`

### `flash/` — Flash Messages
- **`message.rs`** — `FlashMessage` data structure
- **`extractor.rs`** — `Message`, the extractor that reads and writes them in the session

### `forms/` — Form System
- **`form/`** — `mod.rs` (`Forms`), `renderer.rs` (the whole form: its errors, its fields through their components, its scripts), `validator.rs`, `serialize.rs`, `database_error.rs` (a database error turned into a form error)
- **`validation_form/`** — `ValidationForm<F>` (validation proven by the type) in `mod.rs`, its `save` / `delete` in `write.rs`
- **`fields/`** — field types: `generic`, `text`, `password`, `number`, `boolean`, `choice`, `datetime`, `file`, `media`, `binary`, `special`, `hidden`
- **`fields/upload/`** — an uploaded file: `config`, `size`, `path`, `discard`, `transaction` (the file moved with its row)
- **`config/`** — a field's configuration: `field_config` (`FieldConfig`, `TextConfig`, `NumericConfig`, `FieldBounds`), `limit` (`Limit<T>`), `bool_choice`
- **`traits/`** — what a form implements: `runique_form` (`RuniqueForm`, `FormAccess`), `model_form` (`ModelForm`, form bound to a model), `form_entity` (`FormEntity`), `form_field` (`FormField`)
- **`schema/`** — a model's schema turned into form fields: `model`, `column`
- **`data/`** — from a form's values to its model's: `column_value` (field text → column value), `form_data` (values → entity types, `FormDataError`), `read_key`, `save` (the row a write points at)
- **`prisme/`** — the request body: `extractor` (`Prisme`, `prisme_pipeline`: CSRF check + body parsing, consumed via `request.form::<T>("name")`), `aegis` (body extraction), `multipart` (multipart reading, uploaded files), `staging` (the files kept until the form is accepted), `refusal`

### `log/` — Log channels
- **`config.rs`** — `RuniqueLog`; **`themes/`** — one file per category (`admin`, `auth`, `db`, `errors`, `forms`, `subprocess`…): its channels and the messages Runique writes there; **`messages.rs`** — `messages!`, which declares them; **`global.rs`** — the active configuration, the `log_level!` macro
- **`output/`** — `destination.rs` (`LogOutput`, `LogRotation`, `LogSink`: where the lines go), `file_format.rs` (`LogFormat`: text, JSON, Markdown)
- **`trace_ext.rs`** — `TraceResult`: for the projects: logs a `Result` that is otherwise dropped
- **`init.rs`** — `init_logging()`; **`subscriber.rs`** — what receives the lines

### `macros/` — Macros
- **`database/`** — `impl_objects!`, `search!` / `search_cond!` (`filter.rs`), `Objects` query builder (`objects.rs`, `query.rs`), list fields `HasLists` / `ListField` (`list.rs`), `found_or_404.rs`
- **`context/`** — `context!` / `context_update!` (`context_macros.rs`, `context_builder.rs`), flash macros `flash_now!` / `info!` / `success!` / `warning!` / `error!` (`flash.rs`)
- **`errors/`** — `impl_from_error!`
- **`forms/`** — `impl_form_access!` (`impl_form.rs`), `enums.rs`, `repeat_use.rs`
- **`template/`** — `include_templates.rs`

### `mailer/` — Email
- **`mod.rs`** — `Email`, `dispatch_email`, `MailerConfig`, `mailer_configured`

### `middleware/` — Middlewares outside of security
The slots are in `app/staging/middleware_stack.rs`; the middlewares of security are in `security/`.
- **`engine/`** — `extensions_middleware` (slot 0): puts the engine in the request's extensions
- **`dev/cache.rs`** — dev-mode cache control headers (slot 90)
- **`errors/`** — `error_pages.rs`: error handling middleware (slot 50: 500, 404, custom pages); `render.rs`, `fallback.rs`
- **`lang/`** — the language of each visitor (slot 40), the `/{lang}/…` routes (slot 52)
- **`session/current_account.rs`** — `auth_middleware` (slot 107): reads the signed-in account again on every request, `CurrentUser` or the session closed
- **`session/lifetime_upgrade.rs`** — `session_ttl_upgrade` (slot 105): the authenticated session lifetime

### `router/` — Routing
- **`urlpatterns.rs`** — `urlpatterns!` macro
- **`view.rs`** — `view!` macro (GET and POST on one route)
- **`routes.rs`** — `Routes`, what `urlpatterns!` produces
- **`register_url.rs`** — registry of URL names: `register_name_url`, `reverse`, `reverse_with_parameters`
- **`router_ext.rs`** — `RouterExt`: rate limit and login guard on a route

### `runique_test/` — Testing business logic (`test-utils` feature)
- **`builder.rs`**, **`transaction.rs`**, **`outcome.rs`**, **`expect.rs`** — `runique_test`, its rolled-back transaction, what a run gives back, `expect_db_error`

### `schema/` — Description of a model
- **`model_schema.rs`** — `ModelSchema`, with `column.rs`, `primary_key_def.rs`, `foreign_key.rs`, `index.rs`, `hooks.rs`, `schema_diff.rs`
- **`pk_type.rs`** — `Pk`, the primary key type chosen by feature

### `subprocess/` — A program beside the application (`subprocess` feature)
- **`upstream.rs`** — `Upstream`: a path prefix forwarded to the program; **`staging.rs`** — `SubProcessStaging`
- **`process/`** — `supervise.rs` (starts, watches and restarts the process), `free_port.rs`, `owned_port/` (whose port it is, per system)
- **`proxy/`** — `forward.rs`, `headers.rs` (CSRF, identity and headers handled by Runique), `websocket.rs` (a client's WebSocket joined to the upstream's)

### `security/` — What protects a site
One folder per theme, its middlewares included; their settings are in `config/server/`.
- **`csrf/`** — `middleware.rs` (slot 110, always active), `token.rs` (`CsrfToken`), `mask.rs`, `rotate.rs`, `exempt_paths.rs`, `refusal.rs`
- **`headers/`** — `security_headers.rs` (slot 80, always active: CSP, HSTS…), `csp_header.rs` (the CSP header prepared once, only the nonce changes per request), `csp_nonce.rs`, `cors.rs` (slot 30)
- **`hosts/`** — `allowed_hosts.rs` (slot 55), `https_redirect.rs` (slot 57, behind a proxy), `open_redirect.rs` (slot 70), `trusted_proxies.rs` (slot 10: the client's address)
- **`abuse/`** — `rate_limit.rs` (`RateLimiter`, 429 + `Retry-After`), `anti_bot.rs` (honeypot, slot 115), `expiring_counters.rs`
- **`html/`** — `escape.rs`, `sanitizer.rs`, `allowed_html.rs`: text escaped for HTML, rich text cleaned
- **`password/`** — Argon2 / Bcrypt / Scrypt hashing and verification: `config.rs` (`PasswordConfig`), `hasher.rs`, `service.rs`, `global.rs`
- **`session_cipher.rs`** — session encryption (`SessionKey`)

### `table_runique/` — The framework's own tables
- one file per table (`eihwaz_users.rs`, `eihwaz_sessions.rs`…) and `eihwaz_indexes.rs`; `mod.rs` lists their migrations

### Root files
- **`lib.rs`** — module declarations, the prelude, and `translation` (re-export of `runique_i18n`: `t`, `tf`, `Lang`)
- **`versions.rs`** — the crate's version and SeaORM's, read by the `runique` command

The constants of a part are in its `constants.rs` (a `constants/` folder for the admin: `messages.rs`, `route_names.rs`, `form_names.rs`): `admin/`, `auth/`, `errors/`, `flash/`, `forms/`, `subprocess/`, `templates/`. Those one file alone uses stay in that file.

### `utils/` — A row's key and fields
- **`row_key.rs`**, **`by_field_name.rs`**, **`with_primary_key.rs`** — read or set the key and the fields of a row whose type is generic

---

## Command (`runique/runique_cli/src/`)

- **`main.rs`** — reads the arguments; each command's logic is in its own module
- **`new_project/`** — `runique new`: layout, `SECRET_KEY`, the project's `migration` crate; `starter/` holds the files it copies
- **`master/`** — what the commands on a database share: `collect_data/` (the `.env`, cargo's metadata), `treat/`, `validate/` (what is refused before connecting), `apply/` (the connection)
- **`migration/orchestrator/`** — `makemigrations`: collects, orders, checks, then writes the batch all or nothing
- **`migration/builder_data/`** — what changed between the models and the database: `read/` (the models, the snapshots), `rename/`, `create/`, `update/`, `delete/`
- **`migration/data/`** — one folder per type a migration acts on: `table/`, `column/`, `key/`, `index/`, `primary_key/`, `enum_type/`, `enum_value/`, `enum_column/`
- **`migration/up/`**, **`down/`**, **`status/`** — `runique migration up | down | status`
- **`migration/utils/`** — what several commands call: `couples/`, `renames/`, `generated_modules/`, `database/`, `treat/`, `launch/`, `recover/`, `migration_status/`
- **`migration/runtime/`**, **`migration/types`** — what a generated migration calls while it runs; these paths don't change
- **`table_runique/`** — the command's copy of the framework's tables, compared with the original by the tests
- **`create_superuser/`**, **`test_runner/`** — `runique create-superuser`, `runique test`
- **`db/`**, **`utils/`** — the connection, the project's lock, the migration crate, the messages of a refusal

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
3. Forms: `runique/src/forms/form/mod.rs`
4. Middleware: `runique/src/middleware/`, `runique/src/security/`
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
