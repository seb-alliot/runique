#!/bin/bash
# La passe de mutants de la crate runique, un module après l'autre, du plus
# petit au plus gros. Elle juge une copie figée des sources, pas l'arbre de
# travail : un chantier en cours ne la fait pas échouer.
#
#   scripts/mutants.sh figer            copie les sources actuelles pour la passe (tests verts d'abord)
#   scripts/mutants.sh voir             lance la passe dans ce terminal, avancement affiché ;
#                                       Ctrl+C l'arrête, elle reprendra où elle en était
#   scripts/mutants.sh lancer           la lance en service, sans terminal
#   scripts/mutants.sh arreter          arrête le service ; rien n'est perdu
#   scripts/mutants.sh etat             où elle en est, module par module
#   scripts/mutants.sh etat <module>    les ratés et les délais d'un module
#
# Les résultats et la copie figée sont dans .claude/mutants/, hors de target/ :
# un `cargo clean` ne les emporte pas. Seules les copies de travail de
# cargo-mutants sont dans target/mutants-tmp.
#
# Ne pas modifier ce fichier pendant qu'une passe tourne : le shell le lit au
# fur et à mesure.
#
# Pour l'adapter à une autre machine, ce qui a été mesuré (décembre 2026,
# portable de 29 Go, 24 fils) :
# - un mutant demande environ 4 Go de mémoire propre, et son dossier de
#   compilation pèse 11 Go, que le système garde en cache : compter 14 Go par
#   mutant jugé en même temps. À deux sur 29 Go, la passe a été tuée ;
# - juger plusieurs mutants à la fois ne fausse pas les verdicts : chaque copie
#   du projet a sa propre base PostgreSQL et MySQL (tests/helpers/db_isolation.rs) ;
# - un mutant prend 2 min 30 à 3 min, presque tout en tests : c'est la mémoire
#   qui limite le nombre à la fois, pas le processeur ;
# - `--iterate` saute les mutants attrapés ou non compilables d'un lancement
#   précédent du même module, et rejoue les ratés et les délais ;
# - le plafond mémoire et la priorité processeur passent par systemd. Sans lui
#   (Windows hors WSL2), seul le nombre de mutants à la fois sert de limite, et
#   il faut d'abord voir si la suite de tests passe sur cette machine : la CI
#   ne la lance que sous Linux.
unit=runique-mutants
root=$(cd "$(dirname "$0")/.." && pwd)
copy=$root/.claude/mutants/sources
results=$root/.claude/mutants/resultats
# Mutants jugés en même temps, et le plafond qui va avec (14 Go chacun, plus
# une marge) : 1 et 16G ici ; 4 et 60G sur une machine de 64 Go.
# Essai du 02/12/2026 à 2 et 19G (MemoryMax=21G) : deux fois plus vite (56 mutants
# de `config` en 1 h 10), aucun arrêt pour la mémoire, mais le groupe a atteint
# MemoryHigh et la suite sans mutant du module suivant a échoué sur un délai de
# 5 s (db::config, ouverture d'un fichier SQLite) : la passe s'est arrêtée, code 4.
jobs=1
limits="-p MemoryHigh=16G -p MemoryMax=18G -p CPUWeight=20"

running() {
  systemctl --user is-active -q $unit.service || pgrep -x cargo-mutants > /dev/null
}

# Posé le temps d'une vérification (tests, compilation) : deux charges à la
# fois, c'est ce qui a fait tomber la machine.
busy=$root/.claude/mutants/verification-en-cours
refuse_if_busy() {
  if [ -e "$busy" ]; then
    echo "une vérification est en cours ($(cat "$busy")) : attendre qu'elle rende"
    exit 1
  fi
}

case "${1:-etat}" in
  figer)
    if running; then
      echo "une passe tourne : l'arrêter d'abord"
      exit 1
    fi
    mkdir -p "$copy"
    rsync -a --delete --exclude=/target --exclude=/.git --exclude=/.claude \
      --exclude='/mutants.out*' "$root/" "$copy/"
    date '+%d/%m/%Y %H:%M' > "$root/.claude/mutants/figee-le"
    echo "sources copiées dans $copy"
    ;;
  voir)
    refuse_if_busy
    if running; then
      echo "une passe tourne déjà"
      exit 1
    fi
    exec systemd-run --user --scope --quiet $limits /usr/bin/bash "$0" passe
    ;;
  lancer)
    refuse_if_busy
    if running; then
      echo "une passe tourne déjà"
      exit 0
    fi
    systemctl --user reset-failed $unit.service 2>/dev/null
    systemd-run --user --unit=$unit --setenv=PATH --setenv=HOME $limits \
      /usr/bin/bash "$root/scripts/mutants.sh" passe
    ;;
  arreter)
    systemctl --user stop $unit.service
    echo "arrêtée"
    ;;
  passe)
    if [ ! -d "$copy" ]; then
      echo "pas de copie figée : scripts/mutants.sh figer d'abord"
      exit 1
    fi
    cd "$copy" || exit 1
    if [ -f "$root/runique/.env.test" ]; then
      set -a; . "$root/runique/.env.test"; set +a
    fi
    export TMPDIR=$root/target/mutants-tmp
    mkdir -p "$TMPDIR" "$results"
    src=runique/src
    # Ctrl+C arrête toute la passe, pas seulement le module en cours.
    trap 'exit 130' INT TERM
    pass() {
      local name=$1; shift
      local out=$results/$name
      mkdir -p "$out"
      # Dans un terminal, cargo-mutants affiche lui-même son avancement ; en
      # service, il écrit dans le journal du module.
      if [ -t 1 ]; then
        echo "== $name"
        cargo mutants -p runique --no-shuffle --iterate --jobs $jobs -o "$out" "$@"
      else
        cargo mutants -p runique --no-shuffle --iterate --jobs $jobs -o "$out" "$@" >> "$out/run.log" 2>&1
      fi
      local code=$?
      echo "code de sortie: $code ($(date '+%d/%m %H:%M'))" >> "$out/run.log"
      # 4 : la suite échoue sans mutant. Aucun verdict ne vaudrait rien.
      [ "$code" = 4 ] && exit 4
    }
    # `acme` n'est pas jugé : il n'est compilé qu'avec sa feature, et les deux
    # tiers de ses mutants demandent un serveur ACME en face. `subprocess` non
    # plus : sa feature n'est pas dans `.cargo/mutants.toml`.
    pass router -f "$src/router/**"
    pass autres -f "$src/engine/**" -f "$src/flash/**" -f "$src/mailer/**" -f "$src/utils/**" \
      -f "$src/table_runique/**" -f "$src/atomic/**" -f "$src/aliases/**" -f $src/lib.rs -f $src/versions.rs
    for module in http config errors component macros runique_test log templates db security schema app \
      middleware auth admin forms; do
      pass $module -f "$src/$module/**"
    done
    ;;
  etat)
    if [ -n "$2" ]; then
      out=$results/$2/mutants.out
      for verdict in missed timeout; do
        echo "== $verdict"
        sed -E 's/ in [0-9]+s build.*//' "$out/$verdict.txt"
      done
      exit 0
    fi
    if systemctl --user is-active -q $unit.service; then
      state="en cours, en service"
    elif pgrep -x cargo-mutants > /dev/null; then
      state="en cours, dans un terminal"
    else
      state="arrêtée"
    fi
    echo "passe : $state   $(date '+%d/%m %H:%M')"
    if [ -f "$root/.claude/mutants/figee-le" ]; then
      echo "sources figées le $(cat "$root/.claude/mutants/figee-le")"
    else
      echo "pas de copie figée"
    fi
    [ -d "$results" ] || exit 0
    python3 - "$results" <<'PY'
import json, os, sys
results = sys.argv[1]
def lines(path):
    try:
        with open(path) as f:
            return sum(1 for line in f if line.strip())
    except OSError:
        return 0
print(f"{'module':<14}{'déjà jugés':>11}{'à traiter':>10}{'attrapés':>9}{'ratés':>7}{'non compil.':>12}{'délai':>7}{'restent':>9}")
for module in sorted(os.listdir(results), key=lambda m: os.path.getmtime(os.path.join(results, m))):
    out = os.path.join(results, module, "mutants.out")
    if not os.path.isdir(out):
        continue
    before = lines(os.path.join(out, "previously_caught.txt"))
    caught, missed, unviable, timeout = (lines(os.path.join(out, f"{v}.txt")) for v in ("caught", "missed", "unviable", "timeout"))
    try:
        with open(os.path.join(out, "mutants.json")) as f:
            todo = len(json.load(f))
        left = todo - caught - missed - unviable - timeout
    except (OSError, ValueError):
        todo = left = "?"
    print(f"{module:<14}{before:>11}{todo:>10}{caught:>9}{missed:>7}{unviable:>12}{timeout:>7}{left:>9}")
PY
    ;;
  *)
    sed -n '2,12p' "$0"
    ;;
esac
