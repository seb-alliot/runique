# Résultats cargo-mutants de runique

Branche orpheline : uniquement des résultats de passes de mutants, sans le code.
Les deux machines (fixe Windows, portable Linux) y déposent leurs résultats.

## Passe en cours (fixe Windows, arrêtée le 06/12/2026 01:06, reprise prévue)

Code jugé : commit `532bc490` (makemigration) **+ modifications locales non commitées**,
fournies dans `sources-locales.patch` (create_superuser : questions injectables `Prompter`,
boucle infinie sans terminal corrigée, nouveaux tests ; clé i18n `cli.superuser.error.no_answer` ;
`opt-level = 3` des crates de hachage en debug ; `test_sea_migrate.rs`).
Les noms de mutants (`fichier:ligne:colonne`) portent sur ce code-là :
appliquer le patch sur 532bc490 pour retrouver les mêmes lignes.

- `runique-cli` : jugé sur ce code le 05/12 (17:53-22:20).
- `runique` : modules terminés jugés sur 532bc490 (identique pour runique/src) ; `auth` en cours ;
  `admin`, `forms`, `pk-big`, `pk-uuid` pas commencés (leur `previously_caught.txt` contient
  les verdicts reportés depuis les passes précédentes par `outils/rebase.py`).

| module | état | reportés (previously_caught) | attrapés | ratés | non compilables | délais |
|---|---|---|---|---|---|---|
| cli-builder_data | terminé | 1740 | 37 | 0 | 1 | 0 |
| cli-data | terminé | 1740 | 2 | 12 | 0 | 0 |
| cli-orchestrator | terminé | 1740 | 0 | 14 | 0 | 3 |
| cli-migration | terminé | 1740 | 1 | 17 | 0 | 0 |
| cli-autres | terminé | 1740 | 69 | 74 | 7 | 0 |
| router | terminé | 4370 | 0 | 0 | 0 | 0 |
| autres | terminé | 4370 | 35 | 1 | 8 | 0 |
| http | terminé | 4370 | 2 | 2 | 1 | 0 |
| config | terminé | 4370 | 2 | 0 | 0 | 0 |
| errors | terminé | 4370 | 0 | 0 | 0 | 0 |
| macros | terminé | 4370 | 0 | 0 | 0 | 0 |
| runique_test | terminé | 4370 | 4 | 0 | 0 | 0 |
| log | terminé | 4370 | 14 | 0 | 0 | 0 |
| templates | terminé | 4370 | 11 | 1 | 0 | 0 |
| db | terminé | 4370 | 5 | 8 | 0 | 0 |
| security | terminé | 4370 | 112 | 4 | 3 | 0 |
| schema | terminé | 4370 | 0 | 0 | 0 | 0 |
| app | terminé | 4370 | 75 | 8 | 4 | 0 |
| middleware | terminé | 4370 | 36 | 7 | 0 | 1 |
| auth | en cours | 4517 | 0 | 0 | 0 | 0 |
| admin | pas commencé | 4370 | 0 | 0 | 0 | 0 |
| forms | pas commencé | 4370 | 0 | 0 | 0 | 0 |
| pk-big | pas commencé | 144 | 0 | 0 | 0 | 0 |
| pk-uuid | pas commencé | 144 | 0 | 0 | 0 | 0 |

Remarques :
- Passe sous Windows : le code `#[cfg(unix)]` n'y est pas compilé ; certains ratés en dépendent
  (ex. `hash_via_provider` de create_superuser.rs, `forms/prisme/multipart.rs`).
- Les 13 délais de `auth` jugés avant le 06/12 01:00 sont de faux délais (tests de hachage trop
  lents sous 8 copies, corrigé par `opt-level = 3` et `--timeout 1500`) : à retester.
- `rapports/rapport-rates-final-8c67c0cc.md` : les 392 ratés analysés de l'ancienne passe (8c67c0cc).

## Utiliser ces résultats

`cargo mutants --iterate -o <dossier>` saute les mutants listés dans `previously_caught.txt`,
`caught.txt` et `unviable.txt` du dossier `<dossier>/mutants.out/`, **à nom identique**
(fichier:ligne:colonne). Sur un autre commit, reporter d'abord les verdicts avec
`outils/rebase.py` (clé = fichier + texte de mutation + rang, sans la ligne ; `--force=` pour
retester en entier les fichiers dont du code a changé).

`outils/mutants.ps1` : le script de passe du fixe Windows (modules, délais, reprise), à
transposer dans `scripts/mutants.sh` du portable.
