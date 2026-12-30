"""Les bases du banc : une par projet, créée, interrogée, lue puis supprimée."""
import pathlib
import re
import sqlite3
import subprocess

ROOT = pathlib.Path(__file__).resolve().parents[2]
WORK = ROOT / "target" / "migration_bench"
ENGINES = ("sqlite", "postgres", "mysql")


class SqlError(Exception):
    """Une requête refusée par la base."""


def start_servers(engines):
    """Démarre les serveurs des moteurs demandés et attend qu'ils répondent."""
    services = [engine for engine in engines if engine != "sqlite"]
    if services:
        subprocess.run(["docker", "compose", "up", "-d", "--wait", *services], cwd=ROOT, check=True)


def database(engine, name, folder):
    """La base `name` du moteur `engine` ; `folder` porte le fichier SQLite."""
    if engine == "sqlite":
        return Sqlite(folder / "data.db")
    return {"postgres": Postgres, "mysql": MySql}[engine](f"migration_bench_{name}")


class Server:
    """Une base d'un conteneur de docker-compose.yml."""

    service = ""

    def __init__(self, name):
        self.name = name
        found = subprocess.run(
            ["docker", "compose", "ps", "-q", self.service],
            cwd=ROOT, capture_output=True, text=True, check=True,
        )
        self.container = found.stdout.strip()

    def _in_container(self, command, sent=""):
        done = subprocess.run(
            ["docker", "exec", "-i", self.container, "sh", "-c", command],
            input=sent, capture_output=True, text=True,
        )
        if done.returncode:
            raise SqlError(done.stderr.strip())
        return done.stdout


class Postgres(Server):
    service = "postgres"

    @property
    def url(self):
        return f"postgres://runique:runique_test@localhost:5433/{self.name}"

    def create(self):
        self.drop()
        self._in_container(f"createdb -U runique {self.name}")

    def drop(self):
        self._in_container(f"dropdb --if-exists --force -U runique {self.name}")

    def ask(self, sql):
        return self._in_container(
            f"psql -qAt -v ON_ERROR_STOP=1 -U runique {self.name}", sql
        ).splitlines()

    def structure(self):
        dump = self._in_container(f"pg_dump -s -U runique {self.name}")
        dump = re.sub(r"(?m)^(--|\\).*\n", "", dump)
        kept = []
        for statement in re.split(r";\n", dump):
            if not statement.strip() or "EXTENSION" in statement:
                continue
            if re.search(r"OWNER TO|ADD CONSTRAINT \w+ PRIMARY", statement):
                continue
            # Une contrainte unique garde le nom de sa première colonne, et une
            # séquence celui de sa première table : comparées sans leur nom.
            statement = re.sub(r"ADD CONSTRAINT \w+ UNIQUE", "ADD CONSTRAINT x UNIQUE", statement)
            statement = re.sub(r"SEQUENCE NAME \S+", "SEQUENCE", statement)
            # Un défaut retiré laisse parfois `DEFAULT NULL` : le même que sans défaut.
            statement = re.sub(r" DEFAULT NULL::[\w ]+?(\([\d,]+\))?(?= NOT NULL|,?\n)", "", statement)
            kept.append(_lines_in_order(statement))
        return sorted(kept)


class MySql(Server):
    service = "mysql"

    @property
    def url(self):
        return f"mysql://runique:runique_test@localhost:3307/{self.name}"

    def _client(self, command, sent=""):
        return self._in_container(f"MYSQL_PWD=$MYSQL_ROOT_PASSWORD {command}", sent)

    def create(self):
        self.drop()
        self._client(f"mysql -uroot -e 'CREATE DATABASE {self.name}'")

    def drop(self):
        self._client(f"mysql -uroot -e 'DROP DATABASE IF EXISTS {self.name}'")

    def ask(self, sql):
        out = self._client(f"mysql --default-character-set=utf8mb4 -uroot -N {self.name}", sql)
        return [line.replace("\t", "|") for line in out.splitlines()]

    def structure(self):
        dump = self._client(f"mysqldump -uroot --no-data --skip-comments {self.name}")
        dump = re.sub(r" AUTO_INCREMENT=\d+", "", dump)
        # L'index d'une colonne unique garde le nom de la première.
        dump = re.sub(r"UNIQUE KEY `\w+` \((`\w+`)\)", r"UNIQUE KEY x (\1)", dump)
        return sorted(_lines_in_order(s) for s in dump.split(";\n") if "CREATE TABLE" in s)


class Sqlite:
    def __init__(self, file):
        self.file = file

    @property
    def url(self):
        return f"sqlite://{self.file}?mode=rwc"

    def create(self):
        self.drop()

    def drop(self):
        self.file.unlink(missing_ok=True)

    def ask(self, sql):
        connection = sqlite3.connect(self.file)
        try:
            lines = []
            for statement in filter(str.strip, sql.split(";\n")):
                for row in connection.execute(statement):
                    lines.append("|".join("" if value is None else str(value) for value in row))
            connection.commit()
            return lines
        except sqlite3.Error as refused:
            raise SqlError(str(refused)) from refused
        finally:
            connection.close()

    def structure(self):
        connection = sqlite3.connect(self.file)

        def rows(sql):
            return connection.execute(sql).fetchall()

        # Le texte des CREATE TABLE dépend du chemin suivi (colonne ajoutée ou
        # table reconstruite) : les tables sont lues par les pragmas.
        found = [
            sql for (sql,) in rows(
                "SELECT sql FROM sqlite_master WHERE sql IS NOT NULL "
                "AND type <> 'table' AND name NOT LIKE 'sqlite_%'"
            )
        ]
        for (table,) in rows("SELECT name FROM sqlite_master WHERE type = 'table'"):
            columns = sorted(str(c[1:]) for c in rows(f'PRAGMA table_info("{table}")'))
            keys = sorted(str(k[2:]) for k in rows(f'PRAGMA foreign_key_list("{table}")'))
            indexes = sorted(
                str((index[2], [c[2] for c in rows(f'PRAGMA index_info("{index[1]}")')]))
                for index in rows(f'PRAGMA index_list("{table}")')
            )
            found += [f"{table} colonnes {columns}", f"{table} clés {keys}", f"{table} index {indexes}"]
        connection.close()
        return sorted(found)


def _lines_in_order(statement):
    """Une table sans l'ordre de ses colonnes, qui dépend du chemin suivi."""
    statement = statement.strip()
    if not statement.startswith("CREATE TABLE"):
        return statement
    return "\n".join(sorted(line.strip().rstrip(",") for line in statement.splitlines()))
