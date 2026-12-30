"""Ce que la liste des cas ne couvre pas : un projet par groupe de changements.

Chaque changement fait l'aller, le retour, puis l'aller de nouveau. Un
changement en échec est défait : les suivants repartent de l'état d'avant.
"""
import re
import subprocess
import time

import terminal
from project import Project

WRITTEN = "prêt(s) à migrer"
UP_DONE = "Migration terminée."
DOWN_DONE = "Retour arrière terminé."
NOTHING = "Aucun changement détecté"

FIRST_WORDS = {
    "en": "No changes detected",
    "fr": NOTHING,
    "de": "Keine Änderungen erkannt",
    "es": "No se detectaron cambios",
    "it": "Nessuna modifica rilevata",
    "pt": "Nenhuma alteração detectada",
    "ja": "変更は検出されませんでした",
    "zh": "未检测到变更",
    "ru": "Изменений не обнаружено",
}

BY_HAND = """use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("by_hand"))
                    .col(ColumnDef::new(Alias::new("id")).integer().primary_key())
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Alias::new("by_hand")).to_owned())
            .await
    }
}
"""


def model(name, table, fields, pk="id => Pk", enums="", relations="", meta="", was=""):
    """Le texte d'un `model!`."""
    parts = [name, f'table: "{table}"' + (f', changed_from: "{was}"' if was else ""), f"pk: {pk}"]
    if enums:
        parts.append(f"enums: {{ {enums} }}")
    parts.append("{\n" + "".join(f"        {field},\n" for field in fields) + "    }")
    if relations:
        parts.append(f"relations: {{ {relations} }}")
    if meta:
        parts.append(f"meta: {{ {meta} }}")
    return "model! {\n    " + ",\n    ".join(parts) + "\n}"


def extension(fields, enums=""):
    """Le texte d'un `extend!` sur la table des comptes."""
    enums = f"    enums: {{ {enums} }},\n" if enums else ""
    lines = "".join(f"        {field},\n" for field in fields)
    return f'extend! {{\n    table: "eihwaz_users",\n{enums}    fields: {{\n{lines}    }}\n}}'


def accept(question, _shown):
    """Accepte les changements destructifs ; toute autre question arrête."""
    return terminal.UP + terminal.ENTER if "Les appliquer" in question else terminal.CTRL_C


GROUPS = {
    "columns": ("column_types", "conversions", "defaults"),
    "relations": ("relations", "extended_accounts", "paused_tables"),
    "renames": ("composite_keys", "renamed_target", "several_batches", "written_by_hand"),
    "refusals": ("refusals", "missing_folders", "languages"),
    "questions": ("questions", "back_with_a_value", "refused_by_the_rows", "withdrawn"),
}
AT_THE_END = ("everything_undone", "compiled_application")


def play(engine, group, keep):
    project = Project(engine, group)
    try:
        changes = Changes(project)
        if changes.start():
            for theme in GROUPS[group] + AT_THE_END:
                getattr(changes, theme)()
    finally:
        project.close(keep or bool(project.failures))
    return [project]


class Changes:
    def __init__(self, project):
        self.project = project
        self.engine = project.engine
        self.true = "true" if self.engine == "postgres" else "1"
        # Les modèles en place, sans leurs changed_from.
        self.current = {"seed": model("Seed", "seeds", ["a: text [nullable]"])}

    # Un changement

    def start(self):
        """Une première migration, qui crée aussi les tables du framework."""
        project = self.project
        project.set_models(self.current)
        done = project.run("makemigrations", why="première table", says=[WRITTEN]) and project.run(
            "migration", "up", why="première table", says=[UP_DONE]
        )
        if done:
            project.check_applied("première table")
        return done

    def change(self, why, models, settled=None, asks=False, rows=(), after=(), before=()):
        """L'aller, le retour et l'aller de nouveau de `models`.

        `models` complète ou remplace les modèles en place (None en retire un).
        `settled` : les mêmes une fois migrés, quand ils portent changed_from.
        `asks` : makemigrations pose sa question au lieu de recevoir --force.
        `rows` : lignes écrites après le premier aller. `after`, `before` : ce
        que rendent des requêtes après l'aller, après le retour.
        """
        project = self.project
        structure, files = project.database.structure(), project.migration_files()
        names = project.migration_names()
        project.set_models(self._with(models))
        edited = project.models()

        if asks:
            written = project.run("makemigrations", why=why, answer=accept, says=[WRITTEN])
        else:
            written = project.run("makemigrations", "--force", why=why, says=[WRITTEN])
        if not written:
            return self._give_up(why, files)
        count = str(len(project.migration_names()) - len(names))
        pending = project.migration_files()
        project.run("makemigrations", "--force", why=f"{why}, relancé avant up", says=["inchangée(s)"])
        project.check_migration_files(pending, f"{why}, relancé avant up")

        if not project.run("migration", "up", why=why, says=[UP_DONE]):
            project.check_structure(structure, f"{why}, up en échec")
            return self._give_up(why, files)
        project.check_applied(why)
        project.check_no_trailing_blank(why)
        changed = project.database.structure()
        for request in rows:
            project.sql(request)
        project.check_rows(why, after)
        project.run("makemigrations", why=f"{why}, une fois appliqué", says=[NOTHING])

        if not project.run("migration", "down", "-n", count, why=f"{why}, retour", says=[DOWN_DONE]):
            raise RuntimeError(f"{why} : retour impossible, la suite n'aurait plus de sens")
        project.check_structure(structure, f"{why}, retour")
        project.check_migration_files(files, f"{why}, retour")
        project.check_models(edited, f"{why}, retour")
        project.check_applied(f"{why}, retour")
        project.check_rows(f"{why}, retour", before)

        project.run("makemigrations", "--force", why=f"{why}, de nouveau", says=[WRITTEN])
        project.run("migration", "up", why=f"{why}, de nouveau", says=[UP_DONE])
        project.check_structure(changed, f"{why}, de nouveau")
        project.check_applied(f"{why}, de nouveau")
        self.current = self._with(settled or models)
        return True

    def _with(self, models):
        merged = {**self.current, **models}
        return {path: text for path, text in merged.items() if text}

    def _give_up(self, why, files):
        """Remet les modèles : makemigrations retire alors ce qui attendait."""
        project = self.project
        project.set_models(self.current)
        if project.migration_files() != files:
            project.run("makemigrations", "--force", why=f"{why}, abandonné")
            project.check_migration_files(files, f"{why}, abandonné")
        return False

    def apply(self, why, models):
        """Un aller simple."""
        self.current = self._with(models)
        self.project.set_models(self.current)
        self.project.run("makemigrations", "--force", why=why, says=[WRITTEN])
        done = self.project.run("migration", "up", why=why, says=[UP_DONE])
        self.project.check_applied(why)
        return done

    # Les colonnes

    def column_types(self):
        fields = [
            "f_text: text [nullable, max_length: 80]", "f_char: char [nullable]",
            "f_email: email [nullable]", "f_phone: phone [nullable]", "f_url: url [nullable]",
            "f_color: color [nullable]", "f_slug: slug [nullable]", "f_pass: password [nullable]",
            "f_area: textarea [nullable]", "f_plain: plaintext [nullable]",
            "f_rich: richtext [nullable]", "f_ip: ip [nullable]", "f_int: int [nullable]",
            "f_big: bigint [nullable]", "f_i16: i16 [nullable]", "f_float: float [nullable]",
            "f_f32: f32 [nullable]", "f_pct: percent [nullable]",
            "f_dec: decimal [max_digits: 8, decimal_places: 2, nullable]",
            "f_bool: bool [nullable]", "f_date: date [nullable]", "f_time: time [nullable]",
            "f_dt: datetime [nullable]", "f_ts: timestamp_tz [nullable]", "f_uuid: uuid [nullable]",
            "f_json: json [nullable]", "f_bin: binary [nullable]",
            "f_vbin: var_binary [nullable, max_length: 40]", "f_blob: blob [nullable]",
            'f_img: image [nullable, upload_to: "img/"]',
            'f_doc: document [nullable, upload_to: "doc/"]',
        ]
        if self.engine == "postgres":
            fields += ["f_atext: array(text) [nullable]", "f_ai: array(i32) [nullable]",
                       "f_ats: array(timestamp) [nullable]"]
        else:
            fields.append("f_i8: i8 [nullable]")
        if self.engine == "mysql":
            fields.append("f_u32: u32 [nullable]")
        whole = {"all_field": model("AllField", "all_fields", fields)}
        self.change("tous les types", whole)
        self.project.sql(
            "INSERT INTO all_fields (f_text, f_int, f_dec, f_bool, f_date) "
            f"VALUES ('l''été', 12, 3.50, {self.true}, '2026-01-02')"
        )
        kept = [("SELECT f_text FROM all_fields", ["l'été"])]
        self.change("colonnes retirées", {"all_field": model("AllField", "all_fields", fields[:1])},
                    asks=True, after=kept, before=kept)
        self.change("colonnes ajoutées", whole, after=kept, before=kept)

    def conversions(self):
        was = [
            "n: int [nullable]", "b: bigint [nullable]", "f: float [nullable]",
            "t: text [nullable, max_length: 40]", "a: textarea [nullable]", "d: date [nullable]",
            "dt: datetime [nullable]", "o: bool [nullable]",
            "dc: decimal [max_digits: 8, decimal_places: 2, nullable]", "u: uuid [nullable]",
            "j: json [nullable]", "s: i16 [nullable]",
        ]
        now = [
            "n: bigint [nullable]", "b: text [nullable]",
            "f: decimal [max_digits: 10, decimal_places: 3, nullable]", "t: int [nullable]",
            "a: text [nullable, max_length: 60]", "d: datetime [nullable]", "dt: date [nullable]",
            "o: bool [nullable, default: true]", "dc: float [nullable]", "u: uuid [nullable]",
            "j: json [nullable]", "s: int [nullable]",
        ]
        self.change("table à convertir", {"conv": model("Conv", "convs", was)})
        self.project.sql(
            "INSERT INTO convs (n, b, f, t, a, d, dt, o, dc, s) VALUES (7, 70, 1.5, '42', 'long', "
            f"'2026-01-02', '2026-01-02 03:04:05', {self.true}, 3.25, 3)"
        )
        kept = [(f"SELECT {column} FROM convs", [value]) for column, value in
                (("n", "7"), ("b", "70"), ("t", "42"), ("a", "long"), ("s", "3"))]
        self.change("types convertis", {"conv": model("Conv", "convs", now)},
                    asks=True, after=kept, before=kept)

    def defaults(self):
        key = "k: text [nullable]"
        given = {
            "n: int": ("5", "5"), "z: bigint": ("-3", "-3"), "f: float": ("1.5", "1.5"),
            "t: text": ('"l\'été"', "l'été"), "a: textarea": ('"long"', "long"),
            "o: bool": ("true", None), "q: text": (r'"a\"b"', 'a"b'),
        }
        amount = "dc: decimal [max_digits: 6, decimal_places: 2, {}]"
        with_defaults = [f"{field} [default: {rust}]" for field, (rust, _) in given.items()]
        required = [f"{field} [required]" for field in given]
        self.change("table sans défaut", {"dflt": model("Dflt", "dflts", [key])})
        self.project.sql("INSERT INTO dflts (k) VALUES ('x')")
        filled = [(f"SELECT {field.split(':')[0]} FROM dflts", [row])
                  for field, (_, row) in given.items() if row]
        self.change("défauts ajoutés", {"dflt": model(
            "Dflt", "dflts", [key, *with_defaults, amount.format("default: 2.5")])}, after=filled)
        self.change("défauts retirés", {"dflt": model(
            "Dflt", "dflts", [key, *required, amount.format("required")])}, after=filled, before=filled)

    # Les relations

    def relations(self):
        project = self.project

        def book(action):
            presence = "nullable" if action == "set_null" else "required"
            return model("Book", "books",
                         ["title: text [required, max_length: 60]", f"author_id: Pk [{presence}]"],
                         relations=f"belongs_to: Author via author_id [{action}]")

        author = model("Author", "authors", ["name: text [required, max_length: 60]",
                                             "code: text [unique, nullable, max_length: 20]"])
        self.change("modèles en sous-dossiers", {"people/author": author, "shop/book": book("cascade")})
        declared = (project.entities / "mod.rs").read_text()
        project.check('#[path = "shop/book.rs"]' in declared, "mod.rs déclare les sous-dossiers")
        project.sql("INSERT INTO authors (name) VALUES ('Hugo')")
        project.sql("INSERT INTO books (title, author_id) SELECT 'Un', id FROM authors")
        kept = [("SELECT title FROM books", ["Un"])]
        for action in ("restrict", "set_null", "no_action", "cascade, cascade"):
            self.change(f"clé étrangère [{action}]", {"shop/book": book(action)}, after=kept, before=kept)
        self.current["book"] = self.current.pop("shop/book")
        project.set_models(self.current)
        project.run("makemigrations", why="fichier de modèle déplacé", says=[NOTHING])

    def composite_keys(self):
        self.change("clés composées, liste, enum entier", {
            "site": self._site("Site", "sites", "Red"),
            "visit": model(
                "Visit", "visits",
                ["country: text [required, max_length: 10]", "num: int [required]",
                 "user_id: Pk [nullable]", "parent_id: Pk [nullable]"],
                relations="belongs_to: Site via (country, num) to (country, num) [cascade], "
                          "belongs_to: eihwaz_users via user_id [set_null], "
                          'belongs_to: Visit via parent_id [set_null] as "visit_parent"'),
            "pair": self._pair("v: text [nullable]"),
        })
        for request in (
            "INSERT INTO sites (country, num, mood) VALUES ('fr', 1, 2)",
            "INSERT INTO sites_tags (owner_id, value) SELECT id, 'Red' FROM sites",
            "INSERT INTO sites_tags (owner_id, value) SELECT id, 'Blue' FROM sites",
            "INSERT INTO visits (country, num) VALUES ('fr', 1)",
            "INSERT INTO pairs (a, b, v) VALUES (1, 2, 'x')",
        ):
            self.project.sql(request)

    def _site(self, name, table, red, was="", tags="tags", more=("", "")):
        return model(
            name, table,
            ["country: text [required, max_length: 10]", "num: int [required]",
             "mood: choice [enum(Mood), required]",
             f'{tags}: checkbox [enum(Tag)' + (', changed_from: "tags"]' if was else "]")],
            enums=f"Mood: i16 [Sad = 1, Glad = 2{more[0]}], Tag: [{red}, Blue, Green{more[1]}]",
            meta='unique_together: [(country, num)], indexes: [(num) as "sites_by_num"]', was=was)

    def _pair(self, *fields, pk="(a, b)"):
        return model("Pair", "pairs", ["a: int [required]", "b: int [required]", *fields], pk=pk)

    def renamed_target(self):
        """La table visée par une clé composée change de nom avec sa liste."""
        def values(table):
            column = "value" if self.engine == "sqlite" else "concat(value, '')"
            return f"SELECT {column} FROM {table} ORDER BY 1"

        more = (", Wild = 3", ", Black")
        self.change(
            "table visée et liste renommées",
            {"site": self._site("Site", "places", 'Rouge [changed_from: "Red"]', "sites", "labels", more)},
            settled={"site": self._site("Site", "places", "Rouge", "", "labels", more)},
            asks=True,
            after=[(values("places_labels"), ["Blue", "Rouge"]), ("SELECT num FROM visits", ["1"])],
            before=[(values("sites_tags"), ["Blue", "Red"]), ("SELECT num FROM visits", ["1"])],
        )

    # La table des comptes, les tables en pause

    def extended_accounts(self):
        rank = 'rank: choice [enum(Rank), default: "Low", required]'
        self.change("extend! ajouté", {"profile": extension(
            ["bio: textarea [nullable]", "phone: phone [nullable]", "level: int [default: 1]"])})
        changed = ["phone: text [nullable, max_length: 40]", "level: bigint [default: 2]", rank]
        self.change(
            "extend! modifié",
            {"profile": extension(['about: textarea [nullable, changed_from: "bio"]', *changed], "Rank: [Low, High]")},
            settled={"profile": extension(["about: textarea [nullable]", *changed], "Rank: [Low, High]")},
            asks=True)
        reduced = ["about: textarea [nullable]", rank]
        self.change(
            "extend! réduit, valeurs changées",
            {"profile": extension(reduced, 'Rank: [Low, Top [changed_from: "High"], Mid]')},
            settled={"profile": extension(reduced, "Rank: [Low, Top, Mid]")}, asks=True)
        self.change("extend! retiré", {"profile": None}, asks=True)

    def paused_tables(self):
        project = self.project
        paused = "managed: false"
        project.set_models(self._with({"ghost": model("Ghost", "ghosts", ["a: text [nullable]"], meta=paused)}))
        project.run("makemigrations", why="table jamais créée en pause", says=["Tables en pause", "ghosts"])
        self.change("table reprise", {"ghost": model("Ghost", "ghosts", ["a: text [nullable]"])})
        files = project.migration_files()
        project.set_models(self._with({"ghost": model(
            "Ghost", "ghosts", ["a: text [nullable]", "b: int [nullable]"], meta=paused)}))
        project.run("makemigrations", "--force", why="table créée en pause", says=["ghosts"], silent_on=[WRITTEN])
        project.check_migration_files(files, "table créée en pause")
        project.set_models(self.current)

    # Plusieurs migrations

    def several_batches(self):
        project = self.project
        first = dict(self.current)
        states = [(project.migration_files(), project.database.structure())]
        self.apply("premier lot", {"pair": self._pair("v: text [nullable]", "w: text [nullable]")})
        states.append((project.migration_files(), project.database.structure()))
        # Le nom d'une migration porte la seconde.
        time.sleep(1.1)
        self.apply("second lot", {"pair": self._pair(
            "v: text [nullable]", 'x: text [nullable, changed_from: "w"]')})
        for why, (files, structure) in zip(("second lot", "premier lot"), reversed(states)):
            project.run("migration", "down", why=f"{why}, retour", says=[DOWN_DONE])
            project.check_migration_files(files, f"{why}, retour")
            project.check_structure(structure, f"{why}, retour")
            project.check_applied(f"{why}, retour")
        project.check('changed_from: "w"' in project.models()["pair"], "second lot, retour : changed_from remis")
        project.run("migration", "down", "-n", "0", why="aucune migration à défaire")
        project.check_migration_files(states[0][0], "aucune migration à défaire")
        project.check_structure(states[0][1], "aucune migration à défaire")
        self.current = first
        project.set_models(first)
        project.run("makemigrations", "--force", why="lots défaits", says=[NOTHING])

    def written_by_hand(self):
        project = self.project
        name = "m29990101_000000_by_hand"
        file, library = project.migrations / f"{name}.rs", project.migrations / "lib.rs"
        original = library.read_text()
        file.write_text(BY_HAND)
        text = original.replace("\npub struct Migrator;", f"mod {name};\n\npub struct Migrator;", 1)
        end = text.rindex("        ]")
        library.write_text(f"{text[:end]}            Box::new({name}::Migration),\n{text[end:]}")
        files = project.migration_files()
        project.run("migration", "up", why="écrite à la main", says=[UP_DONE])
        project.check_applied("écrite à la main")
        project.run("migration", "down", why="écrite à la main", says=["écrite(s) à la main", name])
        project.check_migration_files(files, "écrite à la main, retour")
        project.run("migration", "up", why="écrite à la main, de nouveau", says=[UP_DONE])
        project.run("migration", "status", why="écrite à la main", says=[name], silent_on=["Pending"])
        project.run("migration", "down", why="écrite à la main, à la fin")
        file.unlink()
        library.write_text(original)
        project.run("makemigrations", why="écrite à la main, retirée", says=[NOTHING])
        project.check_applied("écrite à la main, retirée")

    # Ce que la commande refuse

    def refusals(self):
        self.apply("tables des refus", {
            "book": model("Book", "books", ["title: text [nullable]"]),
            "ghost": model("Ghost", "ghosts", ["a: text [nullable]"]),
            "pair": self._pair("v: text [nullable]"),
            "site": self._site("Site", "sites", "Red"),
        })
        def one(name, table, *fields, **more):
            return {name.lower(): model(name, table, fields or ["a: text [nullable]"], **more)}

        same = {"enums": "Same: [A, B]"}
        ghost = {"was": "ghosts"}
        site = self.current["site"]
        cases = [
            ("deux modèles d'une table", one("Dup", "books"), ["books"]),
            ("tables à la casse près", one("Case", "Books"), ["majuscules"]),
            ("enum déclaré deux fois",
             {**one("One", "ones", "a: choice [enum(Same), nullable]", **same),
              **one("Two", "twos", "a: choice [enum(Same), nullable]", **same)},
             ["déclarés par plusieurs modèles"]),
            ("clé primaire changée", {"pair": self._pair("v: text [required]", pk="(a, b, v)")}, ["clé primaire"]),
            ("deux colonnes issues d'une",
             {"pair": self._pair('x: text [nullable, changed_from: "v"]', 'y: text [nullable, changed_from: "v"]')},
             ["se disent renommés depuis"]),
            ("deux tables issues d'une",
             {"ghost": None, **one("Ghosta", "ghostas", **ghost), **one("Ghostb", "ghostbs", **ghost)},
             ["Deux tables se disent renommées"]),
            ("valeur d'enum retirée", {"site": site.replace(", Green", "")}, ["Green", "changed_from"]),
            ("cible inconnue",
             one("Far", "fars", "x_id: Pk [nullable]", relations="belongs_to: Nowhere via x_id [cascade]"),
             ["aucun modèle"]),
            ("nom trop long",
             one("Long", "l" * 40, "c" * 40 + ": text [nullable]", meta=f"indexes: [({'c' * 40})]"),
             ["trop longs"]),
            ("deux fichiers du même nom",
             {"shop/ghost": model("Ghost2", "ghost2s", ["a: text [nullable]"])}, ["portent le même nom"]),
            ("modèle illisible", {"bad": 'model! { Bad, table: "bads", pk: id => Pk, { a: txt [nullable] } }'},
             ["invalide dans", "bad.rs"]),
            ("renamed_from", one("Old", "olds", 'a: text [renamed_from: "b"]'), ["changed_from"]),
            ("deux modèles par fichier",
             {"both": "\n".join([*one("Lefty", "lefts").values(), *one("Righty", "rights").values()])},
             ["un modèle par fichier"]),
        ]
        if self.engine != "postgres":
            cases += [
                ("index using", one("Srch", "srchs", meta='indexes: [(a) using icontains as "s_a"]'), ["PostgreSQL"]),
                ("tableau", one("Arr", "arrs", "a: array(text) [nullable]"), ["PostgreSQL"]),
                ("extension", one("Exn", "exns", meta='extensions: ["unaccent"]'), ["PostgreSQL"]),
            ]
        if self.engine == "mysql":
            cases += [
                ("texte long unique", one("Lng", "lngs", "a: textarea [unique]"), ["index"]),
                ("index partiel", one("Prt", "prts", meta='indexes: [(a) where (a isnull) as "p_a"]'), ["where"]),
            ]
        project = self.project
        files = project.migration_files()
        for why, models, says in cases:
            project.set_models(self._with(models))
            project.run("makemigrations", "--force", why=f"refus, {why}", code=1, says=says)
            project.check_migration_files(files, f"refus, {why}")
        project.set_models(self.current)
        project.run("makemigrations", why="après les refus", says=[NOTHING])

    # Les questions

    def _asks(self, *fields, **more):
        return {"ask": model("Ask", "asks", ["a: text [nullable]", *fields, "z: text [nullable]"], **more)}

    def questions(self):
        project = self.project
        self.apply("tables des questions",
                   {**self._asks(), "calm": model("Calm", "calms", ["a: text [nullable]"])})
        project.sql("INSERT INTO asks (a) VALUES ('x')")
        names = project.migration_names()
        self.current = self._with({
            **self._asks("n: int [required]"),
            "calm": model("Calm", "calms", ["a: text [nullable]", "b: text [nullable]"]),
        })
        project.set_models(self.current)
        project.run("makemigrations", why="table laissée de côté", says=["Mises en pause", "asks", "1 fichier(s)"],
                    answer=lambda question, shown: terminal.DOWN + terminal.ENTER)
        written = [name for name in project.migration_names() if name not in names]
        project.check(len(written) == 1 and "calms" in written[0], f"table laissée de côté : fichiers {written}")

        typed = []

        def wrong_then_right(question, shown):
            if "Valeur de" not in question:
                return terminal.ENTER
            if not typed:
                typed.append("abc")
                return b"abc" + terminal.ENTER
            if len(typed) == 1 and "ne convient pas" in shown:
                typed.append("9")
                return terminal.BACKSPACE * 3 + b"9" + terminal.ENTER
            return None

        project.run("makemigrations", why="valeur tapée", answer=wrong_then_right,
                    says=["ne convient pas", "2 fichier(s)"])
        project.run("migration", "up", why="valeur tapée", says=[UP_DONE])
        project.check_rows("valeur tapée", [("SELECT n FROM asks", ["9"])])

    def back_with_a_value(self):
        project = self.project
        required = dict(self.current)
        self.apply("colonne devenue facultative", self._asks("n: int [nullable]"))
        project.sql("INSERT INTO asks (a) VALUES ('y')")
        structure, files = project.database.structure(), project.migration_files()
        project.run("migration", "down", why="retour sans terminal", code=1, says=["Des lignes ont besoin"])
        project.run("migration", "down", why="retour arrêté", code=1, says=["Rien n'a été annulé"],
                    answer=lambda question, shown: terminal.DOWN + terminal.ENTER)
        project.check_structure(structure, "retour arrêté")
        project.check_migration_files(files, "retour arrêté")
        project.run("migration", "down", why="retour avec une valeur", answer=type_four, says=[DOWN_DONE])
        project.check_rows("retour avec une valeur", [("SELECT n FROM asks ORDER BY id", ["9", "4"])])
        self.current = required

    def refused_by_the_rows(self):
        project = self.project
        project.sql("UPDATE asks SET a = 'same'")
        structure = project.database.structure()
        self.current = self._with(self._asks("m: text [nullable]", "n: int [required]", meta="unique_together: [(a)]"))
        project.set_models(self.current)
        project.run("makemigrations", "--force", why="lignes en double", says=[WRITTEN])
        files, models = project.migration_files(), project.models()
        undone = ["Runique a défait ceux de cette migration"] if self.engine == "mysql" else []
        project.run("migration", "up", why="lignes en double", code=1, says=["a échoué sur", *undone])
        project.check_structure(structure, "lignes en double")
        project.check_migration_files(files, "lignes en double")
        project.check(project.models() == models, "lignes en double : modèles inchangés")
        project.sql("UPDATE asks SET a = 'other' WHERE n = 4")
        project.run("migration", "up", why="lignes corrigées", says=[UP_DONE])
        project.check_applied("lignes corrigées")

    def withdrawn(self):
        project = self.project
        files = project.migration_files()
        project.set_models(self._with({"late": model("Late", "lates", ["a: text [nullable]"])}))
        project.run("makemigrations", why="table en attente", says=["1 fichier(s)"])
        project.set_models(self.current)
        project.run("makemigrations", why="modèle remis", says=["retirée(s)"])
        project.check_migration_files(files, "modèle remis")

    # Pour finir

    def everything_undone(self):
        project = self.project
        structure = project.database.structure()
        count = str(len(project.migration_names()))
        project.run("migration", "down", "-n", count, why="tout défaire", answer=type_four, says=[DOWN_DONE])
        left = [path for path in project.migration_files() if path.startswith(("m2", "snapshots/tables/"))]
        project.check(not left, f"tout défaire : fichiers restants {left}")
        names = re.findall(r'table: "(?!eihwaz_)(\w+)"', " ".join(self.current.values()))
        named = re.compile(rf"\b({'|'.join(names)})\b")
        tables = [line for line in project.database.structure() if named.search(line)]
        project.check(not tables, f"tout défaire : tables restantes {tables}")
        project.check_applied("tout défaire")
        project.run("migration", "down", "-n", "999", why="défaire plus que ce qui existe")
        project.set_models(self.current)
        project.run("makemigrations", "--force", why="tout refaire", says=[WRITTEN])
        project.run("migration", "up", why="tout refaire", says=[UP_DONE])
        project.check_structure(structure, "tout refaire")
        project.check_applied("tout refaire")

    def missing_folders(self):
        self.project.run("makemigrations", "--entities", "src/nowhere", why="dossier absent", code=1,
                         says=["Impossible de lire le dossier"])
        self.project.run("migration", "up", "--migrations", "nowhere/src", why="crate absente", code=1,
                         says=["Crate de migrations introuvable"])

    def languages(self):
        for lang, words in FIRST_WORDS.items():
            self.project.speak(lang)
            self.project.run("makemigrations", why=f"langue {lang}", says=[words])
        self.project.speak("fr")

    def compiled_application(self):
        """Les modèles du projet compilent dans l'application."""
        project = self.project
        done = subprocess.run(
            ["cargo", "check", "--quiet", "--color", "never"], cwd=project.folder,
            env=project.env, capture_output=True, text=True,
        )
        project.note(done.stderr)
        project.check(done.returncode == 0, "l'application compile avec ses modèles", done.stderr)


def type_four(question, _shown):
    return b"4" + terminal.ENTER if "Valeur de" in question else terminal.ENTER
