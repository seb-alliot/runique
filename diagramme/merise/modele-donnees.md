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
        bool is_director
        bool is_admin
        bool is_superuser
        datetime created_at
        datetime updated_at
        datetime activated_at
        int session_version
    }
    GROUPE {
        int id PK
        string name UK
        bool is_staff
        bool is_active
        cle_compte manager_id FK
        cle_compte taken_back_by FK
    }
    GROUPE_DROIT {
        int id PK
        int group_id FK
        cle_compte user_id FK
        string resource_key
        string column_name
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
        int group_id FK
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
| `eihwaz_users` | `id` (int/bigint/uuid¹) | username, email, password, is_active, **is_director**, **is_admin**, is_superuser, created_at?, updated_at?, activated_at?, **session_version** (défaut 0) | — | username UNIQUE, email UNIQUE ; CHECK `ACTIVE_NEEDS_ACTIVATION` ; CHECK `ONE_RANK_AT_MOST` |
| `eihwaz_groups` | `id` (int) | name, **is_staff**, **is_active**, **manager_id**, **taken_back_by** | manager_id → users.id **RESTRICT** ; taken_back_by → users.id **SET NULL** | name UNIQUE |
| `eihwaz_rights` | `id` (int) | group_id?, user_id?, resource_key, **column_name** (défaut `""`), can_create/read/**read_own**/update/update_own/delete/delete_own | group_id → groups.id **CASCADE** ; user_id → users.id **CASCADE** | CHECK un seul holder ; CHECK ligne de groupe ≠ clés du framework ; CHECK ligne colonne = read/create/update only ; UNIQUE (group, resource, column_name) ; UNIQUE (user, resource, column_name) |
| `eihwaz_users_groups` | (`user_id`,`group_id`) | — | user_id → users.id **CASCADE**, group_id → groups.id **CASCADE** | PK composite |
| `eihwaz_sessions` | `id` (int) | cookie_id (hash SHA-256), user_id, session_id, session_data? (**chiffré**, format `v1:`), expires_at | user_id → users.id **CASCADE** | cookie_id UNIQUE |
| `eihwaz_history` | `id` (bigint) | resource_key, object_pk, **object_repr**, action, user_id, username, created_at, summary?, batch_id? | **aucune** | object_repr tronqué à 255 (`OBJECT_REPR_MAX`) ; index (resource_key, object_pk) et (user_id) |
| `eihwaz_reset_tokens` | `id` (bigint) | token_hash, user_id, expires_at | user_id → users.id **CASCADE** | token_hash UNIQUE ; user_id UNIQUE |

Dans le MCD, `cle_compte` désigne ce type (ce n'est pas un nom du code).

Migrations du framework (`FRAMEWORK_MIGRATION_NAMES`) : `m000000_000001_runique_eihwaz_users`,
`…000002_runique_admin_table` (groupes, droits, users_groupes), `…000003_runique_eihwaz_sessions`,
`…000004_runique_eihwaz_history`, `…000005_runique_reset_tokens`, `…000007_runique_eihwaz_indexes`. La CLI place en tête de
`lib.rs` ces six-là plus sa propre table (`EihwazMigrationMigration`).

¹ `id` / `user_id` = `uuid` si `pk-uuid`, sinon `bigint` si `big-pk`, sinon `integer`.
`eihwaz_groups.id` et `group_id` restent **toujours** `integer` (indépendants de `Pk`).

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

## Évolutions 4.1

Les noms français des groupes et des droits passent à l'anglais ; le tableau ci-dessus garde ceux
de la 4.0. Une base neuve est créée avec les nouveaux noms. Une base existante se convertit avec
les scripts de [`MIGRATION-4.1`](../../docs/fr/MIGRATION-4.1.fr.md). Les noms des migrations du
framework ne changent pas.

| 4.0 | 4.1 |
|-----|-----|
| `eihwaz_groupes`, `eihwaz_groupes_droits`, `eihwaz_users_groupes` | `eihwaz_groups`, `eihwaz_rights`, `eihwaz_users_groups` |
| `nom`, `responsable_id`, `repris_par` | `name`, `manager_id`, `taken_back_by` |
| `groupe_id`, `colonne`, `is_dirigeant` | `group_id`, `column_name`, `is_director` |
| clés `groupes`, `droits`, `users_groupes` | `groups`, `rights`, `users_groups` |
| rangs Lambda, Dirigeant | Member, Director |

## Anomalies / dette données

| ID | Anomalie | Statut |
|----|----------|--------|
| **D1** | `users_groups.user_id` hors cfg big-pk | ✅ corrigé (`user_pk_reference`) |
| **D2** | `history.user_id` sans FK | voulu et documenté dans le code (`create_eihwaz_history_table`) : faux positif |
| **D3** | index absents : `eihwaz_sessions(user_id)`, `eihwaz_reset_tokens(expires_at)` ; `eihwaz_history` a les siens | ✅ ajoutés par `m000000_000007_runique_eihwaz_indexes` |
| **D4/S4** | double id session `cookie_id` / `session_id` | documentation |
| **D5** | table fantôme `eihwaz_droits` | ✅ supprimée |
| Rank CHECK | `ONE_RANK_AT_MOST` + `ACTIVE_NEEDS_ACTIVATION` | ✅ en base (pas seulement ORM) |
