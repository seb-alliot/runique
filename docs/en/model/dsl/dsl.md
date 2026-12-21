# `model!` DSL & `extend!`

## Exposed macros

- `model! { ... }`: declares a model (SeaORM entity + migrations + admin form)
- `extend! { ... }`: adds columns to an existing framework table
- `#[form(...)]`: links a Rust form to a `model!` (see [Forms & concepts](/docs/en/model/forms))

All available via `use runique::prelude::*`.

---

## `model!` structure

The parser expects blocks **in this strict order** (optional blocks may be absent but not reordered):

```rust
model! {
    ModelName,              // 1. Name (PascalCase)
    table: "table_name",   // 2. SQL table name (optionally followed by changed_from: "old_name", then columns: camelCase,)
    pk: field => type,     // 3. Primary key
    enums: { ... },        // 4. Optional — local enums
    { ... },               // 5. Fields — anonymous block, semantic types
    relations: { ... },    // 6. Optional — SeaORM relations
    meta: { ... },         // 7. Optional — constraints & ordering
}
```

```rust
model! {
    Article,
    table: "articles",
    pk: id => i32,
    {
        title:      text     [required, max_length: 150],
        content:    textarea [required],
        is_active:  bool     [default: true],
        created_at: datetime [auto_now],
    }
}
```

> The field block is **always** an anonymous `{ ... }` block, never prefixed with a `fields:`
> keyword. Don't confuse this with `extend!{}`, which *does* require `fields:`. They are two
> different macros with two different grammars (see below).

---

## Primary key (`pk`)

```
pk: field_name => type
```

| Type   | Postgres SQL            | MySQL SQL                | Auto-increment | Creation                       |
|--------|--------------------------|----------------------------|----------------|----------------------------------|
| `i32`  | `SERIAL`                | `INT AUTO_INCREMENT`       | ✅ Yes          | DB sequence                      |
| `i64`  | `BIGSERIAL`             | `BIGINT AUTO_INCREMENT`    | ✅ Yes          | DB sequence                      |
| `uuid` | `UUID`                  | `VARCHAR(36)`               | ❌ No           | `Uuid::now_v7()` in Rust          |
| `Pk`   | alias `i32`/`i64`/`Uuid`| same                        | depends on type | depends on the active feature   |

**The `Pk` alias** defers to the application's global type, resolved by a Cargo feature.
**Only one** may be active at a time (`compile_error!` if two are declared together):

```toml
[dependencies]
# nothing declared → Pk = i32 (default)
runique = { version = "4.0.0", features = ["postgres", "big-pk"] }    # Pk = i64
runique = { version = "4.0.0", features = ["postgres", "pk-uuid"] }   # Pk = Uuid (generated via Uuid::now_v7())
```

The `runique` command follows the same feature: `makemigrations` and `migration up` read from your project's `Cargo.toml` (through cargo) what `Pk` stands for, however the command was installed. One install therefore serves a project in `i32`, another in `big-pk` and a third in `pk-uuid`. Run it from the project root.

Use `big-pk` when you expect more than ~2 billion rows in a table, or when you need to interoperate with an existing schema using `BIGINT` primary keys. Use `pk-uuid` for non-sequential identifiers (multi-tenant setups, client-side generation, exposing ids publicly without leaking row volume).

### Key of several fields

When no single column names a row, the key is made of several fields of the model, named in
parentheses:

```rust
model! {
    DayStat,
    table: "day_stats",
    pk: (guild_id, day),
    {
        guild_id: text [required],
        day:      date [required],
        messages: int [required],
    }
}
```

`guild_id` may repeat, and so may `day`, never both together. The database gets one primary key,
`PRIMARY KEY (guild_id, day)`, and no `id` column.

- **The fields** are declared in the block like the others, with their options. Their order in
  `pk:` is the one of the key, in the database and in Rust:
  `Entity::find_by_id(("111".to_string(), day))`.
- **2 to 12 fields**, not `nullable`, of type `text`, `email`, `url`, `slug`, `char`, `i8`, `i16`,
  `int`, `bigint`, `u32`, `u64`, `uuid`, `date`, `choice` or `radio`.
- **On create**, each field without a `default` must be given its value: Runique makes none up, and
  the insert is refused without it. The key never changes afterwards: forms and the admin show it
  locked.
- **In a route**, there is one parameter per field: `{stat_guild_id}` and `{stat_day}` for the form
  `"stat"`. If one is missing, the row is "not found" and nothing is created.
- **In the admin**, the address of a row joins the values (`111~2026-12-20`), and each field of the
  key has its rights, like any other column.
- **Refused with such a key**: a list field (`checkbox`, `multichoice`), `has_many`, `has_one` and
  `many_to_many` in that model. They name a row by a single column. Another model points to it by
  naming the whole key: see [`belongs_to` on several columns](#belongs_to-on-several-columns).

### `Pk` on a regular field (not just the primary key)

The `Pk` keyword can also be used on an **ordinary FK field**, not only in `pk: id => Pk`.
This is the recommended way to declare a column referencing another table's primary key: it
then automatically follows the same feature, never drifting out of sync if you switch
`big-pk`/`pk-uuid` later.

```rust
model! {
    Chapter,
    table: "chapters",
    pk: id => Pk,
    {
        course_id: Pk [required],   // automatically follows Course.id's type
        title:     text [required],
    },
    relations: {
        belongs_to: Course via course_id [cascade],
    }
}
```

**Avoid**: declaring an FK with a fixed type (`course_id: int [required]`) when the
referenced table uses `pk: id => Pk`. It compiles and works as long as `Pk` is `i32`, but
silently drifts the moment a feature (`big-pk`/`pk-uuid`) changes. This is the same bug class
documented below for `big-pk`. Using `Pk` on the FK field removes the risk at the source, with
no conversion code (`.try_into()`) to maintain.

**Constraint when enabling `big-pk`/`pk-uuid`**: every FK column pointing at a `Pk` primary key
must stay consistent with it. The `course_id: Pk` form (above) guarantees this automatically; a
column fixed as `bigint`/`int`/`uuid` must be updated manually if you switch feature afterward.

> **The `big-pk`/`pk-uuid` choice must be made before the first migration.**
> Once migrations have been applied, switching mode is a breaking change: the database columns
> already have a concrete type, and changing the feature only changes the Rust type; the
> schema stays untouched. Switching after the fact requires a manual migration to `ALTER` every
> PK and FK column, risking truncation (`big-pk` → default) or total format incompatibility
> (`pk-uuid` ↔ any integer type). Pick one mode at project start.
>
> `makemigrations` doesn't migrate a primary key. If the name or the type of the key of a table
> already applied changes, or the fields of a key of several and their order (in the model, or through the feature for a key written `Pk`), the
> command stops, lists the tables concerned (`users: id (Integer) -> id (Uuid)`) and writes
> nothing, with or without `--force`. Put the former key back to go on.

---

## Field types

The Rust type shown is the one of a NOT NULL column; a `nullable` column gives `Option<T>`.

| DSL type           | Generated Rust type       | SQL column created by `makemigrations` |
|--------------------|---------------------------|---------------------------------|
| `text`             | `String`                  | `VARCHAR`, or `VARCHAR(n)` with `max_length: n` |
| `char`             | `String`                  | `VARCHAR`                       |
| `email`            | `String`                  | `VARCHAR(254)`, format validated |
| `password`         | `String`                  | `VARCHAR`, hashed automatically |
| `richtext`         | `String`                  | `TEXT`, HTML written in a text area, sanitized on save (no visual editor) |
| `textarea`         | `String`                  | `TEXT`, multi-line             |
| `url`              | `String`                  | `VARCHAR`, format validated    |
| `slug`             | `String`                  | `VARCHAR`                       |
| `color`            | `String`                  | `VARCHAR`, hex color           |
| `phone`            | `String`                  | `VARCHAR(20)`, or `VARCHAR(n)` with `max_length: n` |
| `i8`               | `i8`                      | `TINYINT`                       |
| `i16`              | `i16`                     | `SMALLINT`                      |
| `int`              | `i32`                     | `INTEGER`                       |
| `bigint`           | `i64`                     | `BIGINT`                        |
| `u32`              | `u32`                     | `INTEGER UNSIGNED`              |
| `u64`              | `u64`                     | `BIGINT UNSIGNED`               |
| `f32`              | `f32`                     | `FLOAT`                         |
| `float`            | `f64`                     | `DOUBLE`                        |
| `percent`          | `f64`                     | `DOUBLE`, form bounded to 0–100 |
| `decimal`          | `Decimal`                 | `DECIMAL(p, s)`, needs `max_digits` and `decimal_places` |
| `bool`             | `bool`                    | `BOOLEAN`                       |
| `date`             | `NaiveDate`                | `DATE`                          |
| `time`             | `NaiveTime`                | `TIME`                          |
| `datetime`         | `NaiveDateTime`            | `DATETIME`                      |
| `timestamp`        | `NaiveDateTime`            | `DATETIME`                      |
| `timestamp_tz`     | `DateTime<Utc>`            | `TIMESTAMP WITH TIME ZONE`      |
| `uuid`             | `Uuid`                     | `UUID`                          |
| `Pk`               | `i32`/`i64`/`Uuid`         | depends on the feature, see above |
| `json`             | `serde_json::Value`        | `JSON`                          |
| `json_binary`      | `serde_json::Value`        | `JSON`                          |
| `array(text)`      | `Vec<String>`              | `TEXT[]`, Postgres only (see below) |
| `array(i32)`       | `Vec<i32>`                 | `INTEGER[]`, Postgres only (see below) |
| `array(EnumName)`  | `Vec<EnumName>`            | array of the enum's type, Postgres only (see below) |
| `binary`           | `Vec<u8>`                  | `BINARY(n)`, 255 by default, `max_length: n` |
| `var_binary`       | `Vec<u8>`                  | `VARBINARY(n)`, 255 by default, `max_length: n` |
| `blob`             | `Vec<u8>`                  | `BLOB`                          |
| `ip`               | `String`                   | `VARCHAR`, format validated    |
| `cidr`             | `String`                   | `VARCHAR`                       |
| `mac_address`      | `String`                   | `VARCHAR`                       |
| `interval`         | `String`                   | `VARCHAR`                       |
| `image`            | `String`                   | `VARCHAR`, file path           |
| `audio`            | `String`                   | `VARCHAR`, file path           |
| `video`            | `String`                   | `VARCHAR`, file path           |
| `document`         | `String`                   | `VARCHAR`, file path           |
| `file`             | `String`                   | `VARCHAR`, file path           |
| `choice`           | `EnumName`                 | the enum's column, requires `enum(EnumName)`, rendered as `<select>` |
| `radio`            | `EnumName`                 | same as `choice`, rendered as radio buttons |
| `multichoice`      | — (list, see below)        | a table of its own `{table}_{field}`, rendered as `<select multiple>` |
| `checkbox`         | — (list, see below)        | same as `multichoice`, rendered as checkboxes |

A `VARCHAR` without a length takes the engine's default: unbounded on Postgres, `VARCHAR(255)`
on MySQL, `TEXT` on SQLite. `ip`, `cidr`, `mac_address` and `interval` stay `VARCHAR`:
their native types only exist on Postgres.

**Engine limits**, refused at compile time when a single engine feature is enabled: `i8` and
`u32` on Postgres, `u64` on Postgres and SQLite (the value can't be read back into the Rust
type). On MySQL, `binary` is a **fixed-length** column padded with `0x00`: use
`var_binary` to read back exactly the bytes written.

**Arrays, on Postgres only.** `array(text)`, `array(i32)` and `array(EnumName)` keep several values
in the column itself:

```rust
role_ids: array(text) [nullable, default: []],
emojis:   array(text) [default: ["👍", "👎"]],
steps:    array(i32)  [required],
actions:  array(Sanction) [nullable, default: ["BAN"]],
```

- `default:` takes a list in brackets, empty or not.
- `array(EnumName)` needs a text enum declared in `enums:`; its `default:` is made of the stored values
  of the enum. For a list on the three engines, see the `checkbox` and `multichoice` fields.
- In the admin and the forms, the value is typed as a JSON list: `["a", "b"]`, `[1, 2]`.
- On MySQL and SQLite, the model is refused at compile time and `makemigrations` stops: use
  `json`.
- Turning an already migrated `json` column into `array(…)` doesn't convert its values: Postgres
  refuses the migration.

> **`decimal` needs its precision and scale**: `max_digits` (all digits) and
> `decimal_places` (those after the point), otherwise a compile error. Without them,
> MySQL would create `DECIMAL(10, 0)` and round every value to an integer.
> Bounds: `1 ≤ max_digits ≤ 65`, `decimal_places ≤ 30` and `≤ max_digits`.
>
> ```rust
> price: decimal [required, max_digits: 10, decimal_places: 2],   // up to 99999999.99
> ```

---

## Field options

Inside a `[...]` block, comma-separated, value after `:` when the option takes one:

```rust
username: text [required, max_length: 150, unique],
```

| Option                    | Description                                                        |
|---------------------------|----------------------------------------------------------------------|
| `required`                | Field **mandatory in the form**. Says nothing about the column     |
| `nullable`                | `NULL` column, Rust type `Option<T>`                              |
| `unique`                  | `UNIQUE` constraint                                                |
| `max_length: n`           | Max length: validation **and** column size (`VARCHAR(n)`, `BINARY(n)`, `VARBINARY(n)`) |
| `min_length: n`           | Min length (validation)                                            |
| `min: n` / `max: n`       | Integer bounds (validation), integer types only                   |
| `min: n.0` / `max: n.0`   | Float bounds (validation), `float`, `f32`, `decimal`; one bound is enough |
| `max_digits: n`           | `decimal` only, total number of digits (required)                 |
| `decimal_places: n`       | `decimal` only, digits after the point (required)                 |
| `default: value`          | SQL default value (`true`, `0`, `"draft"`, etc.); on an enum field, one of its stored values |
| `auto_now`                | Filled on creation, excluded from forms                           |
| `auto_now_update`         | Filled on every save, excluded from forms                         |
| `readonly`                | Excluded from the generated migration (column exists on the Rust side, not managed by `derive_form`) |
| `label: "str"`            | Custom label in forms                                              |
| `upload_to: "path"`       | File field, upload directory                                      |
| `max_size: n MB`          | File field, max size (`KB`/`MB`/`GB`)                             |
| `rows: n`                 | `textarea` / `richtext` / `json`, widget height                   |
| `enum(EnumName)`          | Binds the field to an enum declared in `enums:`                    |
| `changed_from: "x"`      | Renames the column, or the list field (see below)                 |
| `column: "x"`             | Exact name of the SQL column (see below)                           |
| `skip`                    | Excluded from generated forms                                      |
| `no_hash`                 | `password` fields only, disables automatic hashing                |

An unknown attribute, or one not valid for the type, is a **compile error** naming the field and
the attribute. `makemigrations` reads the DSL with the same parser as the macro: a model one
refuses, the other refuses too, with file, line and column.

> **A column's name decides nothing.** A `created_at` column without `auto_now` has no default,
> a `cache_key` column is migrated like any other: only attributes count.

> **`readonly`** (DB-level) is distinct from `#[form]`'s own `readonly`
> (`field_readonly()`, disables a field in the HTML rendering of one specific form instance).
> `readonly` on the model field excludes the column from the generated migration;
> `field_readonly()` just disables a widget at runtime. Both can coexist.

### Nullability

A column is **NOT NULL** unless declared `nullable`. `required` only concerns the form. The
parser refuses, at compile time:

- `required` together with `nullable`;
- `nullable` on `auto_now` / `auto_now_update`: the framework always fills them;
- a field that isn't text-like (number, date, choice, uuid, json…) declared without `required`,
  `nullable` or `default`: an optional field left empty would have nothing to store in a NOT
  NULL column. Text, file, binary and `bool` fields are accepted without these attributes.

> **A text or file field left empty writes nothing to its column.** Runique does not store an
> empty text. On a NOT NULL column with no default:
>
> - on creation, the database refuses the row ("A required value is missing");
> - on update, the former value is kept: emptying the field does not clear it.
>
> For a truly optional field, declare it `nullable`: left empty, it is `NULL`, on creation and on
> update alike. An unchecked `bool` box does store `false`.

```rust
{
    title:        text  [required],          // NOT NULL, mandatory in the form
    subtitle:     text,                      // NOT NULL: to fill on creation (see the note)
    summary:      text  [nullable],          // optional: NULL when left empty — Option<String>
    score:        int   [default: 0],        // NOT NULL, 0 when nothing is typed
    published_on: date  [nullable],          // may be NULL — Option<NaiveDate>
}
```

### `auto_now` / `auto_now_update`

Filled by the entity itself (`ActiveModelBehavior::before_save`), the same way on every engine:
`auto_now` on creation unless already set, `auto_now_update` on every save. The migration also
adds `DEFAULT CURRENT_TIMESTAMP`, for an insert made outside SeaORM. The Rust type is `T` (never
`Option<T>`), and these fields are excluded from `admin_from_form` and `admin_partial_update`.

### Column lengths

`max_length` sets the column size, tracked by the snapshots: growing it produces a plain
`ALTER`, shrinking it needs `--force` (longer values would be cut or refused). A snapshot written
before 3.0 takes the model's lengths once, without producing a migration.

### Bounds and `customize`

`min_length`, `max_length`, `min` and `max` reach the forms generated from the model. A form may
**tighten** them in `customize`, never **loosen** them: a `customize` that lengthens a
`max_length`, lowers a `min`, etc. panics when the form is built, with a message naming the field
and the bound.

### Naming the columns: `columns:` and `column:`

A column has the name of its field. To take over a database that already exists, with its own
names, two options, both optional:

```rust
model! {
    Guild,
    table: "guilds",
    columns: camelCase,                    // every column of the model
    pk: guild_id => Pk,                    // → "guildId"
    {
        access_type: text,                 // → "accessType"
        kind: text [column: "type"],       // → "type", this field only
    }
}
```

`columns:` goes after `table:` (and `changed_from:`), before `pk:`, and takes `camelCase` or
`snake_case`. `column:` wins over `columns:`. The primary key follows `columns:`.

**Only the SQL changes.** `via:`, `meta:`, `#[form(fields = [...])]`, the forms, the rights and the
admin keep the name of the field (`access_type`). What is written in SQL takes the column's: the
migrations, the name built for an index, `Column::AccessType.as_str()`, the former name given to
`changed_from`, the columns written as text in `search_cond!(… or("accessType" …))`, and the keys
of a row read with `into_json()`.

Refused at compile time: any other value for `columns:`, an invalid column name (same rules as
`table:`), and two fields on the same column. A list field (`checkbox`, `multichoice`) has no
column: `column:` is refused on it, and its table keeps `owner_id` and `value`. `extend!{}` takes
neither.

> **On a table already migrated**, adding `columns:` or `column:` changes the names of the columns:
> give the former one with `changed_from`, otherwise `makemigrations` sees a column removed and a
> column added. `access_type: text [column: "accessType", changed_from: "access_type"]`.
> A primary key already migrated can't change its name: `makemigrations` refuses it.

### Renaming a column: `changed_from`

Renaming a field without this option produces a `DROP COLUMN` + `ADD COLUMN` → **data loss**.
The tool is non-interactive and cannot guess intent: you must state it explicitly.

```rust
// before:  job_title: text,
// after:
title: text [changed_from: "job_title"],
```

`makemigrations` then emits `ALTER TABLE … RENAME COLUMN job_title TO title` (supported by
PostgreSQL, MySQL and SQLite), with no data loss. The attribute is a migration-only
directive: it has no effect on the generated entity or form. Guard: if the old column still
exists in the snapshot (stale hint), no rename is emitted.

Works in both `model!{}` and `extend!{}`.

### Renaming a table or a list field: `changed_from`

The same word is used for tables. You write the **new** name, and `changed_from` says what the
table used to be called:

```rust
// before:  table: "shop",
// after:
model! {
    Shop,
    table: "bakery", changed_from: "shop",
    pk: id => i32,
    { ... }
}
```

`changed_from` goes right after `table:`, before `pk:`. `makemigrations` then generates a table
rename, with no data loss and without `--force`. Without it, changing `table:` amounts to dropping
the old table and creating another one: it is blocked without `--force`.

A list field (`checkbox`, `multichoice`) stores its values in a table named `<table>_<field>`.
It follows the rename of the model's table by itself. To rename the field itself, use the same
attribute as for a column:

```rust
// before:  genres: checkbox [enum(Genre)],
// after:
styles: checkbox [enum(Genre), changed_from: "genres"],
```

The other models have nothing to change: a `belongs_to` names the model's file, not its table.
What the migration does is detailed in
[Renaming a table](/docs/en/architecture/makemigrations).

The former name only takes letters, digits and `_`; an `eihwaz_*` table can't be renamed.

**The directive doesn't stay in your file.** Once the rename is applied by
`runique migration up`, Runique itself removes the `changed_from` from the model file (table,
column or list field, in `model!{}` as in `extend!{}`). Only the directive goes, with its comma;
the rest of the file isn't touched. If Runique can't remove it cleanly, it leaves the file as it
is and tells you: remove it by hand then.

---

## Enums

Declared in a separate `enums: { ... }` block, then referenced via `enum(EnumName)`.

> **An enum name is declared only once in the project.** Under PostgreSQL, a text enum is a type of the database, and there is only one per name: two models each declaring a `Status` enum would fight over the same type (unless they share it, see [Naming the type](#naming-the-type-of-an-enum)). `makemigrations` therefore stops, naming the enum and the models (`Status: orders, invoices`), whether the values are identical or not, with or without `--force`, and an `extend!{}` block counts as a model. Give each its own name: `OrderStatus`, `InvoiceStatus`. Several fields of one model may share its enum. An integer enum (`EnumName: i16 [...]`) is not a type of the database and is not concerned.

```rust
model! {
    Order,
    table: "orders",
    pk: id => i32,
    enums: {
        OrderStatus: [
            Pending    = ("pending",    "Pending"),
            InProgress = ("in_progress","In progress"),
            Delivered  = ("delivered",  "Delivered"),
            Cancelled  = ("cancelled",  "Cancelled"),
        ],
        Priority: i32 [Low = 0, Normal = 1, High = 2, Urgent = 9],
    },
    {
        status:   choice [enum(OrderStatus), required],
        priority: choice [enum(Priority), required],
    },
}
```

### Four variant forms: never confuse these

> **Watch out, common trap**: `:` and `=` do **not** do the same thing. A single symbol
> difference completely changes the behavior, with no compile error to warn you. Always check
> against this table, never guess by analogy.

| Syntax                                | Stored DB value        | Displayed label (`Display`)                        |
|-----------------------------------------|--------------------------|--------------------------------------------------------|
| `Variant`                               | `"Variant"` (the name)   | `"Variant"`, falls back to the DB value                 |
| `Variant: "Label"`                      | `"Variant"` (**unchanged**) | `"Label"`                                            |
| `Variant = "db_value"`                  | `"db_value"`              | `"db_value"`, falls back to the DB value, **not** `Variant` |
| `Variant = ("db_value", "Label")`       | `"db_value"`              | `"Label"`                                                |

Rule summary:
- `:` (colon) affects **only the display**: the stored value is always the variant name.
- `=` alone (no parentheses) affects **only the stored value**: display falls back to it, never to the variant name.
- `= (a, b)` sets both independently. It is the only form that lets a variant name, a DB value and a label all differ.

**The label is purely cosmetic.** It affects neither:
- the actual storage (`#[sea_orm(string_value = ...)]` / `#[sea_orm(num_value = ...)]` always use the DB value, never the label),
- nor parsing comparisons (`FromStr` compares against the DB value and the Rust variant name first; the label is only accepted as a fallback, and only when it differs from the other two).

Changing a label (`Published: "Published"` → `Published: "Live"`) therefore has **no** impact on stored data or on code comparing enum values.

> **The DB value is stored exactly as written.** No automatic transformation.

### Changing a value: `changed_from`

A value of a text enum is renamed, or merged into another, by saying on the value that stays what
it was before. Runique never guesses: a value that changes without `changed_from` is a value taken
out and a value added.

```rust
enums: {
    Genre: [
        Novel [changed_from: "Roman"],     // renamed: "Novel" is new
        Crime,
        Essay [changed_from: "Poetry"],    // merged: "Essay" was already there
    ],
},
```

| What `changed_from` names | The value it is on | What the migration does |
|---|---|---|
| a value the enum no longer has | new | **rename**: the rows follow, under PostgreSQL the type is renamed in place |
| a value the enum no longer has | already in the enum | **merge**: the rows of the former value are to take this one, then the former value goes |

The former value is written as it is stored (`= "…"` if it had one). After a variant of any form:
`Essay = ("essay", "Essay") [changed_from: "poetry"]`. Refused at compile time: a value the enum
still has, the same former value on two variants, and an integer enum (its numbers aren't
followed by the migrations). Once `runique migration up` has applied the enum's migration, the
directive is taken out of the model file (`[]` is left, and read as nothing).

**A value taken out that a column uses.** Without `changed_from`, `makemigrations` stops and
names the columns: Runique doesn't decide what becomes of their rows. `--force` doesn't lift
this refusal. The field's `default` isn't used for it: it only gives the value of rows inserted
later. A value no column uses goes without anything to declare. The `UPDATE` of the rows of a
merge isn't written yet: until then the file holds a warning that names the value the rows are
to take.

**An enum lives as long as a field uses it.** Declared in `enums:` without a field, it doesn't
exist in the database. When the last field that uses it goes (the field, or its whole model),
the enum goes with it: under PostgreSQL its type is dropped, and `runique migration up` takes its
snapshot out. Its values aren't kept anywhere: declared again later, it is created anew. Before
removing the last field of an enum, make sure its values are no longer needed.

**The `default` of an enum field** is always one of its stored values: `default: "Crime"`. Any
other text (`default: ""`, a variant name whose stored value differs) is refused at compile time.
A field that may hold no value is declared `nullable`, without a default.

### Naming the type of an enum

Under PostgreSQL, the type of an enum has its name in lower case: `OrderStatus` creates `orderstatus`.
`as "Name"`, optional, gives it another name, upper case included. A project can take over the types of
an existing database this way:

```rust
enums: {
    VerificationLevel as "VerificationLevel": [Low = "LOW", High = "HIGH"],
},
```

- The name follows the rules of a table name: letters, digits and `_`, 63 characters at most.
- MySQL and SQLite have no enum types: the name has no effect there.
- An integer enum has no type of its own: `as` is refused there at compile time.
- On an enum already migrated, adding `as` renames its type, without touching the rows.

**Sharing an enum between several models.** Models that give the same `as "Name"` and the same values, in
the same order, use the same type: it is created once, and dropped with the last field that uses it. Each
model keeps its own Rust enum. If the values differ, `makemigrations` stops, naming the enum and the
models: a value is added or renamed in all the models at once.

### Backing types

| Syntax                | DB storage                                        |
|-------------------------|------------------------------------------------------|
| `EnumName: [A, B]`      | Native `ENUM` (Postgres) or `VARCHAR` (MySQL/SQLite)  |
| `EnumName: i8 [...]`    | `TINYINT`, refused on Postgres                       |
| `EnumName: i16 [...]`   | `SMALLINT`                                            |
| `EnumName: i32 [...]`   | `INTEGER`                                             |
| `EnumName: i64 [...]`   | `BIGINT`                                              |

For an integer enum, `=` sets the stored number, and **every variant needs one** (`Low = 0` or
`Low = (0, "Low")`), within the type's range, with no duplicate. Otherwise it's a compile error:
two variants sharing a value would be read back as one another.

### Generated methods

| Method | Return | Description |
|--------|--------|-------------|
| `.to_string()` | `String` | Display label |
| `.db_value()` | `&'static str` / `i8` … `i64` | Exact DB value |
| `.form_value()` | `&'static str` | Value a form sends (stored value for a text enum, variant name for an integer enum) |
| `::from_str(s)` / `.parse()` | `Result<Self, ()>` | Parse from DB value, label, or variant name |
| `::iter()` | `impl Iterator<Item = Self>` | Iterate over all variants |

```rust
use sea_orm::Iterable;

let s = OrderStatus::Pending;
s.db_value()   // → "pending"
s.to_string()  // → "Pending"

// For a <select>
let options: Vec<(String, String)> = OrderStatus::iter()
    .map(|v| (v.db_value().to_string(), v.to_string()))
    .collect();

// Parse from a DB value
let status: Option<OrderStatus> = "pending".parse().ok();
```

**In Tera templates**, the comparison value must match **exactly** what is stored in the database (case-sensitive).

---

## File fields

```rust
model! {
    Article,
    table: "articles",
    pk: id => i32,
    {
        image:      image    [upload_to: "media/articles"],
        attachment: document [upload_to: "docs/"],
        upload:     file     [upload_to: "media/uploads"],
    },
}
```

| Type      | Allowed extensions                 | Form field                                |
|-----------|------------------------------------|-------------------------------------------|
| `image`   | `jpg jpeg png gif webp avif`       | `MediaField::image`, content checked     |
| `audio`   | `mp3 ogg oga wav m4a flac aac`     | `MediaField::audio`, content checked     |
| `video`   | `mp4 webm mov ogv`                 | `MediaField::video`, content checked     |
| `document`| `pdf doc docx txt odt`             | `FileField::document`                     |
| `file`    | no filter (except active extensions: `.svg`, `.html`, `.js`…) | `FileField::any`                          |

`upload_to:` is required for these five types. The path is relative to `MEDIA_ROOT`. See [Fields](/docs/en/formulaire/fields) for the content check.

---

## Relations

```rust
relations: {
    belongs_to: Course via course_id [cascade],                  // foreign key
    has_many: Comment via article_id as comments,                // the reverse of a belongs_to
    has_one: Profile via user_id as profile,
    many_to_many: Role through UserRole linked role_id,          // through a junction table
}
```

| Type           | DB constraint   | Description                   |
|----------------|-----------------|--------------------------------|
| `belongs_to`   | ✅ `FOREIGN KEY` + index | N-1 relation         |
| `has_many`     | ❌ code only     | 1-N relation, the reverse of a `belongs_to` of the target |
| `has_one`      | ❌ code only     | 1-1 relation, the reverse of a `belongs_to` of the target |
| `many_to_many` | ❌ code only     | N-N relation through a junction table declared separately |

Only `belongs_to` creates something in the database. The other three are query paths built on
`belongs_to` already declared: the target's for `has_many` and `has_one`, the junction table's
two for `many_to_many`.

### `belongs_to`: the foreign key

`belongs_to: target via column [on_delete, on_update] as "name"` is the **only** way to declare a foreign
key. It produces both the SQL constraint and the SeaORM relation:

- **`target`** is the module of the target entity (the file `target.rs` in `src/entities/`) or
  a framework table (`eihwaz_users`, …). The model's PascalCase name is accepted too: `Cour`
  becomes `cour`. The key references that model's **real table and real
  primary key**, whatever its name (`pk: code => i32` included). An unresolved target is a
  `makemigrations` error.
- **`column`** is a declared field of the model (preferably `Pk`, see above) or its primary key:
  `pk: guild_id => Pk` with `belongs_to: Guild via guild_id [cascade]` gives at most one row per
  `Guild`, under the same key. The key is then given when the row is created, and must exist
  in the target table: neither the database nor Runique makes one up, and an insert without it is
  an error. Forms and the admin ask for it when the row is created, then show it without letting it
  change.
- **Actions** in brackets: the first for `ON DELETE`, the second (optional) for `ON UPDATE`:
  `cascade`, `set_null`, `restrict`, `set_default`, `no_action`. The `ON DELETE` action is
  required: without it, a compile error. Without an `ON UPDATE` action, it is `no_action`. An unknown action is a
  compile error, and `set_null` requires a `nullable` column.
- **Index**: `makemigrations` creates an index `idx_<table>_<column>` on every `belongs_to`
  column, as Django does, unless the column is the primary key or its first field, already `unique` or leads an
  index declared in `meta`.
- **Name**: `as "name"`, optional, gives the constraint the written name, as is. Without it, it is
  called `<table>_<column>_<target table>_fkey`. It serves a database whose keys already have a
  name, or a built name over PostgreSQL's 63 characters. It follows the rule of index names: 1 to
  63 letters, digits or underscores, with no digit first. Adding it, changing it or removing it
  renames the key in the database; renaming a table leaves it alone.
- **Cycles**: two new tables referencing each other are handled. On SQLite, the key stays in the
  `CREATE TABLE`; on Postgres and MySQL, the one closing the cycle is added by an `ALTER TABLE`
  once the other table exists.

> Since 3.0, the former `fk(table.col, action)` field option no longer exists: it is a compile
> error pointing to `belongs_to`.

### `belongs_to` on several columns

When a row is only known by several columns together, the `belongs_to` names them in parentheses,
and `to (…)` gives the ones of the target:

```rust
// member.rs
model! {
    Member,
    table: "members",
    pk: id => Pk,
    {
        guild_id: text [required],
        user_id:  text [required],
    },
    meta: {
        unique_together: [(guild_id, user_id)],
    }
}

// battle.rs
relations: {
    belongs_to: Member via (guild_id, player_id) to (guild_id, user_id) [cascade],
}
```

Each column goes with the one of the same rank: `guild_id` refers to `guild_id` of `Member`,
`player_id` to `user_id`. The database gets a single foreign key.

- **2 to 12 columns**, as many on both sides, written by the name of their field. `to` is required
  here, and refused with a single column, which always refers to the primary key.
- **The columns of `to`** are the [primary key](#key-of-several-fields) of the target or one of its
  `unique_together`, in the same order. Otherwise `makemigrations` stops and says so. A table of the
  framework can't be the target.
- **Actions and name** are written as for one column. `set_null` empties them all: they must all be
  `nullable`. If one of them is empty, the row points to nothing.
- **The index and the default name** join the columns: `idx_battles_guild_id_player_id` and
  `battles_guild_id_player_id_members_fkey`.
- **In Rust**, so does the variant: `Relation::GuildIdPlayerId`. `find_related(member::Entity)` works
  as usual. `has_many` and `has_one` take a single column: they don't follow this relation the
  other way.
- **Two migrations** when both tables already exist: create the `unique_together` first, then the
  `belongs_to`. To remove them, the other way round. `makemigrations` refuses to do both at once.
- **Renaming a column it refers to**: the key follows, provided the `unique_together` has a name
  (`as "…"`). Without one, its index changes name with the column, and `makemigrations` refuses.

### `has_many` and `has_one`: the reverse of a `belongs_to`

`has_many: target via column as name` (and `has_one`, same form):

- **`column`** is the column of the target that points at this model: the one of its `belongs_to`.
- **`as name`** names the relation. `via` and `as` are both required.

```rust
// article.rs
relations: {
    has_many: Comment via article_id as comments,
}

// comment.rs
relations: {
    belongs_to: Article via article_id [cascade],
}
```

**Toward a framework table** (`eihwaz_users`, …), whose entity is written by hand in `runique`:
`has_many` and `has_one` generate the classic SeaORM relation (`has_many(entity)`, `has_one(entity)`), and the `via`
column is not checked.

### `many_to_many`: through a junction table

`many_to_many: target through junction linked column`:

- **`through junction`** is the junction table: an ordinary model, written by you, with a
  `belongs_to` toward each side. Like any model, its file is
  named after it (`user_role.rs`) and goes anywhere under `src/entities/`.
- **`linked column`** is the column of the junction that points at the target. It also names
  the path (see below).
- **`via column`** is the junction's column that leads back to this model. It is written only
  when the junction has more than one `belongs_to` toward this model, that is in a relation of a
  model toward itself. In every other case it is deduced, and writing it is refused.

```rust
// user_role.rs
model! {
    UserRole,
    table: "user_roles",
    pk: id => Pk,
    {
        user_id: Pk [required],
        role_id: Pk [required],
    },
    relations: {
        belongs_to: User via user_id [cascade],
        belongs_to: Role via role_id [cascade],
    },
    meta: { unique_together: [(user_id, role_id)] }
}

// user.rs
relations: {
    many_to_many: Role through UserRole linked role_id,
}
```

A model linked to itself (users following users) writes `via`:

```rust
// user.rs: the junction Follow has two belongs_to toward User
relations: {
    many_to_many: User through Follow via follower_id linked followed_id,
}
```

A `many_to_many` generates, in the model's module, one `Linked` type per path, under
`linked::<junction>::<Column>`, or `linked::<junction>::<via>::<Column>` when `via` is written:

```rust
let roles = user.find_linked(user::linked::user_role::RoleId).all(&db).await?;
let followed = user.find_linked(user::linked::follow::follower_id::FollowedId).all(&db).await?;
```

The name takes every word of the path: two different paths always get two different names. The
same path declared twice is refused.

### Names and `Related`

- Each `belongs_to`, `has_many` and `has_one` is a variant of the model's `Relation` enum:
  `belongs_to` is named after its column (`via author_id` → `Relation::AuthorId`), `has_many` and
  `has_one` after their `as` (`as comments` → `Relation::Comments`). Two relations that would give
  the same variant are refused. A `many_to_many` has no variant: it is reached by its `Linked`.
- `Related<Target>` is only generated for a target only one relation of the model goes to;
  `find_related(Target)` then works too, `many_to_many` included. For two relations toward the
  same target it couldn't tell which one to follow: go through the `Relation` variant or the
  `Linked`.
- A relation of a model toward itself never gets `Related`: `find_related` puts no alias on its
  joins, so the same table would appear twice in the query. `find_related(Entity)` toward itself
  is therefore refused at compile time. These relations go through a `Linked`, which
  `find_linked` joins under an alias: the one named after its path for a `many_to_many`, and for a
  `belongs_to`, a `has_many` or a `has_one`, `linked::<Variant>`, named after its variant in
  `Relation`:

  ```rust
  // belongs_to: Category via parent_id, has_many: Category via parent_id as children
  let parent = cat.find_linked(category::linked::ParentId).one(&db).await?;
  let children = cat.find_linked(category::linked::Children).all(&db).await?;
  // every category with its parent, in one query
  let pairs = category::Entity::find()
      .find_also_linked(category::linked::ParentId)
      .all(&db)
      .await?;
  ```

### Checked at compile time

The columns a relation takes from another model (`via` of `has_many` and `has_one`, `via` and
`linked` of `many_to_many`) must exist in that model and bear a `belongs_to` toward the right
model there. For `many_to_many`, `via` missing when it is needed, or written when it is not, stops
the compilation too. Each refusal comes with a message saying what to fix.

---

## List fields: `multichoice` and `checkbox`

A list field holds **several values of an enum**. `multichoice` is rendered as a
`<select multiple>`, `checkbox` as checkboxes; both are stored and used the same way.

```rust
model! {
    Book,
    table: "books",
    pk: id => Pk,
    enums: { Genre: [Novel, Crime, Youth = ("youth", "Youth")] },
    {
        title:  text [required],
        genres: checkbox [enum(Genre), required],   // required = at least one value
    }
}
```

- **Storage**: no column in `books`, and no `genres` field in the `Model`. The values live in a
  `books_genres` table created by `makemigrations`: `id`, `owner_id` (FK `ON DELETE CASCADE` to
  the owning row), `value` (the enum's column), a unique index `(owner_id, value)` and an index
  `(value, owner_id)` for filters.
- **Attributes**: the enum is mandatory; only `required`, `enum(...)`, `label` and `changed_from` are accepted
  (an empty list already says "none"). A list field can't be referenced in `meta` or by
  `belongs_to`, and isn't accepted in `extend!{}`. A name that would hide a SeaORM method (`get`,
  `set`, `delete`, `find_related`…) is refused.

### Reading and writing

```rust
let genres: Vec<Genre> = book.genres(&db).await?;          // in the order they were set
book.set_genres(&db, [Genre::Novel, Genre::Crime]).await?; // replaces, in a transaction, no duplicates
let by_book = book::Model::load_genres(&db, &books).await?; // a whole page: 1 query
```

### Filtering

```rust
search!(book::Entity => Genres has Genre::Novel)
search!(book::Entity => Genres has_any [Genre::Novel, Genre::Crime])
search!(book::Entity => Genres has_all [Genre::Novel, Genre::Crime])
search!(book::Entity => !Genres has Genre::Novel, Title icontains "night")

book::Entity::objects.filter(book::List::Genres.has(Genre::Novel))   // without search!
```

The filters are portable subqueries (Postgres, MySQL, SQLite) and are typed: passing a
value of another enum doesn't compile.

### Postgres: rows and lists in one query

With the `postgres` feature, `fetch_with` returns the rows of a query **with** their list, in a
single round trip (the query's filter and order are kept):

```rust
let page: Vec<(book::Model, Vec<Genre>)> =
    book::List::Genres.fetch_with(&db, book::Entity::find().limit(50)).await?;
```

On another engine it returns an error; use `load_genres` after reading the page.

### Forms and admin

**In the admin**, the field is shown (checkboxes or multiple select), saved with its row in the
same transaction, and pre-filled on the edit page. It follows the rights of its name, like a
column: shown when the account may read it, locked when it may not update it. The history
traces a changed list like a column, with its values before and after, and an admin's rights
grid offers the list fields after the columns.

One limit: `.form(|f| f.fields([...]))` only takes columns. A model declaring its fields that way
does not show its list fields.

**Outside the admin**, `save()` does not write the list: it lives in its own table, not in a
column. Write it from your view. In a form, the checked values are read with
`cleaned_enums::<Genre>("genres")`, then saved with `set_genres` (see "Reading and writing" above):

```rust
let genres = form.cleaned_enums::<Genre>("genres");
book.set_genres(&db, genres).await?;
```

---

## Meta

```rust
meta: {
    ordering: [-created_at, title],
    unique_together: [(slug, lang)],
    indexes: [(lang, sort_order)],
    verbose_name: "Article",
    verbose_name_plural: "Articles",
}
```

| Key                   | Syntax                | Effect                                      |
|-----------------------|-----------------------|-----------------------------------------------|
| `ordering`            | `[field, -field]`     | Default sort order, `-` = `DESC`              |
| `unique_together`     | `[(col1, col2)]`, `[(col1, col2) as "name"]` | Multi-column `UNIQUE` constraint |
| `indexes`             | `[(col1, col2)]`, `[(col1, col2) as "name"]` | Multi-column simple index |
| `verbose_name`        | `"string"`            | Singular name in the admin interface          |
| `verbose_name_plural` | `"string"`            | Plural name in the admin interface            |
| `owner`               | `field`               | Column of the row's owner: a `belongs_to` to `eihwaz_users` (checked at compile time). Opens the `can_update_own` / `can_delete_own` rights, and the admin imposes it on create |
| `label`               | `field`               | Column a row is named by in the admin history (its key otherwise) |
| `managed`             | `true` / `false`      | `false` pauses the table: `makemigrations` no longer generates or drops anything for it (true by default). See [Pausing a table](/docs/en/architecture/makemigrations) |

**Naming an index.** Without `as`, the name is built: `{table}_{columns}_uniq` or `idx_{table}_{columns}`. Over 63 characters, `makemigrations` refuses it: give a shorter one.

```rust
unique_together: [(group_id, source_message_id, relayed_channel_id) as "group_messages_origin_key"],
```

The name has 1 to 63 characters (letters, digits, underscores, no leading digit). Under PostgreSQL and SQLite it must be unique in the whole database (the schema, for PostgreSQL), not only in the table: two models giving the same name make `migration up` fail.

---

## `extend!{}`: extending framework tables

Adds columns to a Runique table and generates a complete SeaORM entity for that table.

`extend!{}` produces two things:

1. **SQL schema**: `makemigrations` detects the block and generates `ALTER TABLE ADD COLUMN` statements
2. **Full entity**: `Model`, `Column`, `Entity`, `Form`, `admin_from_form`, `admin_partial_update` covering **all** columns of the table (base columns + extended columns)

```rust
// src/entities/user_profile.rs
use runique::prelude::*;

extend! {
    table: "eihwaz_users",
    fields: {
        bio:         textarea [nullable],
        avatar:      image    [nullable, upload_to: "avatars/"],
        website:     url      [nullable],
        phone:       phone    [nullable],
        birth_date:  date     [nullable],
        is_verified: bool     [default: false],
    }
}
```

> `extend!{}` **always** requires the `fields:` keyword before the field block, unlike
> `model!{}` (direct anonymous block). These are two different macros with two different
> grammars; don't carry syntax from one over to the other.

Allowed tables: `eihwaz_users`, `eihwaz_groupes`. Any other name causes a compile-time error.

Fields in `extend!{}` use the same types, options and nullability rules as `model!` (including `changed_from`). Columns added to an existing table get a value for the rows already there: declare them `nullable` or with a `default`. No `relations:` block and no list field (`multichoice`/`checkbox`) inside `extend!{}`.

### Enums in `extend!{}`

`extend!{}` accepts an optional `enums: { ... }` block (between `table:` and `fields:`), identical to `model!`. A `choice [enum(EnumName)]` column generates the Rust enum type, the typed column and the populated `ChoiceField`:

```rust
extend! {
    table: "eihwaz_users",
    enums: {
        Seniority: [Junior="junior", Mid="mid", Senior="senior", Lead="lead"],
    },
    fields: {
        job_title: text [nullable],
        seniority: choice [enum(Seniority), nullable],
    }
}
```

`makemigrations` emits the column (on PostgreSQL, a `CREATE TYPE … AS ENUM`; elsewhere a native `VARCHAR`/`ENUM`).

### Full workflow

```bash
# 1. Declare the extension in src/entities/
# 2. Generate the migration
runique makemigrations

# 3. Apply
runique migration up

# 4. Register with ModelAdmin (src/admin.rs)
```

```rust
use runique::admin::ModelAdmin;
use crate::entities::user_profile;

fn accounts() -> ModelAdmin<user_profile::Entity> {
    use user_profile::Column::*;
    ModelAdmin::new()
        .title("User profiles")
        .list(|l| {
            l.display([Username, Bio, IsVerified])
        })
        .form(|f| f.fields([Bio, Avatar, Website, Phone, BirthDate, IsVerified]))
}

// In site(): site.accounts_users(accounts())
```

### What is generated

| Symbol | Description |
| ------ | ----------- |
| `Model` | Struct with all columns (base + extended) |
| `Column` | SeaORM column enum |
| `Entity` | Full `EntityTrait`, usable with `search!` |
| `Form` | The model's form (`{Table}ModelForm`) covering all columns |
| `admin_from_form` | Builds an `ActiveModel` from form data |
| `admin_partial_update` | Builds a partial `ActiveModel` for updates |

### Queries from views

The generated entity is a standard SeaORM `EntityTrait`, so `search!` works directly:

```rust
// All verified profiles
let profiles = search!(user_profile::Entity => IsVerified eq true).all(&db).await?;

// Multi-column search
let results = search!(user_profile::Entity => or(Username icontains q, Bio icontains q)).all(&db).await?;
```

### Relations targeting a framework table

An entity points to a framework table by its table name, in the usual `relations:` block of `model!{}`:

```rust
model! {
    Article,
    table: "articles",
    pk: id => Pk,
    { author_id: Pk [required] },
    relations: {
        belongs_to: eihwaz_users via author_id [cascade],
    }
}
```

---

## See also

| Section | Description |
| --- | --- |
| [Generation & ModelSchema](/docs/en/model/generation) | Generated code, `schema()`, `ModelSchema` |
| [Forms & concepts](/docs/en/model/forms) | `#[form(...)]`, model/form binding |

## Back to summary

- [Models](/docs/en/model)
