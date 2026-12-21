# Makemigrations Internals

The `runique makemigrations` command bridges your Rust entities (`model!{}`, `extend!{}`) and the database schema. It compares your declarations with the last recorded state and writes the SeaORM migrations that take the database from one to the other.

---

## The generation pipeline

### Pass 1: reading the DSL

`makemigrations` reads the `src/entities/*.rs` files without compiling them, with **the same parser as the `model!{}` macro**: the `runique_dsl` crate. A model the macro refuses is refused by the CLI, at the same place and with the same message:

- an error (unknown type or attribute, unknown foreign key action, nullability rule broken…) stops the command with the **file, line and column**;
- a file that isn't valid Rust, or that declares two `model!{}`, is an error, never a file silently skipped;
- **only attributes decide**: a column's name (`created_at`, `cache_key`…) has no effect.

`belongs_to` targets are then resolved the way the macro does: by module name (the `target.rs` file) or by framework table. The foreign key references the target's real table and real primary key; an unresolved target is an error. A `belongs_to` on several columns references the ones `to (…)` names, which must be unique together in the target. Every `belongs_to` column gets an index `idx_<table>_<column>` (unless it is already `unique` or leads an index of `meta`), and every list field (`multichoice` / `checkbox`) its table `{table}_{field}`.

### Pass 2: diff and snapshots

Runique keeps in `migration/src/snapshots/tables/` the state of each table **as it was applied**, as a migration file read back on every run. That file is written by `runique migration up`, once the migration is applied; `makemigrations` never writes it. The diff detects:

- added tables, and added or dropped columns;
- **tables to drop**: a table Runique migrated (it has its snapshot) that no model produces any more (see "Dropping a table" below);
- **column renames** through `[changed_from: "old"]`: a `RENAME COLUMN` instead of a `DROP` + `ADD` (without that hint, the non-interactive tool can't guess the intent);
- changes of type, nullability, uniqueness, **default value** and **length** (`max_length`); a default taken away is set to `NULL` under PostgreSQL and goes with the redefined column under MySQL; under SQLite no column is redefined (the file says so);
- added or dropped enum values, and values renamed or merged through `[changed_from: "old"]` on the value that stays (a rename is **one** operation; nothing is guessed from the order of the values);
- added or dropped foreign keys and indexes.

A snapshot written before 3.0 has no column lengths: `makemigrations` takes the model's, without producing a migration. The next `runique migration up` rewrites it once from the model, even when it has no migration to finish; from then on, a length change is followed. Likewise, an enum known only from the snapshots of its tables (a project migrated before enums had a snapshot of their own) gets its own at the next `migration up`, with the values the database has.

### Pass 3: generation

The diff becomes SeaQuery statements (`Table::create()`, `Table::alter()`, `Index::create()`…) written to new files `migration/src/m<timestamp>_*.rs`, registered in the `Migrator` of `lib.rs`.

1. **Order**: new tables are sorted so a referenced table is created before the tables referencing it; the order is deterministic.
2. **Foreign keys**: declared in the `CREATE TABLE`. For a **cycle** of new tables referencing each other, the key that closes the cycle stays in the `CREATE TABLE` on SQLite (which only checks a key when rows are written), and is added by an `ALTER TABLE` on Postgres and MySQL, once the target table exists.
3. **Framework tables**: `eihwaz_users`, sessions, the admin tables and reset tokens have their migrations in Runique; `makemigrations` puts them first in `lib.rs`. An `eihwaz_*` table declared in `src/entities/` is never recreated; extend it with `extend!{}`.

### One file, every engine

A migration file is written once and must apply on any engine. What only concerns one engine is therefore **chosen at run time**, inside the file, rather than at generation:

- **Enums**: `CREATE TYPE … AS ENUM` on Postgres only; `VARCHAR` elsewhere. A value rename becomes `ALTER TYPE … RENAME VALUE` on Postgres and an `UPDATE` of the data elsewhere.
- **Keys of a cycle**: see above.
- **`auto_now` / `auto_now_update`**: no trigger. The entity fills these columns itself (`ActiveModelBehavior::before_save`), the same way on every engine; the migration only adds `DEFAULT CURRENT_TIMESTAMP`.
- **Column modification on SQLite**: SQLite can't modify an existing column; the file says so in a comment and applies the change on the other engines.

---

## Atomic commit & destructive guard

The passes above only *compute* an in-memory plan. Nothing is written until the full plan (`model!{}` changes plus `extend!{}` changes) is assembled and validated:

1. **Destructive guard**: asked table by table (a table refused is set aside for the run), applied without a question with `makemigrations --force`, refused without a terminal:
    - `DROP COLUMN`;
    - column type change;
    - `nullable → not null`;
    - **length shrink** (smaller `max_length`, or a length added to a column that had none);
    - foreign key removal;
    - adding an `ON DELETE CASCADE` key on an existing table;
    - the enum types of a dropped table (listed with it, no question of their own: they stay when the table is set aside).

   The check covers both `model!{}` and `extend!{}` changes. An enum value taken out that a column uses, with no `changed_from` saying which value its rows take, stops the run on its own, after the questions, and `--force` doesn't lift it.

   > **Exception, column type change**: `--force` unblocks the command, but **never** generates the real `ALTER` for a type change (`String → Decimal`, etc.). The generated file only contains a `// Manual migration required.` comment, and you write it yourself. The console says so in yellow after the generation, column by column. The other destructive categories generate the real SQL as soon as `--force` is passed. This exception is deliberate: a generic type conversion has no reliable cross-engine cast rule (Postgres needs an explicit `USING`, MySQL converts according to its SQL mode, SQLite doesn't support `ALTER COLUMN TYPE` at all).
2. **Protected writing**: the migrations, `lib.rs` and the folders created for them are written as one batch. On a write error, everything is undone: the generated files are removed, and `lib.rs` goes back to its previous state. A hard stop (power cut, `kill -9`) is repaired by the next run, from the journal left in `migration/src/`. See [Atomic file writes](/docs/en/architecture/atomic).

---

## Why customized snapshots?

`makemigrations` compares your models to **the last state it generated itself**, recorded in the snapshots. The result is therefore the same on every machine of the team, and doesn't depend on a database that may have been changed by hand.

Since 4.1, the command **connects to the database first** (the one of the `.env`, as the app does) and stops with an error when it doesn't answer, before anything is read or written. It writes nothing there: only `runique migration up` applies a migration.

It reads there the list of applied migrations (`seaql_migrations`): when one of them is unknown to `lib.rs`, the command stops before anything is computed. A database that applied nothing yet (no such table) is a normal case.

## Dropping a table

Removing a model drops its table. The rule: a table has a snapshot in `migration/src/snapshots/tables/` (so Runique migrated it) and no model produces it any more.

```
$ runique makemigrations

Table `menus`, destructive changes:
  menus: DROP TABLE (data loss)
? Apply them? If not, the table is set aside for this run. ›
  yes
❯ no
```

Answered no, the table is set aside for this run, the other changes go on. Answered yes, or with `--force`, `makemigrations` writes a migration `m…_drop_menus_table.rs`:

- `up` does a `DROP TABLE IF EXISTS`: a table already gone doesn't fail `runique migration up`;
- `down` creates the table again from its snapshot. It comes back **empty**: the rows are lost as soon as the drop is applied.

The snapshot stays as long as the drop isn't applied; `runique migration up` then removes it. In between, `makemigrations` stops on that pending migration (see "Running again before applying"). If you put the model back once it is applied, the table is created again by a migration of its own, empty.

**What counts as a removed model.** The reader only sees the `.rs` files of the first level of `src/entities/`, `mod.rs` excepted. A model commented out, moved to a sub-folder or into `mod.rs`, or whose file changes extension, is absent for it: its table is proposed for dropping. The block without `--force` is the only safety net: read the list before forcing. To keep the model without its table being touched, use `managed: false` (section "Pausing a table", below).

**What is dropped too.** The table of a list field (`checkbox`, `multichoice`) goes with its model, or on its own when the field is removed. A PostgreSQL enum type of the table is only dropped once no column uses it any more: an enum shared by two tables stays until the last one.

**What is never dropped.** The framework's tables (`eihwaz_*`), and any table of the database Runique didn't migrate itself: without a snapshot, it is ignored.

**The order.** The drops close the run. Among them, the table that points to another goes first: the table of a list field before its model's, for instance. PostgreSQL and MySQL refuse to drop a table as long as a foreign key points to it, even when both tables are empty.

**When a table that stays pointed to the dropped one.**

- You kept its `belongs_to`: the command stops with an error, with or without `--force`. Making your models agree is your job, and the project wouldn't compile anyway.
- You removed its `belongs_to`: its migration removes the key, then the table it pointed to is dropped. Under SQLite, removing that key isn't supported yet: the migration is refused before it changed anything (see [the limits](/docs/en/installation/migrations)).

> Changing a model's table name (`table: "…"`) without `changed_from` amounts to dropping the old one and creating the new one: the rows are lost. Both are blocked without `--force`. See "Renaming a table", right below.

## Renaming a table

Changing `table:` while saying where the table comes from, with `changed_from`, renames it without losing anything:

```rust
model! { Shop, table: "bakery", changed_from: "shop", pk: id => i32, { ... } }
```

`makemigrations` writes a single migration for the table, under its new name
(`m…_alter_bakery_table.rs`), without `--force`. In order, `up`:

1. renames the table;
2. recreates under their new name the indexes whose name held the former one (`idx_shop_city` becomes `idx_bakery_city`): the new one is created, then the old one dropped;
3. gives the table's foreign keys their new name (`shop_owner_id_…_fkey` becomes `bakery_owner_id_…_fkey`). A key named with `as "name"` keeps its name.

`down` goes the other way and gives the table its former name back last.

**The tables pointing to it.** Their rows don't have to change: the engine makes the key follow when the table is renamed. Only the key's name held the former table name. Each of those tables therefore gets its own migration, which runs after the rename and renames its key (`products_shop_id_shop_fkey` becomes `products_shop_id_bakery_fkey`). Your other models don't change: `belongs_to: shop` names the file `shop.rs`.

**Depending on the engine.** PostgreSQL and MySQL have no statement that renames a key: it is removed then added again, which makes the engine check the table's rows again. Under SQLite a key follows its table and its name is never used to reach it: nothing is done, and the rename goes through even when the table has keys.

**List tables.** The table of a list field (`bakery_genres`) follows the rename of its model, with its indexes and its key. Renaming the field is declared on the field: `styles: checkbox [enum(Genre), changed_from: "genres"]`.

**When the declaration counts.** As for a column, `changed_from` only holds when the table of the former name has a snapshot, no model produces it any more, and the new name has no snapshot yet. Once `runique migration up` has run, the snapshot is under the new name, the one of the former name is removed, and the `changed_from` is removed from the model file, in the same batch of files: everything is written, or nothing. Only the directive goes, with its comma; the rest of the file is kept as it is. This holds for every `changed_from` of the model or `extend!{}` block whose table was just migrated, columns included. If a power cut interrupts that batch, the next `makemigrations` puts the files back as they were, the model files included. A typo in the former name isn't silent: `makemigrations` sees a table to drop and stops without `--force`.

**In the same run.** A rename and other changes to the same table (a column added, an index removed) go in the same file. One combination is refused: giving the renamed table a **new** key to a table created or renamed in that same run. Do the rename, `runique migration up`, then the key. Two models can't both say they were renamed from the same table.

**Between the two commands.** As soon as you changed `table:`, your code targets the new name while the database still has the former one: queries on that table fail until `runique migration up`, as after adding a column.

## Naming an index

The name of an index of `meta` is built from the table and its columns (`{table}_{columns}_uniq` for `unique_together`, `idx_{table}_{columns}` for `indexes`). When it goes over 63 characters, `makemigrations` stops and names it, with or without `--force`, and writes nothing. Without renaming the table or a column, give the index a shorter name with `as`:

```rust
meta: {
    unique_together: [(guild_id, date_key, user_id, target_user_id) as "member_interactions_key"],
}
```

On the next run, for an index already migrated:

- **only the name changes** (`as` added, removed or changed): the index is created under its new name, then the old one is dropped;
- **the columns or the uniqueness change under the same name**: the index is dropped, then created again. `down` puts the former one back;
- **one of its columns is renamed** with `changed_from`: the engine makes the index follow, under the same name. Nothing is created again.

A built name follows the renaming of its table; a name given with `as` doesn't change. The full syntax is in [the DSL](/docs/en/model/dsl).

## Pausing a table: `managed: false`

To have `makemigrations` leave a table alone without removing its model, declare it in the model's `meta`:

```rust
model! {
    Menu,
    table: "menus",
    pk: id => i32,
    { title: text [required] },
    meta: { managed: false }
}
```

As long as the key is `false`:

- nothing is generated for the table: no creation, no alteration, even when you change the model;
- the table is not dropped, with or without `--force`;
- the tables of its list fields (`checkbox`, `multichoice`) are paused with it;
- its snapshot, if it has one, stays as it is;
- a migration still pending for it stays as it is: apply it before running `makemigrations` again.

The model remains a model like any other in your code: the entity is generated, queries and forms work, and a `belongs_to` from another model to it produces its foreign key as usual. If the table doesn't exist in the database, creating it is up to you.

Every run recalls the paused tables:

```
$ runique makemigrations
Paused tables (`managed: false`), ignored by makemigrations: menus
```

To resume, remove the key (or write `managed: true`): `makemigrations` compares the model to the snapshot and generates the difference, as for any table. Without a snapshot, it generates the creation.

`managed` only takes `true` or `false`. One model is one table: two models for the same table are refused, whether one of them is paused or not.

This is the only way to pause a table. A model that is commented out or moved is absent for the reader, and its table is proposed for dropping (see "Dropping a table", above).

## Running again before applying

Until `runique migration up` has run, the migrations written are **pending** (they carry the line `// runique: waiting migrate up`) and their tables have no snapshot. So `makemigrations` compares nothing as long as one is left: it stops, names the pending migrations and sends you to `runique migration up`. No file is written or changed, with or without `--force`, whether the models changed or not.

`makemigrations` never writes over a migration: not an applied one, not a pending one, even edited by hand. Each change made after `runique migration up` gives one more migration, next to the ones before.

Three states stop the command:

- the migration is written and **was never applied** (it still carries its first line);
- the migration was **applied on another database** than the one of your `.env` (its first line is gone, but this database doesn't know it);
- the migration is **applied but its files are not finished** (`runique migration up` was cut between the database and the files).

In all three, `runique migration up` puts the project right.

> To go back on a migration you haven't applied yet, delete its file and its two lines in `lib.rs` (`mod …;` and `Box::new(…::Migration)`), then run `makemigrations` again.

## Two migrations written in parallel

Under the tag, every generated migration carries a second line saying where it starts from for its table:

```rust
// runique: waiting migrate up
// runique: from m20261120_101500_create_menus_table
```

That is the last migration already in place that changes this table, or `none` for the first one. `runique migration up` removes the tag and leaves that line.

Before anything is computed, `makemigrations` refuses to go on when two migrations of `lib.rs` start from the same point for the same table: each was written on its own side (two developers on the same table, then their work brought together), and Runique can't tell which one the table should follow. The message names the table and both migrations; nothing is written. There is no command to bring them together: it is up to the developer to keep only one.

Migrations written before 4.1 don't have that line and are not concerned by this check.

The trade-off: a snapshot means "already migrated". Snapshots copied from another project without their migration files make `makemigrations` believe the tables exist; it then writes nothing for them.

### `extend!{}` logic

When you use `extend! { table: "eihwaz_users", ... }`, `makemigrations`:
1. Identifies the targeted framework table.
2. Stores the extension in a dedicated snapshot folder.
3. Generates an `ALTER TABLE` instead of a `CREATE TABLE`.

Removing a field from the block removes its column. Removing the whole block, or leaving it without a field, removes every column it had added: `makemigrations` sees it through the extension's snapshot, even when the project has no block left. Both are a column removal, refused without `--force` since its data is lost. Once the removal is applied by `migration up`, the snapshot of an extension that has no field left is deleted. The framework's table itself is never dropped.

---

## Concrete examples

### Renaming a column without data loss

Renaming a field directly produces a `DROP` + `ADD` → data lost. The `changed_from` hint tells the non-interactive tool what you mean:

```rust
model! {
    Employee,
    table: "employees",
    pk: id => i32,
    {
        // before:  job_title: text,
        title: text [changed_from: "job_title"],
    }
}
```

`makemigrations` then emits `ALTER TABLE employees RENAME COLUMN job_title TO title` (PostgreSQL, MySQL, SQLite). The attribute is a migration-only directive: no effect on the generated entity or form. Safeguard: if the old column still exists in the snapshot (stale hint), no rename is emitted.

The column may be modified in the same run (`title: text [required, changed_from: "job_title"]`): it is compared to what it was under its former name, and the migration renames it, then modifies it. The modification follows the usual rules: making an optional column required asks for `--force`.

### Extending a framework table with `extend!{}`

To add columns to `eihwaz_users` (or `eihwaz_groupes`) without touching the framework:

```rust
use runique::prelude::*;

extend! {
    table: "eihwaz_users",
    fields: {
        bio:         textarea [nullable],
        avatar:      image    [nullable, upload_to: "avatars/"],
        website:     url      [nullable],
        is_verified: bool     [default: false],
    }
}
```

On the next `makemigrations`, these fields become an `ALTER TABLE eihwaz_users ADD COLUMN …` (never a `CREATE TABLE`). `extend!{}` fields follow the same types, options and nullability rules as `model!{}`, `changed_from` included.

### Generating, applying, rolling back

```bash
# Detect the diff and write the migration files
runique makemigrations

# Destructive changes are blocked by default. To allow them:
runique makemigrations --force
# NB: for a column type change, --force only unblocks the run — the
# generated file still just has a "Manual migration required." comment,
# never a real ALTER (see the note above).

# Custom paths (defaults: src/entities and migration/src)
runique makemigrations --entities src/entities --migrations migration/src

# Apply the generated migrations
runique migration up

# Roll back the last N / see the state
runique migration down -n 1
runique migration status
```

---

← [**Architecture**](/docs/en/architecture) | [**Models**](/docs/en/model) →
