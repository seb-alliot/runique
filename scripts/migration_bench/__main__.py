"""Banc des migrations : la vraie commande `runique`, sur de vraies bases.

    python3 scripts/migration_bench                      # les trois moteurs
    python3 scripts/migration_bench sqlite               # SQLite seul, sans Docker
    python3 scripts/migration_bench postgres mysql
    python3 scripts/migration_bench --only cases_1       # un tiers de tests/cases/list.rs
    python3 scripts/migration_bench --only renames       # un groupe d'other_changes.py
    python3 scripts/migration_bench --match enum         # les cas de la liste dont le nom contient « enum »
    python3 scripts/migration_bench --keep               # garder les bases à la fin

Pour chaque moteur : démarre le serveur de docker-compose.yml, crée les bases
`migration_bench_*`, écrit des modèles dans un projet jetable, puis lance
`makemigrations`, `migration up` et `migration down`. Après chaque commande,
contrôle son code et sa sortie, la structure de la base, ses lignes, les
migrations qu'elle a enregistrées, les fichiers de migration, les snapshots,
lib.rs et les modèles.

Tout est écrit dans target/migration_bench/ ; demo-app et sa base ne servent
pas. Les moteurs et les groupes passent en parallèle. Le détail de chaque
commande est dans target/migration_bench/logs/. Un projet en échec garde sa
base. Le code de sortie est 1 dès qu'un contrôle échoue.
"""
import argparse
import fcntl
import multiprocessing
import shutil
import sys
import time

import engine_run
import listed_cases
from compilation import build_command, build_dependencies
from databases import ENGINES, WORK, start_servers


def main():
    reader = argparse.ArgumentParser(
        prog="python3 scripts/migration_bench", description=__doc__,
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    reader.add_argument("engines", nargs="*", metavar="moteur", help=", ".join(ENGINES))
    reader.add_argument("--only", choices=engine_run.PARTS)
    reader.add_argument("--match", default="", metavar="MOTIF")
    reader.add_argument("--keep", action="store_true")
    asked = reader.parse_args()
    unknown = set(asked.engines) - set(ENGINES)
    if unknown:
        reader.error(f"moteur inconnu : {', '.join(sorted(unknown))}")
    engines = list(dict.fromkeys(asked.engines)) or list(ENGINES)
    # Un motif ne choisit que des cas de la liste.
    parts = [asked.only] if asked.only else listed_cases.GROUPS if asked.match else engine_run.PARTS

    WORK.mkdir(parents=True, exist_ok=True)
    lock = open(WORK / "lock", "w")
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        sys.exit("Le banc tourne déjà : deux passages se gêneraient (mêmes bases, mêmes projets).")

    start = time.monotonic()
    print("Démarrage des serveurs, compilation de la commande et des dépendances", flush=True)
    start_servers(engines)
    build_command()
    build_dependencies(engines)
    shutil.rmtree(WORK / "logs", ignore_errors=True)

    results = multiprocessing.Queue()
    runs = {
        (engine, part): multiprocessing.Process(
            target=engine_run.play, args=(engine, part, asked.match, asked.keep, results)
        )
        for engine in engines for part in parts
    }
    for run in runs.values():
        run.start()
    for run in runs.values():
        run.join()

    reports = {}
    while not results.empty():
        engine, part, lines = results.get()
        reports[engine, part] = lines
    if asked.match and not any(reports.values()):
        sys.exit(f"Aucun cas de la liste ne correspond à « {asked.match} ».")
    print()
    failed = False
    for engine, part in runs:
        # Une partie sans compte rendu s'est arrêtée avant d'en écrire un.
        for name, checks, failures in reports.get((engine, part), [(f"{part} (interrompu)", 0, 1)]):
            failed = failed or failures > 0
            print(f"{engine:<9} {name:<19} {checks:>4} contrôles, {failures} en échec")
    print(f"{'ÉCHEC' if failed else 'OK'} en {time.monotonic() - start:.0f} s, journaux : {WORK / 'logs'}")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
