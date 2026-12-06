# Résultats cargo-mutants de runique

Branche orpheline : uniquement des résultats de passes de mutants, sans le code.
Les deux machines (fixe Windows, portable Linux) y déposent leurs résultats.

## Passe terminée (fixe Windows, 06/12/2026 15:54)

Code jugé : commit `532bc490` (makemigration) **+ modifications locales non commitées**,
fournies dans `sources-locales.patch` (create_superuser : questions injectables `Prompter`,
boucle infinie sans terminal corrigée, nouveaux tests ; clé i18n `cli.superuser.error.no_answer` ;
`opt-level = 3` des crates de hachage en debug ; `test_sea_migrate.rs`).
Les noms de mutants (`fichier:ligne:colonne`) portent sur ce code-là :
appliquer le patch sur 532bc490 pour retrouver les mêmes lignes.

- `runique-cli` : jugé sur ce code le 05/12 (17:53-22:20).
- `runique` : jugé sur 532bc490 (identique pour runique/src), terminé le 06/12 à 15:54.
- Suite complète de `runique-cli` après la passe : 1 218 tests passés, 0 échec (`rapports/tests-runique-cli-0612.log`).
- 239 survivants (ratés + délais) : `rapports/survivants-0612.md` ; rapport brut détaillé : `rapports/rapport-rates-0612-brut.md`.

| module | reportés (previously_caught) | attrapés | ratés | non compilables | délais |
|---|---|---|---|---|---|
| cli-builder_data | 1740 | 37 | 0 | 1 | 0 |
| cli-data | 1740 | 2 | 12 | 0 | 0 |
| cli-orchestrator | 1740 | 0 | 14 | 0 | 3 |
| cli-migration | 1740 | 1 | 17 | 0 | 0 |
| cli-autres | 1740 | 69 | 74 | 7 | 0 |
| router | 4370 | 0 | 0 | 0 | 0 |
| autres | 4370 | 35 | 1 | 8 | 0 |
| http | 4370 | 2 | 2 | 1 | 0 |
| config | 4370 | 2 | 0 | 0 | 0 |
| errors | 4370 | 0 | 0 | 0 | 0 |
| macros | 4370 | 0 | 0 | 0 | 0 |
| runique_test | 4370 | 4 | 0 | 0 | 0 |
| log | 4370 | 14 | 0 | 0 | 0 |
| templates | 4370 | 11 | 1 | 0 | 0 |
| db | 4370 | 5 | 8 | 0 | 0 |
| security | 4370 | 112 | 4 | 3 | 0 |
| schema | 4370 | 0 | 0 | 0 | 0 |
| app | 4370 | 75 | 8 | 4 | 0 |
| middleware | 4370 | 36 | 7 | 0 | 1 |
| auth | 4517 | 7 | 19 | 0 | 0 |
| admin | 4370 | 87 | 14 | 0 | 0 |
| forms | 4370 | 131 | 28 | 19 | 2 |
| pk-big | 144 | 47 | 13 | 13 | 0 |
| pk-uuid | 144 | 49 | 11 | 13 | 0 |

Remarques :
- Passe sous Windows : le code `#[cfg(unix)]` n'y est pas compilé ; certains ratés en dépendent
  (ex. `hash_via_provider` de create_superuser.rs, `forms/prisme/multipart.rs`).
- Les 13 faux délais de `auth` (tests de hachage trop lents sous 8 copies) ont été rejugés après
  `opt-level = 3` sur les crates de hachage et `--timeout 1500`.
- `rapports/rapport-rates-final-8c67c0cc.md` : les 392 ratés analysés de l'ancienne passe (8c67c0cc).

## Utiliser ces résultats

`cargo mutants --iterate -o <dossier>` saute les mutants listés dans `previously_caught.txt`,
`caught.txt` et `unviable.txt` du dossier `<dossier>/mutants.out/`, **à nom identique**
(fichier:ligne:colonne). Sur un autre commit, reporter d'abord les verdicts avec
`outils/rebase.py` (clé = fichier + texte de mutation + rang, sans la ligne ; `--force=` pour
retester en entier les fichiers dont du code a changé).

`outils/mutants.ps1` : le script de passe du fixe Windows (modules, délais, reprise), à
transposer dans `scripts/mutants.sh` du portable.
