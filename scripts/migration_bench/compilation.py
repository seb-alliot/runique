"""Ce que le banc compile : la commande, puis les dépendances une fois par moteur."""
import os
import shutil
import subprocess

from databases import ROOT, WORK

RUNIQUE = WORK / "runique"

APP_MANIFEST = """[package]
name = "library_{name}"
version = "0.1.0"
edition = "2024"

[workspace]
members = ["migration"]

[dependencies]
runique = {{ path = "{root}/runique", features = ["{engine}"] }}
sea-orm-migration = "2.0.4"

[profile.dev]
debug = 0
"""

MIGRATION_MANIFEST = """[package]
name = "migration_{name}"
version = "0.1.0"
edition = "2024"

[lib]
name = "migration"
path = "src/lib.rs"

[[bin]]
name = "migration_{name}"
path = "src/main.rs"

[dependencies]
async-trait = "0.1"
runique = {{ path = "{root}/runique", features = ["{engine}"] }}
runique-cli = {{ path = "{root}/runique/runique_cli" }}
sea-orm-migration = {{ version = "2.0.4", features = ["runtime-tokio-rustls", "sqlx-postgres", "sqlx-mysql", "sqlx-sqlite"] }}
tokio = {{ version = "1", features = ["full"] }}
"""


def write_crates(folder, engine, name):
    """L'application vide `folder` et sa crate `migration`."""
    shutil.rmtree(folder, ignore_errors=True)
    (folder / "src").mkdir(parents=True)
    (folder / "migration/src").mkdir(parents=True)
    # Les versions du dépôt.
    if (ROOT / "Cargo.lock").exists():
        shutil.copy(ROOT / "Cargo.lock", folder)
    names = {"root": ROOT, "engine": engine, "name": name}
    (folder / "Cargo.toml").write_text(APP_MANIFEST.format(**names))
    (folder / "migration/Cargo.toml").write_text(MIGRATION_MANIFEST.format(**names))
    (folder / "src/lib.rs").write_text("")


def build_command():
    """Compile la commande `runique` du dépôt."""
    folder = WORK / "cargo_command"
    subprocess.run(
        ["cargo", "build", "--quiet", "-p", "runique-cli", "--bin", "runique"],
        cwd=ROOT, check=True, env=_env(folder, CARGO_PROFILE_DEV_DEBUG="0"),
    )
    shutil.copy(folder / "debug/runique", RUNIQUE)


def build_dependencies(engines):
    """Compile, tous moteurs à la fois, ce dont les projets dépendent."""
    jobs = str(max(2, (os.cpu_count() or 2) // len(engines)))
    builds = []
    for engine in engines:
        folder = WORK / "projects" / f"{engine}_dependencies"
        write_crates(folder, engine, "dependencies")
        (folder / "migration/src/lib.rs").write_text("")
        (folder / "migration/src/main.rs").write_text("fn main() {}\n")
        builds.append(subprocess.Popen(
            "cargo build --quiet --manifest-path migration/Cargo.toml && cargo check --quiet",
            shell=True, cwd=folder, env=_env(_shared(engine), CARGO_BUILD_JOBS=jobs),
        ))
    if any([build.wait() for build in builds]):
        raise SystemExit("La compilation des dépendances a échoué.")


def project_env(engine, name):
    """L'environnement des commandes d'un projet."""
    # Sa crate est recompilée à chaque migration : seule elle gagne à l'être
    # morceau par morceau.
    return _env(_own(engine, name), CARGO_INCREMENTAL="1")


def lend_dependencies(engine, name):
    """Donne au projet son dossier de compilation, dépendances déjà prêtes.

    Un dossier par projet : cargo n'y laisse passer qu'une compilation à la
    fois. Les fichiers compilés sont des liens physiques, sans place ni copie ;
    les empreintes, que cargo récrit sur place, sont copiées, et son verrou
    n'est pas repris.
    """
    source, target = _shared(engine) / "debug", _own(engine, name) / "debug"
    give_back_dependencies(engine, name)
    target.mkdir(parents=True)
    subprocess.run(["cp", "-al", source / "deps", source / "build", target], check=True)
    subprocess.run(["cp", "-a", source / ".fingerprint", target], check=True)


def give_back_dependencies(engine, name):
    shutil.rmtree(_own(engine, name), ignore_errors=True)


def _shared(engine):
    return WORK / f"cargo_{engine}"


def _own(engine, name):
    return WORK / "cargo_projects" / f"{engine}_{name}"


def _env(folder, **more):
    # Un DATABASE_URL du terminal l'emporterait sur le .env du projet.
    kept = {key: value for key, value in os.environ.items() if key != "DATABASE_URL"}
    built = {"CARGO_TARGET_DIR": str(folder), "CARGO_TERM_COLOR": "never", "CARGO_INCREMENTAL": "0"}
    return {**kept, **built, **more}
