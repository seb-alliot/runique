# Preview

## Reading this page

Preview **4.1.0**, compared with the last published version, **4.0.0**.

At the release, these changes go into the documentation and the changelog, and this page starts over.

This page reaches runique.io when the site is deployed, which doesn't necessarily follow every change to the repository. What runique.io shows may therefore lag behind the repository: when in doubt, the repository is the reference.

Since the preview isn't published, every install command and line on this page points to the GitHub repository.

## Trying the preview

All three lines come from the git repository, branch `main`.

The `runique` command, which generates and applies the migrations:

```bash
cargo install --git https://github.com/seb-alliot/runique --branch main runique-cli
```

The framework, in the project's `Cargo.toml`. Put your engine (`postgres`, `mysql` or `sqlite`) and your options in `features`:

```toml
runique = { git = "https://github.com/seb-alliot/runique", branch = "main", features = ["postgres"] }
```

The framework and the framework's migrations, in `migration/Cargo.toml`. The generated `lib.rs` calls `runique-cli`:

```toml
runique = { git = "https://github.com/seb-alliot/runique", branch = "main" }
runique-cli = { git = "https://github.com/seb-alliot/runique", branch = "main" }
```

`branch = "main"` follows every push to the repository. To pin a state, replace `branch = "main"` with `rev = "<commit>"`.

## Passwords and login

### `PasswordHasher::is_hash` is required

**Status:** Stable

**Before**

The trait of a custom algorithm (`Manual::Custom`) required `hash` and `verify`.

**After**

It also requires `is_hash(&self, value: &str) -> bool`, which says whether a value is a hash of this algorithm. A value set by the code (`add_value`) that it recognizes is stored as is; a typed password is always hashed. `dummy_hash()` is added, with a default implementation.

**Migrate:** implement `is_hash` on your hasher, never answering `true` for a plain-text password.

### An empty password is always refused

**Status:** Stable

**Before**

`AutoConfig::allow_empty` was meant to allow an empty password in `PasswordService::hash()` and `auto_process()`, but Argon2, bcrypt and scrypt refused `hash("")` anyway.

**After**

`allow_empty` is removed. `hash("")` and `auto_process` on an empty field are refused in every mode, custom hasher included. Forms don't change: an empty password field is never hashed, and an edit form left empty keeps the stored hash.

**Migrate:** remove `allow_empty` from your `AutoConfig`.

## Configuration and startup

### Database connection: `DATABASE_URL`, then the `DB_*` keys

**Status:** Stable

**Before**

A `DATABASE_URL` that didn't answer blocked startup. `DB_*` keys without `DB_ENGINE` were ignored in favor of SQLite.

**After**

The application, `makemigrations` and `migration up | down | status` read `DATABASE_URL` first, then the separate keys:

- a complete `DATABASE_URL` that doesn't answer gives way to the keys, with a warning;
- an incomplete `DATABASE_URL` gives way to the keys if they are enough; otherwise startup is refused, without falling back to SQLite;
- keys without `DB_ENGINE` are an error;
- an empty key (`DB_USER=`) counts as missing;
- Runique encodes the user and password from the keys: a password with `@`, `/`, `:` or `#` is written as is in `DB_PASSWORD`.

**Migrate:** remove any hand-made encoding in `DB_PASSWORD`; add `DB_ENGINE` to keys that had none; check that a `DB_ENGINE=sqlite` left next to a server address is intended, since it will be used if the server stops answering.

### Smaller connection pool by default

**Status:** Stable

**Before**

Without settings, the pool kept 20 connections, opened up to 100 and waited 500 ms to get one.

**After**

The defaults are 2 (`DB_MIN_CONNECTIONS`), 10 (`DB_MAX_CONNECTIONS`) and 5000 ms (`DB_ACQUIRE_TIMEOUT`).

**Migrate:** a high-traffic site that relied on the former values writes `DB_MIN_CONNECTIONS=20` and `DB_MAX_CONNECTIONS=100` in its `.env`.

### MariaDB removed

**Status:** Stable

**Before**

A `mariadb` feature and a `mariadb` value for `DB_ENGINE` existed, but SeaORM refuses a `mariadb://` address: MariaDB never really worked.

**After**

The `mariadb` feature, `DatabaseEngine::MariaDB` and the `mariadb` values of `DB_ENGINE` and `DATABASE_URL` are removed.

**Migrate:** switch to the `mysql` feature, with `DB_ENGINE=mysql` and a `mysql://` address.

### The mailer is configured in the `.env` only

**Status:** Stable

**Before**

```rust
builder::new(config)
    .with_mailer_from_env()
```

**After**

`with_mailer()` and `with_mailer_from_env()` are removed. The mailer reads the `.env` (`EMAIL_BACKEND`, `SMTP_HOST`, `SMTP_USER`, `SMTP_PASS`…) at the first send; if a required variable is missing, there is no mailer. A missing mailer no longer prevents startup, except in production when `with_password_reset` is declared.

**Migrate:** remove `.with_mailer_from_env()`; a project that passed a `MailerConfig` to `.with_mailer(…)` puts its values in the `.env`.

### Logs that wrote nothing now write

**Status:** In progress

**Before**

These settings were accepted and did nothing: `middleware(|m| m.csp(…).cors(…))`, `templates(|t| t.load(…).render(…))` and `DB_LOGGING=true`.

**After**

- `middleware.csp`: the policy in force, at startup;
- `middleware.cors`: the allowed origins at startup, then each origin refused;
- `templates.load`: how many templates were loaded;
- `templates.render`: **one line per page rendered**, with its duration. A template that fails is always written, at `ERROR`, with nothing to set;
- `DB_LOGGING=true`: every SQL query, without its values, at `DEBUG`.

**Migrate:** remove `templates(|t| t.render(…))` if it was only there for the errors, and `DB_LOGGING=true` from the `.env` if it was left there.

### Runique's log lines have a target per theme

**Status:** In progress

**Before**

The target of a line was the module that wrote it: `RUST_LOG=runique::admin=debug`.

**After**

The target is `runique::log::<theme>`: `admin`, `auth`, `builder`, `db`, `errors`, `forms`, `mailer`, `middleware`, `session`, `subprocess` or `templates`. The file and line of the code that asked for it are in the `at` field.

**Migrate:** in `RUST_LOG`, replace the module with the theme: `RUST_LOG=runique::log::admin=debug`. A filter on `runique` alone doesn't change.

### `RUNIQUE_ENV=dev` no longer shows the `debug` lines of libraries

**Status:** In progress

**Before**

Without `RUST_LOG`, `RUNIQUE_ENV=dev` showed every `debug` line, even with `DEBUG=false`: those of the libraries, those of the project, and the content of the rich texts read by `html5ever`.

**After**

| `.env` | General level |
|---|---|
| `DEBUG=true` | `debug` |
| `RUNIQUE_ENV=dev` and `DEBUG=false` | `info` |
| production and `DEBUG=false` | `warn` |

In dev, a channel set to `DEBUG` in `with_log` and the queries of `DB_LOGGING=true` still show. On the console, a query is labelled `SQL` instead of `DEBUG`.

Three lines now need `DEBUG=true`, or their channel set by hand:

- how long a span took, when it closes (`close time.busy=…`), those of the project included: `errors.request`;
- a column without a field of its own, shown as a text field: `forms.field`;
- the headers not passed on to the external process: `subprocess.headers`, a new channel.

**Migrate:** to see the `debug!` lines of the project again in dev, set `DEBUG=true`, or `RUST_LOG=info,my_project=debug` for those alone.

### Log files have a format

**Status:** In progress

**Before**

`LogOutput::file` wrote JSON for a `.json` file and plain text for any other. With the console before it, a text file held the console's color codes around the fields of a request.

**After**

`LogFormat` names the three formats: `Text`, `Json` and `Markdown`. The extension picks one (`.json`, `.md` or `.markdown`, text for the rest), and `.format(LogFormat::Text)` sets another whatever the name. A text file no longer holds any color code.

**Migrate:** a `LogOutput::File { path, rotation }` written by hand now has a third field, `format`. Nothing to do with `LogOutput::file(…)`, except for a `.md` file, now written in Markdown.

### No proxy is trusted by default

**Status:** Stable

**Before**

Without `with_trusted_proxies`, Runique believed the `X-Forwarded-For` of a proxy on the machine or a private network (except with ACME). Inside the closure, the private networks were already in the list: `t.proxy("203.0.113.5")` added to them.

**After**

Without configuration, no proxy is trusted: the client's IP is that of the connection. The closure starts from an empty list.

**Migrate:** if the application runs behind a proxy (nginx, Docker, Kubernetes), declare it:

```rust
.middleware(|m| m.with_trusted_proxies(|t| t.private_networks()))
```

A closure that only had `.proxy(…)` or `.cidr(…)` adds `.private_networks()` if it relied on them. Without it, `ClientIp` is the proxy's address, and every visitor shares the same rate limit. `TrustedProxies::default_for_edge` is removed.

### The server configuration is sorted by theme

**Status:** Stable

**Before**

The server's settings were spread over `config.server`, `config.security`, `config.middleware`, `config.static_files` and `engine.features`, some of them twice.

**After**

Everything is in `config.server`, one field per theme: `listen`, `domains`, `session`, `csrf`, `headers`, `tls`, `security`, `request_size`, `delivery`. The builder's methods and the `.env` variables keep their names and effects. `MiddlewareConfig`, `config.middleware`, `config.security` and `engine.features` are gone. `SecurityConfig` now names the `security` theme (secret key, anti-bot field).

| Before | After |
| --- | --- |
| `config.server.ip_server`, `.port`, `.public_url` | `config.server.listen.ip_address`, `.port`, `.public_url` |
| `config.server.domain_server` | `config.server.listen.address()` |
| `config.server.secret_key` | `config.server.security.secret_key` |
| `config.security.enforce_https` | `config.server.tls.redirect_to_https` |
| `config.security.acme_enabled`, `acme_domain`, `acme_email`, `acme_certs_dir` | `config.server.tls.certificate.automatic`, `.domain`, `.contact_email`, `.folder` |
| `config.security.hsts_max_age`, `hsts_include_subdomains`, `hsts_preload` | `config.server.tls.strict_transport.max_age_seconds`, `.include_subdomains`, `.preload` |
| `config.static_files.max_upload_mb`, `max_text_field_kb`, `max_body_mb` | `config.server.request_size.uploaded_file_mb`, `.text_field_kb`, `.whole_request_mb` |
| `engine.features.exclusive_login` | `engine.config.server.session.one_device_at_a_time` |
| `engine.features.enable_cache`, `enable_debug_errors` | `engine.config.server.delivery.lets_browser_cache(dev)`, `.error_pages` |
| `engine.features.enable_host_validation` | `engine.security.hosts.enabled` |

`MiddlewareStaging::new` takes a `ServerConfig`, and `MiddlewareStaging::server()` replaces `features()`, `allowed_hosts()` and `session_duration()`.

**Migrate:** only if your code reads or writes these fields, or writes a `RuniqueEngine { … }` by hand: drop `features` there.

### Subdomains sharing the session

**Status:** Stable

**Before**

Each host had its own session. A form sent from one subdomain to another was refused.

**After**

Nothing changes by default. A site spread over several hosts lists them, parent domain included:

```rust
.middleware(|m| m.share_session_between(vec!["example.com", "app.example.com"]))
```

A visitor signed in on one is signed in on the others. Their forms are accepted between them, the CSRF token still checked, and CORS answers them with cookies. `with_allowed_hosts` accepts them without listing them again.

- The browser sends the cookie to every subdomain of the parent domain, listed or not: none may be in someone else's hands.
- Visitors already signed in sign in once more: the shared cookie has another name.
- A page that calls another host must allow it in its CSP (`connect-src`, `form-action`), with `with_csp`.
- With `RUNIQUE_ENV=dev`, each host keeps its own session.
- The start is refused when no host of the list is the parent of the others.

**Migrate:** nothing.

### The session kept when coming from another site

**Status:** Stable

**Before**

The session cookie was always `SameSite=Strict`. A signed-in visitor following a link from another site, or coming back from an external sign-in or payment page, arrived signed out.

**After**

Nothing changes by default. A site that signs its members in through an external service (Discord, Google) asks for a `SameSite=Lax` cookie:

```rust
.middleware(|m| m.with_session_from_links(true))
```

- Links of other sites then carry the session. Their forms and calls still don't, and the CSRF token is still checked.
- A `GET` route must change nothing: any site can send a signed-in visitor to it.

**Migrate:** nothing.

### The limit of forms without files can be set

**Status:** Stable

**Before**

A form without files, or a JSON body read by `Request`, was limited to 2 MiB with no way to change it.

**After**

`RUNIQUE_MAX_FORM_KB` sets that limit, in KiB. Without it, 2048, as before. This body is read into memory: a high limit multiplies the memory one request can take.

**Migrate:** nothing.

### Linux huge pages can be refused

**Status:** Stable

**Before**

When `/sys/kernel/mm/transparent_hugepage/enabled` is `always`, Linux gathers memory into pages of 2 MiB and the process grows again after the start, even with no visitor.

**After**

`RUNIQUE_DISABLE_HUGE_PAGES=true` refuses them for the application and for the programs it starts afterwards. Without this key, the system decides, as before. Outside Linux it has no effect.

Measured on a large site after the same load test: 237 MB instead of 325, for a throughput 0 to 6% lower depending on the page.

To check: `THP_enabled` is 0 in `/proc/<pid>/status`.

**Migrate:** nothing.

### A `PORT` reserved for the system is refused

**Status:** Stable

**Before**

`PORT` accepted any value from 0 to 65535. When the port could not be opened, the terminal had already announced a running server.

**After**

`.build()` refuses a port reserved for the system:

- Linux and macOS: 0 to 1023, except 80 and 443;
- Windows: 0 and the ports of its own services, including 135, 139, 445, 3389, 5985 and 5986.

With `ACME_ENABLED=true` and the `acme` feature, `PORT` is not checked: the server listens on 80 and 443. A port already in use gives an error naming the address, `PORT` and `IP_SERVER`, and the startup message only appears once the port is open.

**Migrate:** a project listening on a refused port picks another one in its `.env`, for example `PORT=3000`.

### Two middlewares on the same slot

**Status:** Stable

**Before**

Startup stopped on a `panic!`.

**After**

`build()` returns a `BuildError`, with the same message, like the other configuration errors.

**Migrate:** nothing, unless your code caught that `panic!`.

### External process: `with_subprocess` and the `subprocess` feature

**Status:** In progress

**Before**

Runique started no other program: a Node API had to be started and secured separately.

**After**

```toml
runique = { git = "https://github.com/seb-alliot/runique", branch = "main", features = ["postgres", "subprocess"] }
```

```rust
RuniqueApp::builder(config)
    .with_subprocess("/api", |ts| ts)   // node server/main.ts
```

Runique starts the process, forwards the requests under the prefix to it after its own middlewares (CSRF, sessions, headers), restarts it when it stops and stops it with the application. For a program in another language, `runique::subprocess::Upstream` does the same forwarding from a route. Linux and Windows only.

From the client, the program only gets the standard headers and those the project declares: `ts.accept_header("X-Api-Version")`. The others are dropped.

**Migrate:** nothing to change, the feature is off by default. If you already use it, declare your clients' own headers (`X-Api-Key`, `X-Requested-With`…). See [External process](/docs/en/configuration/subprocess).

### A Tera library is added with `with_tera`

**Status:** In progress

**Before**

The Tera filters, functions and components of an external crate could not be added: Tera refused at startup a project template that called them.

**After**

```rust
.with_tera(shop_components::register)
```

`register` is a `fn(&mut Tera) -> TeraResult<()>`. Runique calls it before loading the project's templates, and on every render in development. The start is refused if it fails, or if one of its components has the name of another. The method can be called several times.

The library's templates are loaded as they are: Runique's tags (`{% static %}`, `{% csp %}`…) are not rewritten there.

**Migrate:** nothing to do.

### The CSP is declared by posture

**Status:** In progress

**Before**

```rust
.with_csp(|c| c.policy(SecurityPolicy::strict()))
```

One `SecurityPolicy` was passed whole; adjusting a directive meant building the whole struct.

**After**

One posture is chosen — `strict` (the framework default), `permissive` or `none` — and declaring two does not compile. Inside the closure, thematic items adjust the preset one directive at a time:

```rust
.with_csp(|c| c.strict(|t| t
    .images(|i| i.data(true))
    .connections(|x| x.from("https://api.example.com"))
    .upgrade_insecure(true)
))
```

The themes are `scripts`, `styles`, `images`, `fonts`, `media`, `connections`, `forms`, `objects`, `workers`, `manifest` and `framing`, plus `upgrade_insecure` and `report_only`. Inline scripts and styles are not items: a nonce is always issued, and a nonce makes the browser ignore `'unsafe-inline'`.

An item set to opposite values in the same posture, even across two calls, is refused at startup with a `BuildError`. A directive with no fallback to `default-src` (`base-uri`, `form-action`, `frame-ancestors`) is floored to `'none'` when an item empties it, so it never silently drops its protection.

A project that never calls `.with_csp()` is served the strict posture.

**Migrate:** replace `c.policy(SecurityPolicy::strict())` with `c.strict(|t| t)` and `c.policy(SecurityPolicy::permissive())` with `c.permissive(|t| t)`. Code that built a `SecurityPolicy` by hand moves each directive to its item, or to `.from("…")` for a named host.

### `Cross-Origin-*` headers can be set, `X-XSS-Protection` removed

**Status:** Stable

**Before**

Every page was sent with `Cross-Origin-Embedder-Policy: require-corp`, `Cross-Origin-Opener-Policy: same-origin`, `Cross-Origin-Resource-Policy: same-origin` and `X-XSS-Protection: 1; mode=block`, with no setting. `require-corp` blocked the images, scripts and fonts of any other site that didn't opt in, even when the CSP allowed them.

**After**

| Header | Method | Default |
| --- | --- | --- |
| `Cross-Origin-Embedder-Policy` | `with_embedder_policy` | `EmbedderPolicy::Off`, not sent |
| `Cross-Origin-Opener-Policy` | `with_opener_policy` | `OpenerPolicy::SameOrigin` |
| `Cross-Origin-Resource-Policy` | `with_resource_policy` | `ResourcePolicy::SameOrigin` |

```rust
.middleware(|m| m.with_opener_policy(OpenerPolicy::SameOriginAllowPopups))
```

`SameOriginAllowPopups` keeps the link with a sign-in or payment window the page opens. `Off` removes the header. `X-XSS-Protection` is no longer sent.

**Migrate:** a page that uses `SharedArrayBuffer` needs `with_embedder_policy(EmbedderPolicy::RequireCorp)`. Otherwise, nothing.

## Migrations and the `runique` command

### The command has its own crate, `runique-cli`

**Status:** Stable

**Before**

```bash
cargo install runique --features postgres --locked
```

The command chose the primary key type from its own features.

**After**

```bash
cargo install --git https://github.com/seb-alliot/runique --branch main runique-cli
```

The command is still called `runique` and its subcommands don't change. It ships the three engines and reads the key type from each project's `Cargo.toml`. A project's `migration` crate depends on `runique-cli`, which holds the functions the generated migrations call. `runique::cli`, `runique::new_project` and `runique::auth::create_superuser` move to `runique-cli`; `runique::migration` disappears, and the model description becomes `runique::schema`.

**Migrate:** reinstall the command from the repository, and add `runique-cli` to the `Cargo.toml` of `migration/`, with the lines from [Trying the preview](#trying-the-preview). An application that only uses `model!{}`, the prelude and its generated migrations has nothing else to change.

### `makemigrations` needs the database, and compares it to the project

**Status:** Stable

**Before**

`makemigrations` worked without connecting.

**After**

The command:

- connects first, and stops if the database doesn't answer, without reading or writing anything;
- checks that the engine in the `.env` is among the `runique` features in `Cargo.toml`, like `migration up`, `down`, `status` and `create-superuser`;
- refuses a database where an applied migration isn't in `lib.rs` (another project's database, or a deleted file).

It still writes nothing to the database: only `runique migration up` applies.

**Migrate:** a script or CI job that ran `makemigrations` without a database must provide one.

### `makemigrations` no longer writes the migrations crate

**Status:** Stable

**Before**

A project without a `migration/` folder received one at its first `makemigrations`.

**After**

Only `runique new` creates that crate. `makemigrations` refuses a project that doesn't have it, like `migration up`, `down` and `status`.

**Migrate:** a project set up by hand creates its `migration/` crate.

### Snapshots are written by `migration up`

**Status:** Stable

**Before**

`makemigrations` wrote the table snapshot along with the migration. Run again before applying, it added one more migration.

**After**

- a snapshot is the state of an applied table, written by `migration up` only, after reading the models again (`--entities`);
- run again before applying, `makemigrations` recomputes and replaces the pending migrations: a table created then modified gives a single creation;
- a pending migration carries a tag, which `migration up` removes; an applied migration is never replaced;
- table snapshots have their own folder, `snapshots/tables/`; enum snapshots are in `snapshots/enums/`.

**Migrate:** don't edit a pending migration by hand, it would be replaced at the next run; don't change a model between `makemigrations` and `migration up`. An already migrated project has nothing to do: the next `migration up` moves the snapshots into `snapshots/tables/`. A tool that read `migration/src/snapshots/<table>.rs` reads `migration/src/snapshots/tables/<table>.rs`.

### Refused before writing

**Status:** Stable

**Before**

Several cases were written, then refused at `migration up`, or went through silently.

**After**

`makemigrations` stops without writing anything, naming the cause, when:

- two migrations in `lib.rs` start from the same point for the same table (written in parallel);
- a snapshot can't be read, or is named differently from the table it describes;
- two tables, or two columns of a table, come from the same one with `changed_from`;
- a long field (`textarea`, `richtext`) or a JSON one is `unique` or indexed on MySQL, a `json` field on PostgreSQL;
- two models declare an enum with the same name;
- an enum value a column uses is removed without `changed_from`.

**Migrate:** nothing, beyond fixing what the command reports. A `.rs` file put by hand in `snapshots/` that isn't a snapshot must move out.

### A column's type is migrated, and SQLite redefines its columns

**Status:** Stable

**Before**

A change of type only wrote a comment, "Manual migration required". On SQLite, a column made required, optional or unique, or whose length or default changed, stayed as it was in the database.

**After**

The migration is written, `up` and `down`:

- PostgreSQL casts the values and MySQL redefines the column; a value that can't be converted stops `migration up`;
- SQLite rebuilds the table with its rows, its indexes and its keys, and keeps a value it can't convert as it is; the one exception, a value that is no uuid in a column that becomes `uuid`, stops `migration up`.

A column that enters an enum, or leaves it, goes the same way: it keeps its `NOT NULL` and its default, which MySQL lost.

Removing `unique` from a field also drops the constraint on PostgreSQL and MySQL, where it stayed in place.

`makemigrations` still asks before a change of type.

**Migrate:** a migration already written with the comment is still to be completed by hand. On SQLite, a column modified by an earlier version kept its former definition; on MySQL, a column that entered an enum or left it may have lost its `NOT NULL` and its default. On PostgreSQL and MySQL, a column that is no longer unique in the model may still be in the database. In all these cases, compare the database with the models.

### A required column can be added to a table that has rows

**Status:** Stable

**Before**

Without a `default`, PostgreSQL and SQLite refused the migration. MySQL filled the rows with an empty value or `0`, without a word. SQLite also refused to add a `unique` column, or an `auto_now` column when the table had rows.

**After**

`makemigrations` asks:

```text
Table `books`: the required column "pages" has no default
> Give the existing rows a value
  Set the table aside for this run
```

The value is checked, then the migration adds the column, fills the rows and makes it required. The value doesn't become a default. If the table is set aside, the rest is migrated.

A required column that is `unique`, or binary, can't take the same value everywhere: its table is set aside. Add the column as `nullable` first, fill it, then make it required.

On SQLite, `unique` and `auto_now` columns are added by rebuilding the table.

**Migrate:** without a terminal, `makemigrations` stops on such a column. Give it a `default`, or pass `--force`, which doesn't fill the rows. On MySQL, a required column added by an earlier version may hold empty values or `0`.

### A `nullable` column can become required, even with `NULL` rows

**Status:** Stable

**Before**

On PostgreSQL and MySQL, a `NULL` row stopped `migration up`, even when the column had a `default`.

**After**

The `NULL` rows take the default. Without one, `makemigrations` asks for the value:

```text
Table `books`: the required column "pages" has no default
> Give the NULL rows a value
  Set the table aside for this run
```

The other rows keep their value. The value given doesn't become a default.

**Migrate:** a `unique` or binary column without a default isn't filled: fill its `NULL` rows before `migration up`. Without a terminal, pass `--force`, which fills the rows only if the column has a default.

### `migration down` asks for the values the rows no longer have

**Status:** Stable

**Before**

Bringing back a required column without a default in a table that has rows stopped the rollback on PostgreSQL and SQLite; MySQL put an empty value or `0` in it. A column made `nullable` couldn't become required again while `NULL` rows were left. A value added to an enum stayed there.

**After**

The rows take the column's default. Without one, `migration down` asks for the value, before it touches the database:

```text
Table `books`: the column "pages" becomes required again, and 3 row(s) have no value in it
> Give the NULL rows a value
  Stop: nothing is rolled back
```

A value added to an enum leaves it. If rows hold it, the command asks which of the former values they take. Nothing is asked when no row needs it.

Without an answer or a terminal, the command stops and nothing is rolled back. The same goes when no single value can fit: a `unique` column to fill in several rows.

**Migrate:** nothing in the models. Migrations already written keep their former `down`. A task without a terminal that runs `migration down` fails if rows need a value.

### `migration down` also takes the project's files back

**Status:** Stable

**Before**

`migration down` only touched the database. The snapshots, the migration files and `lib.rs` stayed as they were, and the command didn't say what it had rolled back.

**After**

Once the database is rolled back, the command writes in one batch, all or nothing:

- the snapshots, as they were before the migrations rolled back;
- `lib.rs` without these migrations, and their files deleted;
- the `changed_from` that `migration up` had taken out of the models: the next `makemigrations` writes the same rename again, instead of a drop and a creation.

It then lists the migrations rolled back:

```text
Rolled back migration(s), their files are deleted:
  m20261230_101500_alter_books_table
```

The rest of the models doesn't change: `makemigrations` offers again what was just rolled back.

A migration written by hand keeps its file and its place in `lib.rs`. The command names it, and the next `migration up` applies it again.

If Runique can't read what a migration to roll back changes, the command stops before it touches the database and names the file. If the rollback fails partway under MySQL, the files follow what was rolled back before the error.

**Migrate:** nothing to do. Keep in git the files of a migration you want to apply again as it is after a `migration down`.

### Under MySQL, a migration that fails is undone

**Status:** Stable

**Before**

MySQL commits each change of a table as soon as it is made. A migration stopped halfway left its first changes in place, and an index already created blocked the next run.

**After**

Runique keeps the definition of the tables before each migration. On an error, in `up` or in `down`, it gives the tables the migration changed their columns, their indexes and their foreign keys back. The migrations already finished stay applied. The message says what was undone:

```text
MySQL keeps each change of a table as soon as it is made: Runique undid those of this migration. The tables are as they were before it.
What this migration did to the rows is not undone, in: books.title
```

The rows don't come back: a column or a table that was dropped is created again empty, and a value the migration already wrote stays. The message names the tables and the columns concerned.

A migration written by hand may hold a statement Runique can't follow (a view, a trigger, `execute_unprepared`). Nothing is undone then, and the message says so.

**Migrate:** nothing to do. A `migration` crate that doesn't use `RuniqueMigrator` keeps SeaORM's behavior.

### The messages of `migration up` and `down` follow the project's language

**Status:** Stable

**Before**

The `runique` command spoke the language of `.env`, but the messages written while the migrations ran came out in English.

**After**

They all follow `LANG` in `.env`, or the system's language without it, with the translations of the project's `locales/` folder. An application that applies its migrations itself keeps the language it chose.

**Migrate:** nothing to do.

### Enums have their own migrations

**Status:** Stable

**Before**

An enum's changes were written in the files of the tables that use it.

**After**

An enum is compared once, on its own, and its changes go into a file of its own: `m<date>_create_<enum>_enum.rs`, `m<date>_rename_<enum>_enum.rs`, `m<date>_extend_<enum>_enum.rs` for the values added, `m<date>_alter_<enum>_enum.rs` for the values merged, `m<date>_drop_<enum>_enum.rs` once no model declares it. A renamed value is in `extend` under PostgreSQL, in `alter` under MySQL and SQLite. An enum renamed in the model is recognized and renamed in place. Each enum has its snapshot, `snapshots/enums/<enum>.rs`.

An added value comes before the tables and can be used in the same `migration up`, as the default of a column or in the rows. Under PostgreSQL, which refused this case, the type is replaced with a new one that holds the value: the tables that use the enum are rewritten, and locked until `migration up` ends.

**Migrate:** nothing in the models. A `lib.rs` maintained by hand receives these modules like the others. Under PostgreSQL, a view created by hand that reads a column of the enum makes the addition of a value refused: drop it first, create it again after.

### Foreign keys and indexes, on the three engines

**Status:** Stable

**Before**

Under SQLite, adding or removing a `belongs_to` on an existing table stopped `migration up`. Under MySQL, the index of a `belongs_to` was not created, and a composite index that starts with its column could no longer be dropped.

**After**

SQLite rebuilds the table with the key, or without it. The index of a `belongs_to` is created under MySQL as elsewhere, and any index can be dropped.

A renamed table has its own migration, `m<date>_rename_<table>_table.rs`, which comes before those of the other tables. Its indexes take their new names, even when a foreign key points to one of them.

**Migrate:** nothing in the models. Under SQLite, a migration written by a previous version that removes a key with `drop_foreign_key` is refused. If it is still waiting, delete it, remove its two lines from `lib.rs`, then run `makemigrations` again.

## Models and DSL

### `renamed_from` becomes `changed_from`

**Status:** Stable

**Before**

```rust
username: text [renamed_from: "name"],
```

**After**

```rust
username: text [changed_from: "name"],
table: "bakery", changed_from: "shop",
```

Same meaning: written on the element as it is now, it names the former one. Two names can also be exchanged. Its value is an identifier (letters, digits, `_`, at most 63 characters). `renamed_from` is refused, with a message giving the new word.

**Migrate:** replace `renamed_from` with `changed_from` in the models that still carry one; `migration up` removes them once applied.

### Enum values: explicit renames and merges

**Status:** Stable

**Before**

A value that changed name at the same position in the list was taken for a rename.

**After**

Nothing is guessed. The value that takes another's place says so: `Novel [changed_from: "Roman"]`. Toward a new value, it's a rename; toward a value the enum already had, a merge.

A merge is migrated, where it only wrote a comment until now. With `Roman [changed_from: "Poesie"]`:

- the `Poesie` rows take `Roman`; in a list field, an owner that had both keeps only one;
- PostgreSQL creates the type again without the value and rewrites the tables that use it, locked until `migration up` ends;
- `migration down` gives `Poesie` back to the enum, not to the rows: nothing tells which ones had it.

`makemigrations` asks before a merge. Refused, it sets aside the tables that use the enum, and the rest is migrated.

**Migrate:** a value renamed in a model not yet migrated gets its `changed_from`. A migration already written with the comment is still to be completed by hand: rows may still hold a value taken out.

### The `default` of an enum field is one of its values

**Status:** Stable

**Before**

`default: ""` or a variant name were accepted.

**After**

`default: "…"` must be a stored value of the enum; otherwise compilation fails. A field that can be empty is declared `nullable`, without a default.

**Migrate:** fix the defaults compilation reports.

### Entities in subfolders

**Status:** Stable

**Before**

Only the first level of `src/entities/` was read. A model moved into a subfolder counted as removed.

**After**

Subfolders are read, at any depth. `makemigrations` writes `src/entities/mod.rs` itself: each file in a subfolder is declared there with `#[path = "folder/x.rs"] pub mod x;`, so each entity stays `crate::entities::<name>`. These lines belong to the command and are rewritten at each run; the rest of the file is kept. Two files with the same name in the tree are refused.

**Migrate:** nothing for a flat project. To file a model away, move it into a subfolder and run `runique makemigrations`.

### Partial indexes, search indexes and extensions

**Status:** Stable

**Before**

An index of `meta:` covered every row, and served to sort and compare. A partial index, a search index or a PostgreSQL extension was written by hand in a migration.

**After**

```rust
meta: {
    unique_together: [(slug) where (deleted_at isnull) as "articles_slug_live"],
    indexes: [
        (title) using icontains as "articles_title_search",
        (body) using full_text("simple") as "articles_body_words",
    ],
    extensions: ["unaccent"],
}
```

- `where (…)` only keeps the rows that pass every test: `isnull`, `not_null`, `eq` and `ne`. The value compared must be of the field's type; otherwise, compilation fails.
- `using contains` and `using icontains` speed up the searches of the same name in `search!`, `using full_text("…")` a full-text search with the PostgreSQL configuration it names. They only go on texts, and never in `unique_together`.
- An index with `where` or `using` must have a name, given by `as`.
- `extensions` turns on extensions of the database. `pg_trgm`, which `contains` and `icontains` need, is turned on without being listed. `migration down` removes none.

`where` is refused by `makemigrations` under MySQL; `using` and `extensions` only exist under PostgreSQL.

**Migrate:** nothing. If the database account may not create an extension, `migration up` stops and says so: an administrator runs `CREATE EXTENSION` once, then the command is run again.

### The primary key can be a text: `pk-string`

**Status:** In progress

**Before**

`Pk` was an `i32`, an `i64` with `big-pk` or a `Uuid` with `pk-uuid`.

**After**

With the `pk-string` feature, `Pk` is a `String`. A row created without a key gets the text of a UUIDv7. Only one of the three features can be on.

```toml
runique = { git = "https://github.com/seb-alliot/runique", branch = "main", features = ["postgres", "pk-string"] }
```

With the `admin` feature, `pk-string` doesn't compile yet.

**Migrate:** nothing. `Pk` is then no longer `Copy`: pass `&id` or `id.clone()` where it is read again.

### Renamed types

**Status:** Stable

**Before / After**

- `FileKind` → `UploadType` (`runique::schema::UploadType`, a single definition);
- `FormFieldKind` → `FormFieldType` (`runique_dsl`);
- `ContextHelper` → `ContextBuilder`;
- `RequestInfoHelper` → `RequestSnapshot`, and `RuniqueError::with_request_helper` → `with_request_snapshot`;
- `BuildErrorKind` → `BuildFailure`, and the field `BuildError::kind` → `failure`;
- `ColumnDef::kind` and `.kind(…)` → `field_type` and `.field_type(…)`; `ColumnDef::file_kind` → `upload_type`.

**Migrate:** only if your code names one of these types or fields; none is in the prelude, and `context!{}` and models are written as before.

## Relations

### `belongs_to`: the ON DELETE action is required

**Status:** Stable

**Before**

Without an action in brackets, the foreign key was created as `NO ACTION`.

```rust
belongs_to: Course via course_id,
```

**After**

The ON DELETE action is always written: `cascade`, `set_null`, `restrict`, `set_default` or `no_action`. Without it, the macro refuses the model.

```rust
belongs_to: Course via course_id [cascade],
```

**Migrate:** add `[no_action]` to keep the former behavior, or the action you want.

### Names of the `Relation` variants

**Status:** Stable

**Before**

Each variant was named after the target model: `belongs_to: User via author_id` gave `Relation::User`. Two relations toward the same model gave two variants of the same name, and compilation failed with a Rust error.

**After**

- a `belongs_to` is named after its column: `via author_id` gives `Relation::AuthorId`;
- a `has_many` or a `has_one` is named after its `as`: `as comments` gives `Relation::Comments`.

Two relations toward the same model are therefore possible. If two relations would get the same name, the macro refuses the model with a message saying so.

**Migrate:** rename the `Relation::<Model>` in your code to `Relation::<Column>` or `Relation::<As>`.

### `has_many` and `has_one`: `via` and `as` are required

**Status:** Stable

**Before**

```rust
has_many: Comment,
has_many: Comment as comments,
has_one: Profile as profile,
```

**After**

`via` names the column of the target model that bears the `belongs_to` toward this model; `as` names the relation.

```rust
has_many: Comment via article_id as comments,
has_one: Profile via user_id as profile,
```

**Migrate:** add `via <column>` and `as <name>` to each `has_many` and `has_one`.

### `many_to_many`: `linked` replaces `via`

**Status:** Stable

**Before**

`via` named the junction's column toward this model. It was read, then ignored. The relation had a variant in `Relation`.

```rust
many_to_many: Role through UserRole via user_id,
```

**After**

`linked` names the junction's column that points at the target model. `via` is written only when the junction has more than one `belongs_to` toward this model, that is for a relation of a model toward itself; anywhere else it is refused.

```rust
many_to_many: Role through UserRole linked role_id,
many_to_many: User through Follow via follower_id linked followed_id,
```

A `many_to_many` no longer has a variant in `Relation`. It has a `Linked` type, under `linked::<junction>::<Column>`, or `linked::<junction>::<via>::<Column>` when `via` is written:

```rust
let roles = user.find_linked(user::linked::user_role::RoleId).all(&db).await?;
let followed = user.find_linked(user::linked::follow::follower_id::FollowedId).all(&db).await?;
```

By convention, junctions go in `src/entities/relation/`.

**Migrate:** replace `via <column toward this model>` with `linked <column toward the target>`, and replace the uses of the variant with the `Linked`.

### `Related`: only when there is no ambiguity

**Status:** Stable

**Before**

Each relation generated a `Related<Target>`. Two relations toward the same model gave two conflicting `Related`. A relation toward the model itself compiled, but `find_related` failed in the database: the query joined the same table twice without an alias.

**After**

`Related<Target>`, and so `find_related(Target)`, is only generated when a single relation of the model goes to that target, and never toward the model itself. Otherwise, go through the `Relation` variant or the `Linked`.

**Migrate:** a `find_related` that no longer compiles is replaced by the relation's `Linked`, or by a join on its variant.

### Relations toward the model itself

**Status:** Stable

**Before**

No `Linked`: `find_related(Entity)` compiled and failed in the database.

**After**

A `belongs_to`, `has_many` or `has_one` toward the model itself has a `Linked`, named like its variant: `linked::<Variant>`. Its joins use aliases, and the query works on the three engines.

```rust
// belongs_to: Category via parent_id [cascade],
// has_many: Category via parent_id as children,
let parent = cat.find_linked(category::linked::ParentId).one(&db).await?;
let children = cat.find_linked(category::linked::Children).all(&db).await?;
// every category with its parent, in one query
let pairs = category::Entity::find()
    .find_also_linked(category::linked::ParentId)
    .all(&db)
    .await?;
```

**Migrate:** replace `find_related(Entity)` toward the model itself with the `Linked`.

### Columns checked at compile time

**Status:** Stable

**Before**

A misspelled column in a relation gave an unhelpful Rust error, or nothing at all.

**After**

The columns a relation takes from another model (`via` of `has_many` and `has_one`, `via` and `linked` of `many_to_many`) must exist in that model, spelled exactly as it declares them, and bear a `belongs_to` toward the right model there. Otherwise compilation stops on a message naming the model and the column.

**Migrate:** nothing, beyond fixing what compilation reports.

## Forms

### A hash in form data is refused

**Status:** Stable

**Before**

`admin_from_form` and `admin_partial_update` kept a password that looked like a hash as is.

**After**

The password is always hashed, and text in the Argon2, bcrypt or scrypt format returns `FormDataError::Password`. A password your rule (`pre_hash_hook`) refuses returns the new variant `FormDataError::PasswordRefused { field, message }`. A custom algorithm's hash is hashed like a password. `form.save()` doesn't change.

**Migrate:** set an existing hash on the `ActiveModel`: `model.password = Set(hash)`.

### A model no longer gives its password hashes

**Status:** Stable

**Before**

A model serialized (JSON, template) or printed with `Debug` contained the hash of its `password` fields.

**After**

The field is absent from the JSON and the template, and `Debug` prints `***`. It can still be read on the model: `row.password`. A `password` field added by `extend!{}` is no longer shown or filled in by the admin.

**Migrate:** read the hash on the model loaded from the database. Read back from its own JSON, a model has an unusable password.

### `cleaned` no longer reads the URL

**Status:** Stable

**Before**

When a field was empty, `cleaned::<T>("x")` returned the path or query string parameter of the same name, without any rule of the field having validated it. `Forms::set_url_params(path, query)` gave the URL to the form.

**After**

`cleaned::<T>("x")` returns the value of field `x`, and nothing else. `Forms::set_url_params(path, query)` becomes `Forms::set_path_params(path)`: the query string is no longer given to the form. A search form sent with `GET` doesn't change.

**Migrate:** for a value from the URL, use `request.get_path("x")`, `request.get_path_as::<T>("x")` or `request.get_query("x")`; to prefill a field from a link, `form.add_value("x", value)`.

### `save()` no longer reads a plain `{id}`

**Status:** Stable

**Before**

Outside the admin, `save()` and `delete()` looked for the row under `{<name>_<key>}`, then under `{<key>}`. On `/articles/{id}/comment`, the article's number was taken for the comment's.

**After**

Only `{<name>_<key>}` is read: `{article_id}` for `request.form("article")` and a key named `id`. A plain `{id}` is ignored, and `save()` then creates a row.

**Migrate:** rename the parameter of the routes that update or delete a row through a form: `/articles/{id}/edit` becomes `/articles/{article_id}/edit`. A plain `{id}` is still read with `request.get_path_as::<T>("id")`.

### A URL field only takes `http` and `https`

**Status:** Stable

**Before**

`TextField::url` accepted any absolute URL that could be parsed, `ftp://` and `mailto:` included.

**After**

Another scheme than `http` or `https` is refused, with the field's error message.

**Migrate:** use `TextField::text` for a field that must receive another scheme, and check the value in `clean_field`.

### A bound carries its message: `Limit<T>`

**Status:** Stable

**Before**

Lengths went through `LengthConstraint`, and the `min` / `max` messages were stored in `extra_context`.

**After**

`runique::forms::Limit { value, message }` is used for text lengths (`Limit<u32>`) and for the bounds of date, time, datetime and duration fields: `min_date`, `max_date`, `min_time`, `max_time`, `min_datetime`, `max_datetime`, `min_seconds` and `max_seconds` become `Option<Limit<…>>`, whose value is read with `.value`. `NumericField` gains `min_message` and `max_message`.

**Migrate:** only if your code reads these fields or `extra_context["min_message"]`; writing a form doesn't change (`.min(date, "")`, `.max_length(100, "Too long")`).

### `readonly` and `disabled` are fields of `FieldConfig`

**Status:** Stable

**Before**

`set_readonly` and `set_disabled` stored JSON in `extra_context`, under `"readonly"` and `"disabled"`.

**After**

They write `FieldConfig::readonly` and `FieldConfig::disabled`, of type `BoolChoice`. Templates still read `readonly.choice` and `disabled.choice`.

**Migrate:** only if your code read these keys in `extra_context`.

### Renamed form engine types

**Status:** Stable

**Before / After**

- `CommonFieldConfig` → `FieldAccess`;
- `SpecialFormat` → `TextFormat`;
- `FileFieldType` → `FileType`;
- `Range` (bounds of a number) → `MinMax`.

**Migrate:** only if your code names one of these types.

### Fields are Tera components

**Status:** Stable

**Before**

A `base_string.html` file (or another `base_*.html`, or `form_errors.html`) in the project's templates replaced Runique's.

**After**

Each field is rendered by a `form.component.*` component, which the builder replaces:

```rust
.with_component(component::form::Field::Text, include_str!("../components/form/text.html"))
```

The content must define the component of the same name, with a compatible signature: `build()` checks it. A project file with an old name stops the start. Tera 2.4 is required.

**Migrate:** move these files out of the templates folder, write them as components and give them to `.with_component(…)`; replace `{% include "base_*.html" %}` with `{% form.x.field %}`. Keys, parameters and example: [Form components](/docs/en/formulaire/component).

### `FieldConfig` names a component

**Status:** Stable

**Before / After**

- `FieldConfig::new(name, type, "base_string.html")` → `FieldConfig::new(name, type, component::form::Field::Text)`;
- `FieldConfig::template_name` → removed;
- `FormField::template_name()` → `component_name()`;
- `templates::constants::FIELD_TEMPLATES` → removed;
- a field's `template_name` key in a form's JSON → `component`;
- `RuniqueConfig` → one more field, `components`.

**Migrate:** only if your code names one of them.

### `Forms::fields` is private

**Status:** Stable

**Before / After**

- `form.fields.get("x")` → `form.fields().get("x")`;
- `form.fields["x"]` → `form.fields()["x"]`;
- `form.fields.get_mut("x")` → `form.field_mut("x")`;
- `form.fields.values_mut()` → `form.fields_mut()`, which gives `(name, field)` pairs;
- `form.fields.insert(…)` → `form.field(&…)`.

**Migrate:** only if your code reads or changes the `fields` of a `Forms`. Differences and risks: [Helpers](/docs/en/formulaire/helpers), section "Reading and changing fields".

### Captcha field: `CaptchaField`

**Status:** In progress

**Before**

No captcha provided: against robots, only the hidden field of `.with_anti_bot()`.

**After**

A puzzle to solve, declared like the form's other fields:

```rust
// main.rs
.middleware(|m| m.with_captcha())

// the form
form.field(&CaptchaField::slide("captcha").label("Verification"));
```

Three variants:

- `CaptchaField::slide(…)`: a piece to slide to its hole;
- `CaptchaField::place(…)`: a piece to drop on its hole, anywhere on the image;
- `CaptchaField::rotate(…)`: a disc to turn until the image is whole again.

The field is always required. The solution stays on the server, which checks the answer. A solved puzzle is good for one submission, and stays solved when another field is refused.

- Images: drawn by Runique, or taken from a folder of the project with `.with_captcha_images("folder")`, which replaces `.with_captcha()` (JPEG, PNG, GIF, WebP). Startup stops when the folder is empty or a file is not an image.
- Appearance: the `form.component.captcha` component, replaceable like those of the other fields.
- Limits: 30 puzzles per minute and per IP address. Puzzles are kept in memory for 15 minutes: a restart loses them, and several instances don't share them.
- JavaScript is needed to solve the puzzle.

Still to be settled: the version for people who can't see the image. Today, a sound with beeps to count.

**Migrate:** nothing to change. Without `.with_captcha()`, a form that holds this field shows an error in its place.

## Admin

### Admin pages are changed through components and blocks

**Status:** Stable

**Before**

```rust
.with_admin(|a| a.templates(|t| t
    .with_dashboard("my_theme/dashboard.html")
    .block(Block::ListTable, "my_theme/list_table.html")))
```

`.templates(…)`, on the admin or on a `ModelAdmin`, replaced a whole page or a block with a file from the templates folder. `{% dev_block "name" %}` placed a block in a page.

**After**

The pages are Runique's. What they show is changed on the builder, with HTML compiled into the application:

```rust
// src/main.rs
.with_component(component::admin::Component::StatCard, include_str!("../components/stat_card.html"))
.with_block(component::admin::Block::Topbar, vec![
    component::admin::Component::ThemeToggle.into(),
    component::own("shop.component.stock", include_str!("../components/stock.html")),
    component::admin::Component::Logout.into(),
])
```

- `.with_component(key, content)` replaces a component (`component::admin::Component`) or the frame of a block (`component::admin::Block`). The frame holds `{% components %}` exactly once, where its components go.
- `.with_block(key, list)` picks the components of a block and their order. `component::own(…)` adds one of the project's, `component::named(…)` reuses one already defined.

Both methods also exist on `ModelAdmin`, for the pages of a single model:

```rust
// src/admin.rs
ModelAdmin::<note::Entity>::new()
    .with_component(component::admin::Component::ListCard, include_str!("../components/note_card.html"))
```

`build()` checks the signatures, then renders the pages showing a changed component once, with sample data. An error stops the start and names the component.

The start is also refused when:

- a project file has the name of a former admin template (`admin/list.html`, `admin/blocks/list/table.html`, `admin_base.html`…): the message gives the key to use;
- a project template contains `{% dev_block %}`;
- a model changes a component none of its pages shows.

Removed: `AdminTemplate`, `ModelTemplates`, `GlobalBlock`, the former `Block`, `AdminConfig::templates` and both `.templates(…)` methods. `Page` stays in the prelude.

**Migrate:** rewrite each replaced block as a component and give it to `.with_component(…)`. The keys that change:

- `Block::Kebab` → `Component::RowMenu`;
- `Block::FormFields` → `Component::FormFields`;
- `Block::FormActions` → `Component::FormActions`;
- `GlobalBlock::Sidebar` → `Block::Navbar`;
- `GlobalBlock::DashboardTable` → `Block::DashboardResources`;
- `GlobalBlock::HistoryActionBadge` → `Component::ActionBadge`;
- the other blocks keep their name, in `component::admin::Block`.

A whole page can no longer be replaced: split its content between its blocks. A model's detail page can still be replaced by a route (`AdminView::Detail`).

### Admin stylesheets

**Status:** Stable

**Before**

`.block_stylesheet(…)`, `.global_block_stylesheet(…)` and `.page_stylesheet(…)` gave the sheet of a block or a page.

**After**

A component names its sheet in its metadata, after its signature:

```html
{% component admin.component.stat_card(resource: map, ...rest) {"css": "css/stat_card.css"} %}
```

The path starts at the project's static folder; a list gives several. Without `css`, a replaced component keeps Runique's sheet; `"css": ""` drops it. A sheet that can't be found stops the start.

**Migrate:** write the path in the metadata of the component or of the block's frame, and remove the three methods.

### Variables of the admin pages

**Status:** Stable

**Before**

A replaced template read the page's variables: `visible_columns`, `column_labels`, `sort_by`, `filter_values`, `links`, `rank_choices`, `resource_counts`…

**After**

A component receives its values as parameters, and reads the page's by declaring them with `@` (`@csrf_token: string`). A page's data is grouped, for example `columns`, `sorts`, `filters` and `bulk` for the list, `actions` and `sheet` for the detail, `cards` for the dashboard. The translated texts (`admin_<page>_<key>`) keep their name.

**Migrate:** start from Runique's component, in `runique/templates/admin/component/` or `runique/templates/admin/block/`: its signature gives the parameters.

### Reset mail sent by the admin

**Status:** Stable

**Before**

`.reset_password_email_template("mails/reset.html")` on `AdminConfig`.

**After**

The admin's two mails are components: `Component::EmailReset` and `Component::EmailWelcome` (account created by the staff). They receive `username`, `reset_url`, `lang`, `t_title`, `t_greeting`, `t_body`, `t_btn` and `t_note`, which replaces `t_ignore` and `t_validity`.

**Migrate:** write the mail as a component and give it to `.with_component(component::admin::Component::EmailReset, …)`.

### Dashboard switch removed

**Status:** Stable

**Before**

The `{admin}/toggle-template` route and the `ADMIN_TEMPLATE_SESSION_KEY` session key changed the dashboard's template for one session.

**After**

They are removed, with `nav.toggle_template` and the `admin.dashboard.label.toggle_template` translation.

**Migrate:** remove the links to that route and the code that writes that key.

### `admin_page_context` is asynchronous

**Status:** Stable

**Before**

```rust
admin_page_context(&mut request, &admin, &site, Page::Detail, "articles");
```

**After**

```rust
admin_page_context(&mut request, &admin, &site, Page::Detail, "articles").await;
```

**Migrate:** add `.await`. Without it, the page shows no menu and no stylesheet, and the compiler gives a warning.

### The delete page is replaced by an in-place confirmation

**Status:** Stable

**Before**

`GET {admin}/{resource}/{id}/delete` showed a confirmation page.

**After**

The list, a row's menu and the detail page send the deletion directly, after confirmation in an admin dialog. The route only answers `POST` (405 on `GET`) and returns to the list. Removed: `AdminTemplate::with_delete`, `Page::Delete`, `Block::DeleteWarning`, `Block::DeleteActions`, the `admin/delete.html` template and the `admin.delete.label.*` translations.

**Migrate:** remove `.with_delete(…)`, `t.page(Page::Delete, …)` and the overrides of those two blocks. A hand-written link to `…/delete` becomes a `POST` form, with the CSRF token and `runique_form=admin_delete`, like the one in the `admin.component.action_form` component.

### The admin without a mailer no longer creates accounts

**Status:** Stable

**Before**

Without a mailer, the admin created the account without sending a link: nobody could open it.

**After**

Creating an account and resending a password are refused before anything is written, with a message, when the mailer isn't complete.

**Migrate:** configure the mailer in the `.env` to create accounts from the admin.

### Removed settings

**Status:** Stable

**Before**

`AdminConfig.hot_reload` and `.hot_reload(…)`, and the `admin.filter_fn` and `admin.daemon` log channels, existed but no longer did anything.

**After**

They are removed. A list's filters appear in the `admin.list` log.

**Migrate:** remove `.hot_reload(…)` from `with_admin`, and `.filter_fn(…)` and `.daemon(…)` from `with_log(|l| l.admin(…))`.

### Admin constants

**Status:** Stable

**Before**

`admin_route` and `admin_form`, among the constants of `runique::utils`.

**After**

`runique::admin::constants`: `route_names` (formerly `admin_route`), `form_names` (formerly `admin_form`) and `messages` (`ADMIN_MESSAGE_KEYS`, now a list of template variable and key pairs). The names of the translated texts don't change, except `admin_dashboard_toggle_template`, removed, and `admin_list_responsable_pending`, now `admin_list_manager_pending`.

**Migrate:** `admin_route::LIST` is written `route_names::LIST`, `admin_form::CREATE` is written `form_names::CREATE`.

### The rights of two groups add up without mixing

A member of two groups has the rights of both, but each column keeps the reach of the group that gives it. With one group that reads its own rows, column `content`, and another that reads every row, column `title`, he reads `title` everywhere and `content` on his own rows only. Before, `content` opened on every row. Updates follow the same rule, on the edit page and in a grouped action.

In the list, a column read on his own rows only stays empty on the others, and search, filters and sorting ignore it there.

**Migrate:** `rights_on(…)` now returns `columns` (every row) and `own_columns` (his own rows); code that checks a column on a row of the account reads `own_columns`, or `columns_of(is_his)`. `authorize_view` is asynchronous: add `.await`.

### Grid boxes and page numbers

A box in a rights grid, in an account's groups or in a transfer counts by its value: `0`, `off` or `false` leaves it unticked, an unreadable value refuses the form. Before, its mere presence ticked it.

A huge page number in the address of a list or of the history shows an empty page instead of cutting the connection.

**Migrate:** nothing.

## Language and translations

### The site language is set in the `.env` or on the builder

**Status:** Stable

**Before**

```rust
set_lang(Lang::Fr);
```

Without this call, the application stayed in English; only the `runique` command read `LANG`.

**After**

The application reads `LANG` from its `.env`, and `.with_lang("fr")` on the builder sets it from the code, with the last word. `set_lang()` leaves the prelude, and `switch_lang` and `set_default_lang` are no longer re-exported.

**Migrate:** remove `set_lang(Lang::Fr);` and put `LANG=fr` in the `.env`, or write `.with_lang("fr")` on the builder. A project that already had `LANG=fr` in its `.env` for the command sees its application switch to French.

### `Lang::Other`

**Status:** Stable

**Before**

`Lang` only held Runique's languages.

**After**

`Lang::Other` stands for a language from the project's `locales/` folder. `Lang::code()` is no longer `const`.

**Migrate:** a `match` on `Lang` without a catch-all adds one.

### Framework translation keys

**Status:** Stable

**Before**

```rust
t("forms.required")
```

**After**

Each key follows `folder.subject.kind.key` (`forms.required` becomes `framework.forms.error.required`) and is taken through a constant:

```rust
t(runique::translation::keys::framework::forms::error::REQUIRED)
```

A wrong key no longer compiles instead of being displayed as is.

**Migrate:** replace the `t("…")` calls aimed at a Runique key with the constant.

## Engine and requests

### A page without a form no longer opens a session

**Status:** Stable

**Before**

Every visitor got a session on their first request, to keep their CSRF token, and every response carried the `X-CSRF-Token` header.

**After**

The session opens when the token leaves for the client (a form, `{% csrf %}`, a page holding `{{ csrf_token }}`, `CsrfToken::masked()`) or when the handler stores a value in it. A visitor without a session gets neither a cookie nor `X-CSRF-Token` on the other responses.

**Migrate:** only for a JavaScript client that took its first token from the header of any response. Read it on a page that holds it, or hand it out from a handler with `request.csrf_token.masked()`.

### `get_or_404` returns a handler error

**Status:** Stable

**Before**

```rust
let article = match Article::objects.get_or_404(…).await {
    Ok(a) => a,
    Err(response) => return Ok(response),
};
```

**After**

`get_or_404` returns `AppResult<Model>`:

```rust
let article = Article::objects.get_or_404(…).await?;
```

The page sent is the same (404 if the row is missing, 500 if the query fails), and the error is logged like the others.

**Migrate:** replace the `match` with `?`.

### Two fields of `Request` renamed

**Status:** Stable

**Before**

`request.query_params` and `request.honeypot_field_name`.

**After**

`request.query` and `request.honeypot`, of the same types.

**Migrate:** rename these fields. `request.get_query("x")` doesn't change.

### The secret key is no longer serialized

**Status:** Stable

**Before**

`ServerConfig`, and `RuniqueConfig` which holds it, gave `secret_key` in their JSON and in `Debug`.

**After**

The key is absent from the JSON, and `Debug` prints `***`.

**Migrate:** only if your code reads a `ServerConfig` back from its JSON: set `secret_key` again, an empty key is refused at startup in production.

### `RuniqueEngine` groups its fields

**Status:** Stable

**Before / After**

- `engine.security_hosts` → `engine.security.hosts` (`runique::engine::SecurityPolicies`);
- `engine.security_csp`, `csrf_exempt_paths`, `permissions_policy`, `trusted_proxies` → `engine.config.server.headers.content_security_policy`, `.csrf.exempt_paths`, `.headers.permissions_policy`, `.domains.trusted_proxies`;
- `engine.session_store` → `engine.sessions.memory`, `engine.session_db_store` → `engine.sessions.database` (`runique::engine::SessionStores`);
- `engine.config` becomes an `Arc<RuniqueConfig>`: `engine.config.debug` is written the same;
- `RequestExtensions::with_tera`, `with_config` and `inject` are removed, as are the `OATera` and `OARuniqueConfig` aliases.

**Migrate:** only if your code reads these fields; a `RuniqueEngine { config: … }` literal takes `Arc::new(config)` and one more field, `page_defaults: PageDefaults::default()` (`runique::engine::PageDefaults`). A full literal of `SecurityPolicies`, `SecurityPolicy`, `DbTracing` or `ErrorsTracing` ends with `..Default::default()`: these structs gained fields.

### `prisme_pipeline` and `aegis` return `BodyRefusal`

**Status:** Stable

**Before**

`prisme_pipeline` returned `Result<Prisme, Response>`.

**After**

The refusal of a request body is a `runique::forms::prisme::BodyRefusal`, turned into a response when it is sent.

**Migrate:** only for code that calls these functions directly: `.into_response()` gives back the former response.

### Error functions: new parameters

**Status:** Stable

**Before**

`error_handler_middleware` read Tera and the config from the request's extensions. The debug page only looked for a template's source in `templates/`.

**After**

`error_handler_middleware` reads the engine (`Extension<AEngine>`). `AppError::map_tera`, `ErrorContext::from_tera_error`, `ErrorContext::from_runique_error` and `read_template_source` take one more parameter, last: the template folders (`&[String]`).

**Migrate:** only for code that calls these functions directly: pass `&engine.config.static_files.templates_dir`, and an `Extension(engine)` layer to the middleware.

### Other signatures changed

**Status:** Stable

| Before | After |
| --- | --- |
| `RuniqueContext::tpl` | `RuniqueContext::request` |
| `anti_bot_middleware(State(engine), …)` | without `State`: `middleware::from_fn(anti_bot_middleware)` |
| `RequestExtensions::inject_request(&self, …)` | takes `self` by value |
| `schema()` of `model!` and `extend!`, `ModelMeta::schema`, `ModelForm::schema` return a `ModelSchema` | they return a `&'static ModelSchema` |
| `PasswordHandler::create_field` | removed: Runique never called it |
| `delegate_to_field!` | removed |

**Migrate:** only for code that uses one of these names. A hand-written `schema()` keeps its value in a `LazyLock` and returns a reference to it.

## Module paths

Only a `use` that writes one of these paths needs fixing: the prelude and the macros (`urlpatterns!`, `search!`, `context!`…) are used as before. **Status:** Stable.

### What leaves `runique::utils`

- `utils::aliases` → `runique::aliases`
- `utils::trad` → `runique::translation`
- `utils::mailer` → `runique::mailer`
- `utils::acme` → `runique::acme`
- `utils::password` → `runique::security::password`
- `utils::crypto::csrf` → `runique::security::csrf`
- `utils::crypto::csp_nonce` → `runique::security::headers::csp_nonce`
- `utils::crypto::session_cipher` → `runique::security::session_cipher`
- `utils::reset_token` → `runique::auth::reset_token`
- `utils::forms::sanitizer` → `runique::security::html::sanitizer`
- `utils::forms::parse_html` → `runique::forms::prisme::multipart`
- `utils::parse_bool` → `runique::forms::data::column_value::parse_bool`
- `utils::private_file` → `runique::atomic::private_file`
- `utils::config::env` → `runique::config::env`
- `utils::config::env::css_token` → `runique::config::asset_token::css_token`
- `utils::config::runique_log`, `utils::config::trace_ext` and `utils::init_error` → `runique::log`
- `utils::config::pk` (`Pk`) → `runique::schema`
- `utils::config::url_params` → `runique::http::url_params`
- `utils::resolve_ogimage` → `runique::config::server::listen::public_url`
- `utils::config::integrity` → `runique::templates::integrity`
- `utils::constante` → split among its owners: `runique::auth::constants` (user session keys, `resource_key`), `runique::security::csrf` (`CSRF_TOKEN_KEY`), `runique::security::html::allowed_html` (`ALLOWED_TAGS`, `ALLOWED_ATTRS`, `RICH_CONTENT_FIELDS`), `runique::forms::constants` (`FORM_NAME_KEY`), `runique::flash::constants` (`FLASH_KEY`), `runique::templates::constants`, `runique::errors::constants`, `runique::admin::constants`
- `ASecurityCsp`, `APermissionsPolicy` and `new_serve` → removed

`runique::utils` only keeps `PkOf`, formerly in `runique::auth::gate`.

### Request, context and templates

- `runique::context::request` → `runique::http::request`
- `runique::context::request_extensions` → `runique::http::extension`
- `RuniqueContext` → `runique::http::context`
- `AppError` → `runique::errors`
- `runique::context::tera::{contrib, form, static_tera}` → `runique::templates::filters` (the short names, `runique::templates::MarkdownFilter`…, stay)
- `runique::context::tera::url` → `runique::templates::url`
- `runique::app::templates` → `runique::templates::preprocess` (`preprocess`)
- `RequestSnapshot` (formerly `RequestInfoHelper`) → `runique::errors`

### Routing and database

- `runique::macros::routeur` → `runique::router` (`urlpatterns!`, `view!`, `Routes`, `RouterExt`, `reverse`…)
- `runique::macros::bdd` → `runique::macros::database`
- `runique::migration::{column, foreign_key, hooks, index}` → `runique::schema::{column, foreign_key, hooks, index}`
- `runique::migration::primary_key` → `runique::schema::primary_key_def`
- `runique::migration::schema` → `runique::schema`
- `runique::db::runique_db` → `runique::db::test_db`

### Application and middlewares

- `runique::app::error_build` and `runique::errors::error` → `runique::errors` (`runique::app::BuildError` is still re-exported)
- `runique::app::AdminStaging` → `runique::admin::AdminStaging`
- `runique::app::{CorsConfig, CspConfig, PermissionsPolicyConfig}` → `runique::config::server::headers`
- `runique::app::{HostConfig, TrustedProxiesConfig}` → `runique::config::server::domains`
- `runique::middleware::{SecurityPolicy, HTMX_STYLE_HASHES, PermissionsPolicy, PermissionValue}` → `runique::config::server::headers`
- `runique::middleware::{HostPolicy, TrustedProxies}` → `runique::config::server::domains`
- `runique::middleware::{RateLimiter, ClientIp, HoneypotFieldName, CsrfTokenFunction}` and `runique::middleware::security::*` → `runique::security`
- `runique::middleware::rotate_csrf_token` → `runique::security::csrf::rotate_csrf_token`
- `runique::middleware::{CleaningMemoryStore, RuniqueSessionStore}` → `runique::auth::session::store`
- `runique::middleware::errors::error` → `runique::middleware::errors::error_pages`
- `runique::engine::core` → `runique::engine::runique_engine`

### Forms

- `forms::base` → `forms::traits::form_field` (`FormField`) and `forms::config::field_config` (`FieldConfig`)
- `forms::options` → `forms::config`
- `forms::field` → `forms::traits::runique_form` (`RuniqueForm`, `FormAccess`)
- `forms::model_form` → `forms::traits::model_form`
- `forms::extractor` → `forms::prisme::extractor` (`Prisme`)
- `forms::column_value`, `forms::form_data` → `forms::data::{column_value, form_data}`
- `forms::generic` → `forms::fields::generic`
- `forms::{renderer, validator}` → `forms::form::{renderer, validator}`
- `forms::fields::file::{AllowedExtensions, FileSize, FileUploadConfig, IntoUploadPath}` → `forms::fields::upload`

The short names (`runique::forms::FormField`, `RuniqueForm`, `Prisme`…) don't change.

### Authentication, admin, flash and tests

- `runique::auth::permissions::{groupe, rang, groupes_droits, users_groupes}` → `{group, rank, group_rights, user_groups}` (the prelude exports `group` instead of `groupe`)
- `runique::auth::permissions::{pull_groupes_db, pull_droits_compte, prune_orphan_droits}` → `{load_user_groups, load_account_rights, delete_rights_of_removed_resources}`
- `runique::auth::{current_user, form, user_trait}` → `runique::auth::user::{current_user, forms, runique_user}`
- `runique::auth::{guard, meta}` → `runique::auth::{login_guard, model_meta}`
- `runique::auth::migrations_table` → `runique::table_runique` (`runique::migrations_table` stays)
- `runique::auth::gate::{check, decide, operation, proof, refusal, rights}` → `runique::auth::gate::decision::*`
- `runique::auth::gate::write` → `runique::auth::gate::write::guarded_write`
- `runique::admin::builder::admin_builder` → `builder::model_admin`
- `runique::admin::router::admin_router` → `router::routes`
- `runique::admin::config::config_admin` → `config::settings`
- `runique::admin::trad` → `runique::admin::translation`
- `runique::flash::{flash_manager, flash_struct}` → `{extractor, message}`
- `runique::runique_test::logic::{builder_test, expect_test, struct_test, transaction_test}` → `{builder, expect, outcome, transaction}`

## The framework's tables

### English names for groups and rights

**Status:** In progress

**Before**

```sql
SELECT nom FROM eihwaz_groupes WHERE responsable_id = 1;
```

**After**

```sql
SELECT name FROM eihwaz_groups WHERE manager_id = 1;
```

| Before | After |
| --- | --- |
| `eihwaz_groupes`, `eihwaz_groupes_droits`, `eihwaz_users_groupes` | `eihwaz_groups`, `eihwaz_rights`, `eihwaz_users_groups` |
| `nom`, `responsable_id`, `repris_par` | `name`, `manager_id`, `taken_back_by` |
| `groupe_id`, `colonne`, `is_dirigeant` | `group_id`, `column_name`, `is_director` |
| keys `groupes`, `droits`, `users_groupes` | `groups`, `rights`, `users_groups` |
| `Rang::{Lambda, Dirigeant}` | `Rank::{Member, Director}` |
| `Groupe`, `GroupeModelForm` | `Group`, `GroupModelForm` |
| `CurrentUser::{rang, groupes, droits}` | `CurrentUser::{rank, groups, rights}` |
| `Permission::colonnes`, `ColumnRight::colonne` | `Permission::columns`, `ColumnRight::column_name` |

`create_eihwaz_groupes_table`, `create_droits_unique_par_groupe` and the other functions of `migrations_table` follow the same names. The admin refuses a project model whose table is called `groups`, `rights` or `users_groups`.

**Migrate:** convert the database with the script for its engine, before `runique migration up`, then replace the names in the project. The [4.0 to 4.1 guide](https://github.com/seb-alliot/runique/blob/main/docs/en/MIGRATION-4.1.md) gives the scripts and the order. In a template, a test such as `{% if user.rang != "Lambda" %}` becomes `{% if user.rank != "Member" %}`: nothing reports the old one.

### Foreign key indexes and token expiry

**Status:** In progress

**Before**

On Postgres and SQLite, several foreign keys of the framework's tables had no index: `eihwaz_sessions.user_id`, `eihwaz_groups.manager_id`, `eihwaz_groups.taken_back_by` and `eihwaz_users_groups.group_id`. `eihwaz_reset_tokens.expires_at`, which the purge of expired tokens filters on, had none on any engine.

**After**

A new framework migration, `m000000_000007_runique_eihwaz_indexes`, adds:

- an `idx_{table}_{column}` index for each foreign key no index covers, except on MySQL, which already indexes every foreign key;
- `idx_eihwaz_reset_tokens_expires_at`, on the three engines.

**Migrate:** run `runique makemigrations`, which adds the migration to `lib.rs`, then `runique migration up`.

## Additions, fixes and security

This page only covers what requires changing code. The version's additions, fixes and security advisories are in the [4.1.0 changelog](/releases?version=4.1.0).
