"""Report des verdicts (caught/unviable) d'une ancienne passe sur les noms du
nouveau code : une mutation identique (même fichier, même texte de mutation,
même rang parmi ses homonymes) seulement décalée de ligne n'est pas retestée.
Écrit <module>/mutants.out/previously_caught.txt dans le dossier de résultats.
"""
import re, sys, os, glob
from collections import defaultdict

old_dir, extra_dir, new_cli, new_rq, out_dir = sys.argv[1:6]
opts = sys.argv[6:]
dry = '--dry' in opts
# --only runique : ne touche pas aux modules runique-cli (déjà jugés).
only_rq = '--only-runique' in opts
# --only-cli : ne touche pas aux modules runique (passe en cours ou acquis).
only_cli = '--only-cli' in opts
# --force a.rs,b.rs : fichiers dont le code a changé (pas seulement des ajouts) :
# tout y est retesté, aucun verdict reporté.
force = set()
for o in opts:
    if o.startswith('--force='):
        force |= set(x for x in o[len('--force='):].split(',') if x)

LC = re.compile(r'^(\S+?\.rs):(\d+):(\d+):\s*(.*)$')
CLI_MODS = ['cli-builder_data', 'cli-data', 'cli-orchestrator', 'cli-migration', 'cli-autres']
RQ_MODS = ['router', 'autres', 'http', 'config', 'errors', 'macros', 'runique_test', 'log',
           'templates', 'db', 'security', 'schema', 'app', 'middleware', 'auth', 'admin', 'forms']
PK_MODS = ['pk-big', 'pk-uuid']

def rd(p):
    if not os.path.exists(p):
        return []
    return [l.strip() for l in open(p, encoding='utf-8-sig', errors='replace') if l.strip()]

def keyed(names):
    """nom complet -> clé sans ligne, numérotée par ordre de position."""
    parsed = []
    for n in set(names):
        m = LC.match(n)
        if m:
            parsed.append((m.group(1), int(m.group(2)), int(m.group(3)), m.group(4), n))
    parsed.sort()
    cnt = defaultdict(int); res = {}
    for f, l, c, t, n in parsed:
        k = (f, t); cnt[k] += 1
        res[n] = (f, t, cnt[k])
    return res

def old_sets(mods, base):
    allnames, ok = [], set()
    for mod in mods:
        d = os.path.join(base, mod, 'mutants.out')
        good = rd(os.path.join(d, 'caught.txt')) + rd(os.path.join(d, 'unviable.txt')) + rd(os.path.join(d, 'previously_caught.txt'))
        bad = rd(os.path.join(d, 'missed.txt')) + rd(os.path.join(d, 'timeout.txt'))
        ok.update(good); allnames += good + bad
    return allnames, ok

def exact_ok(mods, bases):
    ok = set()
    for base in bases:
        for mod in mods:
            d = os.path.join(base, mod, 'mutants.out')
            ok.update(rd(os.path.join(d, 'caught.txt')) + rd(os.path.join(d, 'unviable.txt')) + rd(os.path.join(d, 'previously_caught.txt')))
    return ok

def plan(new_list, mods, exact_bases):
    allnames, ok = old_sets(mods, old_dir)
    kold = keyed(allnames)
    ok_keys = {kold[n] for n in ok if n in kold}
    exact = exact_ok(mods, exact_bases) | ok
    knew = keyed(new_list)
    skip = [n for n in new_list if n in exact or knew.get(n) in ok_keys]
    return [n for n in skip if n.split(':', 1)[0] not in force]

new_c, new_r = rd(new_cli), rd(new_rq)
groups = [] if only_rq else [(CLI_MODS, new_c, 'runique-cli')]
if not only_cli:
    groups.append((RQ_MODS, new_r, 'runique'))
    for mod in PK_MODS:
        groups.append(([mod], new_r, mod))

for mods, new_list, label in groups:
    skip = plan(new_list, mods, [old_dir, extra_dir, out_dir])
    print(f'{label:12} nouveaux {len(new_list):5}  sautés {len(skip):5}  à tester {len(new_list) - len(skip):5}')
    if dry:
        continue
    targets = mods if label not in ('runique-cli', 'runique') else mods
    for mod in targets:
        d = os.path.join(out_dir, mod, 'mutants.out')
        os.makedirs(d, exist_ok=True)
        prev = set(rd(os.path.join(d, 'previously_caught.txt')))
        with open(os.path.join(d, 'previously_caught.txt'), 'w', encoding='utf-8', newline='\n') as f:
            f.write('\n'.join(sorted(prev | set(skip))) + '\n')
        for extra in ('caught.txt', 'unviable.txt'):
            p = os.path.join(d, extra)
            if not os.path.exists(p):
                open(p, 'w').close()
