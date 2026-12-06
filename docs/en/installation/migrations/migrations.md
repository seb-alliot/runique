# Migrations

## The `migration` crate

Migrations live in a Rust crate of their own, `migration/`, part of the project's workspace:

```
migration/
├── Cargo.toml        runique + runique-cli + sea-orm-migration, same engine as the app
└── src/
    ├── main.rs       runs SeaORM's CLI (up, down, status), with Runique's up
    ├── lib.rs        the list of migrations, kept up to date by makemigrations
    ├── m<date>_*.rs  the generated migrations
    ├── snapshots/    the schema already migrated, written by migration up
    │   ├── tables/   each table migrated for a model, one file per table
    │   ├── runique/  what the extend!{} blocks added to the framework's tables
    │   └── enums/    the values of each enum, one file per enum
    └── errors/       why the last run was refused, written by Runique (out of git)
```

**You don't create it**: `runique new` writes it with the project, and `runique makemigrations` creates it when it's missing (a project not created by `runique new`), with the engine of `DB_ENGINE`. There is nothing to write by hand in `lib.rs`.

### The expected `Cargo.toml`

Runique writes it once, at creation; after that it's yours and Runique never touches it again. Here is the file as generated (Postgres example):

```toml
[package]
name = "migration"
version = "0.1.0"
edition = "2024"
publish = false

[lib]
name = "migration"
path = "src/lib.rs"

[dependencies]
runique = { version = "4.1.0", features = ["postgres"] }
runique-cli = { version = "4.1.0", default-features = false, features = ["postgres"] }
sea-orm-migration = { version = "=2.0.4", features = [
    "runtime-tokio-rustls",
    "sqlx-postgres",
] }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
async-trait = "0.1"
```

What is required:

- **`runique`** with the same engine feature as the app (`sqlite`, `postgres`, `mysql`): it provides the framework's tables.
- **`runique-cli`** without its default features, with the same engine feature: it provides the functions the generated migrations call, and the `up` that `main.rs` hands to SeaORM.
- **`sea-orm-migration`** at the **exact same version** as Runique's, with `runtime-tokio-rustls` and the engine's driver: `sqlx-sqlite`, `sqlx-postgres`, or `sqlx-mysql`.
- **`sea-orm-migration`'s default features**: they bring `cli::run_cli`, called by `src/main.rs`. With `default-features = false`, add `"cli"` to the list, or the crate no longer compiles.
- **`tokio`** with `macros` and `rt-multi-thread` (`#[tokio::main]` in `main.rs`), and **`async-trait`** (the generated migrations).
- **`[lib] name = "migration"`**: `main.rs` calls `migration::Migrator`.

---

## Two-step workflow

### 1. Write the migration files

```bash
runique makemigrations
```

`makemigrations` reads your models in `src/entities/`, compares them to the snapshots, and writes what changed:

| Pass | Source | Result |
| --- | --- | --- |
| 1 — App tables | `model!{}` blocks | `CREATE TABLE` / `ALTER TABLE` |
| 2 — Framework extensions | `extend!{}` blocks | `ALTER TABLE ADD / DROP COLUMN` on an `eihwaz_*` table |
| 3 — Framework tables | Automatic | `eihwaz_*` migrations placed at the top of `lib.rs` |

The command ends with the number of files written, or "No changes detected" when nothing changed, then gives the next command.

Every generated migration starts with the line `// runique: waiting migrate up`: it marks a migration `runique migration up` hasn't applied yet. Once `runique migration up` succeeded, it removes that line from every migration `lib.rs` declares, leaving the rest of the file untouched. As long as a migration isn't applied, `makemigrations` generates nothing else: it stops, names the pending migrations and sends you to `runique migration up`. It never writes over a migration (see [How makemigrations works](/docs/en/architecture/makemigrations)). Runique writes it as the first line and recognises it wherever it is in the file, as long as it is alone on its line. Don't remove it or add it by hand.

### 2. Apply the migrations

```bash
runique migration up
```

Under PostgreSQL and SQLite, the run is **all or nothing**: every pending migration goes through a single transaction. When one fails, none is applied or recorded in `seaql_migrations`, and the database is as it was before the command. Fix, then run it again. Under MySQL this is not the case: see "Current limits" below.

The `main.rs` of the `migration` crate is what asks for it, by handing the project's migrator to Runique's, which only brings its own `up` and `down`:

```rust
cli::run_cli(runique_cli::migration::runtime::RuniqueMigrator(migration::Migrator)).await;
```

A `migration` crate written before 4.1 holds `cli::run_cli(migration::Migrator).await;`: replace that line with the one above. Without this change, `runique migration up` works as before, one migration at a time, not all or nothing.

### Roll back or check

```bash
runique migration down -n 1    # rolls back the last migration (its down() runs)
runique migration status       # lists the migrations and their state
```

Under PostgreSQL and SQLite, `migration down` is all or nothing, like `migration up`: when the `down()` of a migration fails, none of the run is rolled back.

These commands run the `migration` crate (`cargo run`), which reads `DATABASE_URL` from `.env`: run them from the project root. `sea-orm-cli` isn't needed, and the SeaORM version used is the one `migration/Cargo.toml` pins, the same as runique's.

> `runique makemigrations` is the only tool to use to **write** migrations. Don't use `sea-orm-cli migrate generate`: Runique keeps its own snapshots and the order of `lib.rs`.

---

## Destructive changes — `--force`

Before writing anything, `makemigrations` spots destructive changes and **asks, table by table**, whether to apply them:

- `DROP COLUMN` (data loss)
- a column's type changing (see the limits below)
- `nullable` → required (needs a default value or a prior backfill)
- a shorter length (smaller `max_length`): longer values would be truncated or refused
- a dropped foreign key (orphaned rows possible)
- an `ON DELETE CASCADE` FK added over existing data

The questions come in the order the tables' migrations run. A table refused is set aside for this run: no migration is written for it, the other tables go on, and the question comes back on the next run. A table whose migration depends on a table set aside follows it, without a question: a dropped table that a table set aside still references, or a table that gets a key to the new name of a rename set aside. The console names them.

`--force` applies them all without asking:

```bash
runique makemigrations --force
```

Without a terminal (redirected output, CI) and without `--force`, `makemigrations` stops and writes nothing. It is a command of the developer, run in their terminal; a deployment only runs `runique migration up`, which never asks.

The check covers the app's tables (`model!{}`) as well as the extensions of the framework's tables (`extend!{}`).

---

## Foreign keys and target engine

The generated files are **shared by every engine**: what concerns one engine only is chosen at run time, in the file.

- FKs are declared **in the `CREATE TABLE`**, and referenced tables are created before the tables referencing them.
- **Cycle** (two new tables referencing each other): under SQLite, the key stays in the `CREATE TABLE`; under PostgreSQL / MySQL, the key closing the cycle is added by an `ALTER TABLE` once its target table exists.
- Each `belongs_to` column gets an `idx_<table>_<column>` index.
- Enums become a `CREATE TYPE … AS ENUM` under PostgreSQL, a `VARCHAR` elsewhere.

Switching engines therefore needs no new migrations.

---

## Framework tables — provided automatically

Five framework migrations are placed at the top of `lib.rs`, with nothing to declare:

| Migration | Creates | Order |
| --- | --- | --- |
| `EihwazUsersMigration` | `eihwaz_users` (id, username, email, password, is_active, is_superuser, is_dirigeant, is_admin, session_version, activated_at, created_at, updated_at) | 1st |
| `EihwazSessionsMigration` | `eihwaz_sessions` (persisted authenticated sessions) | 2nd |
| `AdminTableMigration` | `eihwaz_groupes`, `eihwaz_groupes_droits`, `eihwaz_users_groupes` | 3rd |
| `EihwazHistoryMigration` | `eihwaz_history` (the admin's change history) | 4th |
| `EihwazResetTokensMigration` | `eihwaz_reset_tokens` (hashed reset tokens, one live per account) | 5th |

> Don't declare `eihwaz_users` among your entities: to add columns to it, use `extend!{}`.

---

## Extending a framework table — `extend!{}`

```rust
use runique::prelude::*;

extend! {
    table: "eihwaz_users",
    fields: {
        avatar: image [nullable, upload_to: "avatars/"],
        bio: textarea [nullable],
        website: url [nullable],
    }
}
```

`makemigrations` writes the matching `ALTER TABLE ADD COLUMN`. The extension's snapshot is stored in `migration/src/snapshots/runique/<table>.rs`.

### Enums

An enum declared in a model or an `extend!{}` block has its own migrations, apart from those of the tables, whatever the number of fields that use it:

| What changes | Generated file | PostgreSQL | MySQL, SQLite |
|---|---|---|---|
| a new enum | `m<date>_create_<enum>_enum.rs`, before the tables | the type is created | nothing to run: the column is text |
| a renamed enum | `m<date>_rename_<enum>_enum.rs`, before the tables | the type is renamed in place | nothing to run |
| an added value | `m<date>_alter_<enum>_enum.rs`, after the tables | the value is added to the type | nothing to run |
| a value renamed with `changed_from` | the same file | renamed in the type, once | the rows of each column are updated |
| a value taken out that no column uses | the same file | a warning, nothing is migrated | the same warning |
| a value taken out that a column uses | refused without `changed_from` (merge) | the warning names the value its rows are to take | the same warning |
| the last field using the enum removed | with the table or the column that goes | the type is dropped | nothing to run: the column was text |

A value is never recognised as renamed by itself: the value that takes its place says so with `[changed_from: "former"]`, see [Changing a value](/docs/en/model/dsl). Without it, `makemigrations` stops when a column uses the value taken out, `--force` or not.

An enum is recognised as renamed when its columns use an enum the database doesn't have and the one they used is no longer declared: rename it in the model, nothing else to write.

The file is written for the project's engine. When that engine has nothing to run, the file still exists and says so: applying it with `runique migration up` is what records the values of the enum in `migration/src/snapshots/enums/<enum>.rs`.

**Extensible tables:** `eihwaz_users` and `eihwaz_groupes`, and only those. Extending any other table is a **compile** error.

---

## Atomic generation

The changes of the models and of the `extend!{}` blocks are first planned in memory, checked (destructive check, identifier lengths), then written as one batch: migrations and `lib.rs`, all of them or none. The snapshots are written by `runique migration up` once the migrations are applied, in a batch of its own.

- **A write error** undoes everything: the `migration/src/` folder goes back to what it was.
- **A hard stop** (power cut, `kill -9`) is repaired the next time `runique makemigrations` runs. Until then, `runique migration up` refuses to start.

Files left by a cut, refusals to repair, what to do: [Atomic file writes](/docs/en/architecture/atomic).

---

## When a command refuses — the `errors/` folder

When `makemigrations` stops on a table, an enum or a file (a model it can't read, two tables of one name, two migrations written in parallel…), it writes no migration and puts the reason in `migration/src/errors/makemigrations/`: one file per table, enum or file involved, named after what it is about. The console shows a short message and the link to the folder.

- The folder describes **the last run** only: each run takes away the files of the one before, and a run without error empties it.
- No command reads these files: you may delete them.
- A refusal that is about no table, no enum and no file (unreachable database, destructive change without a terminal or `--force`) is still shown in the console.
- **Out of git**: `runique new` adds `/migration/src/errors/` to the project's `.gitignore`. In a project created before, add that line yourself.
- `runique migration up` and `runique migration down` do the same, in `migration/src/errors/up/` and `migration/src/errors/down/`, with a message that names the command. A `migration up` without error empties its folder; `migration down` doesn't empty its own yet.

---

## One command at a time — the `.runique/` folder

Two `runique` commands that would get in each other's way don't run together on one project. The second one says another command is running and waits for it to finish, like cargo, then goes on by itself.

- Each command waits for its double: two `makemigrations`, two `migration up`, two `runique test`…
- `makemigrations`, `migration up`, `migration down` and `migration status` wait for one another.
- `migration up` and `migration down` also wait for `create-superuser` and `runique test`, and the other way round: the tables don't change while they are written to or tested.
- Run together: `makemigrations` or `migration status` with `create-superuser` or `runique test`, and `create-superuser` with `runique test`.
- `create-superuser` takes its lock only once its questions are answered: filling in the wizard blocks no other command.

The locks are files of `migration/.runique/`, which the first command creates, even when it is refused afterwards. The system lets them go when the command ends, even killed: no lock is left behind. The folder can be deleted while no command runs.

- **Out of git**: `runique new` adds `/migration/.runique/` to the project's `.gitignore`. In a project created before, add this line yourself.

---

## Current limits

- **A column's type change isn't migrated yet.** `makemigrations` blocks it; with `--force`, the migration it writes holds only a warning comment, no `ALTER`, while the snapshot already records the new type. The console says so in yellow. Before `runique migration up`, write that migration's `up()` and `down()` by hand (SeaORM's `alter_table` / `modify_column`), or add a new column, copy the data over, then drop the old one. A change to or from an enum is migrated.
- **Removing a model drops its table**, after the question of its table (or with `--force`): see [Dropping a table](/docs/en/architecture/makemigrations). A model the reader no longer sees (commented out, moved to a sub-folder or into `mod.rs`) counts as removed. Under MySQL, an applied drop can't be undone when a later migration of the same run fails.
- **Don't copy another project's snapshots without its migrations**: a snapshot means "already migrated". `makemigrations` then writes nothing for those models, while no migration creates their tables.
- **Two tables can't have the same name but for upper and lower case** (`Post` and `post`): on Windows and macOS their migration files and their snapshots would be the same. `makemigrations` stops, naming both tables, before it writes any file; rename one of them. An upper case in a table name is still allowed.
- **Index and foreign key names are capped at 63 characters, on every engine** (they are built from table and column names; 63 is PostgreSQL's limit, MySQL accept 64): `makemigrations` refuses a name that is too long before writing any file, rather than truncate it; shorten the names involved.
- **Under MySQL, `runique migration up` is not all or nothing.** MySQL commits each schema statement on its own, a transaction changes nothing there: when a migration fails, the ones before it stay applied, and the one that failed can stay half done. Fix the database by hand before running it again. Under PostgreSQL and SQLite, the whole run is rolled back (see "Apply the migrations"), provided the `main.rs` of the `migration` crate is the one of 4.1.
- **Under SQLite, a foreign key can't be added to or removed from an existing table.** SQLite requires rebuilding the table, which Runique doesn't do yet. A `belongs_to` added to or removed from a table already created is therefore refused by `runique makemigrations`, before the file is written, with a message naming the table, `--force` or not. A migration written before this check (by Runique 4.0) is still refused by `runique migration up`, before it changed anything. It applies normally under PostgreSQL and MySQL. A key declared when the table is created is not concerned.

---

## See also

| Section | Description |
| --- | --- |
| [Database](/docs/en/installation/database) | SQLite, PostgreSQL, MySQL |
| [Runique CLI](/docs/en/installation/cli) | Available commands |
| [Models](/docs/en/model) | The `model!{}` DSL |
| [How makemigrations works](/docs/en/architecture/makemigrations) | Snapshots, diff, generation |

## Back to summary

- [Installation](/docs/en/installation)
