# UML — Authentification 4.0 (session, gate, rang, reset)

Sources :
[`auth/`](../../../runique/src/auth/),
[`auth/gate/`](../../../runique/src/auth/gate/),
[`auth/permissions/`](../../../runique/src/auth/permissions/),
[`auth/migrations_table.rs`](../../../runique/src/auth/migrations_table.rs)

## Comptes (`eihwaz_users`)

```mermaid
classDiagram
    class RuniqueUser {
        <<trait>>
        +user_id() Pk
        +email() / username() &str
        +is_active() / is_superuser() bool
        +can_sign_in() bool [défaut is_active()]
        +session_version() i32 [défaut 0]
    }
    class UserModel["user::Model"] {
        +Pk id
        +String username / email / password
        +bool is_active
        +bool is_dirigeant / is_admin / is_superuser
        +Option created_at / updated_at / activated_at
        +i32 session_version
    }
    class BuiltinUserEntity {
        <<unit helpers>>
        +find_by_id / find_by_email / find_by_username
        ~lookup_by_id() Result
        +update_password_by_id
        +activate_account / set_password_and_activate
        +increase_session_version
    }
    class authenticate_user {
        <<fn>>
        verify toujours (hash factice si inconnu)
        puis can_sign_in ; rehash si algorithme périmé
    }
    class authenticate_admin {
        <<fn>>
        authenticate_user, puis rang > Lambda
        ou un groupe is_staff
    }
    class ModelMeta {
        <<impl user::Entity>>
        KEY = users
        IS_ACCOUNT_TABLE / IS_FRAMEWORK_TABLE
        SECRET = [password]
        LABEL = username
    }
    UserModel ..|> RuniqueUser
    BuiltinUserEntity ..> UserModel
    authenticate_user ..> BuiltinUserEntity
    authenticate_admin ..> authenticate_user
    UserModel ..> ModelMeta
```

Changements 4.0 vs diagrammes 3.x :

- **`is_staff` retiré du user** — le staff est un flag de **groupe**.
- **`is_dirigeant` + `is_admin`** ajoutés ; CHECK DB `ONE_RANK_AT_MOST` (au plus un rang).
- CHECK `ACTIVE_NEEDS_ACTIVATION` : `is_active` ⇒ `activated_at` non NULL.
- **`session_version`** : jamais dans un formulaire ; sa hausse ferme les sessions du compte, dans tous les stores.
- Migrations framework déplacées : `auth/migrations_table.rs` (plus `admin/table_admin/`).

## CurrentUser & Rang

```mermaid
classDiagram
    class CurrentUser {
        +Pk id
        +String username
        +Rang rang
        +Vec~Groupe~ groupes
        +Vec~Permission~ droits
        +rights_on(key) Rights
        ~groups_union(key) Option~Permission~
        +can_access_resource(key) bool
        +can_access_admin() bool
        +is_staff() bool
    }
    class Rang {
        <<enum Ord>>
        Lambda < Admin < Dirigeant < Superuser
        ~cibles_gerables() Option~Condition~
    }
    class Groupe {
        +i32 id
        +String nom
        +bool is_staff
        +Vec~Permission~ permissions
    }
    CurrentUser --> Rang
    CurrentUser --> Groupe
    CurrentUser --> Permission
```

`can_access_admin` = `rang > Lambda` **ou** membre d'un groupe `is_staff`.
Les droits d'un Admin sont sur **son compte** (`droits`) ; ceux d'un Lambda
viennent de l'union de ses groupes ; Superuser/Dirigeant = tout (sans grille).

## Gate (preuves) — cœur sécurité écritures

Voir le détail classes dans [../admin/admin-resource-permissions.md](../admin/admin-resource-permissions.md).

```mermaid
flowchart LR
    Req[Requête admin / save_as] --> MW[AdminConstraint]
    MW --> CTX[GateCtx]
    CTX --> DEC{decide: floor → rights → métier}
    DEC -->|ok| PR[Authorized~O,E~]
    DEC -->|non| RF[Refusal]
    PR --> WR[write / save_as]
    WR --> HIST[history log_action même txn]
```

Opérations : `List`, `View`, `Create`, `Update`, `Delete`, `ResetPassword`.
Sur la table comptes, `Update`/`Delete`/`ResetPassword` appliquent
`Rang::cibles_gerables` (strictement inférieur, jamais soi-même).

## Session & lockout

```mermaid
classDiagram
    class session {
        <<mod>>
        +login / logout
        +protect_session / unprotect_session
        +is_authenticated
        +set_auth_session_ttl_secs(secs)
        ~get_user_id(session) Option~Pk~
        ~session_is_current(session, user) bool
    }
    class LoginGuard {
        -Store store  « process-local »
        +new / max_attempts / lockout_secs
        +record_failure / record_success
        +is_locked / attempts / remaining_lockout_secs
        +spawn_cleanup
        +effective_key(username, ip)  « nom trim + minuscules, sinon anonym:ip »
    }
    class LoginError {
        <<enum>>
        CannotSignIn
        Session(Error)
    }
    session ..> LoginError
    AdminConfig --> LoginGuard
```

TTL session : source unique, `AUTH_SESSION_TTL_SECS` (`OnceLock`), posée au build par
`set_auth_session_ttl_secs` depuis `with_session_duration` ; défaut `DEFAULT_AUTH_SESSION_TTL_SECS`
= 86 400 s (24 h) — **AM3** corrigé.
Lockout / rate-limit restent process-local → limite multi-instance (roadmap).
La clé du `LoginGuard` est le nom sans espaces autour et en minuscules : une base qui
compare sans casse (collations MySQL) ouvre le même compte pour `admin`, `Admin`, `admin `,
qui partagent donc un seul compteur. La déconnexion de l'admin exige un jeton CSRF valide.

## Reset password

```mermaid
classDiagram
    class PasswordResetConfig {
        +String forgot_route / reset_route
        +String forgot_template / reset_template
        +Option~String~ email_template
        +u64 max_requests / retry_after
        +Duration token_ttl
        +Option~ExtraContextFn~ extra_context
    }
    class ResetLinkConfig {
        +String reset_route
        +Duration token_ttl
        +minutes() u64
    }
    class ForgotPasswordForm
    class PasswordResetForm
    class ResetToken["reset_token::entity::Model"] {
        <<eihwaz_reset_tokens>>
        +i64 id
        +token_hash UK
        +user_id UK, FK CASCADE
        +expires_at
    }
    class handle_forgot_password
    class handle_password_reset
    PasswordResetConfig ..> ResetLinkConfig : partagé site + admin
    PasswordResetConfig --> ForgotPasswordForm
    PasswordResetConfig --> PasswordResetForm
    handle_forgot_password ..> ResetToken
    handle_password_reset ..> ResetToken
    handle_password_reset ..> BuiltinUserEntity
```

Token brut uniquement dans le mail ; DB = hash
([`security/reset_token/`](../../../runique/src/security/reset_token/) : `generate`, `resolve`,
`peek`, `consume`). Un seul jeton par compte (`user_id` unique). `consume` single-use
(`rows_affected == 1`). `user_id` vient du token, jamais de l'URL → IDOR-safe.
Réponse forgot identique si email inconnu (anti-énumération). Route reset :
`{reset_route}/{token}` (jeton dans le chemin), servie en `no-store`. Le nouveau mot de
passe est haché par `PasswordService::new(password_get())` : la stratégie déclarée par
`password_init` (les champs de `PasswordResetForm` sont `.no_hash()` pour comparer les deux saisies).
E-mails intégrés (`builtin_reset_body`, `builtin_blocked_body`) : nom et lien échappés,
`{` compris (`tf` remplirait sinon un `{}` injecté). `success_redirect` n'existe plus :
la page se réaffiche avec `reset_done = true`.

Un reset réussi écrit dans **une seule transaction** : jeton consommé
(`consume_in_transaction`), mot de passe, activation éventuelle, `session_version + 1`
(`set_password_and_activate_in_transaction`), suppression des sessions du compte en base
(`revoke_in_transaction`, seulement avec le store DB). Après le commit :
`forget_user_sessions` et déconnexion de la session courante. Détail :
[../../flux/auth-session-et-makemigrations.md](../../flux/auth-session-et-makemigrations.md).

## Permissions en base

```mermaid
classDiagram
    class eihwaz_groupes {
        id PK
        nom UK
        is_staff
        is_active
        responsable_id FK users RESTRICT
        repris_par FK users SET NULL
        id INTEGER, quel que soit Pk
    }
    class eihwaz_groupes_droits {
        id PK
        groupe_id? FK groupes CASCADE
        user_id? FK users CASCADE
        resource_key
        colonne  « "" = table »
        can_create/read/read_own
        can_update/update_own
        can_delete/delete_own
    }
    class eihwaz_users_groupes {
        user_id FK CASCADE
        groupe_id FK CASCADE
        PK (user_id, groupe_id)
    }
    eihwaz_groupes "1" --> "*" eihwaz_groupes_droits : groupe
    eihwaz_users "1" --> "*" eihwaz_groupes_droits : admin grid
    eihwaz_users "1" --> "*" eihwaz_users_groupes
    eihwaz_groupes "1" --> "*" eihwaz_users_groupes
```

CHECK : exactement un holder (`groupe_id` XOR `user_id`) ; un groupe ne cible
jamais une table framework (`FRAMEWORK_KEYS`) ; une ligne colonne n'a que read/create/update.
Index uniques : `(groupe_id, resource_key, colonne)` et `(user_id, resource_key, colonne)`
(`create_droits_unique_par_groupe` / `_par_compte`).

## Anomalies / notes

| ID | Note | Statut |
|----|------|--------|
| **AM3** | TTL session unique | ✅ |
| **AM4** | cache permissions | ✅ supprimé (relecture DB) |
| **S1** | sessions anonymes en mémoire seulement | limite connue (anomalies.md) |
| **S2** | `save` relâche le verrou avant l'écriture en base | 🟠 bug ouvert (anomalies.md) |
| **AU1** | lockout process-local | multi-instance roadmap |
| **SU1** | create-superuser pk-uuid | ✅ |
| **S6** | reset sous store personnalisé | ✅ `session_version` |
| Rank rule | codée en WHERE, pas en pre-read cible | design voulu |
