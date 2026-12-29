# Anomalies ouvertes

Révélées par la mise en diagramme et le suivi des flux de données. Seules les anomalies
**encore présentes dans le code** sont listées ici, vérifiées le **2026-12-13** (commit `9331d826a`), la partie migration le **2026-12-19**. Les entrées
corrigées ou devenues sans objet (admin 3.x, chantiers CSRF, uploads, HSTS, formulaires…) ont
été retirées : leur historique est dans git (`git log -p -- diagramme/anomalies.md`) et dans
le CHANGELOG.

Classées par **type de problème** : un bug de logique, un défaut
de documentation, un nom trompeur et une fonctionnalité annoncée mais absente ne se traitent pas
de la même façon. Sévérité (bugs seulement) : 🔴 bloquant/sécurité · 🟠 sérieux · 🟡 mineur.

## Bugs de logique : framework

| ID | Sév. | Anomalie | Localisation | Piste |
|----|------|----------|--------------|-------|
| **S2** | 🟠 | `save` range la session en mémoire (`keep`), **puis** écrit en base sans verrou : deux `save` concurrents d'une même session peuvent atteindre la base dans l'ordre inverse, et la sauvegarde garde l'état d'avant | [cleaning_store.rs](../runique/src/auth/session/store/cleaning_store.rs) (`save` : `keep` puis `update_db_backup`) | sérialiser l'écriture par session, ou versionner l'enregistrement |
| **AM2** | 🟡 | Connexion (anonyme → compte, donc `cycle_id`) : **trois** écritures dans `eihwaz_sessions`. (1) le `session.save()` explicite passe par `create` du store → `persist_to_db` (`upsert_session`) ; (2) `RuniqueSessionStore::create` (upsert sur `cookie_id`) ; (3) la mise à jour de fin de requête (`update_db_backup`). Lu dans le code, non testé | [auth/session/login.rs](../runique/src/auth/session/login.rs) (`login`), [cleaning_store.rs](../runique/src/auth/session/store/cleaning_store.rs) (`create`, `persist_to_db`, `update_db_backup`), [session_db.rs](../runique/src/auth/session/store/session_db.rs) (`create`, `upsert_session`) | **À concevoir avec S2** : écriture unique par `persist_to_db` avec le store par défaut ; l'appel explicite reste la seule écriture d'un store personnalisé (révocation, S6). Piste : un trait de persistance selon le store |

## Bugs de logique : migration (`runique_cli`)

Repris le 2026-12-19. Description, preuve et fichier de chaque cas :
[flux/makemigrations-4-1-cas.md](flux/makemigrations-4-1-cas.md#ce-qui-reste).

| ID | Sév. | Moteur | Sens | Anomalie |
|----|------|--------|------|----------|
| **M-C4** | 🟡 | tous | `makemigrations` | snapshot d'enum illisible : la raison est perdue (`.ok()` dans [read_all_enum_snapshots.rs](../runique/runique_cli/src/migration/builder_data/read/collect_data/snapshots/read_snapshots/read_all_enum_snapshots.rs)) |

## Documentation : pas de défaut de code

| ID | Défaut | Localisation | Piste |
|----|--------|--------------|-------|
| **D4/S4** | `eihwaz_sessions` porte deux identifiants, `cookie_id` (unique) et `session_id`, sans explication dans la doc | [table_runique/eihwaz_sessions.rs](../runique/src/table_runique/eihwaz_sessions.rs) (`create_eihwaz_sessions_table`) | documenter le rôle de chacun |

## Nommage : pas de défaut de logique

| ID | Défaut | Localisation | Piste |
|----|--------|--------------|-------|
| **E1** | `with_debug_errors` : nom trompeur. Le réglage est `delivery.error_pages`, `true` par défaut (c'est `config.debug` qui décide du contenu) ; le désactiver retire **toutes** les pages d'erreur, pas seulement le détail de débogage | [delivery_config.rs](../runique/src/config/server/delivery/delivery_config.rs), [app/staging/middleware_staging.rs](../runique/src/app/staging/middleware_staging.rs) (`with_debug_errors`) | renommer (rupture, version majeure) ou documenter |

## Fonctionnalité annoncée, non écrite

| ID | Manque | Localisation | Piste |
|----|--------|--------------|-------|
| **A7** | La porte annonce un 3ᵉ niveau, « les règles métier du développeur, qui ne peuvent que restreindre », mais seulement dans ses commentaires : aucune API publique ne permet encore d'en déclarer une ; `Scope::All` (`rights.rs`) évoque même un « business filter » de la ressource qui n'existe nulle part (pas d'équivalent de `get_queryset` de Django pour un prédicat arbitraire, région, statut…) | [auth/gate/mod.rs](../runique/src/auth/gate/mod.rs), [auth/gate/decision/rights.rs](../runique/src/auth/gate/decision/rights.rs) | concevoir l'API (restrictive uniquement) ; backlog framework. Testé par MCP, **aucun test automatisé** |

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
| **C7** | Le développeur lit le corps avec un extracteur Axum (`Form<T>`, `Multipart`) au lieu d'un formulaire Runique : le jeton CSRF n'est alors pas vérifié par Runique | Un formulaire se lit par `request.form()` / un formulaire Runique : Prisme vérifie le jeton (`csrf_valid`), `ValidationForm` passe par `is_valid()`, et le middleware refuse en plus un formulaire `cross-site`/`same-site` ([security/csrf/middleware.rs](../runique/src/security/csrf/middleware.rs), [forms/prisme/extractor.rs](../runique/src/forms/prisme/extractor.rs)). Décidé par Sébastien le 2026-12-13 |

## Résolues depuis la passe du 2026-11-12

| ID | Anomalie | Preuve dans le code |
|----|----------|---------------------|
| **IM1** | `init_migrate::write` écrivait le crate `migration/` fichier par fichier | Le crate est écrit par `runique new` seul, dans le même lot atomique que le projet (`AtomicBuilder`) : [new_project/project_files.rs](../runique/runique_cli/src/new_project/project_files.rs) (`write_project_files`), [utils/migration_crate.rs](../runique/runique_cli/src/utils/migration_crate.rs) (`files`). Aucune commande ne l'écrit plus, le master refuse un projet sans lui |
| **MG1** | `makemigrations` créait le crate `migration/` avant les contrôles destructifs | Même raison qu'IM1 : `makemigrations` n'écrit plus le crate |
| **DUP1** | `to_snake_case` en trois versions | Une seule fonction, `snake_case` ([runique_dsl/src/transform_name.rs](../runique/runique_dsl/src/transform_name.rs)), utilisée par le CLI |
| **DC2** | `detect_col_type_builder` : code mort | La fonction n'existe plus (ancien `runique/src/migration/` supprimé) |
| **M-B10** à **M-B19** | Colonne unique sous SQLite, enum renommé en défaut, enum laissé en base, passage d'un enum à un autre, index et clés sous MySQL, défaut d'un texte long, noms échangés, `down` d'une colonne renommée | Un cas chacun, lancé sur les trois moteurs : [tests/cases/](../runique/runique_cli/src/migration/tests/cases/) |
| **M-C1** | `makemigrations` relancé avant `migration up` s'arrêtait, alors que sa doc et le CHANGELOG annoncent le remplacement | Les migrations jamais appliquées sont remplacées : [treat/replace_waiting.rs](../runique/runique_cli/src/migration/orchestrator/treat/replace_waiting.rs) |
| **M-B1** à **M-B5**, **M-B7**, **M-B8** | Redéfinition de colonne sous SQLite, changement de type, unicité, valeur d'enum fusionnée, colonne obligatoire ajoutée, enum sous MySQL, valeur d'enum ajoutée et employée dans le même `up` | Repris dans [makemigrations-4-1-cas.md](flux/makemigrations-4-1-cas.md) ; détail dans le CHANGELOG |
| **D3** | Index absents sur `eihwaz_sessions(user_id)` et `eihwaz_reset_tokens(expires_at)` | Migration `m000000_000007_runique_eihwaz_indexes` ([table_runique/eihwaz_indexes.rs](../runique/src/table_runique/eihwaz_indexes.rs)) |

## Faux positifs (ne pas re-signaler)

| ID | Hypothèse | Réalité vérifiée |
|----|-----------|------------------|
| **M1/AM1** | `makemigrations` ne gérerait pas les `ALTER COLUMN` | Faux : les colonnes modifiées sont trouvées ([data/column/update/find.rs](../runique/runique_cli/src/migration/data/column/update/find.rs)) et écrites en `modify_column` ([orchestrator/treat/build/generated_files/alter.rs](../runique/runique_cli/src/migration/orchestrator/treat/build/generated_files/alter.rs)). Un changement de type l'est aussi, avec conversion des valeurs. |
| **AM2 (divergence)** | `session_id` divergent entre `create` et la sauvegarde | Faux : la mise à jour ne touche jamais `session_id`. Seule reste la double écriture (AM2 ci-dessus). |
| **TR1** | `ErrorContext` exposé en production | Faux : le rendu détaillé dépend de `config.debug` ([middleware/errors/error_pages.rs](../runique/src/middleware/errors/error_pages.rs)). |
| **D2** | `eihwaz_history.user_id` sans clé étrangère | Voulu et documenté dans le code (`create_eihwaz_history_table`) : l'historique survit à la suppression du compte. |
