# Project status: 4.1 and 4.2

What remains for the next two versions. An item may move from one version to the other along the way, when they have to ship together. What comes next for the project is in the [roadmap](https://github.com/seb-alliot/runique/blob/main/docs/en/ROADMAP.md).

**Last update**: December 31, 2026

## 4.1: database infrastructure (in progress)

### Split into crates

The `runique` command decided the primary key type and the engine from its own features, the ones it had been installed with, while the project's `Cargo.toml` is what sets them. For `makemigrations` to follow the project, the command left `runique` for a crate of its own, which reads the project's features through cargo. What it shares with the framework left with it, so that it exists in one place only.

| Status | Step |
|:---:|---|
| ✓ | `runique-cli`: the `runique` command (`new`, `makemigrations`, `migration`, `create-superuser`, `test`) in its own crate, with its own version; it no longer depends on `runique`: installing it only builds the command and the database drivers (614 dependencies instead of 704), and a project's `runique` crate no longer carries what only the command needs (`clap`, `syn`, `dialoguer`…) |
| ✓ | The type of `Pk` and the superuser's key follow the project's feature (`big-pk`, `pk-uuid`), read from its `Cargo.toml`, not the installed command's |
| ✓ | `runique_atomic`: the all-or-nothing batch of files, its journal and its repair, shared by the framework and the command |
| ✓ | `runique_i18n`: the translation engine and the framework's messages, re-exported by `runique::translation` |
| ✓ | Tests of the three new crates run by the CI |
| ☐ | Installation pages updated at publication (`cargo install runique-cli`) |

### Internationalization

| Status | Step |
|:---:|---|
| ✓ | One folder per language, four folders in it (`framework`, `admin`, `cli`, `crates`), one file per subject; keys named `folder.subject.section.key`, each with its constant checked at compile time |
| ✓ | The project's translations in its `locales/` folder: subjects of its own, Runique's messages rewritten, a language Runique doesn't ship (`lang.json` description) |
| ✓ | Language of the site through `LANG` in the `.env` or `.with_lang("fr")` on the builder, which has the last word; `set_lang()` is no longer exposed to projects |
| ✓ | Each visitor's language from their browser (`.with_lang()`, `Accept-Language` header), error pages included |

### Time zone

| Status | Step |
|:---:|---|
| ✓ | The `.env`'s `TIME_ZONE` checked at start; the admin shows the dates of `timestamp_tz` columns at the site's hour; `{{ timezone }}` in templates |
| ☐ | Dates typed in forms read at the site's hour |

### makemigrations

| Status | Step |
|:---:|---|
| ✓ | Plan, validation, atomic commit or rollback |
| ✓ | Plain column rename (`changed_from`) |
| ✓ | Destructive operations asked table by table (a table refused is set aside for the run, the tables that depend on it follow), applied with `--force`, refused without a terminal: `DROP COLUMN`, type change, nullable to `NOT NULL`, reduced length or decimals, `DROP FK`, new `CASCADE` FK |
| ✓ | Length limit of index and foreign key names: refused beyond 63 characters, on every engine, for a name that is created or renamed; a key or an index that is dropped is never refused for its name |
| ✓ | Connection to the database before any computation: `makemigrations` stops with an error when it does not answer |
| ✓ | The `migration/` crate is required (written by `runique new` only); a `migration/` crate out of the workspace must ask `runique` for the engine of `.env` (a member builds with the app) |
| ✓ | One connection rule for the app and the commands: `DATABASE_URL` first, fallback on the `DB_*` keys when it is incomplete or doesn't answer; keys without `DB_ENGINE` refused; user and password of the keys encoded |
| ✓ | A database that doesn't match the project is refused: a migration recorded in the database and missing from `lib.rs` stops the command |
| ✓ | Snapshots checked before any computation: a snapshot that can't be read, or named otherwise than its table, stops the command |
| ✓ | Generated migration marked "pending". Never applied, it is computed again and replaced by the next `makemigrations`, or kept as it is when nothing changed. Not applied on this database yet, or applied but not finished, it stops the command, which names it and sends to `runique migration up`. A file of the folder that bears the name of a migration of the run is never overwritten |
| ✓ | Two parallel changes to the same table: refused, with the tables involved (each migration notes the one it starts from) |
| ✓ | Drop a table when its model disappears: asked first (or `--force`), `DROP TABLE IF EXISTS` in `up`, recreation in `down`, reverse FK order, enum types removed once no column uses them |
| ✓ | `managed: false` in a model's `meta`: `makemigrations` no longer generates or drops anything for its table, and recalls the paused tables at every run |
| ✓ | Table and list field rename (`changed_from`), with indexes, keys and list tables; the directive is removed from the model after `migration up` |
| ☐ | Destructive changes: state what they affect, relations included |
| ✓ | A column's type change, once agreed to or with `--force`: values converted on PostgreSQL (`USING`), column redefined on MySQL, table rebuilt on SQLite |
| ✓ | SQLite: table rebuilt when a column is modified, or a foreign key is added or removed, with its rows, its indexes and its keys |
| ✓ | SQLite: unique column removed, unique or `auto_now` column added to a table that holds rows, by the table rebuild |
| ✓ | Nullable to `NOT NULL`: the `NULL` rows take the default, otherwise the value asked on the console |
| ✓ | Required field added to a table that already holds rows: a choice on the console, give the value of the existing rows or set the table aside for the run |
| ✓ | Column both renamed and modified: the migration renames, then modifies, and the modification goes through the usual guard |
| ✓ | Detect a default value change |
| ✓ | `auto_now` or `auto_now_update` added to or removed from an existing column: the default written or removed in the database (under SQLite, with the table rebuild) |
| ✓ | `unique` removed from a column: the constraint removed in the database, on the three engines |
| ✓ | Column redefined: no second unique constraint on PostgreSQL and MySQL for a column already unique; its default is kept on MySQL (it is written with the column) |
| ☐ | Constraint names read from the database instead of assumed |
| ✓ | Enums: an enum name is declared only once in the project, or alike with `as "Name"`, otherwise `makemigrations` stops, naming the enum and the models |
| ✓ | Two tables whose names only differ by upper and lower case (`Post` and `post`) are refused: on Windows and macOS their migration files and their snapshots would be one and the same. An upper case alone is still accepted |
| ✓ | A migration that was applied is never written again: a `makemigrations` run in the same second, for the same table, writes a new migration instead of overwriting the previous one |
| ✓ | Enums: removed value handled, by a merge into a value that stays; without it, refused when a column uses the enum |
| ✓ | Removed `extend!{}` block: its columns are removed from the database (with `--force`), the framework's table stays |
| ✓ | Changed primary key (name or type): refused with the list of tables, until it is really migrated; the `Pk` alias follows the project's feature, read from its `Cargo.toml` |
| ✓ | In an ALTER migration, a column drop comes last: it is the one instruction that destroys data, and `down` starts by putting the column back |
| ✓ | Code laid out by object: for each object of a migration (table, column, key, index, primary key, enum type, enum value), an action (create, rename, modify, delete) and, for each one, what the comparison finds, its refusal, the text written and the run on the database; the generated text doesn't change |
| ✓ | One entry point for `makemigrations` and `migration up`, `down`, `status`: the project is read, checked and connected to once, the same way for all |
| ✓ | State of each migration read once (present in `lib.rs`, recorded in the database, marked "waiting"), instead of three separate readings |
| ✓ | `up` and `down` branches of a migration separated: `down` is `up` backwards, each instruction replaced by its inverse |
| ☐ | Steps of the command laid out in three sets (reading the project and connecting, comparing, writing the files); refusals returned as values and displayed in one place. Done: reading the project and connecting, then reading the models and the snapshots, where a refused run no longer writes anything on its way; this reading no longer stops at the first file it can't read: it notes what it could not read, and the refusal comes once everything is read. Also done: comparing, which returns each change on its own (a table created, a column renamed, a key removed…), and writing the files from these changes; the generated text does not change; then the writing, step by step (order of the files, building, validation, batch declared then written). Also done: the refusals of `makemigrations` returned as values, and what the command displays shown in one place, once it is over; the steps of `migration up`, and what it displays shown in the same place. Also done: the generic message of `migration up` and `migration down`, with the link to their errors folder. Also done: the steps of `migration down` on the database side. Left: its files (snapshots, `lib.rs`, migrations undone) |
| ✓ | A refused `makemigrations` writes the reason in `migration/src/errors/makemigrations/`, one file per table, enum or file involved; the console gives the link to the folder. The folder describes the last run only: a run without error empties it. It is out of git for a project created by `runique new`. `migration up` and `migration down` do the same in `errors/up/` and `errors/down/`, with a generic message that names the command; an `up` without error empties its folder |
| ✓ | Enums: a value renamed in an enum several columns use is written once, in the migration of the enum, with its places |
| ✓ | Enum values renamed or merged only by `[changed_from: "old"]` on the value that stays, never guessed from their order; a value taken out that a column uses is refused without it, `--force` or not; the `default` of an enum field must be one of its values; `changed_from` replaces `renamed_from` for tables, columns and list fields |
| ✓ | The rows of a merged enum value take the value that stays, on the three engines |
| ✓ | A change of a column's default value is migrated (`SET DEFAULT`; taken away: `SET DEFAULT NULL` under PostgreSQL, the redefined column under MySQL); a redefined enum column keeps the type of its enum |
| ✓ | Missing or unreadable migration file: `makemigrations`, `migration up` and `migration down` stop and name it, and the reason is written in their errors folder. Before, such a file counted as "unmarked", which could pass an unfinished migration off as finished |

### migration up and down

| Status | Step |
|:---:|---|
| ✓ | All-or-nothing `migration up` and `migration down` on PostgreSQL and SQLite: when a migration fails, none of that run stays applied or undone (one transaction around the run) |
| ☐ | All-or-nothing `migration up` and `migration down` on MySQL, by compensation |
| ✓ | Snapshots written when applied: `makemigrations` no longer writes any, `migration up` writes the one of each table it changed once the run succeeded and removes the "pending" mark |
| ✓ | `migration up` reads back from the database what it applied: only an applied migration loses its mark and gets its snapshots, migration by migration, in one batch of files; cut between the database and its files, it finishes them at the next run without replaying the migration; a migration recorded in the database and missing from `lib.rs` stops it before anything is launched; it rewrites the snapshots from before 3.0 (`makemigrations` no longer touches them); it shows the migrations it finished, or on failure those the database applied before the error |
| ✓ | `migration up`, `down` and `status` repair a batch of files cut short (power cut, killed process) before they start, instead of refusing |
| ☐ | Snapshots brought back by `migration down` |
| ☐ | Tables already in the database without being recorded: checked, then recorded without being recreated |
| ☐ | `migration down`: undoes the last migration, leaving nothing half done, and removes the generated migration; also removes a generated migration not applied yet. Done: the database goes back. Left: the files, and the compensation on MySQL |
| ✓ | `migration down` gives a value to the rows that no longer have one: a required column brought back, a column that becomes required again, a value added to an enum that leaves it. The column's default, otherwise the value is asked on the console before the database is touched; without an answer or a terminal, nothing is rolled back |
| ✓ | One `runique` command at a time on a project: each command waits for its double and for those that would get in its way (locks of `migration/.runique/`, let go when the command ends, even killed). Run together: `makemigrations` or `migration status` with `create-superuser` or `runique test`, and `create-superuser` with `runique test`. A refused run writes nothing, except this folder, created at the first run |

### Queries

| Status | Step |
|:---:|---|
| ✓ | `get_or_404` returns the handler's error: `let article = …get_or_404(…).await?;` is enough, 404 when the row doesn't exist, 500 when the lookup fails |
| ☐ | `get_or_create`: fetch a row from conditions, or create it with default values |
| ☐ | `update_or_create`: update a row from conditions, or create it |
| ☐ | `exists()` and `last()` |

### Forms

| Status | Step |
|:---:|---|
| ✓ | `CaptchaField`: a puzzle to solve before sending (slide, drop or turn), enabled by `.with_captcha()` and checked by the server |
| ✓ | The project's own images for the puzzles: `.with_captcha_images("folder")` |
| ☐ | Captcha for people who can't see the image: final version. Done: a sound with beeps to count |

### Limiters

| Status | Step |
|:---:|---|
| ☐ | Cap on the number of keys held in memory by `RateLimiter` and `LoginGuard` |
| ☐ | Tiered lockout: a duration that grows at each repeat (5 min, 15 min, 1 h by default), each tier configurable (`lockout_secs` deprecated, removed in 5.0) |

## 4.2: relations

| Status | Step |
|:---:|---|
| ☐ | Relations named the way Django does: each relation has its own name, its column for `belongs_to`, its mandatory `as` for `has_many` and `has_one`, the path `linked::<junction>::[<via>::]<Column>` for `many_to_many`; several relations toward one model are accepted. `via` is mandatory on `has_many` and `has_one`; `many_to_many` declares its junction and its column toward the target (`through … linked …`), and its column toward this model (`via`) only when the junction has several, which allows a many-to-many toward the model itself. The columns taken from another model are checked at compile time: they must exist and be a `belongs_to` toward the right model. Done: the code. Left: the tests and the documentation |
| ☐ | Automatic creation and removal of many-to-many relation tables (DSL, migrations, macro) |
| ☐ | Honour `cascade`, `restrict` and `set_null` on those tables |
| ☐ | Loading relations in one query, for many-to-many |
| ☐ | Many-to-many access methods on the model |
| ☐ | `search!`: AND groups inside OR, negation of a condition or a group |

### Admin: many-to-many

| Status | Step |
|:---:|---|
| ☐ | Value selection in the form |
| ☐ | Display and filter in the list |
| ☐ | Links saved in the row's transaction, through the rights gate, recorded in the history |
