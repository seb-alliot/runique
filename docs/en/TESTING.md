🌍 **Languages**: [English](TESTING.md) | [Français](../fr/TESTING.fr.md)

# Testing Runique and running demo-app locally

Two separate things live in this repository:

| What | Database | Docker |
| --- | --- | --- |
| The test suite (`runique/`) | SQLite in memory, plus Postgres and MySQL when available | Optional |
| The demo site (`demo-app/`, runique.io) | **Postgres only** | Recommended |

---

## Prerequisites

| Tool | For | Install |
| --- | --- | --- |
| Rust 1.94+ | The tests, demo-app on the machine | [rustup](https://rustup.rs) |
| Docker | Postgres and MySQL (optional for the tests), or demo-app entirely | [docs.docker.com](https://docs.docker.com/get-docker/) |
| `psql` | demo-app on the machine: the seed loads `seed.sql` (pages, code examples) through it | `postgresql-client` package (`apt install postgresql-client`) |
| `runique` CLI | demo-app on the machine: migrations and the admin account | `cargo install --path runique/runique_cli --locked` |
| Node 22+ | JavaScript tests (optional) | [nodejs.org](https://nodejs.org) |

The `runique` CLI is installed from the workspace, to follow the framework's version: run the
command at the root of the repository, where `--path runique/runique_cli` points to the command's crate.
It ships the three engines (SQLite, PostgreSQL, MySQL) by default: no feature to add. Reinstall
it after each update of the workspace (`--force` replaces the installed version).

---

## 1. Run the test suite

### SQLite only: nothing to install

Every test that needs a database gets a fresh in-memory SQLite one. The Postgres and MySQL
tests are skipped, not failed, when no URL is configured.

```bash
cd runique
cargo test --features orm,sqlite,postgres,mysql,all-databases,acme,admin,test-utils
```

This is the exact feature set of the CI's main test job.

Run the tests from `runique/`: Cargo reads `runique/.cargo/config.toml` there, which sets `MEDIA_ROOT` and empties `TEMPLATES_DIR`. Without it, Runique's own templates (`runique/templates`) would also be loaded as a project's, and each component would be defined twice. A test that changes `TEMPLATES_DIR` puts it back with `restore_templates_dir()`.

### With Postgres and MySQL

The root `docker-compose.yml` starts both engines for the tests:

```bash
docker compose up -d
```

Then create `runique/.env.test`:

```env
DATABASE_URL_PG=postgres://runique:runique_test@localhost:5433/runique_test
DATABASE_URL_MYSQL=mysql://runique:runique_test@localhost:3307/runique_test
DATABASE_URL_MYSQL_LOWER=mysql://runique:runique_test@localhost:3308/runique_test
```

The third address is a second MySQL (`mysql_lower`, port 3308), started with
`lower_case_table_names=1`: the setting MySQL runs with on Windows, where it lower-cases table
names. The tests of mixed-case table names
(`runique/tests/migration/test_mixed_case_table_multi_db.rs`) run on both servers. Without this
address, their `mysql_lower` part is skipped.

Each clone of the repository, and each primary key variant (see below), gets its own database,
created on first use: two checkouts, or an `i32` and a `pk-uuid` run, don't overwrite each
other's tables. Don't run the **same** variant twice at once from the same checkout: both runs
would share that database.

### Primary key variants

The CI runs each feature set below in its own job, in parallel, each with a fresh MySQL and
Postgres (so no table left by one key type gets in the way of the next):

```bash
cd runique
cargo test --features big-pk,all-databases,admin
cargo test --features pk-uuid,all-databases,admin
```

`cargo clippy --features big-pk` (or `pk-uuid`) alone enables no database engine: set
`DB_ENGINE=postgres` for it, as the CI does, or the model macros can't pick an engine.

### Other feature sets

```bash
cd runique
cargo test --features all-databases                  # without the admin
cargo test --features all-databases,admin,test-utils # with the form and builder tests
```

Without `test-utils`, 6 test modules are left out with no error and 0 test run:
`test_validation_form`, `test_form_guarantees`, `test_hooks`, `test_login_form`, `test_builder`
and the `handler_req` helper. The CI runs both.

### JavaScript tests

The scripts in `runique/static/js/` are tested on their own, with no server and no browser,
using Node's built-in runner:

```bash
node --test 'runique/tests/js/*.test.mjs'
```

The quotes are needed: Node expands the pattern itself. The CI runs these tests in a separate
job.

---

## 2. Run demo-app locally

demo-app only runs on Postgres: its `Cargo.toml` enables the `postgres` feature, and its
`seed.sql`, replayed at every start, uses Postgres types (`CREATE TYPE … AS ENUM`, sequences).

### Everything in Docker

Docker alone is needed: neither Rust nor the CLIs. From the root of the repository:

```bash
docker compose --profile demo up -d --build
```

The first build compiles the workspace and takes several minutes. The container applies the
migrations at every start, then runs the site on `http://127.0.0.1:3000`. The optional keys
(table below) go in `demo-app/.env`: the container reads it if it exists, but keeps its own
database and its own `DATABASE_URL`.

Admin account, with the CLI already in the image:

```bash
docker compose exec demo runique create-superuser
```

The wizard's steps and the password rules: [3. Create the admin account](#3-create-the-admin-account).

After changing the code: `docker compose --profile demo up -d --build demo`.

### On the machine

**1. Start Postgres**

```bash
docker compose up -d postgres
```

The `runique_demo` database is created on the container's first start
(`docker/postgres-init/01-demo.sql`). A Postgres container created before that script lacks it:
create it with `docker compose exec postgres createdb -U runique runique_demo`.

A Postgres installed on the machine works too: point `DATABASE_URL` at it.

**2. Create `demo-app/.env`**

```env
RUNIQUE_ENV=dev
DEBUG=true
DB_ENGINE=postgres
DATABASE_URL=postgres://runique:runique_test@localhost:5433/runique_demo
SECRET_KEY=change-me-with-32-random-characters-at-least
```

Optional keys:

| Key | For |
| --- | --- |
| `SMTP_HOST`, `SMTP_PORT`, `SMTP_USER`, `SMTP_PASS`, `SMTP_FROM`, `SMTP_STARTTLS` | Sending emails (account activation, password reset). Without them, the admin says it's unavailable: the link is never shown to the staff |
| `GROQ_API_KEY` | The AI feedback on course exercises (`/cours/…/exercice`) |
| `RUNIQUE_MAX_UPLOAD_MB`, `RUNIQUE_MAX_BODY_MB` | Uploads above 100 MB, per file or per request |

**3. Apply the migrations**

```bash
cd demo-app
runique migration up
```

They create the framework's tables (accounts, sessions, groups) and the demo's own.

**4. Run**

```bash
cargo run -p demo-app
```

The site answers on `http://127.0.0.1:3000`. The content (docs, courses, examples) is loaded
from `seed.sql` at every start; changing it needs no migration.

**5. Admin access**

The site holds the first terminal: open a second one, at the root of the repository. The CLI
runs on your machine, not in Docker: it reads `DATABASE_URL` from `demo-app/.env` and reaches the
Postgres container through port 5433, so the container must be up (`docker compose ps`).

```bash
cd demo-app
runique create-superuser
```

The wizard's steps and the password rules: [3. Create the admin account](#3-create-the-admin-account).

Admin is declared in `src/admin.rs` with `ModelAdmin` and wired via `.with_admin(...)`.
Plain `cargo run -p demo-app` is enough; no code generation step.

---

## 3. Create the admin account

`runique create-superuser` is an interactive wizard: run it in a real terminal (in Docker, through
`docker compose exec`, which allocates one; `-T` would break it).

| Step | What to enter |
| --- | --- |
| 1. Algorithm | Keep **Argon2**, the default (Enter). Bcrypt, Scrypt or an external program are the alternatives |
| 2. Username | Any name not already taken |
| 3. Email | A valid email, not already taken; stored in lowercase |
| 4. Password | At least **12 characters**, with a lowercase letter, an uppercase letter, a digit **and a special character** (`-`, `!`, `@`…); typed twice, never shown |
| 5. Review | Confirm, or go back to change a step |

The account is created active and superuser. Sign in at
`http://127.0.0.1:3000/prefix-test/admin-runique/`.

Ctrl+C leaves without creating anything.
