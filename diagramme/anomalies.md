# Anomalies ouvertes

Révélées par la mise en diagramme et le suivi des flux de données. Seules les anomalies
**encore présentes dans le code** sont listées ici, vérifiées le **2026-12-13** (commit `9331d826a`). Les entrées
corrigées ou devenues sans objet (admin 3.x, chantiers CSRF, uploads, HSTS, formulaires…) ont
été retirées : leur historique est dans git (`git log -p -- diagramme/anomalies.md`) et dans
le CHANGELOG.

Classées par **type de problème** : un bug de logique, une migration à ajouter, un défaut
de documentation, un nom trompeur et une fonctionnalité annoncée mais absente ne se traitent pas
de la même façon. Sévérité (bugs seulement) : 🔴 bloquant/sécurité · 🟠 sérieux · 🟡 mineur.

## Bugs de logique : framework

| ID | Sév. | Anomalie | Localisation | Piste |
|----|------|----------|--------------|-------|
| **S2** | 🟠 | `save` relâche le verrou **avant** l'écriture en base (« Release the lock before the async DB writes ») : deux `save` concurrents d'une même session peuvent atteindre la base dans l'ordre inverse, et la sauvegarde garde l'état d'avant | [cleaning_store.rs](../runique/src/middleware/session/cleaning_store.rs) (`save`, `drop(guard)` puis `update_db_backup`) | sérialiser l'écriture par session, ou versionner l'enregistrement |
| **AM2** | 🟡 | Connexion (anonyme → compte, donc `cycle_id`) : **trois** écritures dans `eihwaz_sessions`. (1) le `session.save()` explicite passe par `create` du store → `persist_to_db` (`upsert_session`) ; (2) `RuniqueSessionStore::create` (upsert sur `cookie_id`) ; (3) la mise à jour de fin de requête (`update_db_backup`). Lu dans le code, non testé | [auth/session.rs](../runique/src/auth/session.rs) (`login`), [cleaning_store.rs](../runique/src/middleware/session/cleaning_store.rs) (`create`, `persist_to_db`, `update_db_backup`), [session_db.rs](../runique/src/middleware/session/session_db.rs) (`create`, `upsert_session`) | **À concevoir avec S2** : écriture unique par `persist_to_db` avec le store par défaut ; l'appel explicite reste la seule écriture d'un store personnalisé (révocation, S6). Piste : un trait de persistance selon le store |

## Bugs de logique : migration (`runique_cli`), migration générée ≠ base réelle

Vérifiées le 2026-12-13. **Testé** = le SQL que rend sea-query 1.0.2 (version du `Cargo.lock`)
pour le code généré a été exécuté sur Postgres 16, MySQL 8.4 (conteneurs jetables) et SQLite 3.46 ;
**lu** = vérifié dans le code seulement. Chemins relatifs à
[runique/runique_cli/src/migration/](../runique/runique_cli/src/migration/). Les ID `M-*`
reprennent la numérotation du registre des constats du chantier migration.

| ID | Sév. | Anomalie | Localisation |
|----|------|----------|--------------|
| **M-B1** | 🟠 | *Lu.* SQLite : toute redéfinition de colonne (nullable, unique, longueur, défaut) est ignorée. Le corps est mis sous `unless_sqlite` avec un commentaire WARNING dans le fichier généré, sans message CLI ; le snapshot prend pourtant la nouvelle définition au `up` (écrit depuis les modèles, `up/apply/mod.rs`) | [data/column/update/write.rs](../runique/runique_cli/src/migration/data/column/update/write.rs), [data/unless_sqlite.rs](../runique/runique_cli/src/migration/data/unless_sqlite.rs) |
| **M-B2** | 🟠 | *Lu.* Changement de type non migré : seul `modify_column_type` est appelé (un commentaire « Manual migration required »), donc les autres changements de la même colonne (nullable, défaut, unique, longueur) sont perdus ; pas d'inverse au down. Un avertissement CLI existe (`warn_unmigrated_type_changes`) | [orchestrator/treat/build/alter.rs](../runique/runique_cli/src/migration/orchestrator/treat/build/alter.rs), [data/column/update/type_change.rs](../runique/runique_cli/src/migration/data/column/update/type_change.rs), [utils/treat/down/inverse.rs](../runique/runique_cli/src/migration/utils/treat/down/inverse.rs) (`Modify::ColumnType`) |
| **M-B3** | 🟠 | *Testé.* Unique : `.unique_key()` n'est écrit que si `to.unique`, et rien ne retire l'unicité. (1) Une colonne déjà unique redéfinie (longueur…) reçoit une **2ᵉ** contrainte : Postgres `ADD UNIQUE` → `t_email_key1`, MySQL `MODIFY … UNIQUE` → index `email_2`. (2) Le retour à non-unique (`modify_column` sans `.unique_key()`, aussi le down d'un ajout d'unicité) **ne retire rien** sur les deux moteurs : les doublons restent refusés. Le test `alter_unique_via_modify_column` affirme le contraire (« down must drop the unique ») : il ne vérifie que le texte généré | [data/column/update/write.rs](../runique/runique_cli/src/migration/data/column/update/write.rs), [tests/generate/alter_unique.rs](../runique/runique_cli/src/migration/tests/generate/alter_unique.rs) |
| **M-B4** | 🟠 | *Lu.* Valeur d'enum retirée ou fusionnée : rien n'est exécuté, un WARNING seulement, même avec `change_to`. La doc du DSL promet que les lignes sont remises au défaut : doc et code se contredisent (voir M-C2) | [data/enum_value/delete/write.rs](../runique/runique_cli/src/migration/data/enum_value/delete/write.rs), [runique_dsl/src/parser/enum_default.rs](../runique/runique_dsl/src/parser/enum_default.rs) |
| **M-B5** | 🟠 | *Testé.* `ADD COLUMN` sur une table **qui a des lignes** : SQLite refuse NOT NULL sans défaut, UNIQUE et `DEFAULT CURRENT_TIMESTAMP` (les deux premiers passent sur table vide, UNIQUE jamais) ; Postgres refuse NOT NULL sans défaut ; MySQL accepte tout mais remplit en silence la colonne NOT NULL avec `''`. Aucune variante de `DestructiveItem` ne le signale à makemigrations : l'échec arrive au `up` | [data/column/render_column_def.rs](../runique/runique_cli/src/migration/data/column/render_column_def.rs), [utils/treat/destructive/treat/destructive.rs](../runique/runique_cli/src/migration/utils/treat/destructive/treat/destructive.rs) |
| **M-B6** | 🟠 | *Lu* (le SQL de la colonne recréée est celui de M-B5, testé). Le down recrée vide ce qui a été supprimé : colonne recréée vide (même problème que M-B5), table recréée vide depuis son snapshot ; une valeur d'enum ajoutée n'a pas d'inverse | [utils/treat/down/inverse.rs](../runique/runique_cli/src/migration/utils/treat/down/inverse.rs) |
| **M-B7** | 🟡 | *Testé.* MySQL : une colonne qui entre dans un enum ou en sort perd NOT NULL et son défaut. Sous MySQL l'enum est stocké en `String` : le fichier rend `MODIFY COLUMN state varchar(255)`, et une colonne `NOT NULL DEFAULT 'Draft'` devient `NULL`, sans défaut. Le commentaire du générateur ne raisonne que pour Postgres | [data/enum_column/update/write.rs](../runique/runique_cli/src/migration/data/enum_column/update/write.rs) |
| **M-B8** | 🟠 | *Testé.* Postgres : un `up` qui ajoute une valeur d'enum et l'utilise comme défaut (nouvelle table ou colonne) échoue toujours. `run_migrator` passe **tous** les fichiers en attente dans une seule transaction. Dans l'ordre de `data/order.rs` (`CreateTable` / `ModifyColumns` avant `CreateEnumValues`) : `invalid input value for enum`. Dans l'ordre inverse : `unsafe use of new value … must be committed before they can be used`. La transaction annule tout proprement | [utils/launch/run_migrator.rs](../runique/runique_cli/src/migration/utils/launch/run_migrator.rs), [data/order.rs](../runique/runique_cli/src/migration/data/order.rs) |
| **M-B9** | 🟡 | *Testé* (Postgres : simple `NOTICE … already exists, skipping`, l'ancienne structure reste). Une table déjà présente avec une autre structure passe sans erreur (`.if_not_exists()`) | [data/table/create/write.rs](../runique/runique_cli/src/migration/data/table/create/write.rs) |
| **M-C4** | 🟡 | *Lu.* La raison de l'erreur est perdue : le `.ok()` ne laisse que `SNAPSHOT_UNREADABLE` | [builder_data/read/collect_data/snapshots/read_all_enum_snapshots.rs](../runique/runique_cli/src/migration/builder_data/read/collect_data/snapshots/read_all_enum_snapshots.rs) |

## Migrations à ajouter : tables du framework

| ID | Manque | Localisation | Piste |
|----|--------|--------------|-------|
| **D3** | Index absents des migrations du framework, utiles aux requêtes de purge : `eihwaz_sessions(user_id)` (Postgres n'indexe pas une FK tout seul) et `eihwaz_reset_tokens(expires_at)`. `eihwaz_history` a ses index `(resource_key, object_pk)` et `(user_id)` | [auth/migrations_table.rs](../runique/src/auth/migrations_table.rs) | **À ajouter** : nouvelle migration du framework (`m000000_000006…`), la migration des sessions étant déjà appliquée partout |

## Documentation : pas de défaut de code

| ID | Défaut | Localisation | Piste |
|----|--------|--------------|-------|
| **D4/S4** | `eihwaz_sessions` porte deux identifiants, `cookie_id` (unique) et `session_id`, sans explication dans la doc | [auth/migrations_table.rs](../runique/src/auth/migrations_table.rs) (`create_eihwaz_sessions_table`) | documenter le rôle de chacun |
| **M-C1** | *Lu.* Doc de `orchestrator::run` : un nouveau run « takes the place of the migrations still waiting ». En réalité `validate_waiting` refuse dès qu'une migration est `NeverApplied`, `NotAppliedHere` ou `NotFinished` | [orchestrator/mod.rs](../runique/runique_cli/src/migration/orchestrator/mod.rs), [builder_data/read/validate/waiting/mod.rs](../runique/runique_cli/src/migration/builder_data/read/validate/waiting/mod.rs) | corriger le commentaire |
| **M-C2** | *Lu.* Doc de `validate_enum_defaults` : promet que les lignes d'une valeur retirée reprennent le défaut, ce que la migration ne fait pas (M-B4) | [runique_dsl/src/parser/enum_default.rs](../runique/runique_dsl/src/parser/enum_default.rs) | à trancher avec M-B4 : la doc suit le code, ou le code tient la promesse |

## Nommage : pas de défaut de logique

| ID | Défaut | Localisation | Piste |
|----|--------|--------------|-------|
| **E1** | `enable_debug_errors` / `with_debug_errors` : nom trompeur. Le middleware d'erreurs est toujours monté (c'est `config.debug` qui décide du contenu) ; le désactiver retire **toutes** les pages d'erreur, pas seulement le détail de débogage | [middleware/config/mod.rs](../runique/src/middleware/config/mod.rs), [app/staging/middleware.rs](../runique/src/app/staging/middleware.rs) (`with_debug_errors`) | renommer (rupture, version majeure) ou documenter |

## Fonctionnalité annoncée, non écrite

| ID | Manque | Localisation | Piste |
|----|--------|--------------|-------|
| **A7** | La porte annonce un 3ᵉ niveau, « les règles métier du développeur, qui ne peuvent que restreindre », mais seulement dans ses commentaires : aucune API publique ne permet encore d'en déclarer une ; `Scope::All` (`rights.rs`) évoque même un « business filter » de la ressource qui n'existe nulle part (pas d'équivalent de `get_queryset` de Django pour un prédicat arbitraire, région, statut…) | [auth/gate/mod.rs](../runique/src/auth/gate/mod.rs), [auth/gate/rights.rs](../runique/src/auth/gate/rights.rs) | concevoir l'API (restrictive uniquement) ; backlog framework. Testé par MCP, **aucun test automatisé** |

## Comportements documentés et limites connues

| ID | Comportement | Où c'est dit |
|----|--------------|--------------|
| **S1** | Les sessions anonymes (jeton CSRF, messages flash) ne vivent qu'en mémoire : perdues au redémarrage, absentes d'une autre instance ; un formulaire public ouvert avant échoue au contrôle CSRF, avec le message `csrf.invalid_or_missing` | `docs/*/session/14-sessions.md`, `docs/*/session/store/store.md` |

## Hors scope : contournement du contrat

Un constat qui n'existe que si le développeur sort volontairement du chemin de Runique : il définit
alors lui-même son pipeline, et sa sécurité relève de lui. Ce n'est ni un bug ni une limite de
Runique ; ne pas le re-signaler comme tel.

| ID | Contournement | Contrat de Runique |
|----|---------------|--------------------|
| **C7** | Le développeur lit le corps avec un extracteur Axum (`Form<T>`, `Multipart`) au lieu d'un formulaire Runique : le jeton CSRF n'est alors pas vérifié par Runique | Un formulaire se lit par `request.form()` / un formulaire Runique : Prisme vérifie le jeton (`csrf_valid`), `ValidationForm` passe par `is_valid()`, et le middleware refuse en plus un formulaire `cross-site`/`same-site` ([middleware/security/csrf.rs](../runique/src/middleware/security/csrf.rs), [forms/prisme/extractor.rs](../runique/src/forms/prisme/extractor.rs)). Décidé par Sébastien le 2026-12-13 |

## Résolues depuis la passe du 2026-11-12

| ID | Anomalie | Preuve dans le code |
|----|----------|---------------------|
| **IM1** | `init_migrate::write` écrivait le crate `migration/` fichier par fichier | Le crate est écrit par `runique new` seul, dans le même lot atomique que le projet (`AtomicBuilder`) : [new_project/mod.rs](../runique/runique_cli/src/new_project/mod.rs) (`write_project_files`), [utils/init_migrate.rs](../runique/runique_cli/src/utils/init_migrate.rs) (`files`). Aucune commande ne l'écrit plus, le master refuse un projet sans lui |
| **MG1** | `makemigrations` créait le crate `migration/` avant les contrôles destructifs | Même raison qu'IM1 : `makemigrations` n'écrit plus le crate |
| **DUP1** | `to_snake_case` en trois versions | Une seule fonction, `snake_case` ([runique_dsl/src/transform_name.rs](../runique/runique_dsl/src/transform_name.rs)), utilisée par le CLI |
| **DC2** | `detect_col_type_builder` : code mort | La fonction n'existe plus (ancien `runique/src/migration/` supprimé) |

## Faux positifs (ne pas re-signaler)

| ID | Hypothèse | Réalité vérifiée |
|----|-----------|------------------|
| **M1/AM1** | `makemigrations` ne gérerait pas les `ALTER COLUMN` | Faux : les colonnes modifiées sont trouvées ([data/column/update/find.rs](../runique/runique_cli/src/migration/data/column/update/find.rs)) et écrites en `modify_column` ([orchestrator/treat/build/alter.rs](../runique/runique_cli/src/migration/orchestrator/treat/build/alter.rs)). Seul le changement de **type** reste manuel (M-B2). |
| **AM2 (divergence)** | `session_id` divergent entre `create` et la sauvegarde | Faux : la mise à jour ne touche jamais `session_id`. Seule reste la double écriture (AM2 ci-dessus). |
| **TR1** | `ErrorContext` exposé en production | Faux : le rendu détaillé dépend de `config.debug` ([middleware/errors/error.rs](../runique/src/middleware/errors/error.rs)). |
| **D2** | `eihwaz_history.user_id` sans clé étrangère | Voulu et documenté dans le code (`create_eihwaz_history_table`) : l'historique survit à la suppression du compte. |
