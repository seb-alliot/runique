#!/usr/bin/env python3
"""Réécrit les constantes des clés de traduction à partir des fichiers anglais.

    python3 scripts/i18n_keys.py

Lit `runique/runique_i18n/src/locales/en/` et réécrit
`runique/runique_i18n/src/keys/` : un dossier par dossier de `locales/en/`
(`framework/`, `admin/`, `cli/`, `crates/`), un fichier par sujet, un module par section,
une constante par clé, et la liste `ALL` (`all_keys.rs`). À lancer après avoir ajouté, retiré
ou renommé une clé dans les fichiers de traduction, puis `cargo fmt --all`.

Les fichiers anglais font foi : le script ne lit jamais le Rust qu'il a écrit.
Le test `key_parity` vérifie ensuite que les neuf langues ont les mêmes clés.
"""
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
I18N = ROOT / "runique" / "runique_i18n" / "src"
ENGLISH = I18N / "locales" / "en"
KEYS = I18N / "keys"
# La fiche de la langue n'est pas un sujet : elle n'a pas de clé.
NOT_A_SUBJECT = {"lang.json"}


def flatten(node, prefix):
    for name, value in node.items():
        key = f"{prefix}.{name}"
        if isinstance(value, dict):
            yield from flatten(value, key)
        elif isinstance(value, str):
            yield key
        else:
            sys.exit(f"{key} : ni un texte ni une section")


def const_name(leaf):
    name = re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", leaf)
    name = re.sub(r"[^A-Za-z0-9]", "_", name).upper()
    return f"CODE_{name}" if name[0].isdigit() else name


def emit(node, indent):
    out = ""
    for name, value in node.items():
        if isinstance(value, str):
            out += f'{indent}pub const {name}: &str = "{value}";\n'
    for name, value in node.items():
        if isinstance(value, dict):
            out += f"{indent}pub mod {name} {{\n{emit(value, indent + '    ')}{indent}}}\n"
    return out


def main():
    keys = []
    folders = set()
    for path in sorted(ENGLISH.rglob("*.json")):
        relative = path.relative_to(ENGLISH)
        if relative.as_posix() in NOT_A_SUBJECT:
            continue
        parts = relative.with_suffix("").parts
        if len(parts) > 2:
            sys.exit(f"{relative} : un seul niveau de dossier")
        if len(parts) == 2:
            folders.add(parts[0])
        dotted = ".".join(parts)
        keys += flatten(json.loads(path.read_text(encoding="utf-8")), dotted)
    keys.sort()

    modules = {}
    for key in keys:
        *path, leaf = key.split(".")
        for outer, inner in zip(path, path[1:]):
            if outer == inner:
                sys.exit(f"{key} : un module `{inner}` dans `{outer}` est refusé par clippy")
        node = modules
        for part in path:
            node = node.setdefault(part, {})
        name = const_name(leaf)
        if name in node:
            sys.exit(f"{key} : deux clés donnent la constante {name}")
        node[name] = key

    KEYS.mkdir(exist_ok=True)
    wanted = {"mod.rs", "all_keys.rs"}
    for subject, node in modules.items():
        if subject not in folders:
            wanted.add(f"{subject}.rs")
            continue
        if any(isinstance(value, str) for value in node.values()):
            sys.exit(f"{subject} : un fichier et un dossier du même nom")
        wanted |= {f"{subject}/mod.rs"} | {f"{subject}/{name}.rs" for name in node}
    for stale in sorted(KEYS.rglob("*")):
        relative = stale.relative_to(KEYS).as_posix()
        if stale.is_dir():
            if relative not in folders:
                sys.exit(f"{stale} n'a plus de sujet : retirez-le (gio trash), puis relancez")
        elif relative not in wanted:
            sys.exit(f"{stale} n'a plus de sujet : retirez-le (gio trash), puis relancez")
    for subject, node in modules.items():
        if subject not in folders:
            (KEYS / f"{subject}.rs").write_text(f"//! Keys of `{subject}`.\n" + emit(node, ""), encoding="utf-8")
            continue
        (KEYS / subject).mkdir(exist_ok=True)
        for name, inner in node.items():
            (KEYS / subject / f"{name}.rs").write_text(
                f"//! Keys of `{subject}.{name}`.\n" + emit(inner, ""), encoding="utf-8"
            )
        (KEYS / subject / "mod.rs").write_text(
            f"//! Keys of `{subject}`: one file per file of `locales/<language>/{subject}/`.\n"
            + "".join(f"pub mod {name};\n" for name in sorted(node)),
            encoding="utf-8",
        )

    header = (
        "//! The key of every message of the framework, as a constant: a key misspelt\n"
        "//! in the code no longer compiles, and renaming one is done here.\n"
        "//!\n"
        "//! One folder per folder of a language (`framework/`, `admin/`, `cli/`,\n"
        "//! `crates/`), one file per subject, the file of the same name in each language\n"
        "//! (`locales/<language>/<folder>/<subject>.json`), then one module per section\n"
        "//! of that file. Written from the English files by `scripts/i18n_keys.py`;\n"
        "//! the `key_parity` test holds both lists to each other.\n"
    )
    mods = "".join(
        f"{'' if name == 'all_keys' else 'pub '}mod {name};\n" for name in sorted([*modules, "all_keys"])
    )
    every = "".join(
        "    super::" + "::".join(key.split(".")[:-1]) + "::" + const_name(key.split(".")[-1]) + ",\n"
        for key in keys
    )
    (KEYS / "mod.rs").write_text(f"{header}{mods}\npub use all_keys::ALL;\n", encoding="utf-8")
    (KEYS / "all_keys.rs").write_text(
        "//! The list of every key, for the tests that go through them.\n\n"
        f"/// Every key, sorted.\npub const ALL: &[&str] = &[\n{every}];\n",
        encoding="utf-8",
    )
    print(f"{len(keys)} clés, {len(modules)} sujets : {KEYS.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
