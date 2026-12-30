# Migrations : où est le code, quels tests

Réécrit le 2026-12-19. Chemins relatifs à
[runique_cli/src/migration/](../../runique/runique_cli/src/migration/) sauf indication contraire.

## Du besoin au code

| Besoin | Code |
|---|---|
| lire `.env`, cargo, moteur, se connecter | [master/](../../runique/runique_cli/src/master/) |
| lire modèles, blocs, snapshots, statuts | [builder_data/read/](../../runique/runique_cli/src/migration/builder_data/read/) |
| trouver ce qui change | `find` de chaque type dans [data/](../../runique/runique_cli/src/migration/data/), appelés par [builder_data/](../../runique/runique_cli/src/migration/builder_data/) |
| pertes de données, question | [utils/treat/destructive/](../../runique/runique_cli/src/migration/utils/treat/destructive/) |
| ordre des fichiers, pause | [orchestrator/builder_order/](../../runique/runique_cli/src/migration/orchestrator/builder_order/) |
| texte des fichiers | [orchestrator/treat/build/](../../runique/runique_cli/src/migration/orchestrator/treat/build/), puis le `write` de chaque type |
| inverse d'une instruction | [utils/treat/down/inverse.rs](../../runique/runique_cli/src/migration/utils/treat/down/inverse.rs) |
| ce que le fichier généré appelle | [runtime/](../../runique/runique_cli/src/migration/runtime/), noms définitifs |
| transaction par moteur | [utils/launch/run_migrator.rs](../../runique/runique_cli/src/migration/utils/launch/run_migrator.rs) |
| snapshots et `changed_from` après un `up` | [up/apply/](../../runique/runique_cli/src/migration/up/apply/) |
| lot tout ou rien, reprise | [runique_atomic](../../runique/runique_atomic/) |
| tables du framework, 7 migrations | [table_runique/](../../runique/src/table_runique/) et [eihwaz_migration.rs](../../runique/runique_cli/src/table_runique/eihwaz_migration.rs) |

## Fonctions du `runtime`, par moteur

| Fonction | PostgreSQL | MySQL | SQLite |
|---|---|---|---|
| `create_enum_type` | créé s'il manque | rien | rien |
| `drop_enum_type` | supprimé si aucune colonne ne l'emploie | rien | rien |
| `rename_enum_type` | `ALTER TYPE … RENAME TO` | rien | rien |
| `add_enum_value` | type remplacé | rien | rien |
| `rename_enum_value` | dans le type | lignes mises à jour | lignes mises à jour |
| `merge_enum_value` | lignes, puis type remplacé | lignes mises à jour | lignes mises à jour |
| `add_foreign_key`, `remove_foreign_key` | en place | en place | table reconstruite |
| `drop_foreign_key`, des migrations d'avant | en place, par son nom | idem | refus : SQLite ne garde pas le nom |
| `rename_foreign_key` | retirée puis remise | retirée puis remise | rien |
| `key_changes_supported`, des migrations d'avant | oui | oui | oui |
| `drop_unique` | contrainte retirée | index retiré, un index simple posé avant si une clé en dépend | rien, `rebuild_table` s'en charge |
| `rebuild_table` | rien | rien | table reconstruite |
| `drop_column` | en place | en place | en place, ou table reconstruite si la colonne est unique ou porte une clé |
| `drop_index` | en place | en place, un index prêté à la clé qui en dépend | en place |
| `text_default` | la valeur | une expression | la valeur |

## Tests qui exécutent les migrations

| Sujet | Fichier | Moteurs |
|---|---|---|
| les cas du banc, `up`, `down`, `up` | [tests/cases/](../../runique/runique_cli/src/migration/tests/cases/) | les trois |
| les mêmes, arrêtés après chaque instruction | [stopped_halfway.rs](../../runique/runique_cli/src/migration/tests/cases/stopped_halfway.rs) | MySQL |
| les fichiers après un `down` | [rolled_back_files.rs](../../runique/runique_cli/src/migration/tests/commands/rolled_back_files.rs) | les trois |
| enum : ajout, renommage, fusion, retour | [test_enum_migrations_multi_db.rs](../../runique/tests/migration/test_enum_migrations_multi_db.rs) | les trois |
| colonne obligatoire ajoutée | [test_required_column_multi_db.rs](../../runique/tests/migration/test_required_column_multi_db.rs) | les trois |
| colonne rendue obligatoire | [test_made_required_multi_db.rs](../../runique/tests/migration/test_made_required_multi_db.rs) | les trois |
| table renommée, aller et retour | [test_rename_table_multi_db.rs](../../runique/tests/migration/test_rename_table_multi_db.rs) | les trois |
| type enum et table supprimée | [test_drop_table_multi_db.rs](../../runique/tests/migration/test_drop_table_multi_db.rs) | les trois |
| clé ajoutée, retirée | [test_runtime_keys_multi_db.rs](../../runique/tests/migration/test_runtime_keys_multi_db.rs) | les trois |
| lancement tout ou rien | [test_launch_transaction_multi_db.rs](../../runique/tests/migration/test_launch_transaction_multi_db.rs) | les trois |
| table reconstruite | [rebuild/tests.rs](../../runique/runique_cli/src/migration/data/table/rebuild/tests.rs) | SQLite |

## Fichiers vides

Une seule ligne, « Not written yet » :

| Dossier | Fichiers |
|---|---|
| `up/` | `treat/transaction` (déjà fait par `run_migrator`), `treat/compensation` (fait par `builder_rollback/mysql`) |
| `utils/treat/destructive/` | `collect_data`, `apply` |
| `builder_data/read/` | `collect_data/database`, `validate/anomalies` |
