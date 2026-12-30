"""Les cas de runique_cli/src/migration/tests/cases/list.rs, par la vraie commande.

Ils sont répartis en quelques projets, et joués ensemble dans chacun : les
tables, modèles et enums de chaque cas reçoivent un préfixe (`c07_books`), ce
qui évite une compilation par cas.
"""
import re

import terminal
from databases import ROOT
from project import Project

LIST = ROOT / "runique/runique_cli/src/migration/tests/cases/list.rs"
ALL_ENGINES = ["postgres", "mysql", "sqlite"]
GROUPS = ("cases_1", "cases_2", "cases_3")
NOT_ENUMS = {"unique_together", "indexes", "extensions", "ordering"}


# Lire la liste

def read_cases():
    text = LIST.read_text()
    text = text[text.index("CASES: &[Case] = &["):]
    blocks = re.split(r"\n    Case \{\n", text)[1:]
    cases = [_read_case(block[: block.index("..Case::EMPTY")]) for block in blocks]
    if len(cases) != text.count("..Case::EMPTY"):
        raise ValueError(f"{LIST} : forme inattendue, des cas ne sont pas lus")
    return cases


def _read_case(block):
    case = {key: [] for key in ("before", "after", "fill", "rows", "used", "typed", "changed", "undone")}
    case["engines"] = ALL_ENGINES
    raw_texts = []

    def keep(found):
        raw_texts.append(found[1])
        return f"RAW[{len(raw_texts) - 1}]"

    block = re.sub(r"(?m)^\s*//.*$", "", block)
    block = re.sub(r'r#"(.*?)"#', keep, block, flags=re.S)
    block = re.sub(r"\\\n\s*", "", block)
    fields = re.findall(r"(?ms)^        (\w+): (.*?),\n(?=        \w+: |\s*\Z)", block)
    for key, value in fields:
        if key != "name" and key not in case:
            raise ValueError(f"{LIST} : champ `{key}` inconnu du banc")
        value = value.replace("&[", "[").replace("Some(", "(")
        value = value.replace("Typed::Column(", '("column",').replace("Typed::EnumRows(", '("enum",')
        value = re.sub(r"ColumnType::\w+(\([^)]*\))?", "None", value)
        value = re.sub(r"Engine::(\w+)", lambda found: repr(found[1].lower()), value)
        case[key] = eval(f"({value})", {"RAW": raw_texts})
    return case


# Donner ses propres noms à chaque cas

def prefixed(case, number):
    low, high = f"c{number:02}_", f"C{number:02}"
    text = " ".join(model for _, model in case["before"] + case["after"])
    tables = set(re.findall(r'table: "(\w+)"', text))
    tables |= set(re.findall(r'table: "\w+", changed_from: "(\w+)"', text))
    modules = {module for module, _ in case["before"] + case["after"]}
    enums = set(re.findall(r"enum\((\w+)\)", text))
    enums |= set(re.findall(r'(\w+)(?: as "\w+")?: \[\w+[,\]= ]', text))
    enums -= NOT_ENUMS

    def model(text):
        text = re.sub(r"model! \{ (\w+)", rf"model! {{ {high}\1", text)
        text = re.sub(r'(table: ")(\w+", changed_from: ")', rf"\1{low}\2{low}", text)
        text = re.sub(r'(table: ")(?!c\d\d_)', rf"\1{low}", text)
        text = re.sub(
            r"belongs_to: (\w+)",
            lambda found: f"belongs_to: {low if found[1] in modules else high}{found[1]}", text,
        )
        for enum in enums:
            text = re.sub(rf"\b{enum}\b(?=\)|: \[| as )", high + enum, text)
        return re.sub(r' as "(\w+)"', rf' as "{low}\1"', text)

    def request(text):
        for table in sorted(tables, key=len, reverse=True):
            if re.search(rf"(FROM|INTO|UPDATE|JOIN) {table}", text):
                text = re.sub(rf"\b(?<!c\d\d_){table}(?=\b|_)", low + table, text)
        return text

    named = dict(case)
    for key in ("before", "after"):
        named[key] = {low + module: model(text) for module, text in case[key]}
    for key in ("rows", "used"):
        named[key] = [request(text) for text in case[key]]
    for key in ("changed", "undone"):
        named[key] = [(request(text), rows) for text, rows in case[key]]
    named["fill"] = {(low + table, column): _typed(value) for table, column, value in case["fill"]}
    named["typed_columns"] = {
        (low + entry[1], entry[2]): entry[4] for entry in case["typed"] if entry[0] == "column"
    }
    named["typed_enums"] = {
        ((high + entry[1]).lower(), entry[2]): entry[3] for entry in case["typed"] if entry[0] == "enum"
    }
    return named


def _typed(rust):
    """Ce que le développeur tape pour la valeur Rust `rust`."""
    inside = re.search(r"val\((.*?)\)*$", rust)
    text = inside[1] if inside else rust
    return re.sub(r"(?<=\d)i(64|32)$|(\.to_string\(\)|\.to_owned\(\)|\.into\(\))$", "", text).strip('"')


# Répondre aux questions

class Answers:
    """Les réponses que la liste donne ; une question imprévue arrête la commande."""

    def __init__(self, columns, enums=None, default=False):
        self.columns = columns
        self.enums = enums or {}
        self.default = default
        self.column = None
        self.unexpected = []

    def __call__(self, question, shown):
        if "Valeur de" in question:
            value = self.columns.get(self.column)
            if value is None and self.default:
                value = "x" if "String" in question else "0"
            return self._stop(self.column) if value is None else value.encode() + terminal.ENTER
        if "Les appliquer" in question:
            return terminal.UP + terminal.ENTER
        column = re.search(r"Table `(\w+)` : la colonne.*?« (\w+) »", question)
        if column:
            self.column = column.groups()
            return terminal.ENTER
        value = re.search(r"Enum `(\w+)` : des lignes portent la valeur « (.*?) »", question)
        if value:
            taken = self.enums.get((value[1].lower(), value[2]))
            choices = [
                line.replace("❯", "").strip()
                for line in shown.split(question, 1)[1].splitlines() if line.strip()
            ]
            if taken not in choices:
                return self._stop(value.groups())
            return terminal.DOWN * choices.index(taken) + terminal.ENTER
        return None

    def _stop(self, asked):
        self.unexpected.append(asked)
        return terminal.CTRL_C


def _merged(cases, key):
    return {name: value for case in cases for name, value in case[key].items()}


# Dérouler

def play(engine, group, pattern, keep):
    cases = [prefixed(case, number) for number, case in enumerate(read_cases())]
    cases = cases[GROUPS.index(group)::len(GROUPS)]
    cases = [c for c in cases if engine in c["engines"] and re.search(pattern, c["name"])]
    if not cases:
        return []
    project = Project(engine, group)
    projects = [project]
    try:
        reached = _there_and_back(project, cases)
        if reached:
            projects.append(_from_scratch(engine, group, *reached))
    finally:
        for one in projects:
            one.close(keep or bool(one.failures))
    return projects


def _rows(project, cases, moment):
    for case in cases:
        project.check_rows(f"{case['name']}, {moment}", case[moment])


def _there_and_back(project, cases):
    # Les tables d'avant, et leurs lignes
    project.set_models(_merged(cases, "before"))
    if not project.run("makemigrations", why="modèles de départ", says=["prêt(s) à migrer"]):
        return None
    if not project.run("migration", "up", why="modèles de départ", says=["Migration terminée."]):
        return None
    project.check_applied("modèles de départ")
    for case in cases:
        for request in case["rows"]:
            project.sql(request)
    structure, files = project.database.structure(), project.migration_files()
    count = len(project.migration_names())

    # Le changement : refusé sans terminal, écrit une fois les réponses données
    project.set_models(_merged(cases, "after"))
    edited = project.models()
    project.run("makemigrations", why="changement sans terminal", code=1,
                says=["Changements destructifs détectés", "--force"])
    project.check_migration_files(files, "changement sans terminal")
    fill = Answers(_merged(cases, "fill"), default=True)
    written = project.run("makemigrations", why="changement", answer=fill, says=["prêt(s) à migrer"])
    project.check(not fill.unexpected, f"changement : questions imprévues {fill.unexpected}")
    if not written:
        return None
    new = str(len(project.migration_names()) - count)
    if not project.run("migration", "up", why="changement", says=["Migration terminée."]):
        return None
    project.check_applied("changement")
    changed = project.database.structure()
    _rows(project, cases, "changed")
    marked = [path for path, text in project.models().items() if "changed_from" in text]
    project.check(not marked, f"changement : changed_from encore dans {marked}")
    project.check_no_trailing_blank("changement")
    project.run("makemigrations", why="après le changement", says=["Aucun changement détecté"])
    project.run("migration", "status", why="après le changement", silent_on=["Pending"])

    # Le retour : refusé sans terminal quand des lignes attendent une valeur
    for case in cases:
        for request in case["used"]:
            project.sql(request)
    back = Answers(_merged(cases, "typed_columns"), _merged(cases, "typed_enums"))
    if back.columns or back.enums:
        project.run("migration", "down", "-n", new, why="retour sans terminal", code=1,
                    says=["Des lignes ont besoin d'une valeur", "Rien n'a été annulé"])
        project.check_structure(changed, "retour sans terminal")
    undone = project.run("migration", "down", "-n", new, why="retour", answer=back,
                         says=["Retour arrière terminé.", "leurs fichiers sont supprimés"])
    project.check(not back.unexpected, f"retour : questions imprévues {back.unexpected}")
    if not undone:
        return None
    project.check_structure(structure, "retour")
    project.check_migration_files(files, "retour")
    project.check_models(edited, "retour")
    project.check_applied("retour")
    _rows(project, cases, "undone")

    # De nouveau
    fill.column = None
    project.run("makemigrations", why="de nouveau", answer=fill, says=["prêt(s) à migrer"])
    project.run("migration", "up", why="de nouveau", says=["Migration terminée."])
    project.check_structure(changed, "de nouveau")
    project.check_applied("de nouveau")
    project.run("makemigrations", why="à la fin", says=["Aucun changement détecté"])
    return project.models(), changed


def _from_scratch(engine, group, models, structure):
    """Une base créée d'emblée avec les modèles d'arrivée a la même structure."""
    project = Project(engine, f"{group}_new")
    project.set_models({})
    project.restore_models(models)
    project.run("makemigrations", why="base neuve", says=["prêt(s) à migrer"])
    project.run("migration", "up", why="base neuve", says=["Migration terminée."])
    project.check_applied("base neuve")
    project.check_structure(structure, "base neuve")
    return project
