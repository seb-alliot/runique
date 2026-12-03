🌍 **Languages**:[English](https://github.com/seb-alliot/runique/blob/main/docs/en/CHANGELOG.md) | [Français](https://github.com/seb-alliot/runique/blob/main/docs/fr/CHANGELOG.fr.md)

# Changelog

All notable changes to this project will be documented in this file.

---

## [4.1.0] - unreleased

### Security

* **`login_required` trusted the session alone**: it let a request through as soon as an id was in the session. If closing the session of a deactivated account failed (store down), that account still passed the route. It now relies on the account the auth middleware read from the database.
* **`X-Forwarded-For`: an unreadable entry was skipped**: behind a proxy that writes `ip:port`, the address on its left, which the client can forge, was taken for the client's. An entry that is not an address now stops the walk, and the connection's IP is kept.
* **Rate limit bypass over IPv6**: each address had its own allowance, while an IPv6 subscriber holds a whole `/64`. An IPv6 address is now counted by its `/64` prefix; an IPv4 address seen through an IPv6 socket (`::ffff:1.2.3.4`) is still counted alone.
* **URL field: only `http` and `https` pass**: `TextField::url` accepted any scheme, and relied on the word `javascript:` being removed from the text, which could be bypassed (`java<TAB>script:`, read as `javascript:` by a browser). The URL is now read by the parser browsers follow and must be absolute, in `http` or `https`. **To check**: a URL field that received `ftp://`, `mailto:` or a relative URL now refuses them.
* **Empty host**: an empty `Host` (`Host: .`) no longer matches any entry of the list, even an empty one.
* **`cleaned` could return a URL value that was never validated**: when a field was empty, `cleaned("x")` returned the path or query string parameter of the same name instead, with none of the field's rules applied. A link `/profile/edit?bio=text` was enough: the victim left the field empty, sent the form to the current address, and `cleaned("bio")` returned the link's text. `cleaned` now reads fields only. `save()` wasn't concerned (it reads fields).

### Breaking changes

* **`renamed_from` becomes `changed_from`**: the migration directive of tables, columns and list fields has a new name, with the same meaning (written on the element as it is now, it names the former one: `username: text [changed_from: "name"]`, `table: "bakery", changed_from: "shop"`). The word now also serves enum values, where it renames or merges. `renamed_from` is refused, with a message giving the new word. **To check**: replace `renamed_from` with `changed_from` in the models that still hold one (`migration up` takes them out once applied, so most projects have none left).
* **An enum value is no longer renamed by guess**: until now, a value whose place in the list changed name (same rank, former value gone, new value unknown) was taken for a rename. Nothing is guessed any more: the value that takes the place of another says so, `Novel [changed_from: "Roman"]`. Toward a new value it is a rename; toward a value the enum already had, a merge (the rows of the former value are to take it; the `UPDATE` isn't written yet, the file names it in its warning). A value taken out that a column uses, without `changed_from`, now stops `makemigrations`, naming the columns, `--force` or not; the field's `default` isn't used to replace it. **To check**: a value renamed in a model not yet migrated needs its `changed_from`.
* **The `default` of an enum field is one of its values**: `default: "…"` on a field drawn from an enum of the model must be a stored value of that enum. `default: ""` or a variant name whose stored value differs are refused at compile time. A field that may be empty is declared `nullable`, without a default.

* **Renamed types**: names that didn't say what the thing was get one. `FileKind` becomes `UploadType` and exists only once: `runique::schema::UploadType` is the one of `runique_dsl::ast` (it was written twice); `FormFieldKind` becomes `FormFieldType` (`runique_dsl`); `MediaKind` becomes `MediaType`; `ContextHelper`, what `context!{}` builds, becomes `ContextBuilder`; `RequestInfoHelper` becomes `RequestSnapshot`, and `RuniqueError::with_request_helper` becomes `with_request_snapshot`; `BuildErrorKind` becomes `BuildFailure`, and the field `BuildError::kind` becomes `failure`. The fields follow their types: `ColumnDef::kind` and its method `.kind(…)` become `field_type` and `.field_type(…)`, `ColumnDef::file_kind` becomes `upload_type`, `MediaField::kind` becomes `media_type`; in `runique_dsl`, `FormFieldDecl::kind` and `FieldDef::kind` become `field_type`, and `FieldOption::File { kind }` becomes `{ upload_type }`. **To check**: only if your code names one of these types or fields; none is in the prelude, and `context!{}`, `MediaField::image()` and the models are written as before.
* **An enum has its own migrations**: a text enum is now compared once, for itself, whatever the number of columns that use it, and its changes are written in a file of its own (`m<date>_create_<enum>_enum.rs`, `m<date>_alter_<enum>_enum.rs`), no longer in the files of the tables. A new enum is created before the tables that use it; a renamed or added value comes after them. An enum renamed in the model is recognised (its columns now use an enum the database doesn't have, and the former one is no longer declared) and renamed in place by `m<date>_rename_<enum>_enum.rs`, before the tables, without `--force`: nothing is lost. The file is written for the project's engine: under PostgreSQL it creates the type and gives it its values; under MySQL and SQLite, where the column is text, only a renamed value has something to run (the rows of each column), and a created enum or an added value give a file that says so and runs nothing, but whose application records the values. Each enum also has its snapshot, `snapshots/enums/<enum>.rs`, written by `migration up`; a project already migrated gets them at the next `makemigrations`, with no migration. **To check**: a `lib.rs` kept by hand receives these modules like the others; nothing to change in the models. In code: `Changes` no longer has `enum_renames`, `enum_value_adds` nor `enum_value_drops` (see `RenameFound`, `CreateFound`, `DeleteFound`, and `generate_enum_create_file`, `generate_enum_rename_file`, `generate_enum_alter_file`); the files of the tables no longer create the type of an enum.
* **A column's type is a closed list, `ColumnType`**: in migrations, a column's type was free text (`"Integer"`, `"Text"`…), and a name Runique didn't know silently became a text column. It is now a type, `runique_dsl::ColumnType` (29 values), which the command and the macro read from the same place: a name that is not in the list doesn't compile. In code, `ParsedColumn.col_type` is a `ColumnType` instead of a `String`; `col_type_to_method("Integer")` becomes `ColumnType::Integer.method()`, `detect_col_type_seaorm(&methods)` becomes `ColumnType::from_methods(&methods)`, and `detect_col_type_builder`, which nothing called any more, is removed. `ColumnType::from_name("Integer")` gives the type of a name, or nothing. The text of the generated migrations doesn't change. **Known limit**: when a snapshot is read back, a misspelt type method is still read as a text column, because an enum column legitimately has no type method.

* **An enum name is declared only once**: two models (or a model and an `extend!{}` block) declaring a text enum of the same name now make `makemigrations` fail: it names the enum and the models and writes nothing, with or without `--force`. Until now the command said nothing: under PostgreSQL the type was created once only, and the second model silently got the values of the first. Rename one of the two (`OrderStatus`, `InvoiceStatus`). Several fields of one model on its enum, and integer enums, are not concerned.

* **Log channels `admin.filter_fn` and `admin.daemon` removed**: they came from the former admin (filter functions, code generator) and no longer produced anything. Drop `.filter_fn(...)` and `.daemon(...)` from `with_log(|l| l.admin(...))` calls. A list's filters now show in the `admin.list` log.

* **Admin `hot_reload` removed**: `AdminConfig.hot_reload` and `.hot_reload(...)` in `with_admin` had done nothing since the new admin (in development, templates are reloaded on every render, with or without this setting). Drop the call.

* **`cleaned` no longer reads the URL, `Forms::set_url_params` replaced by `set_path_params`**: `cleaned::<T>("x")` returns the value of field `x` and nothing else. For a value of the URL, use `request.get_path("x")` / `request.get_path_as::<T>("x")` or `request.get_query("x")`; to pre-fill a field from a link, `form.add_value("x", value)`. A search form sent with `GET` doesn't change (its fields are filled from the query string). `Forms::set_url_params(path, query)` becomes `Forms::set_path_params(path)`: the query string is no longer given to the form.

* **Smaller connection pool by default**: without `DB_MIN_CONNECTIONS`, `DB_MAX_CONNECTIONS` and `DB_ACQUIRE_TIMEOUT`, Runique kept 20 connections open, opened up to 100 and waited 500 ms to obtain one. A new project on PostgreSQL could fail at its first start with `PoolTimedOut` (in a debug build, the first connections take longer than that), and a single site could hold every connection of the server (100 by default on PostgreSQL). The defaults are now 2, 10 and 5000 ms. **To check**: a busy site that relied on the former defaults sets `DB_MIN_CONNECTIONS=20` and `DB_MAX_CONNECTIONS=100` in its `.env`. The `.env` written by `runique new` shows these three variables, commented out, with their defaults.

* **The mailer is no longer declared in the builder: `with_mailer()` and `with_mailer_from_env()` removed**: the sending configuration lives in `.env` only (`EMAIL_BACKEND`, `SMTP_HOST`, `SMTP_USER`, `SMTP_PASS`…), read at the first send. It must be complete: if a required variable is missing, there is no mailer. **To do**: drop `.with_mailer_from_env()` from `main.rs`; a project that gave a `MailerConfig` to `.with_mailer(…)` moves its values to `.env`. An absent mailer no longer stops the boot, except in production when `with_password_reset` is declared.
* **The admin creates no account without a mailer**: creating an account and resending a password link from the admin are refused before anything is written when the mailer is not complete, with a message. Before, the account was created with no link sent: nobody could open it.
* **One connection rule, and a fallback on the `DB_*` keys**: the app, `makemigrations` and `migration up | down | status` read `DATABASE_URL` first, then the separate keys. What changes: (1) a complete `DATABASE_URL` whose connection fails no longer blocks right away, Runique warns and tries the keys; (2) an incomplete `DATABASE_URL` (a start naming no known engine, unreadable, a server without a database name, SQLite without a file) gives way to the keys when they are enough, otherwise the start is refused, never falling back on SQLite; (3) keys without `DB_ENGINE` are an error, where they used to be ignored in favour of SQLite; (4) a key with no value (`DB_USER=`) counts as absent; (5) the user and the password given by the keys are encoded by Runique, a password with `@`, `/`, `:` or `#` is written as it is in `DB_PASSWORD`; (6) the migration commands connect before running the `migration` crate and hand it the address that answered. **To check**: a `DB_ENGINE=sqlite` left next to a server address becomes the database in use when the server stops answering; a lone `DB_NAME`, without `DB_ENGINE`, is no longer taken for SQLite; a password already encoded by hand in `DB_PASSWORD` would be encoded a second time. See [Database](https://runique.io/docs/en/installation/database).
* **`makemigrations` needs the database**: the command now connects first, to the database of the `.env` (`DATABASE_URL`, otherwise the `DB_*` keys), and stops with an error when it doesn't answer, before anything is read or written. It still writes nothing to the database; only `runique migration up` applies. The error gives the cause without the password. **To check**: a script or a CI job that ran `makemigrations` with no database available must now provide one. In code, `runique::cli::makemigration::run` is now `async`, and `runique_cli::migration::run` takes the engine of the database as its fourth parameter (`DatabaseEngine`): the migration crate of a project that has none is written for the engine the command is connected to, without reading the environment again.
* **`makemigrations` compares the `.env` and the `Cargo.toml`**: before it connects, the command reads the features of `runique` in the project (`cargo metadata`, the reading that already gives the type of `Pk`) and stops when the engine of the `.env` is not among them, writing nothing. The application already refused this at startup; the command, installed with the three engines, connected anyway and would have written migrations for an engine that is not the project's. With `all-databases` the three engines are there and the `.env` alone decides. Nothing declared in the `.env` means SQLite: the project must then have the `sqlite` feature. **To check**: `cargo` must be able to describe the project from the folder the command runs in, even when no model uses `Pk`.
* **`migration up`, `down`, `status` and `create-superuser` compare the `.env` and the `Cargo.toml` too**: the four commands go through the same reading of the project as `makemigrations` and stop, before they launch the `migration` crate, when the engine of the `.env` is not among the features of `runique` in the project. The migration commands therefore ask `cargo` to describe the project on every launch, no longer only when a model uses `Pk`; `create-superuser` already did. When the database doesn't answer, `create-superuser` gives the same message as the other commands.
* **`makemigrations` refuses a database that doesn't match the project**: the command reads the applied migrations (`seaql_migrations`) and stops, writing nothing, when one of them is not in `lib.rs` (another project's database, or the file of an applied migration deleted). The framework's migrations are always known; their names are exposed in `migrations_table::FRAMEWORK_MIGRATION_NAMES`. A new database, without `seaql_migrations`, passes.
* **`runique migration up` reads the models**: after a run that succeeded, it writes the snapshot of the tables its migrations just changed, from `src/entities` (`--entities` option), and removes the tag of the pending migrations, as one batch. In code, `runique::cli::migrate::up` takes the entities folder as its first parameter. **To check**: don't change a model between `makemigrations` and `migration up`.
* **`makemigrations` no longer writes the snapshots, and run again it replaces**: a snapshot is the state of an applied table, written by `migration up` only. Running `makemigrations` again before applying therefore starts from the same snapshots: the pending migrations are computed again and replaced instead of being followed by one more (a table created then changed before being applied gives a single creation). With no change, no file is rewritten; when the change was taken back, the pending migrations are removed with their line of `lib.rs`; a refused run writes nothing. An applied migration is never replaced. **To check**: a pending migration edited by hand is overwritten by the next run; a tool that read the snapshot right after `makemigrations` must wait for `migration up`. Existing projects have nothing to do: their migrations carry no tag and their snapshots are already there.
* **`makemigrations` refuses two migrations written in parallel**: every generated migration carries, under its tag, the line `// runique: from <migration>` (the last migration in place for its table, or `none`). When two migrations of `lib.rs` start from the same point for the same table, the command stops before anything is computed, names the table and both migrations, and writes nothing. Migrations from before 4.1, without that line, are not concerned.
* **`makemigrations` reads every snapshot before computing**: a `.rs` of `snapshots/` or `snapshots/runique/` that can't be read, or named otherwise than the table it describes, stops the command, writing nothing. Before, only the snapshot of a table a model still describes was opened. **To check**: a `.rs` file put by hand in these folders that is not a snapshot must be moved out.
* **The `runique` command is in its own crate, `runique-cli`**: the binary leaves the `runique` crate. The reason: installed once for every project, the command decided the primary key type from its own features, while each project's `Cargo.toml` is what sets it; out of `runique`, it reads the project's features instead of its own. Installing becomes `cargo install runique-cli --locked` instead of `cargo install runique --features <engine> --locked`: the command ships the three engines by default, one install serves every project (`--no-default-features --features <engine>` to compile a single one); the command is still called `runique` and its subcommands don't change. Everything the command does followed: `runique::cli`, `runique::new_project`, `runique::auth::create_superuser` and the tooling of `runique::migration` (reading the models, diff, generation, `cli_migration`) now live in `runique-cli` under the same paths (`runique_cli::migration::…`, `runique_cli::new_project`, `runique_cli::create_superuser`). The `runique::migration` module is gone: the description of the models, `schema`, moves up to `runique::schema` (`runique::schema::ModelSchema`, `ColumnDef`…); the functions the generated migrations call, `runtime`, are in `runique-cli` (`runique_cli::migration::runtime`), and a project's `migration` crate depends on `runique-cli` for them. An application that only uses `model!{}`, the prelude and its generated migrations has nothing to change. The `runique` crate no longer depends on `clap`, `syn`, `quote`, `proc-macro2`, `crossterm`, `dialoguer` or `rpassword`.
* **The site's language is chosen through the `.env` or the builder, `set_lang()` is no longer exposed**: until now only the `runique` command read `LANG`, and an application stayed in English without `set_lang()`. The application now reads `LANG` from its `.env`, and `.with_lang("fr")` on the builder sets it from the code, with the last word. `set_lang()` leaves the prelude and `runique::utils::trad`: in a `main.rs`, remove the `set_lang(Lang::Fr);` line and put `LANG=fr` in the `.env`, or write `.with_lang("fr")` on the builder. `runique::utils::trad::switch_lang` and `set_default_lang` are no longer re-exported either. A project that already had `LANG=fr` in its `.env` for the command sees its application turn to French. The system's `LANG` is not read by the application.
* **`Lang` gains a case, `Lang::Other`**: a language of the project's `locales/` folder. A `match` on `Lang` without a default case must add one. `Lang::code()` is no longer a `const` function.
* **The framework's translation keys are renamed and go through constants**: every message follows `folder.subject.section.key` (`forms.required` becomes `framework.forms.error.required`, `log.csrf.refused` becomes `framework.csrf.log.refused`), and the framework's code asks for them by a constant (`runique::translation::keys::framework::forms::error::REQUIRED`). A project that called `t("…")` with one of Runique's keys must use the constant; a wrong key no longer compiles instead of being shown as it is. The translation files are laid out as one folder per language, then four folders (`framework`, `admin`, `cli`, `crates`) with one file per subject. `ADMIN_MESSAGE_KEYS` becomes a list of pairs (template variable, key): **the variables of the admin templates don't change**. 45 messages that nothing called are removed.
* **`get_or_404` returns the handler's error**: both `get_or_404` (`Entity::objects` and after filters) return `AppResult<Model>` instead of `Result<Model, Response>`. In a handler, `let article = …get_or_404(…).await?;` is enough; the former `Err(response) => return Ok(response)` no longer compiles and is replaced by `?`. The page sent is the same (404 if the row is missing, 500 if the query fails), and the error is now logged like the other handler errors.
* **`prisme_pipeline` and `aegis` return `BodyRefusal`**: a refused request body (`runique::forms::prisme::BodyRefusal`) only becomes a response when it is sent. Only concerns code calling these two functions directly; `.into_response()` gives back the former response, unchanged.
* **`renamed_from` only takes a plain name**: the value of `[renamed_from: "…"]` must be an identifier (letters, digits, `_`, 63 characters at most), otherwise the model doesn't compile. It is now used to find a snapshot file. A value that wasn't an identifier already matched no column and did nothing.
* **Folders and files with French names moved to English, module paths changed**: `runique::macros::routeur` → `router`, `runique::macros::bdd` → `database`, `runique::utils::constante` → `constants`, `runique::utils::trad` → `translation`, and in `runique::auth::permissions`: `groupe` → `group`, `rang` → `rank`, `groupes_droits` → `group_rights`, `users_groupes` → `user_groups` (the prelude therefore exports the module `group` instead of `groupe`). Only a `use` that writes one of these paths has to be corrected; the macros (`urlpatterns!`, `search!`…) and the prelude are used as before.
* **The middleware settings live with the middlewares**: `CompressionConfig`, `CorsConfig`, `CspConfig`, `HostConfig`, `PermissionsPolicyConfig` and `TrustedProxiesConfig` leave `runique::app::staging` for `runique::middleware::config`, and are taken as `runique::middleware::CorsConfig`. `runique::app::CorsConfig` and `runique::app::staging::cors_config::…` no longer exist. Only a `use` that names one of these types has to be corrected: the closures of `.middleware(|m| m.with_cors(|c| …))` are written as before.
* **The build errors live with the other errors**: `BuildError`, `BuildFailure`, `CheckError` and `CheckReport` leave `runique::app::error_build` for `runique::errors::build`. `runique::app::BuildError` (and the three others) is still re-exported: only a `use` that writes `runique::app::error_build::…` has to be corrected.
* **`acme` and the template loader move**: `runique::utils::acme` becomes `runique::acme`, at the root, with all the certificate code (obtaining, renewal, HTTPS server); `runique::app::templates` becomes `runique::templates::loader`, with the rest of the Tera code. Only a `use` that writes one of these paths has to be corrected.
* **`runique::context` is split into three folders, one subject each**: what a handler receives goes to `runique::http` (`request` for `Request`, `context` for `RuniqueContext`, `extension` for `RequestExtensions`); the template engine goes to `runique::templates` (the former `runique::context::tera`); `AppError` joins the other errors, in `runique::errors`. The prelude still exports `Request`, `AppError` and `RuniqueContext`: only a `use` that writes `runique::context::…` has to be corrected. The `context!` macro is not concerned.
* **Routing has its own folder at the root**: `runique::macros::router` becomes `runique::router` (the `urlpatterns!` and `view!` macros, `Routes`, the registry of URL names, `RouterExt`). `RouterExt`, `Routes`, `reverse`, `reverse_with_parameters`, `register_name_url`, `register_pending`, `add_urls` and `UrlError` are taken as `runique::router::…`, no longer as `runique::macros::…`. The prelude exports them as before, and the macros are written the same way.
* **The `errors` folder has one file per subject**: `runique::errors::error` only holds `RuniqueError` and `RuniqueResult` now; `ErrorContext`, `ErrorType` and the structs of the error page are in `runique::errors::context`, `read_template_source` and `app_package` in `runique::errors::debug_page`. All of them are still reachable directly as `runique::errors::…`: only a `use runique::errors::error::ErrorContext` (or the like) has to be corrected.
* **Files whose name repeated their folder, and three items taken out of the error middleware**: in `runique::app::staging`, `core_staging` → `core`, `static_staging` → `statics`, `admin_staging` → `admin`, `middleware_staging` → `middleware`; in `runique::admin`, `builder::admin_builder` → `builder::model_admin`, `router::admin_router` → `router::routes`, `config::config_admin` → `config::settings`; in `runique::flash`, `flash_manager` → `extractor`, `flash_struct` → `message`; in `runique::runique_test::logic`, `builder_test` → `builder`, `expect_test` → `expect`, `struct_test` → `outcome`, `transaction_test` → `transaction`. `RequestSnapshot` leaves `runique::middleware` for `runique::errors`. The types keep their name and the prelude doesn't change: only a `use` that writes one of these paths has to be corrected.
* **`runique::tooling` becomes `runique::versions`**: the version of the crate, those of SeaORM and the name of the test colour variable.
* **Constants are filed with what uses them**: `runique::utils::constants` only keeps what several parts share (`session_key`, `admin_key`, `versions`). The built-in templates and the tag regex (`SIMPLE_TEMPLATES`, `ADMIN_TEMPLATES`, `LINK_REGEX`…) are in `runique::templates::constants`; the constraint error regex in `runique::forms::constants`; `ALLOWED_TAGS`, `ALLOWED_ATTRS` and `RICH_CONTENT_FIELDS` in `runique::utils::forms::constants`; `DEBUG_MESSAGE_KEYS` in `runique::errors::constants`. These names are no longer re-exported by `runique::utils::*`.
* **The mailer has its own folder at the root**: `runique::utils::mailer` becomes `runique::mailer`, and `Email`, `MailerConfig`, `dispatch_email`, `mailer_configured`, `mailer_init`, `mailer_init_from_env` are no longer re-exported by `runique::utils`. The prelude still exports `Email`, `dispatch_email` and `mailer_configured`.
* **The security primitives have their own folder, `runique::security`**: `runique::utils::password` → `runique::security::password`; `runique::utils::crypto::{csrf, csp_nonce, session_cipher}` → `runique::security::{csrf, csp_nonce, session_cipher}`; `runique::utils::reset_token` → `runique::security::reset_token`. These names (`hash`, `verify`, `PasswordConfig`, `CsrfToken`, `CspNonce`…) are no longer re-exported by `runique::utils`. The prelude exports the same ones as before. The `runique::middleware` folder keeps its name and its content.
* **`runique::utils::constants` is gone**: the session keys go to their owner (`SESSION_USER_ID_KEY`, `SESSION_VERSION_KEY`, `SESSION_ACTIVE_KEY` in `runique::auth::constants`; `CSRF_TOKEN_KEY` in `runique::security::constants`; `FORM_NAME_KEY` in `runique::forms::constants`; `FLASH_KEY` in `runique::flash::constants`; `HP_FIELD_KEY` in `runique::middleware::security::anti_bot`, the only file that uses it), the keys of the framework's tables (`resource_key`) to `runique::auth::constants`, and the admin's (`ADMIN_MESSAGE_KEYS`, `admin_route`, `admin_form`) to `runique::admin::constants`. The former path `runique::utils::constants::session_key::session::…` no longer exists, and `runique::utils::*` no longer re-exports any constant.
* **`runique::utils::config` is gone, each piece goes where it belongs**: reading the `.env` (`env_flag`, `is_debug`, `is_dev`…) in `runique::config::env`; the log channels in `runique::log` (the former `runique::utils::runique_log`, with `TraceResult` and `init_logging`); `Pk` in `runique::schema`; `UrlParams` and `resolve_og_image` in `runique::http`; `build_integrity_map` in `runique::templates::integrity`. `runique::utils` no longer re-exports these names. The prelude still exports `Pk`, `RuniqueLog`, the tracing types, `is_debug` and `is_dev`; `.with_log(|l| …)` is written as before. The label of log lines follows: `runique::log` instead of `runique::utils::config::runique_log`.
* **`runique::utils::translation` becomes `runique::translation`**: `t`, `tf`, `Lang`, `current_lang`, `keys`… are taken as `use runique::translation::{t, tf, Lang};`. It is still the door to the `runique_i18n` crate, now written in `lib.rs`. `runique::utils` only holds the type aliases and the form helpers.
* **`runique::utils::forms` is gone**: multipart reading goes with Prisme (`runique::utils::parse_html` → `runique::forms::prisme::multipart`); HTML sanitizing and escaping go to `runique::security` (`sanitizer`, `escape`, and `ALLOWED_TAGS`, `ALLOWED_ATTRS`, `RICH_CONTENT_FIELDS` in `security::constants`). `sanitize`, `sanitize_rich`, `sanitize_strict` and `sanitize_markdown` are no longer re-exported by `runique::utils`: `use runique::security::sanitizer::sanitize;`. `runique::utils` now only holds the type aliases.
* **`runique::utils::parse_bool` removed**: it read a checkbox by taking any unknown value as `false`, which boolean fields no longer do since 4.0, and nothing called it any more.
* **In `runique::forms`, files are named after what they hold**: `forms::base` → `forms::traits::form_field` (`FormField`) and `forms::config::field_config` (`FieldConfig`, `TextConfig`, `NumericConfig`), `forms::options` → `forms::config`, `forms::field` → `forms::traits::runique_form` (`RuniqueForm`, `FormAccess`), `forms::model_form` → `forms::traits::model_form`, `forms::extractor` → `forms::prisme::extractor` (`Prisme`), `forms::column_value` → `forms::data::column_value`, `forms::form_data` → `forms::data::form_data`. The short names (`runique::forms::FormField`, `RuniqueForm`, `FormAccess`, `Prisme`) and the prelude do not change.
* **Five types of the form engine renamed**: `CommonFieldConfig` → `FieldAccess`, `SpecialFormat` → `TextFormat`, `FileFieldType` → `FileType`, `UploadMedia` → `Upload`, `Range` (a number's bounds) → `MinMax`.
* **`RequestExtensions::inject` removed**: the variant taking `Parts` was called nowhere; `inject_request` stays.
* **`RuniqueEngine` keeps its security policies in `engine.security`**: `security_csp`, `security_hosts`, `csrf_exempt_paths`, `permissions_policy` and `trusted_proxies` become `engine.security.csp`, `.hosts`, `.csrf_exempt_paths`, `.permissions_policy`, `.trusted_proxies` (struct `runique::engine::SecurityPolicies`). `engine.config` becomes an `Arc<RuniqueConfig>`: `engine.config.debug` reads the same, a `RuniqueEngine { config: … }` literal takes `Arc::new(config)`. The request no longer carries Tera and the config on their own: the error middleware and `prisme_pipeline` read them from the engine. `RequestExtensions::with_tera` and `with_config`, and the `OATera` and `OARuniqueConfig` aliases, are removed.
* **The engine's two session stores are in `engine.sessions`** (struct `runique::engine::SessionStores`): `engine.session_store` becomes `engine.sessions.memory` and `engine.session_db_store` becomes `engine.sessions.database`, two `Option<Arc<…>>` without a lock, created at startup before the engine. The database store is no longer created twice: the engine and the memory store's fallback share the same one. `session_store_saturated()` and `close_user_sessions()` don't change.
* **Two middlewares on one slot stop the start with a `BuildError`** instead of a `panic!`: the message is the same, and `build()` returns it like the other configuration errors.
* **The admin's constants are in a `runique::admin::constants` folder**: `messages` (`ADMIN_MESSAGE_KEYS`, still re-exported at the same path), `route_names` (formerly `admin_route`) and `form_names` (formerly `admin_form`). `admin_route::LIST` is written `route_names::LIST`, `admin_form::CREATE` is written `form_names::CREATE`.
* **A bound carries its message: `Limit<T>` replaces `LengthConstraint`**: `runique::forms::Limit { value, message }` is used for text lengths (`Limit<u32>`) and for the bounds of `DateField`, `TimeField`, `DateTimeField` and `DurationField`, whose `min_date`, `max_date`, `min_time`, `max_time`, `min_datetime`, `max_datetime`, `min_seconds` and `max_seconds` become `Option<Limit<…>>` (the value is read through `.value`). `NumericField` gains `min_message` and `max_message`. The messages given to `min` / `max` are no longer stored in `extra_context` under `min_message` / `max_message`. Writing a form does not change: `.min(date, "")`, `.max_length(100, "Too long")` keep their signature, and an empty message keeps the default one.
* **`readonly` and `disabled` are two fields of `FieldConfig`**: `set_readonly` / `set_disabled` (and the form's `field_readonly` / `field_disabled`) write `FieldConfig::readonly` and `FieldConfig::disabled`, of type `BoolChoice`, instead of storing a JSON in `extra_context` under `"readonly"` / `"disabled"`. A field's lock (`is_locked`) no longer depends on what `extra_context` holds. Templates still read `readonly.choice` and `disabled.choice`.

### Removed

* **MariaDB**: SeaORM only knows PostgreSQL, MySQL and SQLite, and refuses a `mariadb://` URL; MariaDB was therefore never really supported. The `mariadb` feature, the `DatabaseEngine::MariaDB` variant and the `mariadb` values of `DB_ENGINE` and `DATABASE_URL` are removed; Runique's tests run on MySQL 8.4. **To check**: a project that turned the `mariadb` feature on moves to `mysql`, with `DB_ENGINE=mysql` and a `mysql://` URL.

### Added

* **`makemigrations` asks, table by table**: the destructive changes are no longer refused as a whole without `--force`. In a terminal, each table that has some is asked about, in the order the migrations of the tables run, its changes listed (the enum types of a dropped table included). A table refused is set aside for the run: no file is written for it, the others go on, and the question comes back on the next run. A table whose migration depends on a table set aside follows it without a question (a dropped table it still references, a key to the new name of a rename set aside); the console names them. `--force` answers yes to all; without a terminal (CI, redirected output) and without `--force`, the command stops as before and writes nothing.

* **The migration generator is laid out by case**: every instruction a migration can hold is an action (create, delete, modify, rename) on an object (table, column, foreign key, index, enum type, enum value), written by a function that does nothing else (`runique_cli/src/migration/generate/`, folders `create/`, `delete/`, `modify/`, `rename/`). A migration is a list of these instructions; `down` goes through the same cases as `up`. Nothing changes for a project: the text of the generated migrations is the same, character for character, and the four public functions of the generator keep their signature.

* **In a generated migration, a column drop comes last**: `makemigrations` wrote a column's drop at the start of `up`, before the changes and the additions. It is the one instruction of an ALTER migration that destroys data; it now closes `up`, and `down` starts by putting the column back. When an instruction fails before it, everything done so far can still be undone. The column's indexes and keys still go before it. Migrations already written don't change; a pending migration is rewritten in the new order by the next `makemigrations`.

* **`runique migration up` is all or nothing under PostgreSQL and SQLite**: every pending migration of a run goes through a single transaction. When one fails, none stays applied or recorded in `seaql_migrations`; until now the ones before it stayed, and under SQLite the failing one could stay half done. Nothing changes under MySQL, where each schema statement commits on its own. For this, the `main.rs` of the `migration` crate hands the project's migrator to Runique's (`runique_cli::migration::runtime::RuniqueMigrator`), which only brings its own `up`; `down`, `status` and the rest are still SeaORM's. **To do** in a project created before 4.1: in `migration/src/main.rs`, replace `cli::run_cli(migration::Migrator).await;` with `cli::run_cli(runique_cli::migration::runtime::RuniqueMigrator(migration::Migrator)).await;`. Without this change, the command works as before, one migration at a time.

* **`runique-cli` no longer depends on `runique`**: the command has its own copy of what it took from the framework, namely the database connection rule (`DATABASE_URL`, then the `DB_*` keys), the hashing algorithms of the superuser's password, the accounts table and the names of the framework's migrations. Installing it no longer builds the web server, the templates or the sessions: 614 dependencies instead of 704. Tests compare each copy with the original in `runique`, so that they don't drift apart silently. The command no longer re-exports `schema`.

* **The site's time zone, `TIME_ZONE`**: the key was called `TZ`: it was read and kept in `config.timezone`, with nothing using it. It is now called `TIME_ZONE` (`TIME_ZONE=Europe/Paris`): `TZ` is also the variable the system reads for the process's local time, and loading it from the `.env` changed that along the way. **To do**: rename `TZ` to `TIME_ZONE` in the `.env`; a `TZ` key left as it is is no longer read, and the site is then in `UTC`. The admin now shows at the site's hour the dates that carry their offset (`timestamp_tz` columns), summer time included; a plain `timestamp` column, which doesn't say what instant it is, is still shown as stored. Templates get `{{ timezone }}`, to hand to the `date` filter (`date(format=…, timezone=timezone)`). A name that is no time zone stops the start. Without `TIME_ZONE`, with `TIME_ZONE=` left empty, or with `UTC`, nothing changes. The `.env` written by `runique new` holds `TIME_ZONE=UTC`, to replace with the site's time zone.

* **`.with_lang("fr")` on the builder**: sets the language of the site from the code, before the `.env`'s `LANG`. The code may be written `fr`, `fr-FR` or `fr_FR.UTF-8`, or be that of a language of the project's `locales/` folder. A code no loaded language answers to stops the start, with the list of the loaded languages. `Lang::find(code)` gives the language of a code, or nothing.
* **One code, one language**: only the first part of a language code counts, everywhere. `fr-LU` is French and `pt-BR` Portuguese, in the `.env`, in `.with_lang()` and for the visitor's browser; before, a variant missing from its language's list gave English without a word in the `.env`. The language descriptions no longer list their regional variants. In a project's `locales/` folder, a `nl-NL` or `nl_NL` folder is accepted and gives the language `nl`, a `pt-BR` folder completes Runique's Portuguese, and two folders for one language stop the start.

* **Two more crates: `runique_i18n` and `runique_atomic`**: the translation engine with its messages, and the all-or-nothing batch of files with its journal, leave `runique` for a crate of their own, because the `runique-cli` command uses them as much as the framework does and they must exist in one place only. Nothing changes for an application: `runique::translation` re-exports the first, and the second stays internal. Publication order: `runique_i18n`, `runique_atomic`, `runique_dsl`, `derive_form`, `runique`, `runique-cli`.

* **Each visitor's language: `.with_lang()`**: `.middleware(|m| m.with_lang())` serves each visitor in the language of their browser (`Accept-Language` header), among Runique's and those of the project's `locales/` folder; without a known language, the site's stays. `t()`, `tf()`, form errors, error pages and the admin follow with no code change. Every answer carries `Vary: Accept-Language`. The header only picks among the loaded languages and is never written back. Outside a request, `with_lang(language, task)` does the same for a task. See [i18n](https://runique.io/docs/en/configuration/i18n).
* **`{{ lang }}` in every template**: the code of the language served, for `<html lang="{{ lang }}">`. A `lang` value passed by the handler keeps priority. The two admin mails now announce the language they are written in, instead of `fr`.

* **The project's translations: the `locales/` folder**: a project keeps its own translations in `locales/<language>/<subject>.json`. Read at start by the application and by the `runique` command, with no code to write. A file of a new subject gives its keys (`t("shop.title")`); a file at the same path as one of Runique's subjects (`framework/forms.json`) rewrites its messages; a folder of another name is a language Runique doesn't ship, described by its `lang.json` (name, variants, fallback language). `Lang::from("nl")` then returns that language, `Lang::available()` lists them, and `Lang::name()` gives its name. An invalid folder stops the start; a misspelt key or untranslated messages are said in the log. `LOCALES_DIR` keeps the folder elsewhere. See [i18n](https://runique.io/docs/en/configuration/i18n).

* **Renaming a table or a list field: `renamed_from`**: `table: "bakery", renamed_from: "shop"` renames the table without losing its rows and without `--force`, instead of dropping it and creating another one. The migration renames the table, then gives their new name to the indexes and foreign keys that held the former one, including the keys of the tables pointing to it; `down` undoes it all. The table of a list field follows the rename of its model, and the field itself is renamed with `[renamed_from: "old"]`, like a column. Under SQLite the rename goes through even when the table has keys. Once `migration up` has run, the snapshot is under the new name and the applied `renamed_from` is removed from the model file, in the same batch of files as the snapshots: only the directive goes, with its comma. This also holds for a column `renamed_from` applied long ago: it is removed the first time a migration touches its table. See [Renaming a table](https://runique.io/docs/en/architecture/makemigrations).
* **Pausing a table: `managed: false`**: in a model's `meta`, `managed: false` makes `makemigrations` generate and drop nothing for its table, nor for the tables of its list fields, with or without `--force`. The model stays usable in the code and can be the target of a `belongs_to`. Every run recalls the paused tables; removing the key resumes the migration where the snapshot had stopped. See [Pausing a table](https://runique.io/docs/en/architecture/makemigrations).
* **Tunable response compression**: `.middleware(|m| m.with_compression(|c| ...))` turns it off (`enabled(false)`, when a proxy already compresses), sets the smallest response that gets compressed (`min_size(bytes)`) and picks the level (`level(...)`, tower-http's `CompressionLevel`). Without this call nothing changes: compression on, from 32 bytes, default level. Images, SSE and gRPC are never compressed.
* **The admin opens its accounts without `with_password_reset`**: an enabled admin serves the page its links lead to itself (`/reset-password/{token}`), with Runique's template and the default rate limit. `with_password_reset(…)` keeps its role for the site: opening the "forgot password" form to visitors and setting routes, templates and rate limit. Without it, that form is not served.
* **Built-in reset pages: a complete stylesheet** (`css/auth.css`): fields, messages, errors and a dark theme, with colors as `--auth-*` variables to redefine.
* **`runique --version`**: the command shows its name and its version (also `-V`), for example `runique-cli 0.1.0`. It is the version of the `runique-cli` crate, distinct from `runique`'s.
* **`ExclusiveLogin`**: the last parameter of `login` takes `ExclusiveLogin::{Off, On, Strict}` as well as a `bool` (`false` = `Off`, `true` = `On`, unchanged). `Strict` refuses the sign-in (`LoginError::Session`) and closes its session when the account's other sessions could not be closed; `On` logs the failure and signs in.
* **Logs follow `.env`**: with nothing written in `with_log`, `RUNIQUE_ENV=dev` turns the useful channels on (`INFO`) and `DEBUG=true` turns them all on, chatty ones included, **in production too**. A channel set by hand keeps its level; `.manual()` switches this off. **To check**: with `DEBUG=true`, the logs hold the value of the fields visitors type in (passwords excepted), and the global filter moves to `debug`. Production without `DEBUG` is unchanged.
* **Admin boot log** (`builder.registry`): the configuration kept, each registered model (columns, filters, actions, form fields) and each route declared `admin`. Three warnings are never silent: an admin sign-in with neither a `LoginGuard` nor a rate limiter (outside development), list options with no effect (`links`, `search_help`, `empty_value`), and Runique's stylesheets not found (a `STATIC_RUNIQUE_PATH` that doesn't hold them).
* **Translated logs**: the log messages added in this version (CSRF, admin, sessions, startup, traced errors) go through i18n, in the 9 languages (`log` section of the language files). They follow the application's language (`.with_lang()` or `LANG`); field names stay in English, the value of `reason` (CSRF refusal) and `outcome` (admin write) is translated. In English, the default language, the text doesn't change. **To check**: a filter or an alert set on a log's text only holds while the language stays the same.
* **A "required" message per field**: a required choice, number or file field left empty shows its own message (`forms.select_required`, `forms.number_required`, `forms.file_required`) instead of the generic one, and the custom message of `set_required(true, Some("…"))` is now honoured inside a form.
* **Atomic file writes**: `runique new`, `runique makemigrations` and the creation of the `migration/` crate write their files as one batch, all of them or none. An error undoes everything; a hard stop (power cut, `kill -9`) is repaired the next time a command runs, from a `.runique-journal` left in the folder. If a file was edited by hand since the cut, the repair touches nothing and lists the files involved. `runique migration up`, `down` and `status` also repair a batch cut short in `migration/` before they start. The messages are translated in the 9 languages (`atomic` section). See [Atomic file writes](https://runique.io/docs/en/architecture/atomic). **To check**: the names `.runique-journal`, `*.runique-tmp` and `*.runique-bak` belong to Runique.
* **`ModelAdmin::with_form::<F>()`**: a model's create and edit pages can be built from a `#[form(schema = …)]` form of the project instead of the form `model!{}` generates; its `customize()` and its `clean` then apply in the admin (for instance `.replace()` on an image). The return type becomes `ModelAdmin<Entity, MyForm>`. Checked at startup: every field is a column or a list field of the model, none is secret or a rank flag, each can hold its column's type, and no column needed to create a row is missing. Rights are still decided by the gate. Without `with_form`, nothing changes.
* **`.replace()` on `FileField` and `MediaField`**: when a new upload replaces a row's file, the old one is deleted once the write is committed. No effect on a field taking several files; an old file that is missing or can't be deleted never fails the request; nothing is deleted outside `MEDIA_ROOT`. Only a column really written loses its old file: a locked field, or a column outside the account's rights, keeps it. Without `.replace()`, nothing changes: the old file stays.
* **Dropping a table**: removing a model drops its table. `makemigrations` spots a table it migrated (it has its snapshot) that no model produces any more, announces it (`menus: DROP TABLE (data loss)`) and writes nothing without `--force`. With `--force`, it writes a migration `m…_drop_{table}_table.rs`: `DROP TABLE IF EXISTS` in `up`, the table created again, empty, in `down`. The drops close the run, the table pointing to another first; the table of a list field follows its model; a cycle of keys loses its closing key before (off SQLite). The snapshot is removed by `migration up` once the drop is applied. The `eihwaz_*` tables are never dropped. **To check before upgrading**: a project that removed a model without dropping its table will see that table proposed for dropping at the first `makemigrations`; a model commented out or moved to a sub-folder counts as removed. See [Dropping a table](https://runique.io/docs/en/architecture/makemigrations).
* **PostgreSQL enum type only dropped once unused**: every type drop the generator writes (undoing a creation, an added column, a column leaving an enum, a dropped table) goes through `runique_cli::migration::runtime::drop_enum_type`, which asks the database whether a column of the current schema still uses it, and leaves it if so. Before, the `DROP TYPE` was written with no check and failed as soon as an enum was shared by two tables.
* **Tag of pending migrations**: every migration `makemigrations` writes starts with the line `// runique: waiting migrate up` (constant `WAIT_MIGRATION`). It is a comment: nothing changes in how migrations are applied. `runique migration up` removes it from every migration of `lib.rs` once the run succeeded, as one batch of files. It is recognised wherever it is in the file, alone on its line; so is the `// runique: column lengths recorded` marker of snapshots, which was only read on the first line. It will be used to replace the pending migrations when `makemigrations` is run again.

### Fixed

* **A column's default value is migrated**: changing only the `default` of a field produced no migration, and redefining a column (made `nullable`, a length changed…) wrote it without its default, which MySQL then removed from the database while the snapshot kept it. The default is now compared, and written with the column: `SET DEFAULT` for a default set or changed; taken away, the redefined column drops it under MySQL and it is set to `NULL` under PostgreSQL. SQLite redefines no column, as before.
* **PostgreSQL: a redefined enum column became text**: a change of nullability, uniqueness or default on an enum field rewrote the column as `varchar`. It keeps the type of its enum.
* **Hard-coded messages go through the translations**: about 220 messages stayed in English (and one in French) whatever the site's language. The CSRF middleware's and the open-redirect guard's responses, which the visitor sees, the errors of the startup, the mailer, the passwords, the uploads and `create-superuser`, and the framework's traces are now translated into the nine languages. The English text is unchanged. A field built from a model that goes past its maximum length shows the field's translated message instead of `"Too long"`. The rest follows: about 110 more messages in `runique` (the checks of the admin and of its routes at start, the errors of `RuniqueError` and of named URLs, of forms, CSRF, sessions, ACME, the email preview in development, and some twenty logs that showed their English text instead of their translation), 30 in the `runique` command (destructive changes and names too long in `makemigrations`, reading the models and the snapshots, missing `DB_*` keys, `create-superuser`), 64 in the DSL and the macros (`model!`, `extend!`, `#[form]`) and 9 in the translation engine itself (the project's `locales/` folder). The macros' errors follow the language of the `.env` or of `LANG` when compiling. Still in English, because Rust requires the text written as it is: the `compile_error!` and the builder's `#[diagnostic::on_unimplemented]` diagnostics. A few English texts change, because a brace written in a message would be taken for a placeholder: `model!{}` and `extend!{}` are written `` `model!` `` and `` `extend!` `` in the messages.
* **PostgreSQL: renamed value of an enum several columns use**: `makemigrations` wrote the rename once per table (or twice in the same file for two columns of a table), and `migration up` failed on the second, the former value being gone from the type. The rename is written once, in the enum's migration, with every column concerned; under MySQL and SQLite those columns are updated by the same call.
* **Order of added or removed enum values**: it changed from one `makemigrations` run to the next. They now come out in the order the model declares them.
* **A `set_default` foreign key looked changed at every `makemigrations`**: a key's action (`on_delete`, `on_update`) was written to the snapshot among five values, and read back among four. `SetDefault` came back as `NoAction`: the key looked different from the model, and the command offered to drop and recreate it at every run. The action is now a closed type (`FkAction`) from end to end, and all five values are read back. In code, `ParsedFk.on_delete` and `on_update` are `FkAction` instead of strings, and `extract_fk_action` / `extract_fk_action_value` return a `FkAction`.
* **One snake_case conversion, for the macro and for the command**: the `model!{}` macro, `runique::schema` and `makemigrations` each turned a model name into snake_case with a function of their own, and the four copies disagreed. For a model targeted by a relation, the macro looked for the module `Blog_Post` or `École` where the command named the table `blog__post` or `école`. A single function replaces them, `runique_dsl::snake_case`: an underscore already written is no longer doubled (`Blog_Post` gives `blog_post`) and accented capitals are lowered like the others (`École` gives `école`). **To check**: only models whose name holds an underscore followed by a capital, or an accented capital, are concerned. `runique_cli::migration::to_snake_case` is removed.
* **`Pk` follows the project's feature, not the installed command's**: `makemigrations`, `migration up` and `create-superuser` resolved the `Pk` alias with the features of the installed `runique` binary. A `pk-uuid` project served by a command installed without that feature got `i32` migrations, without any message. The command now asks cargo which features of `runique` the project turns on (only when a model writes `Pk`), and `create-superuser` creates the account with the project's key type.

* **The files of a folder are read in the same order everywhere**: `extend!{}` blocks were read in the order the system returned the files. Two files each adding columns to the same table could give a migration with its columns in a different order from one machine to another. They are now read by file name, like the models.
* **A folder named like a `.rs` file is said clearly**: an `archive.rs/` sub-folder among the entities stopped `makemigrations` on "Cannot read file", and the same among the snapshots was skipped without a word. Both now stop with the same message, naming the folder and saying to rename or move it.

* **A column renamed and modified in the same run keeps its modification**: with `title: text [required, renamed_from: "job_title"]` on a column optional until then, only the rename was migrated. The column stayed optional in the database while the snapshot recorded it as required, and the gap was never seen again. `makemigrations` now compares the column to what it was under its former name: the migration renames, then modifies, and the modification goes through the usual guard (`--force` for a column that becomes required).

* **A removed `extend!{}` block removes its columns**: deleting a whole `extend!{}` block, or leaving it without a field, produced no migration: the columns stayed in the database and the extension's snapshot on disk. `makemigrations` now also starts from the extensions' snapshots: the columns of the block that is gone are to be dropped, with `--force` like any column removal. `migration up` then deletes the snapshot of an extension that has no field left.

* **`makemigrations` refuses a primary key that changed**: the name or the type of the key of a table already applied could change (in the model, or by adding `big-pk` / `pk-uuid` to a project whose keys are written `Pk`) without the command saying anything or generating a migration: the database kept the former key. The command now stops, lists every table concerned with its former and new key, and writes nothing, with or without `--force`. Migrating a primary key is not supported yet.

* **Two admin messages showed their key**: the message after logging out (`admin.logout_success`) and the label of the password field of the login form (`admin.password`) asked for keys that existed in no language. The first now points to the existing message, the second has its text in the 9 languages.

* **`Pk` follows the project, no longer the command's install**: `makemigrations` and `migration up` resolved the `Pk` alias (primary key and `Pk` field) with the features of the installed command. A `big-pk` or `pk-uuid` project migrated by a command installed without that feature got `integer` columns, silently. The command now reads, through `cargo metadata`, the `runique` feature the project turns on; it only asks cargo when a model writes `Pk`, and stops with a message when it can't read the answer. `create-superuser` follows the same rule: it no longer inserts the account through the entity compiled with the command, but column by column, with the project's key (a UUID generated by the command under `pk-uuid`, the key given by the database otherwise).

* **Schema inspection unavailable outside the workspace**: the `sqlite`, `postgres` and `mysql` features didn't enable the matching engine in `sea-orm-migration`. Built on its own, Runique answered "Operation not supported by backend" to `SchemaManager::has_table` and its neighbours; a project didn't see it as long as its `migration/` crate enabled these features itself. Each engine feature now enables it.
* **Columns of a snapshot read back in reverse**: the reader of snapshots and creation files (`parse_seaorm_source`) returned the columns in the reverse order of the file. Harmless as long as a snapshot was only compared, by name; a table created again from its snapshot (the `down` of a table drop) came back with its columns reversed. They are now returned in the order of the file, the one of the model.
* **Form refused before the write: the file field kept the destination path**: when `save` refused a form without attempting the write (route parameter unreadable for the key type, `abc` for an integer or a number for a UUID; refused column), the returned form kept in its file field the path the upload would have gone to, while the file had never left the staging folder. The upload is now rolled back on every refusal of `save`, of `delete` and of the gate's write: the field takes its former value back. Nothing was written to the database or moved on disk; only the field's value was wrong.
* **`belongs_to` added or removed on an existing table, under SQLite**: `runique migration up` stopped on a panic of the SQL library ("Sqlite does not support modification of foreign key constraints to existing tables"), after already applying the statements placed before it in the migration. The migration is now refused at its first statement, with a message from Runique naming the table; nothing of that migration is applied. The key change goes through Runique (`runique_cli::migration::runtime`), which reads the engine on the connection: it applies under PostgreSQL and MySQL, and the table rebuild for SQLite will land there without the migrations being generated again. Migrations written before keep their former text.
* **SQLite in memory refused by `DatabaseConfig`**: only addresses starting with `sqlite://` were recognised, and the in-memory form written that way (`sqlite://:memory:`) is refused by SeaORM. An address is now read as SQLite from `sqlite:` on, so `DATABASE_URL=sqlite::memory:` connects.
* **`runique_test`: a `COMMIT` inside a test went unnoticed on SQLite**: the detection relied on the final `ROLLBACK` failing, which sqlx 0.9.1 no longer reports when no transaction is open. The test passed while its writes stayed in the database. SQLite now has its own check, like Postgres and MySQL: an accepted `BEGIN` proves the test's transaction had been ended.
* **List fields (`checkbox`, `multichoice`) ignored by the admin**: since the typed admin of 4.0, the ticked values were not saved, with no error, and the field did not show on the edit page. The admin now writes them with their row, in the same transaction, on create and on update; the edit page shows the field, pre-filled. A list field follows the rights of its name, like a column: read, created or updated only when the account may, shown locked when it may read it without updating it. The history traces a changed list like a column, with its values before and after. An admin's rights grid offers the list fields after the columns. **Limit of this version**: a model whose admin declares `.form(|f| f.fields([...]))` cannot name a list field there, so it is not shown.
* **Admin could not create a row with a UUID key (`pk-uuid`)**: since the typed admin of 4.0, the admin inserted a `model!{}` row without its key, which the database only assigns to an integer key; the create was refused ("Action not allowed"). A model with a UUID key now gets its key (UUID v7) on insert when it is missing, whatever the path: admin, form, a SeaORM `insert` in a view. A key that is given is kept.
* **Admin boot check: misleading message for a `readonly` field**: a field needed to create a row, listed in `fields` but also in `readonly`, was told "add it to `fields`" although it was there. The message now points to `create_only`, which freezes it after creation.
* **Startup message naming the wrong database**: it showed `DB_NAME`, or `runique_db` when unset, whatever the connection used. With `DATABASE_URL` alone it named a database that didn't exist; with both, the one that wasn't used. It now shows the name the connection reads (`DATABASE_URL` first, then the `DB_*` keys, then SQLite's default file), and the engine alone when no name can be read. The user and the password of the URL are never shown.
* **`save()` took any `{id}` for the form's row**: outside the admin, `save()` and `delete()` read the key under `{<name>_<key>}`, then under a plain `{<key>}`. On `/articles/{id}/comment`, the article's number was taken for the comment's: comment `id` was updated, or "not found", where the handler meant to add one. Only `{<name>_<key>}` is read now (`{article_id}` for the form `"article"`); a plain `{id}` is read with `request.get_path_as("id")`. **To check**: a route that updated a row through `{id}` must rename it `{<name>_id}`, or `save()` creates a row.
* **A database error signed the user out**: when reading the account failed (database down, pool exhausted), the session was closed as for a deleted account. The request now gets a `503` and the session stays open.
* **Server shutdown**: only Ctrl+C triggered the graceful shutdown. `SIGTERM` (`systemctl stop`, `docker stop`) is now listened to, and the HTTPS (ACME) server, which had none, gives requests in flight 30 seconds.
* **Typed text damaged**: the words `javascript:`, `vbscript:`, `data:` and `file:` were removed from every text field ("data: 2024" lost "data:"). The text is kept as typed; only HTML tags are removed. `sanitize_strict` follows the same rule.
* **Case-sensitive allowed hosts**: `Host: Example.COM` or `example.com.` (trailing dot) were refused. The comparison now ignores case and the trailing dot.
* **Errors dropped without a trace**: about fifteen errors were silently ignored (`.ok()`, `let _ =`): reading a session, the CSRF token, the flash messages, a reset token during a database outage, a hashing failure at reset, a form's validation error. They now go through their domain's log (`session.store`, `middleware.csrf`, `db.query`, `auth.reset`, `forms.validate`…). Four failures are never silent any more (at least `WARN`): closing the session of a deactivated account, saving a session to the database, pruning rights at boot, and the port 80 server stopping in ACME mode.
* **Silent log channels**: `middleware.csrf`, `middleware.anti_bot`, `middleware.https`, `admin.crud` and `admin.bulk` could be set in `with_log` and produced nothing. They now report the whole of CSRF (each refusal with its reason, whether it comes from the middleware, a form, the admin or a file upload, each new token and each rotation), a filled honeypot, a redirect to HTTPS, an admin write and an admin bulk action. `admin.list` reports each list shown (page, rows, total, filters, search). **To check**: a blocked redirect is reported under `middleware.open_redirect` (no longer `host_validation`), a session purge error under `session.cleanup` (no longer `store`).
* **Rollback of a migration plan**: "lib.rs restored" was printed even when the restore had failed. The message now follows the real outcome.
* **`OG_IMAGE` had two defaults**: the configuration gave `favicon_runique.ico`, the rendering `runique_320.avif`. There is now one read and one value: `/runique/static/runique_320.avif`.
* **docs.rs without the admin**: the published documentation was built without the `admin` feature. It is now built with `all-databases`, `admin` and `acme`.
* **`runique migration` with the `DB_*` keys alone**: the migration crate only reads `DATABASE_URL`. When `.env` gave only `DB_ENGINE`, `DB_USER`…, the app connected but the migrations couldn't find the database. The command now passes on the URL built from the keys; a `DATABASE_URL` that is set is still read as is.
* **Engine of the `migration/` crate**: when it creates it, `makemigrations` picks its engine the way the app picks its own, from `DATABASE_URL` first, then `DB_ENGINE`.
* **`runique_test` on MySQL: DDL inside a test was no longer caught**: the check read a variable only MariaDB has. It now sets and releases a savepoint, which the server refuses to release once the test's transaction was committed along the way.

---

## [4.0.0] - 2026-11-08

### Security

* **Locked field read from the request**: a `readonly` field is sent back by the browser; never written, its forged value was still returned by `cleaned()`. A locked field is no longer filled from the request and keeps the value set by code.
* **`extend!{}` booleans**: `admin_from_form` / `admin_partial_update` read any unknown value as `false`; they now refuse a forged value, as for `model!{}`.
* **Password typed as a hash**: a typed value starting with `$argon2`, `$2` or `$scrypt$` was stored unhashed, with cost parameters chosen by the visitor and read again at each sign-in: a sign-up then a single sign-in attempt could exhaust or stop the server. A typed value is now always treated as a password (refused when shaped like a hash), and verification refuses, before computing, a stored hash whose cost exceeds a bound (argon2 64 MiB / 8 passes / 4 lanes, scrypt `ln` 17, bcrypt 14).
* **Admin reset of a higher-ranked account**: an admin with the `update` right on accounts could trigger a reset for a dirigeant or the superuser (pending link overwritten, unsolicited emails). The account is now read under the gate's rank rule: a higher rank is not found, no token, no email, no trace.
* **Built-in reset emails**: the account name went unescaped into the email's HTML (a third party's link or text in a genuine email from the site). It is escaped, like the link's address.
* **`search!`: wildcards in the value**: `contains`, `icontains`, `startswith`, `endswith` let `%` and `_` act as wildcards, and `iexact` was a `LIKE`. They are now taken literally, and `iexact` is an equality; `like` / `ilike` keep the pattern the developer writes. `search_cond!` follows the same rule.
* **Active files refused**: `.html`, `.htm`, `.xhtml`, `.xht`, `.shtml`, `.xml`, `.js`, `.mjs`, `.svgz` join `.svg`: never accepted by a file field, whatever its list. The media CSP adds `form-action 'none'`.
* **`X-Forwarded-For` over several lines**: only the first line was read; behind a proxy that adds its own, the client's forged address passed for its own (rate limits bypassed). Every line is read, in order.
* **`LoginGuard`**: the counter follows the name without case or surrounding spaces, like a database comparing without case (MySQL/MariaDB): `admin`, `Admin` and `admin ` share one lock.
* **Admin sign-out**: refused without a valid CSRF token (another site no longer signs out the user of an older browser).
* **Anti-bot trap**: checked on every writing method (PUT, PATCH, DELETE), not only POST.
* **No copy outliving the session**: admin lists keep no snapshot in the browser's storage (htmx history cache), and the reset pages are served with `Cache-Control: no-store`.
* **Secret files in `0600`**: the `.env` of `runique new` and ACME's TLS private key are no longer readable by the machine's other users.
* **Server path in upload errors**: a file refused by a field (extension, size, content, dimensions) was named in the message by its full staging path (`/var/www/site/media/.staging-…/…`), shown to the visitor under the field: it disclosed the server's folders and `MEDIA_ROOT`. The message now gives the reason and the useful limit only (maximum size, accepted extensions, maximum dimensions), with no file name: the stored name is a UUID that tells the visitor nothing. The path stays in the log.
* **Failed upload**: the visitor reads a translated sentence, no longer the server path or the system error (kept in the log).

* **"Forgot password" answered faster for an unknown address**: the page wrote the reset token, and waited for it, only when the address belonged to an account, so its response time told whether an account existed. The account's lookup, the token and the email now all run in the background: the page answers the same, in the same time, for every address.
* **Admin — refusal on a superuser's account**: the message shown ("Only a superuser can change a superuser's account") told a staff member that the targeted account was a superuser. It is now generic ("Action not allowed", 9 languages); the rule itself is unchanged.
* **CSRF token sent to other sites by `csrf.js`**: the script wraps `fetch` to add `X-CSRF-Token` to `POST`/`PUT`/`PATCH`/`DELETE` requests, without looking at where they go. A `POST` fetch to another domain, made from a page that loads the script (third-party script, project code), carried the session's token to that domain, and another site's response could replace the page's token. The token is now added, and its rotation accepted, only for requests to the page's own origin. **Restart the application** after updating: the static file changes.
* **`extend!{}` of the accounts table put `password` and `is_active` in its forms**: the generated form of an `extend!` of `eihwaz_users` (a profile, say) took both from the account's own columns. An admin could pick a user's password at creation or edit — and know it — and deactivate any account, their own included, past the account rules. Neither is a form field any more, like the rank flags: a new account gets a random password nobody knows (its owner sets theirs from the email link) and starts inactive until its owner activates it; an edit leaves both untouched, whatever the request carries. Built into the typed `ModelAdmin` forms — no generation step.
* **Debug error page could show a file outside `templates/`**: on a template rendering error, the debug page read and displayed `templates/{name}` without checking the name. A template picked from request data (a slug) made `../../.env` show the project's secrets. Only a plain relative path under `templates/` is read now; `..` and absolute paths are refused. The page only exists with `DEBUG=true`, so production deployments without it were not exposed.

* **Form global errors rendered unescaped**: a form's global errors (a `clean()` error, a database error quoting the submitted value) went into the page through a `format!` behind the `is_safe()` `form` filter, so neither was escaped (XSS). They are now rendered by the `form_errors.html` template, under Tera's autoescape.
* **Form sent from another site refused before the handler**: a handler reading its body with an Axum extractor (`Form<T>`, `Multipart`) doesn't check the CSRF token, and the middleware let any form without an `X-CSRF-Token` header through. It now refuses (403) a form whose browser announces `Sec-Fetch-Site: cross-site` or `same-site`, always on. It doesn't replace the token: this header is only sent over HTTPS and on localhost. **Possibly breaking** for an HTML form posted from a subdomain or by a third party: see `csrf_exempt()` and [the CSRF docs](https://runique.io/docs/en/middleware/csrf).
* **`session_data` stored in clear**: the content of signed-in sessions, CSRF token included, could be read in `eihwaz_sessions` (a backup, an SQL injection). It is now encrypted (XChaCha20-Poly1305, key derived from `SECRET_KEY`, tied to the row). A row in clear, altered or copied is refused, and changing `SECRET_KEY` signs users out at restart. **Breaking**: `RuniqueSessionStore::new(db, &secret_key)`; see [the migration guide](https://github.com/seb-alliot/runique/blob/main/docs/en/MIGRATION-4.0.md), which empties `eihwaz_sessions`.
* **A reset left the other sessions of a custom store**: with `with_session_store(...)`, a cookie stolen before the reset stayed valid, since that store can't be searched by user. The `eihwaz_users.session_version` column, increased in the reset's transaction and by `close_user_sessions`, closes every session opened before, whatever the store, with no extra query. **Breaking**: a column to add, see [the migration guide](https://github.com/seb-alliot/runique/blob/main/docs/en/MIGRATION-4.0.md).
* **`add_js` scripts came without an SRI hash or a nonce**: unlike `{% static %}`, the browser didn't check their content. The tag now carries `integrity` and `crossorigin` when the file is among the project's static files, and the request's CSP nonce for a form obtained through `request.form("name")`. As with `{% static %}`, **restart the application** after changing one of these files: its hash is computed at boot.
* **Account created without its activation** (project generated by `runique new`): signing up wrote the account, then its activation separately; an error in between left an account that could not be activated. Both now go in one transaction.
* **Uploads could be validated before they were fully written**: `parse_multipart` never flushed the staged file, so validation could read the size or content of a partial file, and an upload over a field's limit could pass. A failed write could also go unseen and leave a truncated file. The file is now flushed before the form sees it, and a write failure refuses the request.

### Breaking changes

* **Upload size: 100 MB by default, and a variable for the whole request**: without `RUNIQUE_MAX_UPLOAD_MB`, a request stayed at axum's 2 MB, so a 3 MB image under its `.max_size()` was cut off mid-upload. The two limits are now separate and always on: `RUNIQUE_MAX_UPLOAD_MB` per file (100 MB by default) and the new `RUNIQUE_MAX_BODY_MB` for the whole request, all files together (100 MB by default, never under `RUNIQUE_MAX_UPLOAD_MB`, + 1 MB of text fields): several files fit in one form without raising the per-file cap. A file field never accepts more than the server reads: its `.max_size()` is brought down to it, and the hint under the field shows the real limit. A body without files (urlencoded, JSON) read by Runique stays at 2 MB, since it's read into memory. An upload over a limit is refused with a 413 and the `413.html` page (overridable like `404.html`), no longer "Multipart stream error" (400). `StaticConfig::max_body_mb` goes from `Option<u64>` to `u64`, and `StaticConfig::default()` carries the documented limits (100 MB, 1024 KB, 100 MB) instead of 0. See [Assets & Media](https://runique.io/docs/en/env/assets).
* **`AdminTemplate::with_base` and `with_bulk_edit` removed**: the first changed nothing (every admin page extends `admin_base.html` itself), the second named a page no route served (the old admin's bulk edit, its template and script removed with it). A layout is replaced through its blocks (`global_block`), a page through `with_*` or `ModelTemplates::page`.
* **`utils::constante::admin_key::admin_context` removed**: the old admin's template context keys, no longer read by any page. A page's keys are now the fields of its context (`ListContext`, `DetailContext`…), every page rendered by a test.
* **Production refuses a password reset without a mailer**: `with_password_reset()` without `with_mailer()` / `with_mailer_from_env()` (with its `SMTP_*` set) stops the boot, like a missing public URL: the page could never send its link. Debug still boots, and the page then answers every address with the same "not available right now" notice. A reset token is no longer made when no email can carry it.
* **`AdminConfig.reset_route` replaced by `reset_link`**: `Option<ResetLinkConfig>` (the reset page's route and the link's lifetime), set by the builder from `with_password_reset()`. `None` without it: the site serves no reset page, so the admin sends no link instead of one leading nowhere. Reset links are made by one function, `auth::password::send_reset_link`, for the site's page and the admin alike.
* **`decimal` declares its precision**: `price: decimal [max_digits: 10, decimal_places: 2]` (`max_digits` counts every digit, `decimal_places` those after the point: 99999999.99 at most here). A `decimal` without both is a compile error: left out, MySQL/MariaDB created `DECIMAL(10, 0)` and rounded every value to an integer (see *Fixed*). Limits are MySQL/MariaDB's, the lowest of the three engines: 65 digits, 30 after the point.
* **`belongs_to` declares its `ON DELETE` action**: `belongs_to: Course via course_id [cascade]`. Without an action, a compile error, like Django's `on_delete`. `[no_action]` keeps the previous behaviour, with no schema change.
* **New admin: typed `ModelAdmin` builder, ranks and per-account rights**: `admin!{}`, the code generated in `src/admins/` and `runique start` are gone. Declared in `src/admin.rs`, wired with `.with_admin(admin::config)`, `cargo run` is enough. Access rests on three account ranks (`is_superuser`, `is_dirigeant`, `is_admin`) replacing `is_staff` on the account; `is_staff` moves to groups. Every admin operation goes through a single decision gate. The columns of `eihwaz_users`, `eihwaz_groupes`, `eihwaz_groupes_droits` and `eihwaz_history` change: see [the migration guide](https://github.com/seb-alliot/runique/blob/main/docs/en/MIGRATION-4.0.md).
* **The admin list's context**: `has_prev`, `has_next`, `prev_page`, `next_page` and `page_size_options` are replaced by `list_pager`, `filter_pagers` and `filter_size_pager`; `filter_values` becomes a list of `{ value, active, qs }` and `active_filters` maps each column to a list of values. An overridden list template must be adapted: see [the context keys](https://runique.io/docs/en/admin/template-clef).
* **`RuniqueError::Template` carries its line**: `Template(String)` becomes `Template { message, line }`. `RuniqueError::template(&tera_error)` fills both.
* **`EnvironmentInfo.app_version` replaced by `runique_version`**: the old field actually gave Runique's version. The application's version reaches the debug page's context (`app_name`, `app_version`).

### Form engine

#### Breaking changes

* **`AdminConfig::user_resource` / `user_resource_with_template` and `PasswordResetConfig::success_redirect` removed**: stored but read by no code. See `MIGRATION-4.0`.
* **`RuniqueForm::register_dynamic_fields` removed**: it ran after `request.form` had filled the form, so a field it added never got the data sent. See `MIGRATION-4.0`.
* **`request.form()` takes a name, and `ValidationForm::try_new` becomes `try_form`**: `let form: MyForm = request.form("name");` then `ValidationForm::try_form(form, &request)`. The name is rendered as a hidden `runique_form` field (first in the form, before CSRF). The form is only filled and validated when the request sends that same name back: on a page with several forms, only the one submitted gets the data, the CSRF check and its errors; the others stay blank, `is_submitted()` false, and two forms may have same-named fields. A hand-written form must carry the `runique_form` field itself.
* **`FileField::image()` replaced by `MediaField::image()`**: `MediaField` gathers the files whose content is checked (see *Added*). `FileField` keeps `document()` and `any()`. The DSL's `image` type follows, with no change in `model!{}`.
* **Runique no longer deletes the file an upload replaces**: deleting it made going back impossible if a later write failed. Cleaning up the old file is now up to the project.
* **Field HTML ids carry the form's name**: `id="id_{form}-{field}"` (and `for` on labels, `container_{form}-{field}`), so two forms with a same-named field no longer produce duplicate ids. CSS or JS targeting `#id_{field}` must be updated.
* **The CSRF hidden field no longer has an `id`**: `id_csrf_token` was duplicated on every page with two forms. `csrf.js` reads the field by its `name`, unchanged.
* **A field whose rendering fails is shown in place** (`Render error: …`) instead of silently disappearing from field-by-field rendering.
* **`RuniqueForm::build` and `build_with_data` removed**: a form built by hand skipped what `request.form("name")` adds (honeypot, CSRF enforcement on a write, submitted data). A handler gets its forms from `request.form::<T>("name")`, and empties one with `form.clear()`. Tests without a request use `runique::forms::field::build_form_for_test::<T>(tera, csrf_token, "name")` (`test-utils` feature).
* **`RuniqueForm` split in two: `FormAccess` (fields and accessors) and `RuniqueForm` (business logic)**: `#[form(schema = …)]` now generates the `impl FormAccess` itself, so `impl_form_access!(model)` is gone from user code — `impl RuniqueForm for MyForm {}` holds only `clean`, `customize`, hooks… A hand-written form moves `register_fields` and `impl_form_access!()` into its own `impl FormAccess for MyForm { … }`. `FormAccess` is in the prelude; code importing `RuniqueForm` by path and calling `get_form()` / `register_fields()` on a concrete form imports `FormAccess` too. `impl_form_access!(field)` (accessors on a field not named `form`) removed: unused.
* **`save` writes by itself, on the validated form; `on_save`, `before_save`, `after_save`, `save_with` and `SaveContext` removed**: `on_save` did nothing by default, so `save` wrote nothing until the form implemented it. `save(&db)` and `delete(&db)` are now methods of the validated form (`ValidationForm`, returned by `try_form`), for forms tied to an entity: Runique walks the fields and writes the row, through SeaORM outside the admin (the model's `ActiveModelBehavior` included), through the gate inside it (rights, owner, history). The row comes from the URL: `{<name>_<key>}` (the name given to `request.form`), else `{<key>}`, else a create. Both give the form back: `Ok(form)` once written, `Err(form)` with the error set on it. A form without an entity has no `save`: its handler writes after `try_form`. Migration: drop `on_save` and the hooks; business logic goes into `clean_field` / `clean`, outside effects (email) and writes to other tables into the handler after a successful `save`. `Forms::mark_validated` (test-utils) removed.
* **`#[form(schema = …)]`: the `model = …` attribute is removed, `FormEntity` is always generated**: the form is tied to `path::Entity` (`schema = blog` → `blog::Entity`), which gives `search!(@MyForm => …)` and `MyForm::objects` with nothing to declare. `schema =` must therefore name a model module (`model!{}`, `extend!{}`) whose entity has a `ModelMeta`. `FormEntity::Entity` requires `ModelMeta` (instead of `EntityTrait`); `model!{}` and `extend!{}` also generate `FormEntity` for their form.
* **`reverse_with_parameters` returns `Result<String, UrlError>`** (was `Option<String>`) and encodes every value: a `/`, `?` or `#` in a value no longer changes the route reached. A missing parameter (which left `{id}` in the URL) or an unknown one is now an error instead of being silent. `{% link %}` goes through the same code: a template passing a parameter its route does not declare now fails to render.
* **Admin `.extra_routes()` removed** (with `ExtraRoute`): a custom admin route is declared in `urlpatterns!` with the `admin` keyword (`admin "/path" => view!{ … }, name = …, for_model = Entity, overrides = AdminView::…`). It keeps its own path, with no admin prefix, and names its model by type instead of a string key.
* **`urlpatterns!` returns a `Routes`** (instead of an `axum::Router`): the declaration keeps its metadata until `build()`, which lets it hold `admin` routes. A `routes() -> Router` function becomes `routes() -> Routes`; the builder's `.routes()` takes a `Routes` or a `Router`, and `Routes` has `merge` plus the `RouterExt` methods (`login_required`, `rate_limit`…).
* **`admin_page_context`**: an `admin` route can render on the admin's layout (stylesheets, menu with the rights applied, top bar), without granting it any right.
* **`admin` routes in `urlpatterns!`**: `admin "/path" => view!{ … }, name = …, for_model = Entity` (`overrides = AdminView::Detail` replaces the generated detail page; `Standalone` by default). The route keeps its own path behind its own boundary: an anonymous visitor is sent to `/` (to the admin login only when the previous page was an admin page), an account without admin access to `/` with a notice, its session left open.
* **Sentinel and `GuardRules` removed** (`forms::prisme::{sentinel, rules}`, `evaluate_rules`): access control by rank or group name (`staff`, `superuser`, `roles`) goes through the admin boundary and rights (`admin` routes in `urlpatterns!`); `login_required` remains available through `RouterExt::login_required`. Outside the admin, an entry check belongs in the handler. The Prisme pipeline is now Aegis → CSRF.
* **Form errors have their own stylesheet**: `form_errors.html` loads `css/forms.css` from Runique's static files when a form shows an error (selectors in `:where()`, colours overridable through `--runique-form-error-color` / `--runique-form-error-focus`).

* **`cleaned_string`, `cleaned_i32`… `cleaned_bytes` removed, replaced by `cleaned::<T>()`**: `form.cleaned::<i32>("age")`, `form.cleaned::<Decimal>("price")`, `form.cleaned::<String>("name")`. Each helper re-read the field's text on its own, with its own rules, and nothing tied the type asked for to the column: a price read as `f64` lost its exactness without a word. `cleaned::<T>` reads the text the way `T`'s column reads it, through the one reading the write makes too, so `i16` refuses `40000` and `Decimal` keeps every digit. Same whitelist as before (POST > path > query, declared fields only); a password still comes back as typed. `cleaned_enum` and `cleaned_enums` stay. Replace `.cleaned_X(name)` by `.cleaned::<T>(name)` with the type the helper returned.
* **`FormField::to_value()`** is a required method: a field type written outside Runique must say how its value is stored.
* **`required` on a checkbox now means "must be checked"**: it used to mean the column is NOT NULL, which a box always is (it answers `true` or `false`), so a terms box had to be enforced in `clean()`. `cgu: bool [required]` / `BooleanField::new("cgu").required()` now refuse an unchecked box (`forms.must_be_checked`, 9 languages, traced), like Django's form `BooleanField`; `required` with `default: true` is a compile error, a box checked in advance not being consent. **To migrate**: remove `required` from every `bool` that only meant NOT NULL (`active: bool [required]` → `active: bool`) — it would otherwise make the box impossible to leave unchecked, in the admin too. Schema-built forms follow: a NOT NULL `bool` column gives an optional box, only a declared `required` makes it compulsory.
* **`email` and `phone` fields are now bounded in the form** (254 and 20 characters), as their columns already were: a `customize` that replaces one without a `max_length`, or with a larger one, now panics at startup (`loosened max_length`).

#### Added

* **Unknown variable in an admin override refused at boot**: a replaced page or block template reading a variable its page never provides (typo) refuses the boot, in every environment, with the closest key as a hint. The allowed keys come from Runique's own templates and each page's real context, checked by a test. The `with_htmx` fragment is now covered by the missing-page check too.
* **Missing admin page template caught at boot**: in every environment, a replaced page (`with_list`, `ModelAdmin::templates(|t| t.page(…))`…) whose template doesn't exist refuses the boot, naming the page and the path. It used to fail only on its first display.
* **"← Back to the site" link on the admin sign-in page**: below the sign-in button, to `.view_site_url(…)` or `/`. Translated key `admin.login.back_to_site` (9 languages).
* **`add_value` sets a column that is no field**: `save()` writes the value the code gives through `add_value` to a column of the entity the form lacks (an author, the article of a comment), read as the column's type; a name that is no column is ignored. The visitor cannot send it. Same rules as a field (key, secret columns, rights).
* **Per-page size selector on the admin lists**: a selector (10 / 25 / 50 / 100) at the top right, kept across sort, search and filters. Only those values are accepted from the URL; a free size is ignored.
* **Paged filter panel**: each filter group has its arrows, and a single selector (10 / 25 / 50 / 100), under the panel's title, sets the number of values of all groups. `.filter_size(n)` sets the default on `AdminStaging` and in `.list(|l| …)`, on the model of `page_size` / `per_page`. Replaces the fixed cap of 100 values, past which the next ones weren't offered.
* **Several values per filter, and deselecting**: `filter_x=a&filter_x=b` keeps the rows holding `a` or `b`; several columns combine. Clicking an active value turns it off alone. The values stay bound by the gate's scope, and a column accepts at most 100 from the URL.
* **Debug page**: the application's version (read from the project's `Cargo.toml`, in debug only) and Runique's each have their card; footer translated in the 9 languages and a readable date. Error pages and debug page redrawn on the admin's palette.
* **An account's rank and groups shown in the admin**: on the accounts' list and detail, read-only, for every account with access to that list. Changing either still goes through the gate. Two more queries per page, however many rows it has.
* **`request.db_atomic()` and `save`/`delete` inside a transaction**: `save` and `delete` take the connection or a transaction, to tie the form's write to the handler's own; nothing is real before `commit()`. A form on an `admin` route refuses a transaction: the gate decides on what it reads through the connection.
* **`MediaField::audio()` and `MediaField::video()`, DSL types `audio` and `video`**: same rules as `MediaField::image()`, with the file's signature checked on top of its extension.
* **`csrf.js` loaded by itself**: `request.render()` adds a single tag per page as soon as it holds a `csrf_token` field, however many forms it has, and none if the page already loads the script.

#### Fixed

* **`get_or_404` showed a 500 error page for a missing row**: `404.html` was rendered without the texts it expects, so the render failed (Tera 2 refuses a missing variable), and a page that did render went out with status 200. `get_or_404` (on `objects` as on `search!`) now returns a real 404, and a real 500 on a database error, both rendered by the error middleware; in debug, the debug page shows the message passed.

* **The reset follows `password_init`'s strategy**: the built-in reset page hashed with the builder's `config.password`, not with the configuration declared by `password_init`. A project in `Custom` (no hashing included) or `Delegated` mode got an Argon2 hash imposed, and the account could no longer sign in after a reset.
* **`decimal` with a single bound**: `.min()` alone or `.max()` alone (or `min: 0.0` alone in `model!{}`) made every value refused, the missing bound not converting to a `Decimal`. A bound that is not set is no longer compared.
* **Out-of-range `f32`**: on a `float` (32-bit) column, a value past `f32::MAX` passed validation, then was refused on write with "value unconvertible". The field is now bounded to the column's range and shows the bound error.
* **Primary key listed in `#[form(fields = […])]`**: it compiled, then made every request panic, the key being no column of the form. It is now refused at compile time, on its real name (`pk: numero => i32` refuses `numero`).
* **JSON made of spaces**: accepted as empty on validation, it was refused on write. It is now empty on both sides.
* **Integer bounds past 2^53**: `[min: n]` / `[max: n]` on a `bigint` went through an `f64` in the generated form and were rounded. New methods `NumericField::min_i64` / `max_i64`, used by the generated code.
* **ACME certificate never renewed**: the certificate was only read at startup; a process running past 90 days served an expired certificate. It is now checked at startup then every 12 hours, and reloaded without a restart; on failure, the current certificate is kept. The decision is read from the certificate itself, no longer from `expires.txt` (+60 days, blind to shorter certificates): renewed when missing, unreadable, not issued for `ACME_DOMAIN`, or with less than a third of its lifetime left. An old `expires.txt` is ignored.
* **Text fields' protocol filter**: `javascript:`, `data:`, `file:`… were removed anywhere, even inside a word ("profile:" became "pro", "metadata:" became "meta"). They are now removed only at the start of the text or after a character no protocol name can hold.
* **`with_cors` with credentials**: a listed origin with `allow_credentials(true)`, the documented example, panicked at startup (tower-http refuses the `*` wildcard with credentials). The preflight's method and headers are now echoed back, for the listed origins only.
* **Rich text in a `<textarea>`**: the value lost one level of escaping at each edit (`&lt;b&gt;` turned bold). It is escaped once, exact on the way back.
* **Runique's reset pages**: their styles were inline, refused by the default CSP; they now come from a file (`css/auth.css`). The "new password" page no longer shows its messages twice.
* **Admin list links**: a filter name made up in the URL is encoded again, it no longer adds a parameter to the page's links.

* **A file and the row of the same `save` could disagree**: the file is now moved inside the transaction, between the write and the commit. A refused write no longer leaves a published file, nor a missing file behind a written row. One case remains: a successful move then a lost commit leaves an orphan file, never a row without its file.
* **A forged boolean was read as `false`**: a checkbox field accepted any value, and anything other than `true`/`1`/`on` was stored as `false` — a request sending `is_active=banana` deactivated the account without anyone sending `false`. A checkbox now only accepts what it sends: its own value (`"true"` by default, `.checked_value("on")` for a hand-written template whose box sends something else) or nothing (unchecked, which `fill()` still turns into `false`). Anything else is a form error under the field, and is traced (`forms.validate`, field name only — never the value received). Below the field, where a column or the code `model!{}` generates for the admin reads a boolean, six spellings are accepted in any case (`true`/`1`/`on`, `false`/`0`/`off`) and anything else is an error (one shared `parse_bool`).
* **A form whose value its column can't store is invalid**: a field given its column (a `#[form(schema = …)]` form or the admin) reads its value into that column's type during `is_valid()`; one that doesn't fit gets an error under the field instead of a database error at write time. `cleaned::<T>` reads through the field's column when it has one, else through the type `T`.

### Fixed

* **Forms sent despite `preventDefault()`**: `csrf.js` intercepted every submission and always sent the form again. A form sent by `fetch` therefore left twice (the second request could answer "duplicate" after the first had saved), and a check or a confirmation stopping the submission in the browser had no effect. The script now listens on `window`, after the others, and leaves a stopped form alone. **Restart the application** after upgrading: the static file changes.

* **Accounts created in the admin had no dates**: `created_at` and `updated_at` were only written by the CLI or a project's own form. The accounts' entity and an `extend!` of `eihwaz_users` now fill them on save, keeping a date the writer sets.
* **Fields of an admin detail page in random order**: the page followed the template's map, whose order isn't kept. It now shows the list's columns in their order, then the form's, through the new `detail_columns` key, with dates and times last. An automatic list also shows them last; a declared `display` keeps its order.
* **`session_version` on an account's admin page**: the counter that revokes sessions showed among the fields when the account resource declares no `.form()`. It is no longer read there.
* **Admin dates shown in raw ISO**: lists and detail pages showed `2026-11-06T14:58:32.907849`. Date-times and times now read like the history page, from a single function (`2026-11-06 14:58:32`), through the new `display_time` filter.
* **Admin pages without CSS after upgrading Runique**: the statics' `?v=` only followed the project's files, not Runique's, served `immutable` for a year. A CDN or browser therefore kept the old file under the same address, and the browser blocked it because it no longer matched its SRI hash. The token now covers both folders.
* **The failing line was never highlighted on the debug page**: the number was looked for by a regex (`line N`) in the error's text, which Tera 2 no longer writes that way. It is read from the error's span.
* **Wrong Rust version on the debug page**: `rustc --version` ran at runtime, so on the machine running the binary (often without `rustc`). The compiler is now recorded at build time.
* **The list's size selector and search kept the old URL**: `hx-get=""` made the fields get added to the current URL. Changing the size or searching didn't go back to the first page, and the URL grew with each keystroke. Both now target the list's address.
* **`decimal` rounded to an integer on MySQL/MariaDB**: `makemigrations` created a bare `DECIMAL`, which MySQL/MariaDB read as `DECIMAL(10, 0)`: 9.99 was stored as 10, with no error. The column is now created with its declared precision; on an existing table, the next `makemigrations` emits the change, flagged as destructive (`--force`) since a value with more digits than the new precision would be rounded or refused. Values already rounded can't be recovered.
* **Entity, `schema()` and migration agree on every column**: the entity `model!{}` generates now declares each column's type (`#[sea_orm(column_type = …)]`) from the DSL instead of SeaORM guessing it from the Rust type, so a text's length and a decimal's precision reach the entity; `schema()` declared `char`, `timestamp`, `json_binary` and `interval` columns the migration creates as text, date-time and JSON. One mapping now feeds all three, checked for every DSL type.
* **The admin's reset links ignored `token_ttl`**: they always lasted one hour, whatever `with_password_reset(|pr| pr.token_ttl(…))` set, and every reset email, the site's included, announced "1 hour". The admin now follows the setting, and the emails show the link's real lifetime in minutes (9 languages).
* **Admin boot check on a model with an owner**: it required the owner column (`meta: { owner }`) in `fields`, while the gate sets it to the creating account whatever the form sends. A model with an owner can now declare its form without it.
* **Enum columns on MySQL/MariaDB**: `makemigrations` wrote an enum column as `ColumnType::Enum` on every engine, which MySQL/MariaDB create as a native `ENUM(...)`. The migrations that later add or rename a value change nothing there, so the new value was refused (`1265 Data truncated`, or stored as an empty string outside strict mode). The column is now a Postgres enum type on Postgres and a plain string elsewhere, as the entity already reads it; migrations written before keep reading back. On an existing MySQL/MariaDB table, turn the column into a string once (`ALTER TABLE … MODIFY COLUMN … VARCHAR(255) NOT NULL`, with its default).
* **`search!` panicked outside Postgres**: `ilike`, `icontains`, `iexact` and `not_ilike` went through `ILIKE`, which sea-query only renders for Postgres; on MySQL/MariaDB and SQLite the query panicked. They are now `LOWER(column) LIKE`, like `search_cond!`, on every engine.
* **The CLI ignored `DATABASE_URL` from the environment**: `runique migration up` and `create-superuser` loaded `.env` over the environment, so a `DATABASE_URL` given by a CI, a container or the command line was replaced by the `.env` one, and the command ran on that database. The environment now wins, as everywhere else; the language set in `.env` (`LANG`) still wins over the system's.

---

## [3.0.3] - 2026-10-10

### Security

* **Admin — `bulk_create` updated existing rows from a create**: for a resource declaring `bulk_create`, the generated create function updated a row whose split value already existed. The gate only checks the *create* right on a create, so a staff member without the *update* right — or without ownership, or on a superuser's account — could change existing rows. A create now only inserts: existing values are skipped case-insensitively (`Gluten` = `gluten`, new `text_eq_ci` helper), duplicates within the submission too, and a submission whose values all exist is refused (`admin.bulk_create.all_exist`, 9 languages). **Regenerate the admin (`runique start`)**: the fix lives in the generated code.
* **Admin — superuser accounts**: a staff member with the right to edit `users`, but not a superuser, could change a superuser's account — put their own email on it, then ask a password reset and sign in as that superuser (or simply read the reset link on screen without a mailer). Editing, deleting and resetting a superuser's account, alone or in a bulk action, now require a superuser; reading it stays open. The refusal is shown (`admin.access.superuser_only`, 9 languages), and a lookup error refuses too.
* **Open redirect** — two more ways past the redirect guard: a tab hiding a protocol-relative URL (`/\t/evil.com`, which browsers read as `//evil.com`), and a `Location` holding a non-ASCII byte, which the guard couldn't read as text and let through unchecked. The target is now resolved by the WHATWG URL parser browsers follow (`url` crate), and an unreadable header is read lossily instead of skipped. A relative path without a leading slash (`page2`) is now recognised as staying on the site; a scheme other than `http`/`https` is refused. The `Refresh` header (`0; url=//evil.com`), which browsers follow on any status, wasn't checked at all: it now goes through the same check, every spelling of it included (`URL=`, quotes, `,`, no keyword).

### Fixed

* **Admin — editing with a partial form**: the generated update reset every column the edit form doesn't show to `false`, `""` or `NULL`. It now leaves them untouched (`admin_partial_update`); the form's own fields, unchecked boxes included, are written as before. Regenerate the admin to get it.
* **Mailer**: a subject containing a line break is refused (header injection), and the fallback HTML of the account and reset emails escapes the username and link; a failing email template is now traced instead of silently replaced.
* **Binary fields** (`binary`, `var_binary`, `blob`): the column's size limit was skipped when the upload couldn't be recognised or sized at validation time, while `finalize` could still read it into the database. Such an upload is now refused (`forms.file_unreadable`, 9 languages) and the reason is traced. File fields (`FileField`) skipped their size limit the same way when an upload's size couldn't be read; they now refuse it too, while a path already stored (`plats/photo.png`) is still kept as is.
* **`runique create-superuser`** only read `DATABASE_URL` and panicked without it, while the app also accepts `DB_ENGINE` + `DB_USER` / `DB_PASSWORD` / `DB_HOST` / `DB_PORT` / `DB_NAME`: a project configured that way booted, but its superuser couldn't be created. The wizard now reads the same keys as the app, rebuilds the URL from them, and reports a missing key as an error.

---

## [3.0.2] - 2026-10-09

### Security

* **Stored XSS through an upload waiting for its form**: a file sent under a text field's name was staged under the media root, its path shown back in the re-rendered form, and the staging folder served from the site's origin (`/media/.staging-…/page.html`, as `text/html`). Media paths with a segment starting with a dot (`%2E` included) now return 404, every media response carries `Content-Security-Policy: script-src 'none'; object-src 'none'; base-uri 'none'` (an uploaded `.html` no longer runs on the site), and a field that takes no file ignores a staged path.
* **CSRF checked before any upload**: a multipart body wrote its files to disk before the token was checked. Without a valid `X-CSRF-Token` header, a file is now written only after a valid `csrf_token` field; a file before it gets the request refused (403), nothing written. Forms rendered by Runique already put the token first; a hand-written form must place `{% csrf %}` before its `<input type="file">`.
* **Open redirect**: a redirect to `https://allowed.com:x@evil.com` (or `localhost:x@evil.com`) passed the check, while the browser goes to `evil.com`. Credentials in a redirect's authority are now refused.
* **The admin accepted the raw CSRF token**, bypassing the per-response masking (BREACH): it now checks the masked token only, like every other form.
* **Admin password reset**: the action is limited to the accounts table (the built-in `users`, or a model extending it with `extend!{}`), server-side as well as for its button, and the link goes to the account's own email, never to a field of the object shown. Regenerate `src/admins/` (`runique start`) so extended account resources declare their table.

### Fixed

* **Request body size**: urlencoded and JSON bodies had no limit at all, and a multipart body over the limit was cut short silently instead of refused. Bodies keep axum's default limit (2 MB) unless `RUNIQUE_MAX_UPLOAD_MB` is set, which then caps the whole request (+1 MB for the text fields); a body over it is refused with 413.
* **Admin edit**: a replaced upload was deleted before the update, so a failed update left the row pointing at a missing file. It is now removed once the update is saved.
* **`runique new`**: a registration form under `pk-uuid` never got an id (the generated `cfg` tested a feature of the project, not of runique) — an account inserted without an id now gets one from the model itself; the generated project also ships a sign-in page (`/connexion`) and compiles without warnings. Its README gave a `migration/Cargo.toml` without `runique`, which the generated `lib.rs` needs (`sea-orm-cli migrate up` didn't build), described a `users` table and still read "v1.1.54"; its `.env` now documents `RUNIQUE_MAX_UPLOAD_MB`. A registered account was left inactive with no way to activate it, so it could never sign in: the generated `save()` now activates it (business logic decides; confirming the email first stays possible).
* **`makemigrations`** without any model of the project's own wrote nothing: the framework's tables (accounts, sessions) never reached `lib.rs`, and the `sea-orm-cli migrate init` placeholder stayed wired in, so `migrate up` didn't build. They are now wired in on every run.

---

## [3.0.1] - 2026-10-09

### Fixed

* **Generated admin didn't compile with a foreign-key select field**: the generator's choice-list block called `cast_as` without importing `ExprTrait`. Regenerate `src/admins/` (`runique start`) after upgrading. The reference test only compared text; a test now checks every `cast_as` block imports the trait.

---

## [3.0.0] - 2026-10-09

> Three structural additions: `ValidationForm<F>` (validation proven by the type system), `ADb` (one database handle type, identical in production and in tests) and the `runique_test` test builder with its `runique test` command. The model DSL is now read by a single crate, `runique_dsl`, shared by the macro and the CLI. Authentication and the admin went through a full security review, and a `cargo mutants` pass removed dead and duplicate APIs.

### Security

* **CSRF**: an anonymous session's token survived login; it is now rotated at every privilege change (`rotate_csrf_token`).
* **Logout**: the session was saved back under the same id; `logout()` now flushes it and changes its id.
* **`.env` flags**: `ENFORCE_HTTPS=True` (or `TRUE`, `1`, `yes`) didn't enforce HTTPS; flags are now read whatever their case, and an unreadable value logs a warning.
* **`ENFORCE_HTTPS`**: the HTTPS redirect was never mounted; it now is, behind a proxy sending `X-Forwarded-Proto`.
* **`DatabaseConfig`**: the database password was printed by `Debug` and `Serialize`.
* **Password verification**: a malformed stored hash answered faster than a wrong password; both now cost the same.
* **CSP**: a second, nonce-less header overwrote the one carrying the nonce as soon as `.with_csp()` was used.
* **`FileField`**: a plain text value could make the server delete or move any file; only staged uploads are accepted now.
* **Admin**: create, edit and bulk actions wrote every key of the raw request body; all admin writes now go through a single gate (who, which rows, which fields).
* **Admin `extra_routes`**: reachable by any staff member; they now check the right of the operation they declare.
* **Accounts**: deactivating an account or removing a right didn't affect open sessions; accounts and rights are now read from the database on every request.
* **Password reset**: it reactivated an account the staff had deactivated (now prevented by a `CHECK` constraint), and it left the account's other sessions open (now all closed).
* **Password reset links**: built from the request's `Host` header, so an attacker could have a victim's token sent to their own site; they now use `.with_public_url()`, required in production.
* **`upload_to_env()`**: put the server's absolute path in public file URLs.
* **Debug error page**: API keys, secrets and signatures in request headers were shown in clear.
* **Built-in admin lists** (users, groups, rights): sorting and filtering accepted any column, password hashes included.
* **Open redirect**: any host starting with `127.` (such as `127.evil.com`) was treated as local; the address is now parsed.
* **Host validation**: a `Host` header with an unclosed `[` made the request panic.
* **`sanitize_strict`**: some Unicode characters made it panic, and `javajavascript:script:` rebuilt `javascript:` after one pass.
* **`link()` in templates**: path parameters weren't URL-encoded, so a value holding `/` or `?` changed the route reached.
* **Admin user creation**: a failed password hash created the account with an empty hash; the creation now fails.

### Breaking

* **Cargo features**: `default` no longer enables every database engine, and `postgres` / `mysql` / `sqlite` are mutually exclusive.
* **Dependencies**: `argon2` 0.6 and `scrypt` 0.12.
* **`ADb`** replaces `&DatabaseConnection` in every public signature.
* **`login()`** takes the user instead of its fields, and no longer takes the database.
* **`logout()`** clears the whole session, flash messages included.
* **A single user model, `eihwaz_users`**: `UserEntity`, `AdminAuth`, `RuniqueAdminAuth`, `.auth()` and the type parameter of `with_password_reset` are removed.
* **`eihwaz_users`** gets an `activated_at` column and a `CHECK` constraint (upgrade SQL in the migration guide).
* **Permission cache removed**: rights are read from the database; `req.load_user_rights()` loads them outside the admin.
* **`GuardRules`**: roles are group names (`roles([...])`, `staff()`, `superuser()`); `GuardContext` and the `*_role` methods are removed.
* **`with_public_url()`** replaces `PasswordResetConfig::base_url()` and `AdminConfig::reset_password_url()`.
* **Builder**: once-only settings (`routes`, `with_public_url`, `with_database`…) no longer compile when called twice.
* **Prelude**: `tracing::Level` is exported as `LogLevel` (no clash with a model enum named `Level`).
* **`.env`**: `RATE_LIMITING`, `ALLOWED_HOSTS`, `RUNIQUE_ENABLE_CACHE` and `RUNIQUE_USER_TABLE` are no longer read; `DEBUG` is read whatever its case; `RuniqueEnv` is removed.
* **`RUNIQUE_ENV`** (`dev` or `prod`, `prod` when unset or unknown) now sets how the application behaves: session cookie, startup checks, template reload, no-cache, default home page, logs, admin hot reload. `DEBUG` only shows the detailed error pages, including in production, with a warning at startup. New: `is_dev()`, `config.dev`, the `dev` template variable.
* **Development** (`RUNIQUE_ENV=dev`): the public URL is always `http://127.0.0.1:{PORT}`, even with `.with_public_url()`; the request's `Host` is never used any more; `upgrade-insecure-requests` is removed; pages carry no SRI and static files are `no-cache`, so edited CSS reloads without a restart.
* **`with_allowed_hosts`**: validates in production as soon as a host is listed, not in development; `.enabled(...)` still has the last word.
* **`Request::is_get` / `is_post` / `is_put` / `is_delete`** are removed.
* **`request.query::<T>()`** returns `AppResult<T>`: a query string that doesn't fit is a 400.
* **`FormField`**: `validate` and `finalize` are `async fn`.
* **`cleaned_enum`** relies on `FromStr`.
* **`Prisme::for_test` and `Forms::mark_validated`** require the `test-utils` feature.
* **Flash messages**: lowercase CSS classes (`message-success`).
* **Admin**: `extra_routes` names its `CrudOperation`; `ResourcePermissions` and the roles registry are removed; `CountFn` receives the column filters.
* **Model DSL** (`runique_dsl`): columns NOT NULL by default (`nullable`), `fk()` replaced by `belongs_to`, `auto_now` set by the entity, strict CLI reading, `checkbox [enum]` as a list.
* **`runique migration down` / `status`** are removed (use `sea-orm-cli`), along with the `applied/` folder.
* **Sign-in**: `login()` refuses an account that can't sign in (`LoginError`); the session holds only the user id — read the account from `request.user`. `auth_login`, `get_username` and `is_admin_authenticated` are removed, `get_user_id` is internal, `activate_pending` is renamed `activate_account`.
* **`RuniqueUser::password_hash`** and **`RuniqueSessionStore::find_by_user`** are removed.
* **Constants**: `session::SESSION_USER_IS_STAFF_KEY`, `session::IS_ACTIVE` and `session::SESSION_USER_DROITS_KEY` move to `admin_context` (`user::IS_STAFF`, `user::IS_ACTIVE`, `permission::DROITS`); `SESSION_USER_USERNAME_KEY`, `SESSION_USER_IS_SUPERUSER_KEY` and `admin_context::*::REQUIRED` are removed.
* **Model DSL**: `[step]` is removed (it was accepted, then ignored); `extend!{}` accepts only `eihwaz_users` and `eihwaz_groupes` (it never compiled on the other framework tables).
* **Dead and duplicate APIs removed**: `no_statics`, `with_error_handler`, `SessionConfig`, `PasswordConfig::oauth`, `StaticStaging::enable` / `disable`, `attach_middlewares`, `render_with` and others listed in the migration guide.

### Added

* **`runique_test`** test builder and **`runique test`** command: business logic tested against a real database, in a transaction always rolled back, with the SQL trace and swallowed errors detected.
* **`ValidationForm<F>`**: a form that can only be obtained by validating it.
* **Model DSL**: `multichoice` / `checkbox` list fields, `i8` / `i16` enums.
* **`makemigrations`**: indexes on foreign keys, tables referencing each other, column lengths (`max_length`).
* **Password rehash at sign-in** after changing the hashing algorithm.
* **`RuniqueEngine::close_user_sessions`**, **`request.public_url()`**, **`Lang::from_env()`**, public type aliases (`utils::aliases`).
* **`GuardRules`**: an unknown group name is an error instead of a silent refusal.
* **`400.html`**: the page for a malformed request, overridable like `404.html`.
* **`runique create-superuser`**: the password needs 12 characters, with a lowercase letter, an uppercase letter, a digit and a special character.

### Fixed

* **`makemigrations`**: binary column types, a table order that changed between runs, composite-index columns read as `String` in snapshots.
* **`derive_form`**: `timestamp_tz` didn't compile, `i8` / `i16` produced an `i32`, types the engine can't read back are refused at compile time, the parser accepted malformed input (table names, duplicates, `has_many … as` aliases), and attributes were refused on some types but accepted on equivalent ones (`min_length`, `auto_now`).
* **`many_to_many`**: wrong SeaORM `Relation` variant generated on the junction side.
* **Form-level `max_size`** (`Forms::field_max_size`, `RuniqueForm::max_size`) always failed: the override never reached the file field.
* **`extend!{ table: "eihwaz_users" }`** didn't carry `activated_at`.
* **`[max_size: 500KB]`** was read as 500 MB.
* **Admin**: pagination ignored sidebar filters, editing a user's groups was ignored, foreign-key labels and many-to-many writes failed on MariaDB.
* **`order_by_random()`** failed on MariaDB / MySQL.
* **CSRF**: a failure showed no message, `.csrf_exempt()` broke `Request` on the exempted path, and `csrf.js` now refreshes the token right before a form is submitted.
* **Media files**: a replaced upload stayed cached for a year.
* **`FileField`**: blocking disk I/O during uploads, and no fallback when the media folder sits on another filesystem.
* **Password reset**: token generation errors weren't logged.
* **Boot checks** and two CLI messages were not translated.
* **`orm`-only builds** (no database driver) didn't compile.
* **`503.html`** was never registered, so the plain fallback page was always shown.
* **`compile_error!` messages** (database features) are now in English.

### Dependencies

* `sea-orm` / `sea-orm-migration` `=2.0.4`, `argon2` 0.6, `scrypt` 0.12, and routine bumps (`tower-http`, `time`, `tera-contrib`, `indexmap`, `fancy-regex`, `validator`, `rust_decimal`, `syn`).
* New crate **`runique_dsl` 0.1.0** (the model DSL parser); `derive_form` 3.0.0 depends on it. Publish order: `runique_dsl` → `derive_form` → `runique`.

---

## [2.2.0] - 2026-07-27

> Migration to **Tera 2.1**. Beyond the port itself, Tera 2 stops treating a missing value as a
> false one: an undefined variable, a block with no parent, an unknown filter are now errors
> instead of silence. That single change surfaced **ten latent defects**, all predating this
> release and none detectable by the compiler, the test suite or normal use. They are listed
> under *Fix* and *Security* below.

### Breaking — `runique` (Tera 1.20 → 2.1)

* **Template engine upgraded to Tera 2.1.** Project templates may need changes. The three rules that bite:
  * a **`{% block %}` can no longer sit inside `{% if %}` or `{% for %}`** — inheritance resolves blocks statically, so a block whose existence depends on runtime state is rejected. Move the condition *inside* the block;
  * a **block defined in a child but absent from the parent is now an error** (it was silently discarded);
  * **`x.y is defined` no longer protects an undefined `x`** — the attribute access is evaluated first. Use the new optional chaining: `x?.y`.
* **Filters moved out of Tera's core** into `tera-contrib`. Runique re-registers them so **no template change is required**, under both their upstream names and their Tera 1 names: `urlencode`, `urlencode_strict`, `date`, `json_encode`, `striptags`, `spaceless`, `regex_replace`, `slug` (alias `slugify`), `filesize_format` (alias `filesizeformat`), functions `now`, `get_random`, filter `shuffle`, tests `before`, `after`, `matching`.
* **`filter(attribute=…)` was removed upstream with no replacement.** Rewrite as a list comprehension: `{% set x = items | filter(attribute="k", value=v) %}` → `{% set x = [i for i in items if i.k == v] %}`.
* **`int` lost its `default` argument** (it now only takes `base`): use `value | default(value=0) | int`.
* **Admin template blocks `create_denied`, `edit_denied`, `delete_denied`, `group_edit_denied` removed.** They were unreachable: the server denies and redirects before rendering. A project overriding them will now fail at template load.
* **`AdminConfig::site_title` now defaults to empty** instead of `"Administration"`, so an unset title falls back to the translated `admin.base.title` rather than a hardcoded English-ish string. Set it explicitly via `.site_title(...)` to override.

### Security — `runique` (password hashes written to the audit log and shown in the admin)

* **`eihwaz_history` recorded the value of every changed field, password columns included.** Editing a user through the admin stored the old and new Argon2 hashes in the history table, and the history diff view displayed them. Impact: credential material duplicated outside the users table, retained indefinitely, and readable by anyone holding the *history* permission **without** access to the users table — a permission-boundary bypass, plus offline-cracking material for weak passwords.
  Sensitive values are now replaced by `••••••` at **five** chokepoints — two on write (`diff_fields`, `summary_json` covering all four bulk paths) and two on read (`DiffField`, `parse_diff`). The field is still listed: *that* a password changed is legitimate audit data, its value is not. **Redaction on read also neutralizes rows written before this release, with no data migration.**

### Security — `runique` (non-bypassable sensitive-field marking)

* **`FieldConfig::is_password`**, private, one-way, derived from the type. Any field built with `type_field == "password"` is marked at construction — the protection cannot be lost by forgetting to ask for it. `mark_password()` sets it; **no operation clears it**. The reader `is_password()` also re-tests the type, so even a deserialization setting the flag to `false` is ineffective. It replaces the `field_type() == "password"` string comparisons previously scattered across `fill()`, and now drives widget rendering, the GET skip, the `required` relaxation on edit, and log masking.
* **`form_fields` no longer carries password values.** They were serialized into the create/edit page context — not rendered by the built-in templates, but a project template iterating `form_fields` would have printed them.

### Fix — `runique` (readonly/disabled never applied on nine field types)

* `base_datetime.html`, `base_file.html`, `base_special.html`, `base_string.html` and `base_hidden.html` all test `readonly.choice` / `disabled.choice`, but **9 of the 18 field renderers never inserted them** — Tera 1 evaluated the missing variable as false, so the attribute was simply never emitted, silently. `text.rs` even carried an `// IMPORTANT: Inject readonly/disabled config` comment followed by nothing. Fixed by collapsing the contract into a single path: **`FormField::base_context()`** provides `field`, `readonly` and `disabled`, and all 18 renderers start from it. A new field type inherits the contract without thinking about it.

### Fix — `runique` (admin templates duplicated the permission rules — and got them wrong)

* Nine admin templates recomputed permissions in Tera by walking `current_user.groupes[].permissions[]`, **shadowing** the flags `inject_context` already provides. That copy tested only `can_update` / `can_delete` and **ignored `can_update_own` / `can_delete_own`**: a user holding own-record rights on a record they own was *granted* access by the server and *refused* by the UI. The duplicated computation is removed from `create`, `edit`, `delete` and `bulk_edit`, whose guards were unreachable anyway (`authorize_get` / `MemberAction::authorize` redirect before rendering).

### Fix — `runique` (twenty-two inert `title` blocks, and a `<title>` ignoring `site_title`)

* Eleven admin templates declared `{% block title %}` while the root template hardcoded its `<title>` with no such block: every admin page shared one browser-tab title. The root now declares the block, defaulting to `site_title`, then to the translated `admin.base.title` — so per-page titles work, an unset title is localized, and the value configured in `main.rs` finally reaches the tab.

### Fix — `runique` (internal templates loaded one by one)

* Tera 2 resolves `{% include %}` and `{% extends %}` when a template is *added*, so a loop over `add_raw_template` rejected any template whose dependency came later in iteration order (`debug.html` includes six partials declared after it) — **the framework would not boot**. Internal templates are now added as a single batch via `add_raw_templates`, which validates once at the end and rolls back atomically on failure.

### Fix — `runique` (login page crashed; per-field errors never displayed)

* `login.html` dereferenced `form.username` and `errors.username`, **neither of which is inserted by any of the five login render paths** — a fatal error under Tera 2. Beyond the crash, it means the per-field error messages of the login form could never be displayed: the only place inserting `errors` is a local `_context` in `renderer.rs` that is built and discarded.

### Fix — `runique` (debug error page parsed a fabricated error)

* `from_runique_error` called `tera.get_template(name).unwrap_err()` and parsed a line number out of the resulting *"template not found"* error — unrelated to where rendering actually failed. It now reads the message carried by `RuniqueError::Template`. (`get_template` also became private upstream.)

### Fix — `runique` (eight missing i18n keys)

* `admin.base.theme_toggle`, `admin.base.back_to_site`, `admin.dashboard.kpi_resources`, `admin.dashboard.kpi_entries`, `admin.dashboard.kpi_largest`, `admin.dashboard.th_count`, `admin.detail.btn_reset_password` and its new short variant were referenced by templates but existed **neither** in `ADMIN_MESSAGE_KEYS` **nor** in any translation file. The `{% if key %}…{% else %}French{% endif %}` pattern hid the gap: eight admin labels were hardcoded French in a framework shipping nine languages. Added across all nine.

### Fix — `runique` (migration generator: invalid SQL ordering, Postgres identifier case-folding, SQLite panic)

* **`ALTER COLUMN ... TYPE ... USING` combined with a nullable spec produced invalid SQL.** `modify_column(...)` chained `.not_null()`/`.null()` together with `.using(...)` for enum/type-transition migrations; sea-query appends `USING` at the very end of the whole `ALTER TABLE` statement regardless of which clause it "belongs" to, so the result read `TYPE t, ALTER COLUMN x SET NOT NULL USING expr` — `USING` stranded after `SET NOT NULL` instead of right after `TYPE`, rejected by Postgres. An enum/type transition never changes nullability, so the nullable spec is simply no longer set on that particular `modify_column`.
* **Postgres identifier case-folding mismatch on `ALTER TYPE ... ADD VALUE`/`RENAME VALUE`.** The raw `CREATE TYPE` `DO` block is never quoted, so Postgres folds the name to lowercase at creation — but the `Type::alter()` builder always quotes its type name, preserving case, so it looked up a different, non-existent identifier (`"ChangelogCategory"` instead of the stored `changelogcategory`). Fixed by lowercasing the name passed to that specific builder call; `CREATE`/`DROP TYPE` and `ColumnType::Enum` needed no change since neither is ever quoted.
* **`modify_column` panics unconditionally on SQLite.** Not a SQL-syntax rejection — sea-query's SQLite backend refuses to render *any* `modify_column` at all, a real engine limitation (SQLite's `ALTER TABLE` only supports `ADD`/`RENAME`/`DROP COLUMN`). Affected every enum-transition and general nullable/type/unique-change migration once it reached that engine. Now skipped on SQLite: harmless for enum transitions (SQLite has no native enum — `ColumnType::Enum` already renders as plain text), and flagged with an explicit warning comment in the generated file for the general case, where the constraint change is genuinely not applied on that engine.
* **Foreign keys are now always declared inline in `CREATE TABLE`**, not only for SQLite. A migration file is fixed forever once committed, so its shape cannot depend on whichever engine `makemigrations` happened to target when it was generated. The separate `..._create_relations` migration mechanism is removed — it would otherwise double-declare the same constraint.
* **`updated_at` triggers are now always emitted with a runtime backend check**, for the same reason: previously gated at generation time, a file generated while targeting Postgres silently broke every other engine.

### Fix — `runique` (`makemigrations`: a `migration/` bootstrapped via `sea-orm-cli migrate init` produced invalid Rust)

* `sea-orm-cli migrate init` is the documented first step to scaffold the `migration` crate (`Cargo.toml`, `src/main.rs`) before ever running `makemigrations` — but its generated `lib.rs` uses a different shape than Runique's own (a single-line `vec![Box::new(X::Migration)]`, `pub use sea_orm_migration::prelude::*;`). The old line-based patching in `update_migration_lib`/`ensure_admin_migration_positioned` assumed Runique's own multi-line layout: new entries were inserted *after* the whole, already-closed `vec![...]` statement instead of inside it, the framework migrations (`Eihwaz*`) landed outside `Migrator::migrations()` entirely, and `sea-orm-cli`'s own placeholder migration (`up()`/`down()` both a bare `todo!()`) was never removed — it would panic the first time any migration actually ran. `lib.rs` is now parsed into a small, formatting-independent model (module list + vec entries) and always re-rendered canonically; the placeholder module and its file are dropped on the very first `makemigrations` run.

### Fix — `runique new` (scaffold: invalid `{% static %}` syntax crashed new projects at boot)

* The generated `templates/about/about.html` used `{% static 'css/about.css' %}` (single quotes) — invalid syntax, failing the whole app at template-load time with `Unknown tag`. Fixed to double quotes, matching every other template.

### Fix — `runique` (`CAST(... AS TEXT)` invalid on MySQL/MariaDB — search and filters)

* `CAST(col AS TEXT)` is Postgres/SQLite syntax; MySQL/MariaDB reject `TEXT` as a cast target and require `CHAR`, since sea-query never translates the cast type name across backends. Affected every case-insensitive search and column filter built on a raw `CAST`: the admin generator's `list_fn`/`count_fn` column filters, the bulk-action lookup, the m2m option query, the FK label lookup, the built-in `users`/`groupes`/`droits` resources, and both arms of the public `search_cond!` macro (`all_columns icontains`, `or(...)`). Fixed with new shared helpers `text_cast_type`/`text_eq`/`ilike` (`runique::admin::helper::sql_dialect`) that pick `CHAR` vs `TEXT` from `db.get_database_backend()` at runtime — a migration file or generated resource is committed once but must run correctly on whichever engine the project actually uses, not whichever engine happened to be configured when it was generated.
* **Breaking for `search_cond!` callers:** every arm now takes the live `&DatabaseConnection` as its first argument — `search_cond!(db => Entity => or(...))` instead of `search_cond!(Entity => or(...))` — including the two `?Col in`/`not_in` arms that don't need it internally, since a macro can't mix arms with different argument counts without introducing parsing ambiguity between a leading `$entity:ty` and a leading `$db:expr`. `search!` is unaffected (it filters through typed `ColumnTrait` methods, which sea-orm already renders correctly per backend).

### Fix — `runique` (CSRF check ignored the `X-CSRF-Token` header — broke JSON/fetch clients)

* `Prisme`'s CSRF check (`forms/extractor.rs`) only ever read the `csrf_token` field from the parsed body/query — Runique itself exposes the token via an `x-csrf-token` **response** header (so JS clients can read it without scraping a hidden form field), but nothing on the way back **in** ever read it from a request header. A `fetch`/XHR client sending the token as `X-CSRF-Token` with a JSON body (no `csrf_token` field) always failed CSRF validation, so `checked_data()` returned `None` and any code relying on it silently saw an empty request — no error, just data that was never there. `check_csrf` now falls back to the `X-CSRF-Token` header when the body has no `csrf_token` field. Safe as a fallback: a plain cross-site `<form>` can't set custom headers at all, and a `fetch`/XHR that does triggers a CORS preflight the browser only completes for origins the app explicitly allowed (`CorsConfig` is disabled by default, and its `any_origin() + allow_credentials(true)` combination is a build-time error) — so this opens no path a body-only check didn't already have to guard against.

### Internal — `runique`

* `JsonMap` is now `HashMap<String, serde_json::Value>`. It was typed on `tera::Value`, which in Tera 1 *was* `serde_json::Value`; the two types diverged in 2.0, dragging the whole forms layer into the migration for no reason. Tera 2 passes filter arguments as `Kwargs`, so no alias is needed there.
* Custom filters and functions ported to the Tera 2 signature (`Fn(Arg, Kwargs, &State) -> Res`). `markdown`, `sanitize`, `form` and `csrf_field` now declare `is_safe()` and return `Value::safe_string`, which **removes `MARKDOWN_REGEX` and `SANITIZE_REGEX`** from the template preprocessor: safety is now an invariant sitting next to the sanitizer rather than a `| safe` injected into template source by a regex. `plaintext` is deliberately left escaped.
* Both CSRF entry points (`csrf_field` filter, `csrf_token()` function) now run the token through `escape_html` before interpolation — the tag is emitted unescaped, so its safety must not depend on a guarantee made in another module.
* Test helper `tests/helpers/tera.rs` (`kwargs()`, `no_kwargs()`) and a new `tests/context/test_autoescape.rs` covering the escaping contract end to end: a plain variable is escaped, `plaintext` stays escaped, `markdown` emits HTML without `| safe`, and the same value is escaped without the filter.

### Added — `derive_form` (`pk-uuid` feature, `Pk` on regular fields)

* New Cargo feature **`pk-uuid`**: the `Pk` alias resolves to `Uuid` (`Uuid::now_v7()`), mutually exclusive with `big-pk` via a `compile_error!` if both are enabled.
* The **`Pk` keyword can now be used on any field**, not just the primary key — typically foreign keys pointing at a `Pk`-typed table. It resolves immediately at parse time to the concrete `i32`/`i64`/`Uuid` type behind the active feature, the same mechanism already used for `pk: id => Pk`. This closes a real FK/PK desync bug class: a foreign key hardcoded as `int` silently breaks (or worse, silently truncates) the moment the referenced table's PK switches to `big-pk`/`pk-uuid`. Five such fields were found and fixed in `demo-app`.

### Breaking — `derive_form` (legacy `fields:` syntax removed)

* The v1 field grammar (`fields: { name: SqlType [options] }` inside `model!{}`) is **removed**. The anonymous-block syntax (`{ name: SemanticType [options] }`) introduced alongside it is now the only accepted form. `extend!{}` is unaffected — it always required `fields:` and still does; the two macros have distinct grammars.
* Auditing this removal surfaced that v2 had shipped without full parity with v1. Closed before removing v1:
  * missing types added: `char`, `i8`, `i16`, `u32`, `u64`, `f32`, `timestamp`, `timestamp_tz`, `json_binary`, `binary`, `var_binary`, `blob`, `cidr`, `mac_address`, `interval`;
  * missing options added: `readonly`, `label: "..."`;
  * confirmed-dead options removed rather than ported: `index` (was already a no-op under v1), `select_as` (set but never read anywhere in the codebase).

### Fix — `derive_form` (v2 grammar: silent misroutes and no-ops)

* `json` fields declared under the v2 grammar were routed to `FieldType::Text` instead of `FieldType::Json` — grouped by mistake with `richtext`/`textarea`.
* `min_length`, `min`, `max`, `min_f`, `max_f` and `max_size` parsed successfully under the v2 grammar but were never translated into the generated validation/schema — writing `[max_size: 1000]` on a v2 field compiled and had **zero effect**.
* `var_binary` fell through to the generic `String`/`VARCHAR` SQL mapping instead of `VarBinary`, in both the `model!{}` and `extend!{}` migration parsers.

---

## [2.1.21] - 2026-06-30

> Security and robustness audit from a full reverse-engineering of the framework into
> UML/Merise diagrams (`diagramme/` folder). Several false positives were dismissed after
> verification (makemigrations does handle `ALTER COLUMN`, the error page is gated on `debug`,
> the error handler is mounted by default).

### Breaking — `runique` (CSRF fail-closed: raw body access removed)

* **`Prisme::data` is now `pub(crate)`** (was `pub`). Reading `req.prisme.data` directly let user code consume the request body **bypassing CSRF validation** (anomaly C2) — the framework never did this internally (admin CRUD, login and `req.form()` all gate CSRF before touching the body), but third-party handlers could. The body is now reachable from a handler only through `req.prisme.checked_data()` (returns `Some` **only when CSRF is valid**, `None` otherwise — for API/AJAX endpoints that read the body without an HTML form) or `req.form()`. Migration: replace `req.prisme.data.get("x")` with `req.prisme.checked_data().and_then(|d| d.get("x").cloned())`.

### Security — `runique` (uploads committed before any check)

* **Uploaded files were moved straight into `MEDIA_ROOT` during body parsing** — i.e. **before** CSRF validation, **before** form validation, and **without** extension checks (unauthenticated file write on any public route, disk fill, possibly-served content). `parse_multipart` now writes to a **staging** dir `.staging-{uuid}` (not served); `FileField::finalize` is the **sole committer** (it also handles the no-`upload_to` case by moving to `MEDIA_ROOT` root and storing a relative path); `sweep_stale_staging` purges staging dirs orphaned by a rejected request (failures logged, never swallowed).

### Security — `runique` (hardened headers never set + dead `STRICT_CSP`)

* **`STRICT_CSP` (env, default `true`) was read but never consumed**, and `enable_header_security` was always `false` → no hardened security headers (HSTS, X-Frame-Options, COOP/CORP), **even in ACME mode** where Runique terminates TLS. `strict_csp` now drives `enable_header_security` (secure-by-default; the `.with_csp(...)` builder still wins). **HSTS** is only emitted when Runique actually serves HTTPS (`enforce_https` or `acme_enabled`, via `SecurityConfig::should_emit_hsts`) — avoids a one-year HTTPS lock-in on an HTTP deployment.

### Security — `runique` (empty/weak `SECRET_KEY` accepted in production)

* Boot validation rejected the **default** key but **not** an **empty** key (`SECRET_KEY=""`) nor a **too-short** one → CSRF/HMAC silently broken. `cross_validate` now refuses to start in production for any empty, default, or < 32-character key (`secret_key_is_weak`, HMAC-SHA256 floor). In debug: warning only.

### Security — `runique` (SMTP password in clear in logs)

* `MailerConfig` derived `Debug`, so `{:?}` (in a log) printed the SMTP password in clear. Manual `Debug` impl now masks `password: "***"`.

### Fix — `runique` (inconsistent authenticated session duration)

* `login()` hardcoded **24h**, overriding the value set via `with_session_duration(...)` that the refresh middleware (`session_ttl_upgrade`) already uses → cookie, `eihwaz_sessions` row and refresh diverged on the first request. **Single source** now: `login` reads the builder value (via an `OnceLock` set at build), 24h default if unset, warning if re-set to a different value.

### Fix — `runique` (incompatible FK under the `big-pk` feature)

* `eihwaz_users_groupes.user_id` was hardcoded `INTEGER` while `eihwaz_users.id` becomes `BIGINT` under `big-pk` → **type-incompatible** foreign key (migration failure on strict Postgres). Aligned with the other tables' conditional `big-pk` block.

### Fix — `runique` (silently swallowed errors — "zero swallowed errors" sweep)

* Several failing `Result`s were ignored (`let _ =`, `if let Ok` without `else`) and are now **traced**: form transaction rollback, `eihwaz_history` audit insert, user→group assignment (RBAC), file and reset-token cleanup, honeypot session insert, reset email template render, poisoned permission-cache lock (now recovered via `into_inner` instead of skipped).

### Feature — `runique` (fail-closed CSRF accessor)

* `Prisme::checked_data()`: returns body data **only when CSRF is valid**, for handlers that would read `req.prisme.data` directly without going through `req.form()`.
* CSRF per-method policy collapsed into a single source of truth (`csrf_required`): GET/HEAD are exempt, **every** other method (POST/PUT/PATCH/DELETE, but also OPTIONS/TRACE/unknown) requires a valid token (fail-closed). The pipeline and `Request::form()` now share it so they cannot drift. Behavior unchanged.

### Fix — `runique` (clean 503 on session-store saturation instead of a generic 500)

* When the in-memory session store hit its high watermark, a new login's session `create` was refused by the store (typed error, logged) but tower surfaced it at response-commit time as a generic **500**. Added `CleaningMemoryStore::is_saturated()` and `RuniqueEngine::session_store_saturated()` so a login handler can **fail fast and clean**: the admin login now returns **503 Service Unavailable** with a `Retry-After` header (rendered via a new `503.html` template + `render_503`, translated in the 9 locales). Public login handlers can guard the same way via `engine.session_store_saturated()`.

### Fix — `runique` (phantom `eihwaz_droits` table)

* The legacy single `eihwaz_droits` rights table (superseded by the per-group `eihwaz_groupes_droits` matrix) survived as dead weight: an **orphan entity file** (not declared in `permissions/mod.rs`, never compiled, no migration) **and** an entry in the `extend!{}` framework-table whitelist + phantom-column registry — so `extend!{ table: "eihwaz_droits", … }` would have been accepted at macro time and then failed at migration runtime against a table that does not exist. Removed on all fronts (entity file, `FRAMEWORK_TABLES`, `EIHWAZ_DROITS` registry static/arm, misleading comment).

### Misc — `runique`

* `ColumnDef::to_form_field` logs (debug level) when an unhandled column type falls back to a default text field.
* Removed an unreachable duplicate `(model)` arm in `impl_form_access!` (the second copy lacked the `customize` hook call and could never match — `macro_rules!` picks the first arm).
* Session docs (fr/en): the authenticated session duration is explicitly documented (single source, builder-only, Django `SESSION_COOKIE_AGE` equivalent, example, and a "remember me" pattern via per-session `set_expiry`).

---

## [2.1.20] - 2026-06-25

### Fix — `runique` (admin i18n: permission column headers showed raw keys)

* **The admin permission list showed `CAN CREATE` / `CAN READ`… instead of localized labels.** The header label resolves via `t("permission.col.{col}")`, but the locale catalogs stored those translations as **flat dotted keys** (`"permission": { "col.can_create": "Create" }`) while the resolver splits on every `.` and walks nested objects (`permission` → `col` → `can_create`). The `col` lookup failed, the key fell through to the snake_case humanization fallback, so the translations **never resolved in any of the 9 languages**. Fixed by nesting the block as `"permission": { "col": { "can_create": … } }` in all locale files.

### Fix / Feature — `runique` (admin list responsive on mobile)

* **Columns overlapped on narrow viewports.** In `table-layout: fixed` (≤480px) only the secondary `<th>/<td>` were `display:none`, not the secondary `<col>` elements — the phantom columns kept reserving width, squeezing the main column to ~7% so text spilled over its neighbours (`#2:usersOui`). Fixed by zeroing the secondary `<col>` width and clipping cells in that range.
* **Mobile list redesigned as collapsible cards (≤480px):** instead of a cramped, truncated table, each row now renders as a card. Collapsed it shows only the id (title) with a chevron and a kebab; the chevron expands all fields (`field label : value`, booleans as badges). Pure CSS using the existing per-cell `data-label`; the accordion reuses the existing expand-button `.open` toggle via `:has()` (no JS change). The dashboard resources table is unaffected.
* **Create action on mobile:** the header's full "Create" button (a lone indigo block next to empty space) is hidden ≤600px; the action moves into the existing row kebab (below "Edit"), gated by `can_create`. Empty lists keep the empty-state create button. Desktop is unchanged.

---

## [2.1.19] - 2026-06-24

### Fix — `runique` (session DB persistence: `eihwaz_sessions_cookie_id_key` unique violation)

* **Authenticated session persistence raised a duplicate-key error on login, two distinct causes.** (1) `login()` read `session.id()` *before* the session was saved; after `cycle_id()` (session-fixation protection, triggered on every anonymous→authenticated transition) the id is `None` until the next `save()`, and `unwrap_or_default()` turned that into an **empty `cookie_id`** — the first login inserted a row with `cookie_id=""`, every later login collided on the unique constraint. (2) On restart the in-memory store is empty but the pre-restart DB row survives; the first login reusing the same cookie (no privilege elevation → no `cycle_id()`) hit a plain `INSERT` against the existing row.
* **Fix:** `login()` now calls `session.save().await?` before reading the id and skips persistence (with a `WARN`) if no id is available, instead of writing a corrupt row; `logout()` no longer issues `delete("")`. `RuniqueSessionStore::create` and `upsert_session` were rewritten as **atomic `ON CONFLICT` upserts** (portable across Postgres / MySQL-MariaDB / SQLite via SeaORM, `exec_without_returning` to avoid `RecordNotInserted`), removing the prior read-then-write race in `upsert_session`. Column ownership is partitioned between the two writers (`create` owns identity + TTL, `upsert_session` owns payload + TTL) so neither clobbers the other; both reject an empty `cookie_id` early.

### Fix — `runique` (admin template `render()` calls missing `.html`)

* Several admin handlers rendered templates by a name without the `.html` extension, which silently failed to resolve (falling back to a generic error): `admin/history`, `admin/history_diff`, `admin/history_timeline`, `admin/history_batch`, plus the `404` / `500` / `debug` renders in the query/object macros and the debug error page. All now use the registered `.html` names.

### Feature — `runique` (admin panel: light/dark theme toggle + warmer dark)

* The admin panel gained a **native light/dark theme toggle** (sun/moon button in the topbar) persisted in `localStorage`, with an inline anti-FOUC head script (CSP nonce) that applies the chosen — or system-preferred — theme before first paint. All colors moved to theme-aware tokens in `variables.css` (`:root` = warmer dark, `[data-theme="light"]` = light), and the previously hardcoded focus rings / alert / diff colors now follow the active theme.

### Feature — `runique` (admin dashboard restructure + history resource names)

* **Dashboard:** removed the redundant per-resource stat cards that duplicated the resources table; replaced by three compact aggregate KPI cards (resource count, total entries, largest table) computed in-template, with the per-resource count merged into the table as a right-aligned column.
* **History:** the history views (timeline, diff, batch, list) now display the **resource's nav title** (e.g. "Profils utilisateurs") instead of the raw SQL key (`user_profile`), via a shared `resource_title_map` injected by the handlers. URL filter params keep the raw key.

---

## [2.1.18] - 2026-06-17

### Fix / Feature — `runique` (form scripts: `{% form.x.js %}` accessor + end of literal Tera tags)

* **A form's auto-injected `<script>` shipped as raw text in field-by-field rendering:** when a form declaring `js_files` (via `add_js`) was rendered field by field (`{% form.x.field %}`), the `form` filter hand-built the script tag with **literal** Tera tags — `<script {% csp %} src="{% static "…" %}" defer>` — and injected it after the index-guessed "last field". Two problems. (1) The template preprocessor (`process_content`) that turns `{% csp %}` / `{% static %}` into real Tera expressions only runs at template **load** time, never on a runtime filter string; and the `form` filter output is `| safe`, so Tera does not re-parse it: the `<script>` shipped with `src="{% static "…" %}"` verbatim (never loaded) and with no real CSP nonce (blocked by CSP). (2) The "after the last field" anchor was fragile: a custom-layout template that does not render the highest-index field silently got no scripts. Full-form rendering (`{% form.x %}`, used by the admin via `form_fields.html`) was unaffected — it goes through `renderer::render_js`, which correctly renders the `js.html` template (real `{{ csp_nonce }}`, real `{{ … | static }}`).

* **Fix:** the second tag generator and the guessed injection were removed. A form's js is now rendered **once** by `render_js` (single source = `js.html`), exposed at two coherent points: in **full-form** it is emitted last in the `html` (after the fields it drives); in **field-by-field** a new explicit accessor **`{% form.x.js %}`** (Django `{{ form.media }}` style) emits the same block — real CSP nonce and resolved static URL, regardless of how many `add_js` files. No more dead Tera tags, no more silent failure: the dev places `{% form.x.js %}` wherever they want when rendering fields one by one. Honeypot and CSRF keep their anchors (first / last field) unchanged.

---

## [2.1.17] - 2026-06-15

### Fix — `runique` (CLI `makemigrations` — enum column defaults)

* **`[default: …]` was still dropped on enum columns:** the 2.1.15 fix made `render_column_def` emit `.default(<value>)`, but only on the non-enum branch — the `ColumnType::Enum` branch was rendered with `{null}{uniq}` and never appended `{default}`. A `choice [enum(X)]` column with a `[default: "Y"]` therefore lost its default, and a `required` (NOT NULL) enum column added to a populated table failed at migration time with `column "…" contains null values`. Fixed: the enum branch of `render_column_def` now appends `{default}` like every other column, so an `ADD COLUMN <enum> NOT NULL DEFAULT '<variant>'` lets Postgres backfill existing rows instead of erroring. The emission is engine-independent (Postgres/MySQL/SQLite); the Postgres-only `CREATE TYPE` gating is unchanged.

* **3 pipeline tests added** (`tests_pipeline.rs`, now 14): the enum default reaches the parsed `ParsedColumn`, is emitted in CREATE across all three engines, and is emitted on the `extend!{}` ADD COLUMN path across all three engines (with `CREATE TYPE` still Postgres-only).

### Fix — `runique` (admin display of rich-text fields + two template filters)

* **Rich-text field values were double-escaped in the admin detail/list views:** a `richtext` field is sanitized at write time by ammonia, which normalizes a stray `>` in text to the entity `&gt;` (valid HTML). The admin detail and list templates rendered the stored value through `{{ value }}` (auto-escaped), so the already-encoded `&gt;` was escaped again to `&amp;gt;` and shown literally as `&gt;` on screen. Fixed without weakening security, via **output-side** sanitization: the admin now knows which columns are rich (`RICH_CONTENT_FIELDS`, the same classification used on write, injected as `rich_fields`), and renders them through new filters instead of trusting storage.

* **New `| sanitize` filter (rich HTML, output-sanitized):** re-runs `sanitize_rich` (ammonia) on the value **at render time**, and the template preprocessor forces `| safe` on every `| sanitize` (mirroring `| markdown`). The `| safe` therefore only ever emits ammonia's own XSS-free output, re-cleaned regardless of how the value reached the database — sanitize-on-output, not trust-on-input. Used by the admin detail view to render rich fields as real HTML.

* **New `| plaintext` filter (text preview):** projects a value to plain text via `sanitize_strict` — strips every tag and decodes entities, so a stored `&gt;` becomes a real `>` that Tera then escapes once. No `| safe` is forced (the output is plain text and stays auto-escaped). Used by the admin list cells, where rendering block-level rich HTML would break the truncated single-line layout.

### Fix — `runique` (form text fields: destructive input mutation)

* **Plain-text fields silently deleted legitimate `<`, `>`, `&`:** `TextField::set_value` ran `value.replace(['<', '>', '&'], "")` whenever the input contained `<` or `>`, so any non-rich field stored mangled data — `one bug => fix` became `one bug = fix`, `R&D` became `RD`, `a < b` became `a  b`. The replacement also short-circuited `sanitize_strict` entirely. Fixed: non-rich fields now go through `sanitize_strict` alone, which already strips every tag (scripts included) via ammonia and decodes entities, leaving legitimate punctuation intact. XSS protection is unchanged — it was never that input mutation but the output-side auto-escaping (and `sanitize_strict`'s tag stripping). Two tests added in `sanitizer.rs`: legitimate `=>` / `&` survive, `<script>` around punctuation is still removed.

### Fix — `runique` (session DB backup: authenticated sessions lost on restart)

* **The DB session backup froze its expiry and logged users out after a restart:** the `CleaningMemoryStore` is memory-first with a DB fallback (`eihwaz_sessions`) that lets authenticated sessions survive a server restart. `save()` persisted via `update_session_data`, which only wrote `session_data` and **never refreshed `expires_at`**. The row's expiry stayed frozen at whatever `create()` first wrote — and at login time that was still the 5-minute *anonymous* inactivity window, because the TTL-upgrade middleware only promotes the session to the authenticated duration from the *next* request. Result: a few minutes after login the DB row looked expired (`find_by_cookie_id` filters `expires_at > now`), so any restart logged the user out, with no error to explain it. Fixed on three fronts: (1) a single `persist_to_db(record)` is now the only DB write path for both `create()` and `save()` — it writes the **whole** snapshot (cookie_id, user_id, expiry, data) via `upsert_session`, so a partial/stale backup is impossible by construction (the now-unused `update_session_data` was removed); (2) `login()` promotes the session TTL to the authenticated duration on the login request itself, so the first persisted row already carries the long expiry; (3) the DB read in `load()` and the backup write now **log** their errors instead of swallowing them (`if let Ok(...)` / `.ok()`), so a future schema/connection problem is visible instead of silently killing the fallback. Three regression tests added in `tests/middleware/test_session_db.rs`, including a second `upsert_session` that must move `expires_at` forward rather than leave it frozen.

### Feature — `runique` (tracing: file/JSON outputs, custom sinks, external subscriber)

* **Per-module tracing can now fan out to files and custom destinations, not just the console.** `RuniqueLog` gained a repeatable `.output(LogOutput)`: `LogOutput::stdout()` (colored console), `LogOutput::file("logs/app.json")` (non-blocking rolling file — format inferred from the extension, JSON for `.json` else plain text; rotation `Daily`/`Hourly`/`Never`), and `LogOutput::sink(impl LogSink)` for a developer-provided destination (database, HTTP collector, queue) that receives a Runique-owned `LogRecord` without any `tracing` type leaking into the public API. `RUNIQUE_LOG_FILE` adds a file output at runtime without recompiling. File writers are non-blocking; their `WorkerGuard`s live in `RuniqueApp` and are flushed on shutdown. No built-in database sink ships on purpose — `LogSink` is the hook to wire one.

* **`.with_log(|l| l.external())` lets the application own the single global subscriber.** A process can install only one global `tracing` subscriber; when the app installs its own (custom layer stack, OpenTelemetry…), `external()` makes Runique install nothing while still emitting its events to the `tracing` facade, so the app's subscriber receives them (filter the `runique` target to drop them). No Cargo feature, no breaking change.

### Feature / Security — `runique` (password reset: DB-persisted, hashed, IDOR-hardened tokens)

* **Reset tokens are persisted in the database, survive a restart, and work across instances.** The forgot/reset-password flow kept its tokens in process memory (`LazyLock<Mutex<HashMap>>`), so any redeploy between sending the email and clicking the link killed the link, and the flow broke under horizontal scaling. Tokens now live in a new framework table `eihwaz_reset_tokens` (`EihwazResetTokensMigration`, auto-injected into the project `Migrator` by the `makemigrations` CLI like the sessions table, and excluded from the user-model scan). Hardening: the table stores the token's **SHA-256 hash**, never the raw token, so a DB read leak cannot be replayed; single-use is atomic (the row is deleted — only the delete that affects one row wins); requesting a new token drops the user's previous ones. The lifetime is configurable via `PasswordResetConfig::token_ttl(Duration)` (default 1 hour). `encrypt_email`/`decrypt_email` (email never cleartext in the URL) are unchanged.

* **IDOR hardening of the reset mutation.** The password update now keys on the `user_id` carried by the (secret) token row — resolved server-side — instead of the email field coming from the URL/form. A new `UserEntity::update_password_by_id` (default impl, non-breaking; overridden by the built-in user for a single query) performs the update; the URL email is only a UX cross-check against the token-bound user.

### Fix — `runique` (tracing: security-critical sites no longer silent by default)

* **A handful of swallowed-`Result` sites that break a guarantee now log at `WARN` even when their tracing category is off.** A new `TraceResult::trace_or(level, default, ctx)` floors the level so session-ID rotation (anti-fixation), exclusive-login invalidation, login session persistence, reset-email dispatch and error-template render failure are no longer silent in a default production config. The `errors` tracing node (`http`/`render`) is now wired onto the error middleware (handled HTTP errors are gated; critical 500s stay direct `error!`). Emission tests via `tracing-test` validate that the swallowed error's `file:line` is captured.

### Fix — `runique` (error pages: responsive + i18n)

* **The debug error page is now responsive and operator-facing messages are localized.** The diagnostic page (stack traces, template source, headers table) had no media queries and a fixed 80 % width, overflowing on mobile/tablet for content that varies a lot per error: added overflow-safety on long values, breakpoints (992/768/600/480) and a horizontally-scrolling headers table on small screens. The production 404/429/500 pages gained `overflow-wrap` (a long/custom message no longer overflows) and the three templates are now consistent and fully i18n-driven (the hardcoded English status lines were removed). Startup banners, the subscriber warnings and the "ACME feature missing" hints now go through `t()`/`tf()` (keys added in all 9 languages); internal `tracing` context tags stay in fixed English for log aggregation/grep.

---

## [2.1.16] - 2026-06-15

### Chore — `runique` (dependencies, toolchain)

* **SeaORM bumped to `2.0.0-rc.40` and MSRV raised to Rust 1.94:** updated `sea-orm` / `sea-orm-migration` from `rc.38` to the pinned `=2.0.0-rc.40`. The new release candidate raises its minimum supported Rust version, so the workspace `rust-version` is bumped to `1.94` accordingly.

---

## [2.1.15] - 2026-06-13

### Feature — `runique` (routing, templates)

* **Named URLs for built-in routes (`forgot_password`, `reset_password`, `admin`):** framework-registered routes (password reset and admin panel) were mounted directly via Axum `Router::route()` without being registered in the URL name registry. They could not be referenced via `{% link %}` in templates. Fixed: `build.rs` now calls `register_name_url` after mounting password-reset routes (`"forgot_password"` → configured `forgot_route`, `"reset_password"` → configured `reset_route` with `{token}/{encrypted_email}` placeholders) and after mounting the admin panel (`"admin"` → the configured prefix). The registration picks up any custom routes set by the developer via `PasswordResetConfig::forgot_route()` / `.reset_route()` / `AdminConfig::prefix()`.

### Security — `runique` (auth)

* **User enumeration via timing attack on login (medium):** `authenticate_user` and `DefaultAdminAuth::authenticate` returned `None` immediately via `?` when the username was not found in the database, skipping the password hash verification entirely. An attacker measuring response times could distinguish "user does not exist" (fast — no hash work) from "wrong password" (slow — full Argon2 verification), allowing silent username enumeration. Fixed: both functions now always call `verify()` before short-circuiting. When the user is not found, the password is verified against a pre-computed dummy Argon2 hash (`DUMMY_HASH`, initialised once at first use via `LazyLock`) — burning the same CPU time regardless of whether the account exists. The `?` on the user lookup is deferred to after `verify()` returns, so the result is always discarded once timing-sensitive work is done.

### Security — `runique` (admin)

* **Missing authorization on the admin `reset-password` action (medium):** in `admin_post_id` (`admin/admin_main/mod.rs`), the `edit` and `delete` actions were gated by a permission check (`can_update` / `can_delete`, with `_own` + ownership fallback), but the `reset-password` action had no authorization gate at all — and, unlike `admin_get_id`, this handler does not check `can_access` either. Any user authenticated to the admin panel (`is_staff` or `is_superuser`) with **zero permissions** on the resource could `POST {prefix}/{resource}/{id}/reset-password` to trigger a password-reset for any record, including superuser accounts. CSRF and authentication were enforced, but not authorization. Aggravating factor: when no mailer is configured, the reset link (token + encrypted email) is returned to the calling admin in a flash message — a low-privilege staff user could obtain a working reset link for a higher-privileged account. Fixed: `reset-password` now requires `can_update` (global, or `can_update_own` on an owned record), aligned with `edit`.

### Security — `runique` (admin generator — SQL hardening)

* **Manual SQL escaping in foreign-key label resolution:** the admin generator (`admin/daemon/generator.rs`) built the FK label lookup queries (`list_fn` and `get_fn`) by string-concatenating an `IN (...)` clause with `Expr::cust(format!("CAST(id AS TEXT) IN ({})", ids_csv))`, where `ids_csv` was assembled via `format!("'{}'", s.replace('\'', "''"))`. Escaping only single quotes is insufficient on MySQL/MariaDB, where the backslash is an escape character by default — a value containing a backslash could break out of the literal. In practice the values are DB-stored FK ids (integers), so the exploitability was negligible, but it was manual escaping where the rest of the generator already uses whitelisted identifiers and bound values. Fixed: both queries now use bound values via the typed sea-query API — `Expr::cust("CAST(id AS TEXT)").is_in(fk_ids.clone())` in `list_fn` and `.eq(fk_key.clone())` in `get_fn`. No data is interpolated into the SQL string anymore; the placeholder is backend-correct on PostgreSQL/MySQL/SQLite.

### Fix — `runique` (CLI `makemigrations` — refactor for solid, reliable use)

* **Column `[default: …]` values were parsed but never emitted:** `ParsedColumn` only carried a `has_default_now` flag (for `CURRENT_TIMESTAMP`); the literal value of `[default: 0]` / `[default: true]` / `[default: "x"]` was consumed by the parser and discarded, so no `.default(...)` ever reached the generated SQL — only auto timestamps got a default. Worst case: a `bool [default: true]` rendered as `NOT NULL` *without* a default, an `ADD COLUMN` that fails on a populated table. Fixed: `ParsedColumn` gains a `default_value: Option<String>`; `parser_builder` and `parser_extend` now capture the literal, `render_column_def` emits `.default(<value>)` (covering CREATE, snapshot and ALTER). The snapshot round-trip is preserved — `parser_seaorm` only treats `.default(Expr::current_timestamp())` as a timestamp default and reads literal defaults back into `default_value`.

* **`bool` was not-null by default (inconsistent with other scalars):** `bool`/`boolean` were missing from the v2 semantic-type list, so a boolean field without `required` was generated `NOT NULL` (v1 behaviour) while `int`, `text`, etc. were nullable. Combined with the dropped default above, a `bool [default: true]` produced an unrunnable `ADD COLUMN NOT NULL`. Fixed: `bool`/`boolean` added to the v2 type set — nullable unless `required`, consistent with the other scalar types.

* **CASCADE foreign keys on brand-new tables flagged as destructive:** the destructive guard reported `ADD FOREIGN KEY … ON DELETE CASCADE (existing rows may be deleted)` for every CASCADE FK, including tables created in the same batch — which have no rows to lose. A first-time / from-scratch generation of any schema with CASCADE FKs wrongly required `--force`. Fixed: the CASCADE check now skips new tables (`is_new_table`), since only an existing populated table carries the risk.

* **Pure pipeline test suite added:** `migration/utils/tests_pipeline.rs` — 11 dependency-free tests (no DB/Docker) covering default parsing & emission, bool nullability, the snapshot round-trip stability invariant ("generate twice = no changes"), the destructive guard (CASCADE new vs existing, DROP COLUMN), enum value additions, and Postgres-only `CREATE TYPE`/`DROP TYPE` gating.

* **Rollback deleted pre-existing snapshots instead of restoring them:** on a mid-batch write failure, the rollback ran `fs::remove_file` on every file already written, including `snapshots/{table}.rs`. For an ALTER on an existing table the snapshot already existed and was *overwritten* during the run, so deleting it lost the previous content — the next `makemigrations` would see no snapshot and regenerate a full `CREATE TABLE` for an already-migrated table. Fixed: the content of every existing target is backed up in memory before writing (like the existing `lib.rs` backup); on rollback each file is *restored* if it had a backup, otherwise removed.

* **Destructive guard didn't cover `extend!{}` blocks:** `check_destructive` only ran on the main model changes; the extend pass computed its own diffs and generated ALTER files directly, with no destructive check and ignoring `--force`. A DROP COLUMN / type change / nullable→required / dropped or CASCADE FK introduced via an `extend!{}` block was emitted silently. Fixed: extend changes are now included in a single destructive guard that honors the same `--force` flag as the main pass.

* **Non-atomic generation across passes (refactor to plan → validate → commit):** the command wrote in three independent passes (main models, then `extend!{}`, then `AdminTableMigration` positioning), each committing on its own. A failure in a later pass left the earlier ones committed. Reworked into a single flow: both the main and extend changes are planned in memory first (`Plan { files, dirs, lib_modules }`), validated by one destructive guard, then committed atomically by a single `commit_plan` — directory creation, target backups, file writes, `lib.rs` registration and admin-migration positioning all run under one rollback. As a side effect, a project containing *only* `extend!{}` blocks (no own models) now generates its migrations correctly — previously an early `return` on empty model changes skipped the extend pass entirely.

### Feature — `runique` / `derive_form` (DSL `model!` / `extend!`)

* **Enums in `extend!{}`:** `extend!{}` now accepts an optional `enums: { … }` block (between `table:` and `fields:`), identical to `model!`. A `choice [enum(EnumName)]` column generates the real Rust enum type (`DeriveActiveEnum`), maps the entity field to it (instead of `String`), parses it in `admin_from_form` / `admin_partial_update` via `FromStr`, and populates the admin `ChoiceField` with the variants. `makemigrations` emits the column (Postgres: `CREATE TYPE … AS ENUM`; other engines: native `VARCHAR`/`ENUM`). The shared `generate_enums` was factored into `generate_enum_defs(&[EnumDef])`, reused by both macros. Degrades cleanly: `choice [enum(X)]` without a declared `enums:` block keeps the old `String` behaviour.

* **Column rename via `[renamed_from: "old"]`:** renaming a field previously produced a `DROP COLUMN` + `ADD COLUMN` — silent data loss. The new explicit hint makes `makemigrations` emit `ALTER TABLE … RENAME COLUMN old TO new` (portable across PostgreSQL, MySQL/MariaDB and SQLite), with no data loss. It is a migration-only directive (no effect on the generated entity/form) and is tolerated by both DSL field parsers (`FormFieldDecl` for v2/`extend!`, `FieldDef` for v1). Guard against a stale hint: if the old column still exists in the snapshot, no rename is emitted (falls back to add). `ParsedColumn.renamed_from` is transient and never written to snapshots.

### Fix — `runique` (CLI `makemigrations` — cross-engine correctness)

* **Enum value rename produced broken SQL on Postgres:** a positional change of an enum value generated a data `UPDATE` *before* `ALTER TYPE … ADD VALUE`, plus a misleading "value removed" warning — unrunnable on a native PG enum (a value cannot be written before it exists, and a freshly added value cannot be used in the same transaction). A rename is now modelled as **one** operation: on Postgres it emits `ALTER TYPE … RENAME VALUE 'old' TO 'new'` (atomic, updates existing rows); on VARCHAR-backed engines it emits a plain data `UPDATE`. The renamed pair is excluded from the add/drop lists. Enum value add/drop DDL is now also gated to Postgres only (previously `ALTER TYPE` was emitted on MySQL/SQLite too — invalid SQL).

* **Foreign keys broke `migrate` on SQLite:** all FK constraints were grouped into a separate `create_relations` migration applied via `ALTER TABLE … ADD CONSTRAINT`. PostgreSQL and MySQL/MariaDB accept this, but SQLite cannot add a FK to an existing table — `migrate` panicked. Fixed: for SQLite (`DbKind::Other`), FKs are now declared **inline in the `CREATE TABLE`** (`build_create_table_cols` gains an `inline_fks` flag) and the `create_relations` migration is skipped. PostgreSQL/MariaDB are unchanged; the snapshot keeps FKs as separate statements (round-trip stable). Validated end-to-end (`fresh` + full `reset`) on all three engines via a multi-engine smoke script.

* **Pipeline test suite expanded (11 → 63):** `migration/utils/tests_pipeline.rs` now covers enums in `extend!`, enum value rename per engine, column rename (hint, portability, stale hint, `extend!`), primary-key types (i32/i64/uuid), per-engine timestamps, FK actions, `i32`-backed enums, the full destructive matrix, ALTER add/drop/modify column + FK + index, semantic type mapping, `Changes::is_empty`, the no-op diff, ignored (`readonly`) columns, topological FK ordering, and inline-FK-on-SQLite. All dependency-free (no DB/Docker).

### Fix — `runique` (forms, admin)

* **`add_js()` scripts blocked by CSP `strict-dynamic` in admin forms:** `render_js()` built its own isolated Tera context containing only `js_files`, with no access to the request-scoped `csp_nonce`. Under `strict-dynamic`, any `<script>` tag without the matching nonce is blocked by the browser. Fixed: `FormRenderer` gains a `csp_nonce: Option<String>` field and a `set_nonce()` method; `Forms` exposes `set_csp_nonce()`; the admin CRUD handlers (`handle_crud.rs`) inject the nonce from the request context into the form renderer before serialisation via a new `inject_csp_nonce()` helper, called at every `context.insert(FORM_FIELDS, …)` site (create GET/POST, edit GET/POST).

* **`TextField` double-encoded `&` when storing plain-text input:** `sanitize_strict()` used `ammonia::Builder::new().tags(HashSet::new()).clean(input)` to strip all HTML tags. This is correct, but ammonia always HTML-encodes `&` → `&amp;` in its output even when no tags remain — a side effect of its HTML-entity serialiser. The raw output was then stored in the database. When Tera later rendered it with autoescaping active, the `&` in `&amp;` was re-encoded to `&amp;amp;`, so the browser displayed the literal text `&amp;` instead of `&`. Fixed: after ammonia strips the tags, the result is decoded back to plain text via `html_escape::decode_html_entities()` — removing the spurious entity encoding before storage. Dangerous protocol stripping (`javascript:`, `vbscript:`, `data:`, `file:`) runs on the decoded string, preserving security guarantees. New dependency: `html-escape = "0.2"`.

---

## [2.1.14] - 2026-06-06

### Fix — `runique` (admin filters & search — PostgreSQL regression)

* **`?` placeholder in `cust_with_values` broke every admin filter and search on PostgreSQL (regression introduced by the 2.1.12 SQL-injection fix):** to bind values safely, 2.1.12 replaced inline interpolation with `Expr::cust_with_values(format!("CAST(col AS TEXT) = ?"), [val])`. The `?` marker is only the bind placeholder on MySQL/SQLite — PostgreSQL uses `$N`. In sea-query's `CustomWithExpr` renderer the placeholder is matched against the backend's own marker (`$` on Postgres), so an unrecognized `?` is emitted verbatim and the value is never bound. The condition collapsed to `WHERE CAST(col AS TEXT) = ` immediately followed by ` LIMIT`, producing a `syntax error at or near "LIMIT"` 500 on any filtered list or search. Completely silent on MySQL/SQLite. Fixed: all raw-SQL conditions are rebuilt with typed sea-query expressions that emit the backend-correct placeholder automatically — equality via `Expr::col(Alias::new(col)).cast_as(Alias::new("TEXT")).eq(val)`, case-insensitive search via `Expr::expr(Func::lower(Expr::col(...).cast_as(Alias::new("TEXT")))).like(pattern)` with the pattern lowered in Rust. Applied to the generated `list_fn` column filters, the `search_cond!` macro (both `all_columns` and `or(...)` arms), the bulk-upsert lookup and the m2m option query in the admin generator, and the builtin user / group / permission resources. The `search!` macro was unaffected — it already builds conditions through typed `ColumnTrait` methods.

* **Filter sidebar values sorted in Rust, descending:** the `DISTINCT` query no longer carries the `ORDER BY CAST(col AS TEXT) DESC` introduced in 2.1.13 (it was entangled with the broken raw-SQL path). Distinct values are now sorted inside the generated closure (`sort_by` — numeric when both sides parse as integers, lexicographic otherwise), descending — highest version / id and most recent value first in each dropdown. The main list ordering is untouched (still driven by the clickable column headers).

---

## [2.1.13] - 2026-06-01

### Fix — `runique` (admin templates)

* **Admin sort links lost active filters:** clicking a column header to sort reset all active `list_filter` values. The sort links in `list_partial.html` did not include `{{ filter_qs }}`, unlike the pagination links. Fixed: `filter_qs` is now appended to the `href` and `hx-get` of both the `id` column and dynamic column headers.

* **Admin filter sidebar values unordered:** generated `filter_fn` closures retrieved distinct values then re-sorted them in Rust with `sort_by` (numeric-then-lexicographic ascending), overriding any DB-side ordering. Fixed: the in-memory `sort_by` is removed; the `DISTINCT` query now uses `ORDER BY CAST(col AS TEXT) DESC` so values arrive pre-sorted from the DB — dates show newest first, string values show highest alphabetically first.

### Fix — `runique` (admin templates, admin CSS)

* **Double-escaping of string values in admin list and detail views:** `{{ value | escape }}` was used in `list_partial.html` and `detail.html` while Tera's autoescape was already active. The `escape` filter converts `/` to `&#x2F;`, then autoescape re-encodes `&` to `&amp;`, so the browser rendered the literal text `&#x2F;` instead of `/`. Same issue in the hidden filter inputs (`value="{{ val | escape }}"`), which would have caused filter comparisons to fail for values containing `/`. Fixed: all three occurrences replaced with plain `{{ value }}` / `{{ val }}` — autoescape alone is sufficient for XSS protection here.

* **Admin filter sidebar CSS used mismatched selectors:** the CSS section for the list filter panel used hyphen-style selectors (`.admin-filter-sidebar`, `.filter-group`, `.admin-list-layout`, etc.) while the templates had already been refactored to BEM (`.admin-filter__sidebar`, `.admin-filter__group`, `.admin-list__layout`, etc.). The filter panel had no effective styling. Fixed: the entire section is rewritten with BEM selectors; mobile now uses an offcanvas pattern (`position: fixed; right: -300px` → `.mobile-open { right: 0 }`) with a backdrop overlay.

### Fix — `runique` (templates)

* **Internal templates not autoescaped — XSS vector on admin form fields:** Tera's autoescape is activated for logical keys ending in `.html` or `.xml`. Internal framework templates were registered without the `.html` suffix, so their variables were rendered raw. In particular, `{{ form_fields.html }}` (which holds Runique-generated form HTML) was not autoescaped and would have been misinterpreted as a missing variable. Fixed: all internal template keys now include the `.html` suffix; the template preprocessor (`process_content`) rewrites `{{ form_fields.html }}` to `{{ form_fields.html | safe }}` via `ADMIN_FORM_HTML_REGEX` — the only variable exempt from autoescaping because it is always Runique-generated HTML, never user input. The `{% extends %}` keys in doc examples were updated accordingly (`"admin/admin_template.html"`, `"admin_base.html"`).

* **`resolve_og_image`: CSS version hash applied to media URLs, and potential double slash:** the function appended `?v=<hash>` to the OG image URL unconditionally when a CSS build token was present. The hash is computed from static assets (CSS/JS) at build time and has no relation to the media file's content — applying it to an uploaded image is semantically wrong and breaks scraper cache-busting when the image changes without a redeploy. Additionally, if an `allowed_hosts` entry contained a trailing slash, the host prefix (`https://host/`) concatenated with an `og_image` starting with `/` produced a double slash (`https://host//media/...`). Fixed: the `?v=` is removed entirely from OG image URLs; `trim_end_matches('/')` is applied to the host and `trim_start_matches('/')` to the image path before concatenation; absolute URLs (`http://` / `https://`) are returned early without modification.

---

## [2.1.12] - 2026-05-30

### Fix — `runique` (sessions)

* **DB session fallback broken after `cycle_id()` (critical regression introduced in 2.1.9):** the session fixation fix added `session.cycle_id()` on every privilege elevation. tower-sessions calls `create()` (not `save()`) at response commit for a recycled session. `create()` in `CleaningMemoryStore` had no DB persistence, so the authenticated session data was never written to the DB store after a login — breaking the warm-restart fallback entirely. Fixed: `create()` now persists to `RuniqueSessionStore` when `SESSION_USER_ID_KEY` is present, identical to the existing logic in `save()`.

* **Orphaned DB session entries after `cycle_id()` (cleanup regression):** tower-sessions calls `delete(old_id)` after `create(new_id)` during `cycle_id()`. `CleaningMemoryStore::delete()` only removed the entry from memory, leaving the old session ID as an orphan in the DB. Fixed: `delete()` now also calls `db.delete()` when the DB fallback is configured. The operation is idempotent — `logout()` already removes the entry via `RuniqueSessionStore::delete()` before calling `session.delete()`.

* **`exclusive_login` only invalidated memory sessions, not DB sessions:** `CleaningMemoryStore::save()` evicted in-memory sessions for the same user when `exclusive_login = true`, but never called `RuniqueSessionStore::invalidate_other_sessions()`. After a server restart, the evicted sessions were restored from DB, making the exclusive-login guarantee ineffective. Fixed: the DB invalidation is now collected inside the lock and executed after release, symmetric with the memory cleanup. Using `Pk` directly (`serde_json::from_value::<Pk>`) instead of `as_i64` — correct under the `big-pk` feature flag.

### Security — `runique` (forms, admin, templates)

* **CSRF token computed but never enforced on public forms (critical):** the Prisme pipeline computes `csrf_valid` for every mutating request but returns it as a flag without rejecting. The form layer (`Request::form()` / `is_valid()`) never consumed it, and the CSRF hidden-field validator is a no-op since `set_expected_value` was removed (masked tokens differ per request). Only the admin panel re-checked the flag manually, so any public POST handler built on the documented `form.is_valid()` pattern accepted cross-site forged submissions — verified end-to-end against a live registration endpoint (an account was created with no session cookie and no token). Fixed: `Request::form()` now sets `force_invalid` when the request is mutating and `prisme.csrf_valid` is false, so `is_valid()` fails closed — reusing the existing honeypot mechanism without reintroducing `set_expected_value`.

* **SQL injection on MySQL/MariaDB via raw-SQL value interpolation (high):** admin list filters, search (`search_cond!`), bulk `group_set`, and the m2m option query built conditions with `Expr::cust(format!("... = '{}'", val))` escaped only by doubling single quotes (`'` → `''`). This is sufficient on PostgreSQL/SQLite (`standard_conforming_strings`) but bypassable on MySQL/MariaDB, where a backslash escapes the following quote (`\'` followed by `''` breaks out of the string literal). An authenticated staff user with read access could execute arbitrary SQL. Fixed: all attacker-controlled values are now bound parameters via `Expr::cust_with_values(..., [val])`, delegating escaping to sea-query's backend-aware layer. Column identifiers stay inline but remain whitelisted (`FILTER_COLS` / `SORT_COLS`) or schema-fixed.

* **SQL injection in built-in admin resources (high):** the hand-written `list_fn` of the built-in `users`, `groupes`, and `droits` resources interpolated the filter column name (`?filter_<col>=`) directly into `CAST({col} AS TEXT)` with **no** whitelist — an identifier injection exploitable on every backend, not just MySQL — in addition to the unsafe value escaping. Fixed: column names are validated against an `[A-Za-z0-9_]` charset before use, and values are bound via `cust_with_values`.

* **Stored XSS via the `| markdown` filter (high):** the template preprocessor rewrites every `{{ x | markdown }}` to `{{ x | markdown | safe }}`, and the filter emitted `pulldown-cmark` output without sanitization. Raw inline HTML (`<script>`, `onerror=`) and `javascript:` link/image URLs passed through unescaped, making any user-authored Markdown a stored-XSS vector. Fixed: the filter now runs its output through a new `sanitize_markdown()` (ammonia) — http/https/mailto schemes only, no `style` attribute, raw HTML stripped, `rel="noopener noreferrer"` on links. The shared `ALLOWED_TAGS` / `ALLOWED_ATTRS` whitelist was widened (h1–h6, tables, `del`/`s`/`sub`/`sup`, `hr`, `img`, `code[class]`) to cover Markdown output without enabling any script-bearing element.

* **Open-redirect filter bypass via backslash (medium):** `is_safe_redirect` treated `/\evil.com` as a safe relative path (`starts_with('/')` but not `"//"`). Browsers normalize `\` to `/`, turning it into the protocol-relative `//evil.com`. Fixed: backslashes are normalized to forward slashes before the same-origin determination.

* **IP spoofing via `X-Forwarded-For` in standalone-TLS mode (medium):** the built-in TLS server (`axum_server::bind_rustls`, used for ACME / standalone HTTPS) served the router via `into_make_service()` without connect-info. With no `ConnectInfo<SocketAddr>`, `trusted_proxies` saw `conn_ip = None`, defaulted to loopback (a trusted CIDR), and therefore honored the client-controlled `X-Forwarded-For` header — letting any client forge its IP (rate-limit bypass, forged audit logs). Fixed on three layers: (1) the TLS serve path now uses `into_make_service_with_connect_info::<SocketAddr>()`, exposing the real peer IP; (2) `extract_client_ip` returns loopback without ever reading `X-Forwarded-For` when the peer IP is unknown, so a missing connect-info can no longer enable spoofing; (3) IPv4-mapped IPv6 peers and XFF entries (`::ffff:a.b.c.d`, seen on dual-stack sockets) are canonicalized to IPv4 before the trusted-CIDR check, so a private reverse proxy is correctly recognized. Covered by unit tests in `trusted_proxies.rs`.

* **`is_authenticated` deserialized the user id as `i32` (low):** under the `big-pk` feature (`i64`), a user id exceeding `i32::MAX` failed to deserialize, so `is_authenticated` returned `false` inconsistently with `get_user_id` (which uses `Pk`). Fixed: it now reads `Pk`.

---

## [2.1.10] - 2026-05-30

### Fix — `runique` (admin)

* **Edit and delete blocked for all resources without `own_field` (critical regression):** operator precedence in the ownership check produced `(action == "edit" && !can_update && !can_update_own) || !check_owns_record(...)`. Because `check_owns_record` returns `false` when `own_field` is not declared, `!check_owns_record()` was always `true`, causing every edit and delete request to return "permission denied" regardless of the user's actual rights. Fixed: the condition is now `!can_update && !(can_update_own && check_owns_record(...))`, applied separately in `admin_get_id` and `admin_post_id`.

---

## [2.1.9] - 2026-05-28

### Security — `runique` (admin, auth)

* **SQL injection in admin list filters (high):** the column name from URL parameters (`?filter_<col>=val`) was interpolated directly into `Expr::cust(format!("CAST({} AS TEXT) = '{}'", col, ...))` without any validation. An authenticated staff user with minimal view rights could execute arbitrary SQL against the database. Fixed: the generator now emits two static whitelists (`SORT_COLS`, `FILTER_COLS`) built at code generation time from the declared `list_display` and `list_filter` columns. Any column name not in the whitelist is silently discarded before reaching the query.

* **Session fixation on login (medium):** `login()` did not call `session.cycle_id()` on privilege elevation (anonymous → authenticated). An attacker who planted a session ID in the victim's browser before login could reuse it after authentication. Fixed: `session.cycle_id().await` is now called on every privilege elevation (new session or user switch). Mitigated in practice by `SameSite=Strict` + `HttpOnly` cookie attributes, but the standard mitigation was absent.

* **Admin write access granularity (medium):** `check_write_access` returned `true` if any of `can_create`, `can_update`, or `can_delete` was set. A staff user granted only `can_create` could also edit and delete any record. Fixed: three separate guards (`check_can_create`, `check_can_update`, `check_can_delete`) are now applied per operation and per HTTP method. Bulk POST actions are also gated per action type (`delete` → `can_delete`, others → `can_update`).

* **IDOR — `can_update_own` / `can_delete_own` not enforced (low):** the "own" permission flags existed in the permission model and were injected into templates, but the CRUD closures `(db, id)` / `(db, id, data)` carried no user identity, making ownership verification structurally impossible. Edit and delete routes silently fell back to allowing any record. Fixed: a new `own_field: "field_name"` DSL option declares the JSON field used for ownership comparison. When a user has `can_update_own` (without `can_update`), the handler fetches the record via `get_fn` and compares `record[own_field]` against `current_user.id`. If `own_field` is not declared, "own" permissions are blocked by default (safe fallback).

### Added — `runique` (forms, debug)

* **`eprintln!` debug output for the full form processing pipeline:** when `DEBUG=true` and the corresponding `FormTracing` field is configured, each stage now emits both a `tracing` structured event (filtered by subscriber level) and an `eprintln!` directly to stderr (bypasses the subscriber filter). Stages covered: field registration, `set_value` per field (POST), checkbox normalization, validate per field, validate result, finalize per field, render per field.

### Added — `runique` (admin DSL)

* **`own_field` in `admin!{}`:** new optional DSL key that declares the record ownership field for `can_update_own` / `can_delete_own` enforcement. Example: `own_field: "user_id"`.

### Security — `runique` (forms)

* **`save()` / `save_as()` guard against skipped validation (low):** a developer could call `form.save()` without a prior successful `is_valid()` call, bypassing field validation, CSRF token verification, and `clean()` business rules entirely. Fixed: both methods now return `Err(DbErr::Custom(...))` immediately if `is_valid()` was not called or returned `false`. The check is performed via the internal `is_save_allowed()` method (`!force_invalid && validated && !has_errors()`). A `#[doc(hidden)]` `Forms::mark_validated()` helper is provided for tests that verify save/hook behavior in isolation.

---

## [2.1.8] - 2026-05-28

### Fixed — `runique` (admin, bulk)

* **`bulk_create` violated UNIQUE constraint on re-submit:** the generated `create_fn` performed a plain INSERT per value. Re-submitting the same days caused a UNIQUE violation that stopped the loop. The generator now emits an upsert: for each value, it checks whether a record with that value already exists (via `Expr::cust(format!("CAST({field} AS TEXT) = '{}'"...))`), then updates if found or inserts if not.
* **Edit view used multi-select form when `bulk_create` was declared:** when `bulk_create` is declared without an explicit `edit_form`, the daemon now auto-generates an `edit_form_builder` using `module::AdminForm` (standard single-record form). The individual edit view no longer uses the multi-select create form.
* **Unique fields appeared in bulk edit form:** bulk editing a resource with UNIQUE-constrained fields could produce a UNIQUE violation when the same value was applied to multiple records. The generator now emits `UNIQUE_FIELDS` per entity (from `derive_form!{}` `unique` constraints). These fields are automatically excluded from the bulk edit form (both GET rendering and POST update map).

### Added — `runique` (middleware)

* **Anti-bot honeypot middleware:** `AntiBot::new("field_name")` injects a hidden trap field into all forms on the protected scope. If the field is filled on POST, `form.is_valid()` returns `false` immediately without running field-level validation.
* **`RateLimiter` per-method configuration:** `rate_limit_get()`, `rate_limit_post()`, `rate_limit_put()`, `rate_limit_delete()` allow setting independent limits per HTTP method in addition to the global `rate_limit()`.

### Added — `runique` (forms)

* **`FormTracing` structured tracing for all form pipeline stages:** when `RuniqueLog::forms` is configured, each stage (field registration, `set_value`, validate, finalize, render) emits a structured `tracing` event at the configured level.
* **`cleaned_enum<T>()` on `RuniqueForm`:** reads a validated field value and tries to convert it to a SeaORM `ActiveEnum`.
* **`add_value()` on `RuniqueForm`:** forces a value on a named field, bypassing `fill()`. Useful for fields skipped by the form pipeline (e.g. password hash pre-computed before form processing).

---

## [2.1.6] - 2026-05-23

### Added — `derive_form` (extend)

* **`extend!{}` block in `derive_form!{}`:** a new `extend { Table { fields: { ... } } }` block allows adding custom columns to framework tables (e.g. `eihwaz_users`) using the same field DSL as `derive_form!{}`. The macro generates the `ALTER TABLE` migration, injects the columns into the existing SeaORM entity, and produces an `AdminForm` for use in `admin!{}`. The base table columns remain invisible to the user — only the declared extensions are surfaced.

### Added — `runique` (admin)

* **Structured tracing in admin CRUD operations and all party to of framework:** `handle_create_post` and `handle_edit_post` now emit structured log events controlled by `RuniqueLog::admin.crud`. Events cover form validation outcome, successful save, and database errors (unique violations distinguished from other errors).

### Fixed — `runique` (migrations)

* **`EihwazSessionsMigration::down()` failed with "no such table: eihwaz_sessions":** `AdminTableMigration::down()` already drops `eihwaz_sessions` (with `.if_exists()`). When `migrate reset` ran all DOWN migrations in reverse, `AdminTableMigration::down()` executed first, leaving the table gone. `EihwazSessionsMigration::down()` then tried to drop it again without `.if_exists()` and crashed. Fixed by adding `.if_exists()` to `EihwazSessionsMigration::down()`.

---

## [2.1.5] - 2026-05-20

### Fixed — `runique` (forms)

* **`parse_constraint_name` extracted table-name segments as field names for multi-word tables:** for a table named `changelog_entry`, the primary key constraint `changelog_entry_pkey` was split into `["changelog", "entry", "pkey"]` and the middle part `"entry"` was returned as a field name, producing a spurious "Field 'entry' value is already taken" error on every INSERT. Constraints ending in `_pkey` or `_fkey` now return `None` immediately, so primary key and foreign key violations fall through to the generic error message instead.

### Fixed — `runique` (admin)

* **Admin sidebar filters were not cumulative:** clicking a filter value in one column silently discarded active filters from other columns, because each filter link only included its own `filter_col=val` parameter. Links in `list_partial.html` now iterate over `active_filters` and preserve every other active column filter in the generated URL, both for value selection and for the per-column clear (✕) link.

---

## [2.1.4] - 2026-05-20

### Fixed — `runique` (admin daemon)

* **Admin generator emitted hardcoded `i32`/`i64` for PK parsing:** the `detect_big_pk` approach read the project's `Cargo.toml` to decide the parse type, but failed when `cargo clippy --all-features` was used on the workspace (workspace-wide feature activation made `Pk = i64` even for projects without `big-pk` in their own `Cargo.toml`). The generator now emits `parse::<Pk>()` by default, which resolves to the correct type at compile time via the `Pk` type alias. Explicit `id_type: I32 | I64 | Uuid` overrides still emit concrete types.

---

## [2.1.3] - 2026-05-20

### Fixed — `runique` (file uploads)

* **`parse_multipart` created upload directories for all multipart requests:** `create_dir_all` was called unconditionally at the start of `parse_multipart`, causing a crash in production on any form POST when `MEDIA_ROOT` was not set — even for forms with no file fields. Upload directories are now created lazily, only when an actual file part is encountered.
* **`resolve_media_root()` defaulted to relative `"media"` string:** the fallback was a bare relative path, making the effective directory unpredictable depending on the process working directory. The resolution now follows a three-level priority chain: `MEDIA_ROOT` env var → `{BASE_DIR}/media` → `{cwd}/media`, anchoring the path to the project root in all environments.

### Fixed — `runique` (admin daemon)

* **Admin generator used `i32` for all entity PKs regardless of `big-pk` feature:** the daemon always emitted `id.parse::<i32>()` in generated handlers. When a project enables the `big-pk` feature (making `pk: id => Pk` generate `i64`), the generated `admin.rs` failed to compile with type mismatch errors. The daemon now reads the project's `Cargo.toml` at startup — if `big-pk` is present in the features, the default id type is `i64`; otherwise `i32`. An explicit `id_type: I32 | I64 | Uuid` in `admin!{}` always takes precedence.

### Fixed — `runique` (makemigrations)

* **No destructive-change prompt before generating migrations:** `makemigrations` silently generated DROP COLUMN, type changes, nullable→NOT NULL alterations, dropped foreign keys, and CASCADE foreign keys without warning. A `collect_destructive_messages()` function now inspects all pending changes and, if any are destructive, prints a summary and prompts for confirmation (bypassed by `--force`).

---

## [2.1.2] - 2026-05-17

### Fixed — `runique` (migration utils)

* **`unique_together` generates `.unique_key()` — not found on `IndexCreateStatement`:** sea-query rc.27+ renamed `IndexCreateStatement::unique_key()` to `unique()`. The call in `generators.rs` is updated; `.unique_key()` on `ColumnDef` is unaffected.
* **Enum tuple syntax `Variant = ("db_value", "Display")` ignored in migrations:** `parser_builder.rs` only handled `syn::Lit` directly after `=`. When the value was a tuple `(...)`, parsing failed and fell back to the Rust variant name (e.g. `'Entree'` instead of `'entree'`), causing SeaORM deserialization failures. Fixed with a `parenthesized!` branch that extracts the first string from the tuple.

### Fixed — `runique` (admin prefix)

* **Admin middleware redirected to `/` on unauthenticated access:** now redirects to `{prefix}/login` using the configured prefix from `AdminState`. Unmatched routes pass through without triggering the redirect.
* **`admin_prefix` missing from all admin template contexts:** `inject_admin_prefix` was not called in `inject_context` (shared handler entry point), causing `Variable admin_prefix not found` in templates. Now injected centrally so every admin view has access to it.
* **`AdminRoutes` struct added:** `admins::routes(prefix)` now returns `AdminRoutes { router, prefix }` instead of a bare `axum::Router`, so the staging layer can propagate the prefix to `AdminConfig` automatically without a separate `.prefix()` call.
* **`list_filter` in `configure {}` for builtin resources:** sidebar filters declared via `configure { users: { list_filter: [...] } }` were silently ignored — the generator didn't pass them to `DisplayConfig`. The generator now includes the `list_filter` chain in the `configure` call, consistent with resource-level declarations.

### Fixed — `derive_form` 2.0.3

* **Time/Date/Datetime fields not saved in `partial_update`:** a `return None` arm at the top of the match in `generate_partial_update` was silently discarding all temporal fields before reaching the correct chrono-parsing arms added in 2.0.2 — those arms were unreachable dead code. The blocking arm is removed; `NaiveTime`, `NaiveDate`, `NaiveDateTime`, and `DateTime<Utc>` now persist correctly via `admin_partial_update`.
* **`auto_now`/`auto_now_update` fields absent from `Column` enum and `Model` struct:** the filter in `generate_sea_model` excluded these fields from both `ActiveModel` and `Column`, making `Entity::Column::CreatedAt` unavailable for sorting or filtering. The filter is removed; `auto_now` fields now appear in `Model` and `Column` as `Option<T>` and remain excluded only from `ActiveModel` to prevent manual overwrites.

### Added — `runique` 2.1.2

* **CORS support:** new `with_cors(|c| c.origin("https://app.example.com").allow_credentials(true))` on `MiddlewareStaging`. `CorsConfig` accepts `.origin()`, `.any_origin()`, `.allow_credentials()`, `.max_age()`. Wildcard origin combined with `allow_credentials(true)` is rejected at build time with a `BuildError`.
* **Trusted proxies:** new `with_trusted_proxies(|t| t.private_networks().proxy("203.0.113.5"))` middleware. Validates `X-Forwarded-For` chains and injects `ClientIp` into handler extensions. Defaults to RFC 1918 + loopback — covers nginx on the same machine and Docker networks without configuration. `.none()` clears all trust for direct-exposure deployments.
* **`Permissions-Policy` header:** new `with_permissions_policy(|p| ...)` middleware. Sends the `Permissions-Policy` header; all sensors, hardware APIs, and payment are denied by default. Individual directives can be overridden via the builder.
* **Open redirect protection:** automatic middleware on all 3xx responses. `Location` headers pointing to external origins are blocked unless the destination is in the configured allowed hosts list. Stops unintentional redirects introduced by handler logic.
* **`RuniqueAppBuilder::with_custom_db`:** attaches any `Any + Send + Sync + 'static` value as an Axum extension, making secondary connections (Redis pools, alternate databases) available in handlers via `Extension<T>`.
* **`EihwazSessionsMigration` included in `AdminTableMigration`:** `create_eihwaz_sessions_table()` is now called inside `AdminTableMigration::up()` (between `eihwaz_users_groupes` and `eihwaz_history`). The corresponding `DROP` is added to `down()`. New projects no longer need to add this migration manually.
* **`makemigrations` injects `EihwazSessionsMigration`:** `ensure_admin_migration_positioned()` now inserts `Box::new(migrations_table::EihwazSessionsMigration)` between `EihwazUsersMigration` and `AdminTableMigration` in the generated `lib.rs`. The duplicate-filter and `FRAMEWORK_TABLE_PATTERNS` are updated accordingly.
* **Admin login — `admin_prefix` injected in all error paths:** `inject_admin_prefix` was missing from the four error render paths in `admin_login_post` (CSRF invalid, account locked, session error, wrong credentials), causing a `Variable admin_prefix not found` 500 error on failed logins. Fixed in all four paths.
* **Admin bulk JS — checkboxes rebound after HTMX swap:** `admin-bulk.js` now listens to `htmx:afterSwap` on `#list-content` and re-attaches all checkbox listeners (`#bulk-check-all` and `.bulk-check`). Previously, pagination and filter navigation via HTMX recreated DOM elements without event listeners, breaking the select-all checkbox.
* **Admin bulk edit:** new `GET /{resource}/bulk_edit` and `POST /{resource}/bulk_edit` handlers. When IDs are selected in the list view and the bulk-edit action is triggered, a form is rendered with the shared fields editable. On submit, each record is updated independently; unique-constraint violations are skipped with a warning rather than aborting the whole batch.
* **M2M support in admin DSL:** `m2m: [["field", "Label", "junction_table", "self_fk", "target_fk", "entity::path"]]` in `admin!{}` generates a `M2mLoaderFn` closure. In create/edit forms, all available choices are loaded from the target table and pre-selected IDs are read from the junction table. Submitted values (prefixed `m2m_field__`) are diffed against the current state; only inserts and deletes are applied.
* **`AdminConfig::extra_routes()`:** `.with_admin(|a| a.extra_routes(vec![("/path", get(handler))]))` attaches custom routes inside the admin prefix without needing a separate `merge()` call on the router.
* **`Request` query/path helpers:** four new methods on `runique::context::Request`:
  * `get_path(key) -> Option<&str>` — raw path parameter.
  * `get_path_as::<T>(key) -> Option<T>` — typed path parameter (parses via `FromStr`).
  * `get_query(key) -> Option<&str>` — raw query string parameter (replaces `from_url`).
  * `query::<T>() -> T` — deserializes the full query string into a struct via `serde_qs`; `raw_query` is now stored on `Request` at extraction time.
* **DSL `bulk_create: field` — multi-record creation from a single form submit:** when `bulk_create: field_name` is declared on a resource in `admin!{}`, the generated `create_fn` splits `data[field_name]` by comma and inserts one record per value. Designed for `CheckboxField` multi-select (e.g. selecting multiple days of the week to create one `horaire` row per day).
* **FK resolution in `list_display` — optional 3rd element `"table.column"`:** declaring `["col", "Label", "table.column"]` in `list_display` resolves the raw FK id to a human-readable label in the list view. A `SELECT CAST(id AS TEXT), column FROM table WHERE id IN (...)` query runs after the main fetch and replaces each id in-place. Compatible with `i32`, `i64` and UUID. FK columns are automatically excluded from full-text search.
* **FK select in admin create/edit forms:** when a `list_display` entry has a 3rd FK element, the generated `form_builder` closure loads all rows from the related table and injects a `<select>` dropdown (via `Forms::field_choices`) for that field, with the existing value pre-selected in edit mode.
* **`Forms::field_choices` added:** new method on `Forms` that replaces a field by name with a `ChoiceField` populated from a `Vec<(String, String)>` of `(value, label)` pairs. Preserves the current value and the required flag.
* **History pagination uses `AdminConfig::page_size`:** the two history handlers (`/admin/history` and per-object history) previously used a hardcoded `PER_PAGE = 50`. They now read `admin.config.page_size`, controlled via `.with_admin(|a| a.page_size(N))` in the builder.
* **`GroupAction::val(field, label, value)` — fixed-value group action:** new constructor for enum-type fields. The 3-element DSL syntax `["field", "Label", "value"]` generates `GroupAction::val` instead of `GroupAction::bool`, submitting the exact string value (e.g. `"valide"`) rather than `"true"`/`"false"`.
* **`with_group_actions` merges same-field actions:** multiple `GroupAction` entries targeting the same field are merged into a single `<select>` with all choices combined. Previously, duplicate `name="ga_*"` selects caused the last (empty) value to overwrite the selected one, silently discarding the update.
* **`RuniqueQueryBuilder::order_by_random()`:** orders results by `RANDOM()` without raw SQL.
* **`RuniqueQueryBuilder::order_by_expr(expr, order)`:** orders by an arbitrary SeaORM `IntoSimpleExpr` expression.
* **`RuniqueQueryBuilder::one()`:** returns `Result<Option<E::Model>, DbErr>`. Returns `Err` if more than one row matches — analogous to Django's `.get()`. Fetches at most 2 rows internally to detect the ambiguous case without a full scan.
* **`Request::headers`:** HTTP request headers (`axum::http::HeaderMap`) now available on `Request` in all handlers.
* **`PasswordResetConfig::email_template(path)`:** optional custom Tera template for password reset emails; falls back to the built-in template if not set.
* **Translation placeholders unified:** all language files (`fr`, `en`, `de`, `es`, `it`, `ja`, `pt`, `ru`, `zh`) migrated from positional `{0}`/`{1}`/`{2}` to anonymous `{}` to match the Rust `format!` convention used at runtime.

### Added — `derive_form` 2.0.3

* **`extend!{}` macro — extend framework tables:** generates a `schema()` function that `makemigrations` uses to emit `ALTER TABLE ADD COLUMN` statements for the named framework table. Only allowed on built-in tables (`eihwaz_users`, `eihwaz_groupes`, `eihwaz_droits`, `eihwaz_sessions`, `eihwaz_users_groupes`, `eihwaz_groupes_droits`). Other names are rejected at compile time.
* **`phone` field type:** `phone: phone [required]` in `model!{}` — stored as VARCHAR, rendered as `<input type="tel">` in forms.

---

## [2.1.1] - 2026-05-02

### Fixed — `derive_form` 2.0.2

* **`fk()` in v2 blocks silently ignored:** `FormFieldAttr::Fk(FkDef)` added to AST, parser, and propagation to `FieldOption::Fk`.
* **`skip` attribute unknown:** `FormFieldAttr::Skip` added to AST, parser, and generator (field excluded from form rendering).
* **`many_to_many(target).through(via)` syntax broken:** corrected to `many_to_many(target, via)` in `foreignkey.rs`.
* **`sea_query::ForeignKeyAction` not found:** re-exported as `runique::migration::ForeignKeyAction`; generator paths updated.
* **`.references_column()` method missing:** replaced with `.to_column()` in FK builder.
* **PascalCase model names in relation paths:** `to_snake_case()` used consistently instead of `.to_lowercase()` across `relation_enum.rs` and `foreignkey.rs` (e.g. `super::menuimage` → `super::menu_image`).
* **`rust_decimal::Decimal` not found:** type mapped to `::runique::sea_orm::prelude::Decimal` in `sea_model.rs`.
* **`via_self` FK column → wrong relation variant:** `_id` suffix stripped and PascalCase applied to derive the correct variant name in `ManyToMany` `Related` impl.
* **`Decimal` missing from `generate_partial_update`:** `FieldType::Decimal(_)` added to the numeric arm.
* **`Decimal` missing from `generate_from_str_map`:** `FieldType::Decimal(_)` added to the float/decimal arm.
* **`unique_together` / `indexes` never generated in SQL:** `parser_builder.rs` was silently ignoring the `meta` block. Now parsed and converted to `ParsedIndex` entries (`{table}_{cols}_uniq` for unique constraints, `idx_{table}_{cols}` for plain indexes).

### Added — `runique` 2.1.1-alpha.3

* **`OrderDir` enum** added to `migration::schema` (`Asc` / `Desc`).
* **`ModelSchema` builder methods:** `order_by()`, `unique_together()`, `verbose_name()`, `verbose_name_plural()`.
* **`ForeignKeyAction` re-exported** from `runique::migration`.
* **`RelationDef::as_name()`** no-op method added for DSL compatibility.

---

## [2.1.0] - 2026-04-20

### Breaking

* **`Prisme<T>` removed — form extraction via `req.form::<T>()`:**
  Handler parameters no longer accept `Prisme<MyForm>`. Use `let form = req.form::<MyForm>()` instead.
  `Request` must be the **last parameter** of every handler (body-consuming extractor).
  `AdminBody` extractor removed — admin POST handlers read form data from `req.prisme.data`.

### Added

* **`EihwazSessionsMigration` — persistent session table:**
  `migrations_table::EihwazSessionsMigration` creates the `eihwaz_sessions` table.
  To be added to the `Migrator` vec after `EihwazUsersMigration`.
  `eihwaz_sessions` is now listed in `FRAMEWORK_TABLES` and excluded from `makemigrations` scan.

### Fixed

* **`auth_login` — sessions now persisted in DB:**
  `auth_login()` now passes a `RuniqueSessionStore` to `login()`, ensuring a row is created
  in `eihwaz_sessions` at login. Sessions survive server restarts via the DB fallback.

---
