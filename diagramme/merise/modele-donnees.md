# Merise — Modèle de données framework (`eihwaz_*`)

Tables natives du framework, définies dans
[`runique/src/table_runique/mod.rs`](../../runique/src/table_runique/mod.rs)
(déplacées hors `admin/` en 4.0 : nécessaires avec ou sans feature `admin`).
La table utilisateur est toujours `eihwaz_users` : les FK du framework la visent
directement. `history` est créée ici ; son usage UI reste côté admin.

## MCD (conceptuel)

```mermaid
erDiagram
    USER ||--o{ USER_GROUPE : "appartient à"
    GROUPE ||--o{ USER_GROUPE : "regroupe"
    GROUPE ||--o{ GROUPE_DROIT : "possède (table/colonne)"
    USER ||--o{ GROUPE_DROIT : "grille admin (user_id)"
    USER ||--o{ GROUPE : "responsable de"
    USER ||--o{ SESSION : "ouvre"
    USER ||--o{ RESET_TOKEN : "demande"
    USER }o..o{ HISTORY : "trace (réf. faible)"

    USER {
        cle_compte id
        string username UK
        string email UK
        string password
        bool is_active
        bool is_dirigeant
        bool is_admin
        bool is_superuser
        datetime created_at
        datetime updated_at
        datetime activated_at
        int session_version
    }
    GROUPE {
        int id PK
        string nom UK
        bool is_staff
        bool is_active
        cle_compte responsable_id FK
        cle_compte repris_par FK
    }
    GROUPE_DROIT {
        int id PK
        int groupe_id FK
        cle_compte user_id FK
        string resource_key
        string colonne
        bool can_create
        bool can_read
        bool can_read_own
        bool can_update
        bool can_update_own
        bool can_delete
        bool can_delete_own
    }
    USER_GROUPE {
        cle_compte user_id FK
        int groupe_id FK
    }
    SESSION {
        int id PK
        string cookie_id UK
        cle_compte user_id FK
        string session_id
        text session_data "chiffré"
        datetime expires_at
    }
    HISTORY {
        bigint id PK
        string resource_key
        string object_pk
        string object_repr
        string action
        cle_compte user_id
        string username
        datetime created_at
        text summary
        string batch_id
    }
    RESET_TOKEN {
        bigint id PK
        string token_hash UK
        cle_compte user_id FK
        datetime expires_at
    }
```

## MLD (logique relationnel)

| Table | PK | Colonnes | FK | Contraintes |
|-------|----|----------|----|-------------|
| `eihwaz_users` | `id` (int/bigint/uuid¹) | username, email, password, is_active, **is_dirigeant**, **is_admin**, is_superuser, created_at?, updated_at?, activated_at?, **session_version** (défaut 0) | — | username UNIQUE, email UNIQUE ; CHECK `ACTIVE_NEEDS_ACTIVATION` ; CHECK `ONE_RANK_AT_MOST` |
| `eihwaz_groupes` | `id` (int) | nom, **is_staff**, **is_active**, **responsable_id**, **repris_par** | responsable_id → users.id **RESTRICT** ; repris_par → users.id **SET NULL** | nom UNIQUE |
| `eihwaz_groupes_droits` | `id` (int) | groupe_id?, user_id?, resource_key, **colonne** (défaut `""`), can_create/read/**read_own**/update/update_own/delete/delete_own | groupe_id → groupes.id **CASCADE** ; user_id → users.id **CASCADE** | CHECK un seul holder ; CHECK groupe ≠ framework keys ; CHECK ligne colonne = read/create/update only ; UNIQUE (groupe, resource, colonne) ; UNIQUE (user, resource, colonne) |
| `eihwaz_users_groupes` | (`user_id`,`groupe_id`) | — | user_id → users.id **CASCADE**, groupe_id → groupes.id **CASCADE** | PK composite |
| `eihwaz_sessions` | `id` (int) | cookie_id (hash SHA-256), user_id, session_id, session_data? (**chiffré**, format `v1:`), expires_at | user_id → users.id **CASCADE** | cookie_id UNIQUE |
| `eihwaz_history` | `id` (bigint) | resource_key, object_pk, **object_repr**, action, user_id, username, created_at, summary?, batch_id? | **aucune** | object_repr tronqué à 255 (`OBJECT_REPR_MAX`) ; index (resource_key, object_pk) et (user_id) |
| `eihwaz_reset_tokens` | `id` (bigint) | token_hash, user_id, expires_at | user_id → users.id **CASCADE** | token_hash UNIQUE ; user_id UNIQUE |

Dans le MCD, `cle_compte` désigne ce type (ce n'est pas un nom du code).

Migrations du framework (`FRAMEWORK_MIGRATION_NAMES`) : `m000000_000001_runique_eihwaz_users`,
`…000002_runique_admin_table` (groupes, droits, users_groupes), `…000003_runique_eihwaz_sessions`,
`…000004_runique_eihwaz_history`, `…000005_runique_reset_tokens`. La CLI place en tête de
`lib.rs` ces cinq-là plus sa propre table (`EihwazMigrationMigration`).

¹ `id` / `user_id` = `uuid` si `pk-uuid`, sinon `bigint` si `big-pk`, sinon `integer`.
`eihwaz_groupes.id` et `groupe_id` restent **toujours** `integer` (indépendants de `Pk`).

## Évolutions 4.0 (par rapport aux diagrammes 3.x)

| Avant (3.x) | Après (4.0) |
|-------------|-------------|
| `users.is_staff` | **supprimé** — staff = `groupes.is_staff` |
| rang binaire staff/superuser | **4 rangs** : Lambda / Admin / Dirigeant / Superuser (`is_admin`, `is_dirigeant`, `is_superuser`, au plus un) |
| `groupes` = id + nom | + `is_staff`, `is_active`, `responsable_id`, `repris_par` |
| `groupes_droits` PK (`groupe_id`,`resource_key`) | PK `id` ; holder groupe **ou** compte ; granularité **colonne** ; `can_read_own` |
| history sans `object_repr` | + `object_repr` (libellé figé) |
| migrations dans `admin/table_admin/` | `table_runique/`, un fichier par table |
| `session_data` en clair | **chiffré** (XChaCha20-Poly1305, clé dérivée de `SECRET_KEY`) |
| révocation par la ligne de session seule | + `users.session_version` (tous les stores) |
| `reset_tokens.user_id` sans unicité | UNIQUE : un seul lien vivant par compte |

Le passage de 3.0 à 4.0 ne modifie pas une table existante (`IF NOT EXISTS`) : SQL fourni dans
[`MIGRATION-4.0`](../../docs/fr/MIGRATION-4.0.fr.md).

## Anomalies / dette données

| ID | Anomalie | Statut |
|----|----------|--------|
| **D1** | `users_groupes.user_id` hors cfg big-pk | ✅ corrigé (`user_pk_reference`) |
| **D2** | `history.user_id` sans FK | voulu et documenté dans le code (`create_eihwaz_history_table`) : faux positif |
| **D3** | index absents : `eihwaz_sessions(user_id)`, `eihwaz_reset_tokens(expires_at)` ; `eihwaz_history` a les siens | migration à ajouter (nouvelle migration du framework) |
| **D4/S4** | double id session `cookie_id` / `session_id` | documentation |
| **D5** | table fantôme `eihwaz_droits` | ✅ supprimée |
| Rank CHECK | `ONE_RANK_AT_MOST` + `ACTIVE_NEEDS_ACTIVATION` | ✅ en base (pas seulement ORM) |
