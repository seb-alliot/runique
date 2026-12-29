# Flux — Login/session & makemigrations

## Séquence : login authentifié

[`auth/session/login.rs`](../../runique/src/auth/session/login.rs) (`login`)

```mermaid
sequenceDiagram
    participant H as Handler login
    participant S as Session (tower)
    participant M as CleaningMemoryStore
    participant DB as RuniqueSessionStore

    Note over H: can_sign_in() faux → Err(CannotSignIn), rien d'écrit
    H->>S: existing? logout si user différent (échec → login refusé)
    H->>S: si élévation de privilège : cycle_session_id() (anti-fixation, un essai de plus)<br/>puis rotate_csrf_token()
    H->>S: insert(session_version, user_id)
    Note over S: l'identité seule : le compte est relu à chaque requête
    H->>S: set_expiry(OnInactivity(auth_session_ttl_secs())) — 24 h par défaut
    H->>S: save() → persist_to_db → upsert_session
    Note over M,DB: upsert INSERT (session_id=uuid_B, session_data chiffré)<br/>on_conflict update [SessionData, ExpiresAt]
    H->>DB: create(cookie_id, user_id, session_id=uuid_A, expires)
    Note over DB: create arrive en CONFLIT (ligne déjà insérée)<br/>on_conflict update [UserId, ExpiresAt] — PAS session_id<br/>⇒ session_id final = uuid_B, déterministe (pas de divergence)
    alt ExclusiveLogin::On ou Strict
        H->>DB: invalidate_other_sessions(user_id, keep=cookie_id)
        Note over H,DB: échec : tracé en On, login refusé en Strict
    end
```

> **Lecture du diagramme** : les deux écritures ont des `on_conflict.update_columns`
> disjoints et **aucune** ne touche `session_id` sur conflit. `upsert` (1ʳᵉ, via `save()`)
> fixe `session_id` ; `create` (2ᵉ) ne fait qu'un UPDATE de `[UserId, ExpiresAt]`. Donc
> `session_id` est cohérent — le seul coût réel est **2 aller-retours DB** (AM2 = perf, pas
> divergence). C'est précisément le genre de faux positif qu'un flux complet (avec les
> `update_columns`) élimine d'emblée.

## Séquence : fermeture des sessions d'un compte

[`engine/runique_engine.rs`](../../runique/src/engine/runique_engine.rs) (`close_user_sessions`),
[`auth/password/mod.rs`](../../runique/src/auth/password/mod.rs) (reset)

```mermaid
sequenceDiagram
    participant R as Reset réussi / close_user_sessions
    participant U as eihwaz_users
    participant S as eihwaz_sessions
    participant V as Requête volée (cookie d'avant)
    participant A as auth_middleware

    R->>U: session_version + 1 (dans la transaction pour le reset)
    R->>S: supprime les lignes du compte (store DB seulement :<br/>invalidate_all, ou revoke_in_transaction au reset)
    Note over R: reset : refus de la base → tout est annulé, sessions intactes
    R->>R: forget_user_sessions (copies en mémoire)
    V->>A: requête
    A->>U: relit le compte (déjà fait à chaque requête)
    alt version de la session différente
        A->>A: logout, request.user = None
    else même version
        A->>A: CurrentUser injecté
    end
```

`update_password_by_id` n'augmente pas la version : le re-hachage à la connexion passe par lui et
ne doit déconnecter personne. Une session sans version compte pour 0 et prend fin à la première
hausse. `fresh_user` refait la comparaison : si `logout` a échoué, le `user_id` est encore là.

## Séquence : makemigrations

Relu dans le code le 2026-12-13 (commit `9331d826a`), CLI `runique_cli`. Chemins relatifs à
[runique_cli/src/migration/](../../runique/runique_cli/src/migration/), sauf le master.
Entrée : [master/mod.rs](../../runique/runique_cli/src/master/mod.rs) (`execute`),
[master/apply/transmit/hand_over.rs](../../runique/runique_cli/src/master/apply/transmit/hand_over.rs),
puis [orchestrator/mod.rs](../../runique/runique_cli/src/migration/orchestrator/mod.rs) (`run`).

```mermaid
sequenceDiagram
    participant D as Dev
    participant MA as master
    participant OR as orchestrator::run
    participant BD as builder_data
    participant BO as builder_order
    participant F as dossier migration/

    D->>MA: runique makemigrations [--force]
    MA->>MA: verrou du projet (lock_project)
    MA->>MA: .env, cargo metadata, features, type de Pk
    MA->>MA: valide features, crate migration présente, moteur compilé
    MA->>MA: connexion à la base (FromMaster)
    MA->>OR: hand_over → run(from_master, force, console)

    OR->>F: recover : reprend un run coupé (avant de lire lib.rs)
    OR->>BD: transmit → read
    Note over BD: collect : modèles + extend!{} (Pk du projet),<br/>statut des migrations (base), dossier, snapshots<br/>validate : illisible · parallèles · Unknown ·<br/>NotAppliedHere / NotFinished → refus
    BD-->>OR: ReadState
    OR->>F: crée snapshots/ si absent
    OR->>BD: answers_of(state, storage)
    Note over BD: rename d'abord, puis create, update, delete<br/>(PK changée, nom trop long… → arrêt)<br/>+ éléments destructifs, enums déclarés
    BD-->>OR: Diff

    alt rien n'a changé
        OR->>OR: nothing_to_migrate (plan vide : sert à câbler lib.rs)
    else des changements
        OR->>BO: order : collect → treat (ordres, run_files, timestamp)
        opt destructif et pas --force
            alt console absente
                BO-->>MA: refus (check_destructive)
            else console
                loop une question par table, dans l'ordre des fichiers
                    BO->>D: accepter la perte ?
                    D-->>BO: non → table mise de côté (+ celles qui la suivent),<br/>answers_of relancé, plan recalculé
                end
            end
        end
        BO->>BO: enum_value_without_change (refus, même avec --force)
        BO->>BO: not_indexed (unicité ou index que le moteur n'a pas)
        BO-->>OR: ExecutionPlan
        OR->>OR: build : fichiers marqués WAIT_MIGRATION + FROM_MIGRATION
    end

    OR->>OR: validate_folder : lot = fichiers + lib.rs + retrait du placeholder et de errors/makemigrations/
    OR->>F: validate_existing : fichier déjà présent → refus
    OR->>OR: journal
    OR->>F: write : lot atomique, tout ou rien
    OR-->>MA: WriteFiles
    MA->>D: Display : fichiers écrits, tables en pause
    Note over MA,F: tout refus : raison écrite dans errors/makemigrations/ (display::refused)
```

**Ce que makemigrations n'écrit jamais :** un snapshot. Le snapshot est l'état d'une table après
`migration up`, écrit à ce moment-là depuis les modèles (`up/apply/mod.rs`). Relancé avant tout
`up`, makemigrations remplace les migrations jamais appliquées par le nouveau calcul
(`orchestrator/treat/replace_waiting.rs`). Une migration pas appliquée sur cette base, ou pas
terminée, l'arrête (`builder_data/read/validate/waiting`).

**Tables du framework (`eihwaz_*`) :** jamais lues comme modèles (`scan_models` les saute) ;
seul un bloc `extend!{}` les étend. Leurs 7 migrations sont placées en tête de `lib.rs`, dans
leur ordre, par `utils/lib_file/position_framework_migrations.rs` : 6 viennent de
`runique::migrations_table`, la dernière (`eihwaz_migration`) du CLI.

Les cas par moteur sont dans
[makemigrations-4-1-cas.md](makemigrations-4-1-cas.md).

## Anomalies / flux suspects

### ❌ AM1 — FAUX POSITIF (makemigrations gère bien les `ALTER COLUMN`)
Les colonnes modifiées sont trouvées par la variante `update`
([data/column/update/find.rs](../../runique/runique_cli/src/migration/data/column/update/find.rs)) et écrites en `modify_column`
([orchestrator/treat/build/generated_files/alter.rs](../../runique/runique_cli/src/migration/orchestrator/treat/build/generated_files/alter.rs)). Un
changement de type l'est aussi, avec conversion des valeurs.

### ❌ AM2 — FAUX POSITIF sur la divergence (résidu = perf seulement)
Voir le diagramme ci-dessus : les `on_conflict.update_columns` sont disjoints et **aucun** ne
touche `session_id`. `upsert` (1ʳᵉ) le fixe, `create` (2ᵉ) ne fait qu'un UPDATE
`[UserId, ExpiresAt]`. `session_id` est donc déterministe — pas de divergence. Résidu réel :
**double aller-retour DB** au login (🟡 perf, fusionnable).

### 🟡 AM3 — TTL 24h codé en dur en double — ✅ CORRIGÉ
Une seule durée, `AUTH_SESSION_TTL_SECS`, pour le cookie et la base : réglable par le builder,
24 h par défaut (`DEFAULT_AUTH_SESSION_TTL_SECS`, `auth/session/lifetime.rs`).

### 🟡 AM4 — `pull_groupes_db` à chaque login + cache mémoire process-local — ✅ CORRIGÉ (2026-10-03)
Cache supprimé. L'état du compte et les droits sont relus en base à chaque requête admin
(`load_admin_user`) ; la session ne garde que l'identité.
