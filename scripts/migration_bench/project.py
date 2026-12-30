"""Un projet Runique jetable, la vraie commande lancée dedans, et ses contrôles."""
import difflib
import re
import subprocess
import time

import compilation
import terminal
from databases import WORK, SqlError, database

COMMAND_LIMIT = 900

MIGRATION_MAIN = """use sea_orm_migration::prelude::*;

#[tokio::main]
async fn main() {
    cli::run_cli(runique_cli::migration::runtime::RuniqueMigrator(
        migration::Migrator,
    ))
    .await;
}
"""


class Project:
    def __init__(self, engine, name):
        self.engine = engine
        self.name = name
        self.folder = WORK / "projects" / f"{engine}_{name}"
        self.entities = self.folder / "src" / "entities"
        self.migrations = self.folder / "migration" / "src"
        self.checks = 0
        self.failures = []
        self.output = ""
        compilation.write_crates(self.folder, engine, name)
        self.entities.mkdir()
        (self.entities / "mod.rs").write_text("")
        (self.folder / "src/lib.rs").write_text("pub mod entities;\n")
        (self.migrations / "main.rs").write_text(MIGRATION_MAIN)
        compilation.lend_dependencies(engine, name)
        self.env = compilation.project_env(engine, name)
        self.database = database(engine, name, self.folder)
        self.database.create()
        self.speak("fr")
        (WORK / "logs").mkdir(parents=True, exist_ok=True)
        self.journal = open(WORK / "logs" / f"{engine}_{name}.log", "w")

    # Ce que le projet contient

    def speak(self, lang):
        (self.folder / ".env").write_text(
            f'DB_ENGINE={self.engine}\nDATABASE_URL="{self.database.url}"\nLANG={lang}\n'
        )

    def set_models(self, models):
        """Remplace les modèles : {chemin sans .rs: texte}."""
        for file in self.entities.rglob("*.rs"):
            if file.name != "mod.rs":
                file.unlink()
        for path, text in models.items():
            file = self.entities / f"{path}.rs"
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_text(f"use runique::prelude::*;\n\n{text}\n")

    def models(self):
        """Le texte des modèles, tel qu'il est dans les fichiers."""
        return {
            str(file.relative_to(self.entities))[:-3]: file.read_text()
            for file in sorted(self.entities.rglob("*.rs"))
            if file.name != "mod.rs"
        }

    def restore_models(self, models):
        self.set_models({})
        for path, text in models.items():
            (self.entities / f"{path}.rs").write_text(text)

    def migration_files(self):
        """Les migrations, les snapshots et lib.rs."""
        return {
            str(file.relative_to(self.migrations)): file.read_text()
            for file in sorted(self.migrations.rglob("*"))
            if file.is_file() and "errors" not in file.parts
        }

    def migration_names(self):
        return sorted(file.stem for file in self.migrations.glob("m2*.rs"))

    # La commande

    def run(self, *args, why, code=0, says=(), silent_on=(), answer=None):
        """Lance `runique args` et contrôle son code et sa sortie."""
        command = [str(compilation.RUNIQUE), *args]
        start = time.monotonic()
        self.note(f"### {why} : runique {' '.join(args)}")
        if answer:
            out, status = terminal.run(command, self.folder, self.env, answer)
        else:
            try:
                done = subprocess.run(
                    command, cwd=self.folder, env=self.env, stdin=subprocess.DEVNULL,
                    stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                    timeout=COMMAND_LIMIT,
                )
                out, status = done.stdout, done.returncode
            except subprocess.TimeoutExpired:
                out, status = f"[banc] arrêté après {COMMAND_LIMIT} s", None
        if status:
            # La raison complète d'un refus est écrite dans errors/.
            for file in sorted((self.migrations / "errors").rglob("*")):
                if file.is_file():
                    out += "\n" + file.read_text()
        self.note(f"{out}\n=> {status} en {time.monotonic() - start:.1f} s")
        self.output = out

        label = f"{why}, {' '.join(args)}"
        done = self.check(status == code, f"{label} : code {status}, attendu {code}", out)
        for text in says:
            self.check(text in out, f"{label} : la sortie devrait dire « {text} »", out)
        for text in silent_on:
            self.check(text not in out, f"{label} : la sortie ne devrait pas dire « {text} »", out)
        raw_key = re.search(r"\b(cli|crates|framework)\.[a-z_]+\.[a-z_]+", out)
        self.check(not raw_key, f"{label} : clé de traduction affichée telle quelle", out)
        self.check("panicked" not in out, f"{label} : panique", out)
        return done

    # Les contrôles

    def note(self, text):
        self.journal.write(text + "\n")
        self.journal.flush()

    def check(self, passed, what, shown=""):
        self.checks += 1
        if not passed:
            self.failures.append(what)
            self.note(f"KO {what}")
            print(f"[{self.engine}/{self.name}] KO {what}", flush=True)
            for line in _useful_lines(shown)[-6:]:
                print(f"      {line[:300]}", flush=True)
        return passed

    def sql(self, request):
        try:
            return self.database.ask(request + ";")
        except SqlError as refused:
            self.check(False, f"requête refusée : {request[:200]}", str(refused))
            return []

    def check_rows(self, why, answers):
        """`answers` : des couples (requête, lignes attendues)."""
        for request, expected in answers:
            rows = ["-" if row in ("", "NULL") else row for row in self.sql(request)]
            self.check(rows == list(expected), f"{why} : {request} rend {rows}, attendu {list(expected)}")

    def check_structure(self, expected, why):
        found = self.database.structure()
        lines = [f"manque : {x}" for x in expected if x not in found]
        lines += [f"en trop : {x}" for x in found if x not in expected]
        self.note("\n".join(lines))
        return self.check(found == expected, f"{why} : structure de la base", "\n".join(lines))

    def check_migration_files(self, expected, why):
        return self._check_texts(_comparable(expected), _comparable(self.migration_files()), f"{why} : fichiers de migration")

    def check_models(self, expected, why):
        """Les modèles, à la mise en forme près."""
        return self._check_texts(_words(expected), _words(self.models()), f"{why} : modèles")

    def _check_texts(self, expected, found, why):
        lines = []
        for path in sorted(expected.keys() | found.keys()):
            before, after = expected.get(path), found.get(path)
            if before == after:
                continue
            state = "absent" if after is None else "en trop" if before is None else "différent"
            lines.append(f"{path} : {state}")
            self.note("\n".join(difflib.unified_diff(before or [], after or [], path, path, n=0, lineterm="")))
        return self.check(not lines, why, "\n".join(lines))

    def check_applied(self, why):
        """Fichiers, lib.rs et base nomment les mêmes migrations."""
        names = self.migration_names()
        library = (self.migrations / "lib.rs").read_text()
        declared = sorted(re.findall(r"^mod (m2\w+);", library, re.M))
        listed = sorted(re.findall(r"Box::new\((m2\w+)::Migration\)", library))
        applied = sorted(self.sql("SELECT version FROM seaql_migrations WHERE version LIKE 'm2%'"))
        self.check(declared == names, f"{why} : lib.rs déclare {declared}, le dossier contient {names}")
        self.check(listed == names, f"{why} : lib.rs lance {listed}, le dossier contient {names}")
        self.check(applied == names, f"{why} : la base a appliqué {applied}, le dossier contient {names}")

    def check_no_trailing_blank(self, why):
        left = [path for path, text in self.models().items() if re.search(r"[ \t]$", text, re.M)]
        self.check(not left, f"{why} : espaces en fin de ligne dans {left}")

    def close(self, keep):
        self.journal.close()
        compilation.give_back_dependencies(self.engine, self.name)
        if not keep:
            self.database.drop()


def _useful_lines(output):
    noise = re.compile(r"\s*(Compiling|Finished|Running|Applying|Blocking|Migration '.*applied)")
    return [line for line in output.splitlines() if line.strip() and not noise.match(line)]


def _comparable(files):
    return {
        path: _snapshot_lines(text) if path.startswith("snapshots/") else text.splitlines()
        for path, text in files.items()
    }


def _snapshot_lines(text):
    # Sans guillemets, `Genre` et `genre` nomment le même type : le retour écrit
    # le nom de la base. L'ordre des colonnes suit celui des changements.
    text = re.sub(
        r'Enum \{ name: Alias::new\("\w+"\)', lambda name: name[0].lower(), text
    )
    return sorted(line.strip() for line in text.splitlines())


def _words(models):
    return {path: sorted(re.findall(r'\w+|"[^"]*"|[^\s\w,]', text)) for path, text in models.items()}
