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
| **S2** | 🟠 | `save` relâche le verrou **avant** l'écriture en base (« Release the lock before the async DB writes ») : deux `save` concurrents d'une même session peuvent atteindre la base dans l'ordre inverse, et la sauvegarde garde l'état d'avant | [cleaning_store.rs](../runique/src/middleware/session/cleaning_store.rs) (`save`, `drop(guard)` puis `update_db_backup`) | sérialiser l'écriture par session, ou versionner l'enregistrement |
| **AM2** | 🟡 | Connexion (anonyme → compte, donc `cycle_id`) : **trois** écritures dans `eihwaz_sessions`. (1) le `session.save()` explicite passe par `create` du store → `persist_to_db` (`upsert_session`) ; (2) `RuniqueSessionStore::create` (upsert sur `cookie_id`) ; (3) la mise à jour de fin de requête (`update_db_backup`). Lu dans le code, non testé | [auth/session.rs](../runique/src/auth/session.rs) (`login`), [cleaning_store.rs](../runique/src/middleware/session/cleaning_store.rs) (`create`, `persist_to_db`, `update_db_backup`), [session_db.rs](../runique/src/middleware/session/session_db.rs) (`create`, `upsert_session`) | **À concevoir avec S2** : écriture unique par `persist_to_db` avec le store par défaut ; l'appel explicite reste la seule écriture d'un store personnalisé (révocation, S6). Piste : un trait de persistance selon le store |

## Bugs de logique : migration (`runique_cli`)

Repris le 2026-12-19. Description, preuve et fichier de chaque cas :
[flux/makemigrations-4-1-cas.md](flux/makemigrations-4-1-cas.md#ce-qui-reste).

| ID | Sév. | Moteur | Sens | Anomalie |
|----|------|--------|------|----------|
| **M-B6** | 🟠 | tous | `down` | pas de valeur pour une colonne obligatoire recréée, un `nullable` redevenu obligatoire, une valeur d'enum ajoutée |
| **M-C4** | 🟡 | tous | `makemigrations` | snapshot d'enum illisible : la raison est perdue (`.ok()` dans [read_all_enum_snapshots.rs](../runique/runique_cli/src/migration/builder_data/read/collect_data/snapshots/read_all_enum_snapshots.rs)) |

## Documentation : pas de défaut de code

| ID | Défaut | Localisation | Piste |
|----|--------|--------------|-------|
| **D4/S4** | `eihwaz_sessions` porte deux identifiants, `cookie_id` (unique) et `session_id`, sans explication dans la doc | [auth/migrations_table.rs](../runique/src/auth/migrations_table.rs) (`create_eihwaz_sessions_table`) | documenter le rôle de chacun |
| **M-C1** | *Lu.* Doc de `orchestrator::run` : un nouveau run « takes the place of the migrations still waiting ». En réalité `validate_waiting` refuse dès qu'une migration est `NeverApplied`, `NotAppliedHere` ou `NotFinished` | [orchestrator/mod.rs](../runique/runique_cli/src/migration/orchestrator/mod.rs), [builder_data/read/validate/waiting/mod.rs](../runique/runique_cli/src/migration/builder_data/read/validate/waiting/mod.rs) | corriger le commentaire |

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
| **M-B10** à **M-B19** | Colonne unique sous SQLite, enum renommé en défaut, enum laissé en base, passage d'un enum à un autre, index et clés sous MySQL, défaut d'un texte long, noms échangés, `down` d'une colonne renommée | Un cas chacun, lancé sur les trois moteurs : [tests/cases/](../runique/runique_cli/src/migration/tests/cases/) |
| **M-B1** à **M-B5**, **M-B7**, **M-B8** | Redéfinition de colonne sous SQLite, changement de type, unicité, valeur d'enum fusionnée, colonne obligatoire ajoutée, enum sous MySQL, valeur d'enum ajoutée et employée dans le même `up` | Repris dans [makemigrations-4-1-cas.md](flux/makemigrations-4-1-cas.md) ; détail dans le CHANGELOG |
| **D3** | Index absents sur `eihwaz_sessions(user_id)` et `eihwaz_reset_tokens(expires_at)` | Migration `m000000_000007_runique_eihwaz_indexes` ([auth/migrations_table.rs](../runique/src/auth/migrations_table.rs)) |

## Faux positifs (ne pas re-signaler)

| ID | Hypothèse | Réalité vérifiée |
|----|-----------|------------------|
| **M1/AM1** | `makemigrations` ne gérerait pas les `ALTER COLUMN` | Faux : les colonnes modifiées sont trouvées ([data/column/update/find.rs](../runique/runique_cli/src/migration/data/column/update/find.rs)) et écrites en `modify_column` ([orchestrator/treat/build/alter.rs](../runique/runique_cli/src/migration/orchestrator/treat/build/alter.rs)). Un changement de type l'est aussi, avec conversion des valeurs. |
| **AM2 (divergence)** | `session_id` divergent entre `create` et la sauvegarde | Faux : la mise à jour ne touche jamais `session_id`. Seule reste la double écriture (AM2 ci-dessus). |
| **TR1** | `ErrorContext` exposé en production | Faux : le rendu détaillé dépend de `config.debug` ([middleware/errors/error.rs](../runique/src/middleware/errors/error.rs)). |
| **D2** | `eihwaz_history.user_id` sans clé étrangère | Voulu et documenté dans le code (`create_eihwaz_history_table`) : l'historique survit à la suppression du compte. |
