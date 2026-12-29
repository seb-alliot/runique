Voici mon analyse et proposition de plan commun pour la réorganisation de `src/`, fondée sur la lecture directe du code (et la vérification manuelle des relevés de fichiers.txt et blocs_dupliques.txt).

---

## 1. Arborescence cible par thèmes

### Principe directeur
Aujourd'hui `src/` expose **26 modules de premier niveau** dans lib.rs, dont plusieurs séparent artificially un même thème (ex. `security/` vs `middleware/security/`, `config/server/` vs `middleware/config/`, `auth/session.rs` vs `middleware/session/`, `app/staging/admin.rs` vs `admin/`, `utils/owned_port/` vs `subprocess.rs`, `atomic.rs` à la racine alors que `private_file` est dans `utils/`).

Pour respecter les chemins publics gravés (`runique::forms::fields`, `runique::schema`, `runique::db`, `runique::auth::*`, `runique::migrations_table`, `runique::security::password`, `runique::middleware::session`, `runique::errors`, `runique::utils::aliases`, `runique::prelude`, etc.), les déplacements internes doivent s'appuyer sur des **réexports `pub use` stables** dans lib.rs et dans les `mod.rs` historiques.

### Ce qui est déjà bien placé et ne doit PAS bouger
- **`schema/`** (hors couplage vers `forms`, voir §4) : découpage net (`column`, `foreign_key`, `hooks`, `index`, `pk`, `primary_key`), chemin public gravé.
- **`db/`** : cohérent (`adb`, `builder`, `config`, `engine`, `sql_dialect`, `test_db`, `write`), chemin public gravé.
- **`errors/`** : déjà proprement séparé par sujet (`app_error`, `build`, `constants`, `context`, `debug_page`, `error`, `payload_too_large`, `request_snapshot`), chemin public gravé.
- **`flash/`** : petit, autonome, propre (`constants`, `extractor`, `message`).
- **`router/`** : bien délimité (`get_post`, `register_url`, `router_ext`, `routes`, `urlpatterns`), hormis la dépendance inverse vers `app::staging::admin::DeclaredAdminRoute` (§4).
- **`templates/`** et **`component/`** : rôles bien distincts (Tera/chargement/filtres vs registre/composition de composants), pas besoin de les fusionner.
- **`log/`** : très bien structuré en sous-modules par domaine (`admin`, `auth`, `builder`, `db`, `errors`, `forms`, `mailer`, `middleware`, `migration`, `session`, `subprocess`, `templates` + `file_format`, `output`, `init`, `trace_ext`). Seul `log/mod.rs` est à alléger (§2).
- **`mailer/`** : autonome, ne dépend que de `config::env`, `log`, `translation`.
- **`macros/`** : bien organisé par thème (`context`, `database`, `forms`, `template`).
- **`runique_test/`** : bien isolé derrière `#[cfg(feature = "test-utils")]`.
- **`versions.rs`** : 15 lignes de métadonnées lues par `runique_cli`, parfait à la racine.
- **`translation`** (module inline dans lib.rs) : façade propre vers `runique_i18n`.

### Ce qui doit bouger (et pourquoi)

| Actuel | Cible | Pourquoi (cause du désordre) | Compatibilité publique |
|---|---|---|---|
| atomic.rs (7 lignes, aucun item `pub`) | `utils/atomic.rs` | Module racine `pub mod atomic` vide côté API publique, alors que `runique_atomic::private_file` est déjà réexporté dans utils/mod.rs. | `pub(crate) use` dans `utils` (vérifier §6 si `runique::atomic` est référencé ailleurs). |
| subprocess.rs + `subprocess/*` | `subprocess/mod.rs` + sous-modules | Seul module du crate à mélanger fichier frère `foo.rs` + dossier `foo/`. Tous les autres utilisent `foo/mod.rs`. | Chemin `runique::subprocess::*` inchangé. |
| utils/owned_port/ (1945 lignes : `mod.rs`, `linux.rs`, `windows.rs`) + utils/free_port.rs + utils/node_installed.rs | `subprocess/owned_port/`, `subprocess/free_port.rs` (et `node_installed` dans les tests de `subprocess`) | Tous sous `#[cfg(feature = "subprocess")]`, appelés **uniquement** par `subprocess`. `owned_port` est un sous-système OS complet (`sock_diag` Netlink / Win32 IP Helper) qui n'a rien d'un petit helper transversal dans `utils/`. | Tous `pub(crate)`, zéro impact public. |
| app/staging/subprocess.rs | `subprocess/staging.rs` (réexporté par `app::staging`) | Même thème que `subprocess/` ; évite de disperser la validation des préfixes/en-têtes dans `app/`. | `pub use crate::subprocess::staging::SubProcessStaging;` dans `app::staging`. |
| app/staging/admin.rs (918 lignes) | `admin/staging.rs` (ou `admin/config/staging.rs`) | Cause directe des cycles `admin <-> app` (admin/router/routes.rs, admin/template/trial.rs) et `router <-> app` (router/routes.rs). | `pub use crate::admin::staging::AdminStaging;` dans `app::staging` et `prelude`. |
| acme/serve.rs (`impl RuniqueApp { run_with_acme }`) | `app/acme_serve.rs` (ou passer `(router, engine, upstreams)` en paramètres à une fonction libre dans `acme/serve.rs`) | Aujourd'hui `acme/serve.rs` implémente directement `RuniqueApp` et importe `app::runique_app::{RuniqueApp, connected_db_message, shutdown_signal}`, créant un cycle `app <-> acme`. | `run_with_acme` est `pub(crate)`, zéro impact public. |
| `middleware/config/*` (hors `extensions.rs`) + structs de politiques dans `middleware/security/*` (`HostPolicy`, `SecurityPolicy`, `PermissionsPolicy`, `TrustedProxies`) | `config/server/policies/` (ou dans chaque dossier thème de `config/server/{headers,domains,delivery}/`) | Cause racine du cycle `config <-> middleware` (config/server/mod.rs, headers/mod.rs, domains/mod.rs, delivery/mod.rs). Les structs de données pures de config/politique doivent vivre sous `config/server/`, et `middleware/` ne garder que les couches Axum. | `pub use` dans `middleware::config::*` et `middleware::security::*` (chemins gravés préservés). |
| middleware/config/extensions.rs | `middleware/extensions.rs` (ou `http/extension.rs`) | Ce n'est pas une struct de config mais un middleware Axum. | `pub use` dans `middleware::config::extensions` si besoin. |
| middleware/session/session_db.rs, cleaning_store.rs, freed_memory.rs | Regrouper dans un thème **`session/`** (ou `auth/session_store/`), en ne laissant que les 2 middlewares Axum (`auth.rs`, `ttl_upgrade.rs`) dans `middleware/session/` | `session_db` est une entité SeaORM (`eihwaz_sessions`) référencée par auth/user.rs, auth/session.rs, auth/password.rs, engine/sessions.rs. Le laisser sous `middleware/` crée le cycle `auth <-> middleware`. | `pub use` dans `middleware::session::{CleaningMemoryStore, RuniqueSessionStore, session_db, cleaning_store}` (chemin gravé `middleware::session` préservé). |
| security/reset_token/ | `auth/reset_token/` (ou `auth/password_reset/token/`) | Contient une entité SeaORM liée par FK à `auth::user::Entity` (security/reset_token/entity.rs) et dépend de `ADb`/`sea_orm`. Crée un cycle `security <-> auth`. `security/` devrait rester pur (crypto/primitives sans ORM). | `pub use crate::auth::reset_token;` dans `security/mod.rs` et `prelude`. |
| auth/migrations_table.rs | `db/migrations/` (dossier découpé par table) | Décrit 7 tables du framework (`users`, `groupes`, `groupes_droits`, `users_groupes`, `sessions`, `history`, `reset_tokens`) + détection d'index FK, pas uniquement `auth`. | `pub use crate::db::migrations as migrations_table;` dans `lib.rs` ET dans `auth/mod.rs` (les deux chemins gravés restent valides). |
| http/og_image.rs + `public_link_base` dans auth/password.rs | `config/server/listen/` ou `utils/` | `engine/page_defaults.rs` importe `http::og_image` (cycle `engine <-> http`) et `http/request.rs` importe `auth::password::public_link_base` (cycle `http <-> auth`). | `pub use` dans `http::og_image` si utilisé publiquement. |
| Helpers mono-domaine dans `utils/` : files_or_answer.rs, read_text_field.rs, render_group.rs, upload_failed.rs, hashed.rs, ticked_boxes.rs, with_primary_key.rs, tera_error_template.rs, dev_templates.rs | Rapatrier dans leur thème (`forms/fields/`, `security/password/`, `admin/`, `errors/`, `templates/`) ; isoler les 5 helpers `#[cfg(test)]` (`multipart_request`, `owned_pairs`, `response_text`, `sqlite_with`, `test_dir`) dans `utils/test_support/` | Aujourd'hui `utils/` importe `forms`, `auth::gate`, `http`, `component`, `templates`, `config` : il est devenu un **nœud de cycles** au lieu d'une couche feuille. Ne garder dans `utils/` que les vrais transverses (`aliases`, `closest`, `same_line_count`, `debug_templates_dirs`, `atomic`/`private_file`, et les nouveaux transverses du §3). | Tous `pub(crate)`, aucun chemin public cassé (`utils::aliases` reste intact). |

### Vue synthétique de l'arborescence cible par thèmes
```text
src/
├── lib.rs / versions.rs
├── config/          # RuniqueConfig, env, static_files, server/ (+ politiques pures CSP/CORS/Hosts/Proxies/Compression)
├── db/              # ADb, DatabaseConfig, engine, sql_dialect, write, error (SQLx), migrations/ (réexporté en migrations_table)
├── schema/          # ModelSchema, ColumnDef, Pk, FK, Index, Hooks (sans dépendre de forms)
├── security/        # Primitives pures sans ORM : password/ (hash/verify), csrf (token + verify + policy), csp_nonce, escape, sanitizer, session_cipher
├── session/         # (ou auth/session/) CleaningMemoryStore, RuniqueSessionStore, freed_memory (réexportés dans middleware::session)
├── auth/            # user, user_trait, current_user, guard, session (login/logout), permissions/, gate/, history, meta, reset_token/, password_reset/
├── forms/           # Forms, fields/ (avec upload.rs), prisme/, data/, traits/, validation_form/, validator, renderer, database_error, schema_bridge
├── templates/       # loader, static_tera, url, form, integrity, contrib, constants
├── component/       # Registre et composition de composants Tera (form, admin, block, body, model, source)
├── http/            # Request, RuniqueContext, extension, url_params
├── flash/           # FlashMessage, Message
├── router/          # Routes, RouterExt, urlpatterns!, view!, register_url
├── middleware/      # Couches Axum uniquement : security/, session/ (auth_middleware, ttl_upgrade), errors/, lang/, dev/, extensions
├── errors/          # RuniqueError, AppError, BuildError, ErrorContext, debug_page, request_snapshot, payload_too_large
├── engine/          # RuniqueEngine, PageDefaults, SecurityPolicies, SessionStores
├── app/             # RuniqueApp, builder/, staging/ (Core, Middleware, Static)
├── admin/           # builder/, config/, constants/, middleware/, router/, template/, translation/, staging
├── acme/            # Provisioning & renouvellement TLS
├── subprocess/      # mod.rs, proxy.rs, headers.rs, supervise.rs, websocket.rs, owned_port/, free_port.rs, staging.rs
├── mailer/          # MailerConfig, Email, SMTP/Console
├── log/             # RuniqueLog + sous-modules par domaine
├── macros/          # context/, database/, forms/, template/
├── runique_test/    # Outils de test (feature test-utils)
└── utils/           # aliases/ + petits fichiers pub(crate) strictement transverses + test_support/
```

---

## 2. Fichiers à découper (et selon quelles responsabilités)

Point essentiel vérifié dans le code : **plusieurs des plus gros fichiers de `fichiers.txt` sont en réalité composés à 60–80 % de `#[cfg(test)]`** (ex. `auth/gate/save.rs` : 671 lignes de prod / 1694 lignes de tests ; `forms/fields/file.rs` : 600 prod / 1421 tests ; `auth/gate/change.rs` : 171 prod / 776 tests ; `auth/gate/write.rs` : 205 prod / 540 tests ; `auth/gate/check.rs` : 180 prod / 448 tests ; `admin/middleware/access.rs` : 254 prod / 495 tests).
Pour ceux-là, sortir les tests dans un fichier frère `*_tests.rs` (comme le fait déjà `component/` et `subprocess/`) suffit — il ne faut pas sur-découper une logique prod de 180 lignes.

Voici les **vrais fichiers à découper par responsabilités de production** :

1. **`forms/fields/file.rs` (2021 l., ~600 prod) + `forms/fields/media.rs` (1585 l., ~890 prod)**
   - Aujourd'hui ils se référencent mutuellement (`file.rs:7` importe `media::Upload`, `media.rs:14-18` importe 11 symboles de `file.rs`), et `is_valid_image_content` / `read_image_dimensions` sont dans `file.rs:240-296` alors que seul `MediaField` les appelle !
   - Découpage cible :
     - `forms/fields/upload.rs` : `Upload`, `UploadCheck`, `FileSize`, `FileUploadConfig`, `AllowedExtensions`, `ACTIVE_CONTENT`, `IntoUploadPath`, `is_staged_upload`, `cleanup_files`, `checked_upload_relative`, `ensure_safe_upload_dir`, `discard_staged_uploads`, `remove_replaced`, `parse_file_list`, `size_message`/`file_too_large`/`insert_max_size`.
     - `forms/fields/file.rs` : `FileField`, `FileType` + `pub use super::upload::{...}` pour compatibilité.
     - `forms/fields/media.rs` : `MediaField`, `MediaType`, et les vérifications de contenu (`is_valid_image_content`, `read_image_dimensions`, `has_av_signature` unifiées sur un lecteur de magic bytes commun).
     - Tests dans `file_tests.rs` / `media_tests.rs`.

2. **`security/password.rs` (1382 l., ~845 prod)**
   - Regroupe 4 couches distinctes. Découpage en dossier `security/password/` (`pub use` dans `mod.rs`) :
     - `hasher.rs` : trait `PasswordHasher`, `BaseHash`, `Manual`, bornes de coût (`MAX_*_COST`, `*_cost_allowed`), `verify_constant_time`, `hashed` (rapatrié de `utils/hashed.rs`).
     - `config.rs` : `AutoConfig`, `PasswordConfig`, `PasswordHandler`, `DelegatedConfig`.
     - `service.rs` : `PasswordService`, `unusable_hash`, `is_algorithm_current`.
     - `global.rs` : `PASSWORD_CONFIG`, `DUMMY_HASH*`, `PASSWORD_SLOTS`, `on_blocking_thread`, `password_init`, `password_get`, `hash`, `verify`.
     - Retirer `auto_process(&self, field: &mut TextField)` (security/password.rs:550) vers `forms/fields/text.rs` (casse le cycle `security <-> forms`).

3. **`auth/password.rs` (1006 l., ~850 prod)**
   - Mélange 4 sujets (et son nom crée une confusion permanente avec `security/password.rs`). Découpage en dossier `auth/password/` (ou `auth/password_reset/` réexporté en `auth::password`) :
     - `forms.rs` : `ForgotPasswordForm`, `PasswordResetForm`.
     - `config.rs` : `PasswordResetConfig`, `ResetLinkConfig`, `ExtraContextFn`, `PasswordResetStaging`.
     - `mail.rs` : `ResetMail`, `ResetLinkError`, `may_receive_reset_link`, `send_reset_link`, `builtin_reset_body`, `builtin_blocked_body`.
     - `handlers.rs` : `handle_forgot_password`, `handle_password_reset`, `build_router`, `build_reset_router`, `no_store`.

4. **`auth/migrations_table.rs` (861 l., ~840 prod)**
   - 6 migrations + 7 tables + calcul générique des index FK manquants dans un seul fichier.
   - Découpage en dossier (`db/migrations/` réexporté à `auth::migrations_table` et `runique::migrations_table`) :
     - `mod.rs` (`user_pk_reference`, `FRAMEWORK_MIGRATION_NAMES`, réexports),
     - `users.rs` (`EihwazUsersMigration`, contraintes `CHECK`),
     - `groups.rs` (`AdminTableMigration`, tables `groupes`, `groupes_droits`, `users_groupes`),
     - `sessions.rs` (`EihwazSessionsMigration`),
     - `history.rs` (`EihwazHistoryMigration`),
     - `reset_tokens.rs` (`EihwazResetTokensMigration`),
     - `indexes.rs` (`EihwazIndexesMigration`, `uncovered_fk_columns`, `create_framework_fk_indexes`).

5. **`auth/gate/save.rs` (2365 l., ~671 prod / 1694 tests)**
   - Responsabilités mélangées en prod :
     - `take_back`, `still_responsable`, `keeps_responsable` (lignes 50-150) relèvent de la passation de responsabilité de groupes (à rapprocher de `transfer.rs` ou dans `auth/gate/handover.rs`).
     - `save_as` (create/update/delete + audit) et `bulk_as` (opérations de masse) peuvent être séparés en `save.rs` et `bulk.rs`, + `save_tests.rs`.

6. **`admin/router/context.rs` (884 l., quasi 100 % prod)**
   - Contient les structures de contexte de **toutes** les pages de l'admin + la logique `Pager` / construction de query strings.
   - Découpage en dossier `admin/router/context/` : `chrome.rs` (`Chrome`, `NavLinks`, `NavResource`, `Crumb`, `ResourceRef`), `pager.rs` (`Pager`, `query_string`, `filter_clear_qs`), `list.rs`, `detail.rs`, `form.rs`, `rights.rs`, `history.rs`, `dashboard.rs` (avec `pub use` dans `context/mod.rs`).

7. **`admin/router/routes.rs` (589 l.)**
   - Mélange 4 responsabilités : `AdminState`, `AdminCachePolicy` + `admin_no_store` (middleware de cache → `admin/middleware/cache.rs`), construction du routeur `build_admin_router`, handlers `dashboard` (`my_groups`) et `login`/`logout`.

8. **`admin/router/permission/rights.rs` (906 l.)**
   - Mélange définition de la grille (`TABLE_RIGHTS`, `grid`, `sent_grid`, `within_holder`), vue des droits admin (`rights_view`), vue des droits de groupe (`group_rights`), `group_select_view` et tests.
   - Séparer `grid.rs` (construction/parsing de la grille) + `view.rs` (handlers unifiés, voir §3) + tests.

9. **`admin/builder/model_admin.rs` (1978 l.), `admin/builder/list.rs` (1270 l.), `admin/builder/registered.rs` (1168 l.)**
   - `model_admin.rs` : ~640 lignes de prod (builder + validation `with_form` + exécution des requêtes `list`/`detail`) + ~1330 lignes de tests → séparer validation (`validate_form.rs`), exécution requêtes, et `model_admin_tests.rs`.
   - `list.rs` : ~570 lignes de prod (`ListQuery` parsing URL vs `ListConfig` builder & SQL) + ~700 lignes de tests → séparer `list_query.rs` et `list_config.rs`.
   - `registered.rs` : trait `RegisteredModel` + implémentation CRUD/bulk/sample_row (`sample.rs` pour les données factices de `Trial`, distinct du CRUD réel).

10. **`admin/template/trial.rs` (847 l.)**
    - Mélange moteur d'exécution de l'essai (`Trial`, `report`, `culprit`) et génération des échantillons (`Samples` pour chaque `Page`) → séparer `trial.rs` et `samples.rs`.

11. **`forms/form.rs` (1280 l., ~915 prod)**
    - Mélange `Forms` (conteneur & `fill` & rendu & validation), `JsonFieldData` (sérialisation Tera), et coordination transactionnelle des uploads (`write_with_uploads`, `write_replacing_uploads`, lignes 141-188) → sortir la sérialisation (`serialize.rs`) et les transactions d'upload (`upload_tx.rs`) + `form_tests.rs`.

12. **`forms/prisme/multipart.rs` (1696 l., ~640 prod / ~1050 tests)**
    - Mélange gestion OS des verrous/baux de staging (`LIVE_STAGING`, `Lease`, `StagingDir`, `open_staging_lock`, `flock`/`LockFileEx`, `sweep_stale_staging` — ~300 l.) et streaming/parsing multipart (`parse_multipart*`, `sanitize_filename`) → séparer `forms/prisme/staging.rs` et `forms/prisme/multipart.rs` (+ `multipart_tests.rs`).

13. **`db/config.rs` (1551 l., ~785 prod / ~765 tests)**
    - Mélange parsing/résolution d'URL et `DB_*` (`url_state`, `keys_state`, `sqlite_address`, `database_name`), masquage de secrets (`mask_password`, `mask_userinfo`, `mask_query_secrets`, `redact_url`), et connexion/pool (`DatabaseConfig::connect*`, `watch_slow_queries`).
    - Séparer `db/url.rs` (parsing, encodage SQLite, `database_name`, masquage/redaction) et `db/config.rs` (struct + connexion) + `config_tests.rs`.

14. **`middleware/session/cleaning_store.rs` (1057 l., ~680 prod)**
    - Séparer `shards.rs` (`Shards`, `Kept`, estimation mémoire), `cleaning_store.rs` (`CleaningMemoryStore`, watermarks, `SessionStore`), et `watch_session_refusal`.

15. **`middleware/errors/error.rs` (818 l.)**
    - Mélange middleware + redaction (`redact_sensitive_path`, `snapshot_of`), construction d'`ErrorContext` (`build_error_context`), rendu Tera (`render_status_page`, `render_debug_error_from_context`) et fallbacks HTML bruts (`fallback_status_html`, `critical_error_html`). À scinder en `middleware.rs`, `render.rs`, `fallback.rs`.

16. **`subprocess.rs` (936 l.)**
    - En le passant en `subprocess/mod.rs`, séparer : `headers.rs` (tables `HOP_BY_HOP`, `RESERVED_*`, `STANDARD_HEADERS`, sanitisation, identité `X-Runique-*`), `proxy.rs` (`forward*`, `csrf_refusal`, `OwnedConnector`), `mod.rs` (`Upstream`, builder, lifecycle).

17. **`http/request.rs` (1051 l., ~620 prod / ~430 tests)**
    - Séparer `Request` + `FromRequest` (`request.rs`), rendu Tera & injection `csrf.js` (`render.rs`), et tests (`request_tests.rs`).

18. **`log/mod.rs` (1209 l., ~640 prod / ~570 tests)**
    - Sortir la construction du subscriber (`subscriber.rs` : `init_subscriber`, `build_layers`) et l'état global (`global.rs` : `LOG_CONFIG`, `log_init`, `get_log`, `configured_level`, `log_level!`) pour laisser `mod.rs` concis.

19. **`templates/loader.rs` (700 l.)**
    - Séparer le préprocesseur de syntaxe Runique (`preprocess.rs` : `process_content` et réécritures regex) du chargement disque/Tera (`loader.rs`).

20. **`schema/column.rs` (790 l.)**
    - Séparer la définition pure de colonne SQL (`schema/column.rs`) de sa projection en champ de formulaire (`to_form_field`), ce qui résout en même temps le cycle `schema <-> forms` (§4).

*(À l'inverse, `admin/constants/messages.rs` (642 l.) est une table déclarative de clés i18n : aucun intérêt à le casser sauf si l'on veut un fichier par page, ce qui alourdirait sans gain réel. `middleware/config/csp_config.rs` (629 l.) est homogène : éventuellement séparer `csp_themes.rs` si souhaité, mais pas prioritaire.)*

---

## 3. Les vrais doublons (vérifiés dans le code) et emplacement de la version commune

### A. Vrais doublons de logique métier / technique

| # | Doublon vérifié (chemins et lignes) | Ce qui est dupliqué | Où mettre la version commune |
|---|---|---|---|
| **1** | **Unwrapping d'erreur SQLx** : auth/gate/write.rs (`driver_reports_foreign_key`) vs forms/database_error.rs (`driver_database`) | Même extraction `DbErr::{Exec,Query,Conn}` → `RuntimeErr::SqlxError` → `as_database_error()`, puis test FK violation. | **Thème `db/`** : `db/error.rs` (`pub(crate) fn sqlx_database_error(err: &DbErr) -> Option<&dyn DatabaseError>` + `is_foreign_key_violation`). |
| **2** | **Vérification de token CSRF en temps constant** : forms/prisme/extractor.rs (`token_matches`) vs admin/router/routes.rs vs middleware/security/csrf.rs | Même séquence `unmask_csrf_token(submitted)` + `ct_eq(expected)` répétée avec `use subtle::ConstantTimeEq` dans 3 modules différents. | **Thème `security/`** : `security::csrf::verify_token(submitted: &str, expected: &str) -> bool` (et déplacer `csrf_required` / `is_csrf_exempt` de `forms/prisme/extractor.rs` vers `security/csrf.rs`). |
| **3** | **Référentiel des 7 droits de table / 3 droits de colonne + couverture `within` / `covered`** : auth/permissions/mod.rs (`Permission::within`, `assemble`), auth/gate/rights_grid.rs & L265-L296 (`TableRights::names`, `from_rows`, `covered`), auth/gate/transfer.rs (`flag_mut`, `grants`, `TABLE`), admin/router/permission/rights.rs & L334-L368 (`TABLE_RIGHTS`, `table_flag`, `within_holder`), admin/router/routes.rs (`my_groups`) | 5 endroits énumèrent les mêmes 7 flags (`create`, `read`, `read_own`, `update`, `update_own`, `delete`, `delete_own`), 3 réimplémentent la règle « droit plein couvre `_own` » (`within` / `covered` / `within_holder`), et 2 regroupent les lignes `group_rights::Model` (`assemble` vs `from_rows`). | **Thème `auth/permissions/`** : un type/enum unique `TableRight` + `ColumnRightKind` et méthodes sur `Permission` / `group_rights::Model` (réutilisés par `gate` et `admin`). |
| **4** | **Constante `RANK_FLAGS`** : auth/gate/write.rs vs admin/builder/model_admin.rs | `["is_superuser", "is_dirigeant", "is_admin"]` défini deux fois. | **Thème `auth/constants.rs`** : `pub(crate) const RANK_FLAGS: [&str; 3]`. |
| **5** | **Store de compteurs expirants + mutex résilient au poison + tâche de nettoyage** : auth/guard.rs (`LoginGuard`) vs middleware/security/rate_limit.rs (`RateLimiter`) | Même `Arc<Mutex<HashMap<String, (u32, Instant)>>>`, même pattern `match store.lock() { Ok(s) => s, Err(p) => p.into_inner() }` répété **10 fois**, même `cleanup_interval` (clamp 1..60s), même `spawn_cleanup` (ticker Tokio + `retain`), même logique d'expiration/suppression. *(Attention : fenêtre glissante sur échec pour `LoginGuard`, fenêtre fixe pour `RateLimiter` — le helper doit paramétrer la stratégie ou factoriser le conteneur expirant + lock + cleanup.)* | **`utils/`** (ou `security/window_store.rs`) : petit helper `pub(crate)` de verrouillage (`lock_unpoisoned`, aussi utile dans `forms/prisme/multipart.rs:38` et `cleaning_store.rs:144`) + store expirant dans `security/` (utilisé par `auth::guard` et `middleware::security::rate_limit`). |
| **6** | **Bannière de démarrage serveur** : acme/serve.rs vs app/runique_app.rs | Même affichage console (`OPERATIONAL`, `LAUNCHED`, `connected_db_message`, `TEST_UTILS_FEATURE_ENABLED`, `STOP`) — avec déjà un écart involontaire (`STOP` dans `#[cfg(feature = "orm")]` dans `runique_app.rs` mais hors `cfg` dans `acme/serve.rs` !). | **Thème `app/runique_app.rs`** : `pub(crate) fn print_startup_banner(&self, url: &str)`. |
| **7** | **Snapshot DB dans `CleaningMemoryStore`** : middleware/session/cleaning_store.rs (`db_snapshot`) vs L346-L358 (`persist_to_db`) | `persist_to_db` copie-colle mot pour mot le corps de `db_snapshot`, alors que `update_db_backup` (ligne 378) appelle déjà `db_snapshot(record)`. | **Local au fichier** : appeler `db_snapshot(record)` dans `persist_to_db`. |
| **8** | **Lecture des magic bytes d'upload** : forms/fields/file.rs (`is_valid_image_content`) vs forms/fields/media.rs (`has_av_signature`) + délégation `Upload` entre `FileField` et `MediaField` | Même ouverture asynchrone + lecture de 12 octets + vérification `n < 4` + détection `ftyp`/`RIFF`. Et les ~12 méthodes de `FormField` déléguant à `self.upload` sont copiées entre `FileField` et `MediaField`. | **Thème `forms/fields/`** : helper `read_magic_bytes(path) -> Option<([u8; 12], usize)>` dans `media.rs` (où vont toutes les signatures) + macro interne ou méthode partagée dans `upload.rs`. |
| **9** | **Rendu d'erreur du formulaire de reset** : auth/password.rs, L601-L608, L631-L638, L650-L657, L678-L685, L744-L751 | Le bloc `apply_extra_context` + `context_update!` + `request.render(template)` est répété **6 fois** dans `handle_password_reset`. | **Local à `auth/password/handlers.rs`** : `async fn render_reset_form(...)`. |
| **10** | **POST de sauvegarde de grille de droits** : admin/router/permission/rights.rs (`rights_view`) vs L415-L443 (`group_rights`) | Même séquence exacte (validation `ConfirmForm` → `sent_grid` → écriture DB + mappage `DbErr` → notice success/error → redirect). | **Local à `admin/router/permission/rights.rs`** : `async fn save_rights_grid(...)`. |
| **11** | **Middleware admin d'accès / rechargement utilisateur** : admin/middleware/access.rs (`load_admin_user`) vs L190-L241 (`declared_route_access`) | Même extraction `CurrentUser`/`AccountRead`/`user_id`/`engine`/`fresh_user`/`account_not_read` et même branche « authentifié sans accès admin → flash `ACTION_NOT_ALLOWED` + redirect `/` ». | **Local à `admin/middleware/access.rs`** : helper `deny_non_admin(session, username, log_key)` et helper de chargement. |
| **12** | **Conversion `Result<Option<M>, DbErr>` en `AppResult<M>` (404/500)** : macros/database/query.rs vs macros/database/objects.rs | Exactement le même `match` `Ok(Some)` / `Ok(None) => 404` / `Err(e) => database(e)`. | **Thème `macros/database/`** (ou `errors/app_error.rs`) : `pub(crate) fn ok_or_404<T>(res: Result<Option<T>, DbErr>, msg: &str) -> AppResult<T>`. |
| **13** | **Validation bornée des champs temporels et suivi `submitted`** : forms/fields/datetime.rs, L182-L234, L311-L364, L429-L483 + bornes décimal/flottant dans forms/fields/number.rs | Squelette identique `fails_required` → `trim` → `parse` → check `min`/`max` (`Limit<T>`) répété 4 fois dans `datetime.rs`, plus `set_value`/`set_submitted_value`/`sent_to_the_second` identiques sur `TimeField` et `DateTimeField`. Dans `number.rs`, même logique `check_bounds` répétée pour `Decimal` et `f64`. | **Local à `forms/fields/`** : helper générique `validate_bounded<T: PartialOrd + Display>(...)` dans `datetime.rs` et `check_bound(...)` dans `number.rs`. |
| **14** | **Lecture `FLASH_KEY` dans `Message`** : flash/extractor.rs vs L70-L79 | Même lecture typée + `.trace(...)` dans `push` et `get_all`. | **Local à `flash/extractor.rs`** : `async fn read(&self) -> Messages`. |
| **15** | **Initialisation du contexte Tera de base** : http/request.rs (`from_request`) vs L245-L254 (`Request::new`) | Même initialisation `page_defaults.give` + `lang` + `csrf_token` masqué. | **Local à `http/request.rs`** : `fn base_context(engine, csrf_token) -> Context`. |
| **16** | **Construction d'`ActionLog` pour changement de droits** : auth/gate/rights_grid.rs (`set_admin_rights`) vs L342-L358 (`set_group_rights`) | Même sérialisation `json!({ "droits": { "old", "new" } })` + `log_action`. | **Local à `auth/gate/rights_grid.rs`** : `async fn log_rights_change(...)`. |

### B. Faux positifs de `blocs_dupliques.txt` (à NE PAS factoriser dans `utils/`)
- Signatures de handlers Axum (`Extension(site)`, `Path((resource, id))` dans `admin/router/crud/*.rs` et `permission/*.rs`) : boilerplate idiomatique d'extracteurs Axum.
- `macros/forms/repeat_use.rs:7` vs `:31` : bras `&self` vs `&mut self` d'une macro de dispatch (inévitable sans macro récursive moins lisible).
- `macros/forms/impl_form.rs:11` vs `:22` : bras `(model)` peut simplement rappeler `$crate::impl_form_access!();` (micro-nettoyage local, rien pour `utils/`).
- `security/reset_token/entity.rs` vs `middleware/session/session_db.rs` vs `auth/permissions/user_groups.rs` : `pub enum Relation { ... }` généré par `DeriveRelation` de SeaORM.
- `db/adb.rs:148` vs `:165` : bornes `where F: for<'c> FnOnce(...)` imposées par `sea_orm::TransactionTrait`.
- `admin/template/keys.rs:72` vs `:87` : table statique des clés de contexte des pages `Create` et `Edit` (elles divergent sur `object_id`).
- `middleware/config/csp_config.rs:334/374/397/420` : méthodes `external`/`from` sur types distincts (`Scripts`, `Images`, `Fonts`, `Media`, `Connections`) ; peut rester tel quel pour la clarté de la rustdoc par directive, ou utiliser une petite macro locale au fichier.
- `http/request.rs:766` / `auth/gate/rank.rs:155` / `app/builder/routes.rs:401` / `auth/gate/save.rs:1253` : fixtures de tests créant un `group_rights::ActiveModel` (à mutualiser éventuellement dans `auth/gate/test_support.rs`, pas en prod).
- `forms/fields/special.rs:49/129/364` : délèguent déjà à `crate::utils::read_text_field` (simplement le même appel d'une ligne).

---

## 4. Dépendances inversées et cycles entre modules

Voici les cycles et inversions **réels** relevés dans les imports :

1. **`config <-> middleware`** *(cycle fort)*
   - `config/app.rs:11` → `middleware::lang::SiteLangs`
   - `config/server/mod.rs:27` → `middleware::HostPolicy`
   - `config/server/headers/mod.rs:6` → `middleware::{CorsConfig, PermissionsPolicy, SecurityPolicy}`
   - `config/server/domains/mod.rs:7` → `middleware::security::trusted_proxies::TrustedProxies`
   - `config/server/delivery/mod.rs:4` → `middleware::CompressionConfig`
   - Sens inverse : tous les middlewares (`middleware/security/*.rs`, `middleware/errors/error.rs`, etc.) importent `config::RuniqueConfig` / `config::server::*`.
   - **Cause** : les structs de données de configuration/politique sont restées dans `middleware/config/` et `middleware/security/` alors que `ServerConfig` les agrège.
   - **Remède** : déplacer ces structs de données pures dans `config/server/` (et `SiteLangs` dans `config/` ou `translation`), en gardant des `pub use` dans `middleware/` pour compatibilité.

2. **`auth <-> middleware`** *(cycle fort)*
   - `auth/user.rs:96` → `middleware::session::session_db::Entity`
   - `auth/session.rs:14` → `middleware::{security::csrf::rotate_csrf_token, session::session_db::RuniqueSessionStore}`
   - `auth/password.rs:34` → `middleware::{security::rate_limit::RateLimiter, session::session_db::RuniqueSessionStore}`
   - Sens inverse : `middleware/session/auth.rs`, `cleaning_store.rs`, `session_db.rs`, `middleware/security/csrf.rs` importent `auth::*`.
   - **Cause** : l'entité DB `session_db` vit dans `middleware/session/`, `rotate_csrf_token` dans `middleware/security/csrf.rs`, et `auth/password.rs` embarque le montage routeur + `RateLimiter`.
   - **Remède** : sortir les stores/entités de session dans `session/` (ou `auth/`), déplacer `rotate_csrf_token` vers `security/csrf.rs`, et déplacer `build_router`/`build_reset_router` de `auth/password.rs` vers `app/builder/` (ou `router/`).

3. **`security <-> forms` et `security <-> auth`** *(cycles d'inversion : `security` devrait être une couche basse sans dépendance métier)*
   - `security/password.rs:19` & L550 → `forms::fields::text::TextField` (`auto_process`), alors que `forms` dépend de `security::password`, `security::csrf`, `security::escape`, `security::sanitizer`.
   - `security/reset_token/entity.rs:34-48` → `auth::user::Entity` (et `security/reset_token/mod.rs` → `db::ADb`), alors que `auth/user.rs` et `auth/password.rs` dépendent de `security::password` et `security::reset_token`.
   - **Remède** : déplacer `auto_process` dans `forms/fields/text.rs`, et déplacer `reset_token` dans `auth/reset_token/` (avec `pub use` dans `security/mod.rs`).

4. **`schema <-> forms`** *(cycle)*
   - `schema/mod.rs:4` & `schema/column.rs:13` → `forms::{Forms, fields::*, generic::GenericField, traits::FormField}` (`ModelSchema::to_forms`, `ColumnDef::to_form_field`).
   - Sens inverse : `forms/traits/model_form.rs`, `forms/data/`, etc. dépendent de `schema`.
   - **Cause** : la méthode de conversion schéma → champ vit sur `ColumnDef` dans `schema/`.
   - **Remède** : déplacer l'implémentation `to_form_field` / construction de `Forms` dans `forms/schema_bridge.rs` (via un trait d'extension ou un `impl ColumnDef` côté `forms`, ou un module dédié) — attention à ne pas casser les appels `col.to_form_field()` si publics (voir §6).

5. **`admin <-> app` et `router <-> app`** *(cycles d'inversion : `app` est la couche d'assemblage tout en haut, rien ne devrait l'importer)*
   - `admin/router/routes.rs:30` & `admin/template/trial.rs:47` → `app::staging::AdminStaging`.
   - `router/routes.rs:6` → `app::staging::admin::DeclaredAdminRoute`.
   - Sens inverse : `app/builder/*` et `app/staging/*` importent `admin::*` et `router::*`.
   - **Cause** : `AdminStaging` et `DeclaredAdminRoute` vivent dans `app/staging/admin.rs`.
   - **Remède** : déplacer `AdminStaging` (et `DeclaredAdminRoute`) dans `admin/staging.rs` (avec `pub use` dans `app::staging`).

6. **`app <-> acme`** *(cycle)*
   - `app/runique_app.rs:114` appelle `self.run_with_acme()`.
   - `acme/serve.rs:11-16` implémente `RuniqueApp::run_with_acme` et importe `app::runique_app::{RuniqueApp, connected_db_message, shutdown_signal}`.
   - **Remède** : `acme::serve::serve_https(router, engine, shutdown_fn, ...)` (fonction libre qui n'importe pas `app`), appelée par `RuniqueApp::run` dans `app/runique_app.rs`.

7. **`http <-> engine`, `http <-> auth`, `http <-> forms`, `forms <-> auth`, `forms <-> middleware`** *(enchevêtrement central)*
   - `engine/page_defaults.rs:6` → `http::og_image::resolve_og_image` (alors que `http/request.rs` contient `AEngine`). **Remède** : déplacer `resolve_og_image` dans `config/static_files.rs` ou `utils/`.
   - `http/request.rs:15` → `auth::password::public_link_base` (alors que `auth/password.rs` prend `&mut Request`). **Remède** : déplacer `public_link_base` dans `config/server/listen/` (3 lignes pures).
   - `forms/form.rs:16,28` → `auth::current_user::CurrentUser` (`SaveMode::Gated`) et `http::Request` (`Forms::sent_by(&self, request: &Request)`). Pour `sent_by`, il ne lit que `request.prisme.data` (forms/form.rs:911-915) : lui passer `&Prisme` ou `&StrMap` casse directement la dépendance `forms -> http` !
   - `forms/prisme/multipart.rs:24` → `middleware::security::csrf::log_refusal`, et à l'inverse `middleware/security/csrf.rs:15` & `subprocess.rs:80` → `forms::prisme::extractor::{csrf_required, is_csrf_exempt}`. **Remède** : mettre `csrf_required`, `is_csrf_exempt`, `verify_token` et `log_refusal` dans `security/csrf.rs` !

8. **`utils` qui dépend des couches hautes** *(inversion de couche)*
   - `utils/aliases/definition.rs:18` importe **`crate::prelude::HostPolicy`** (un module interne ne doit jamais importer depuis `crate::prelude` !), et `utils/row_key.rs:3` importe `auth::gate::PkOf` + `forms::data::column_value::column_value`, `utils/files_or_answer.rs` importe `forms`, `utils/ticked_boxes.rs` importe `http::Request`, `utils/dev_templates.rs` importe `component` + `templates`.
   - **Remède** : rapatrier les helpers mono-domaine dans leur module (§1) ; pour `utils/aliases/`, remplacer `crate::prelude::HostPolicy` par le chemin canonique (`crate::config::...` ou `crate::middleware::...`).

9. **`db <-> runique_test`** *(cycle sous `#[cfg(feature = "test-utils")]`)*
   - `db/adb.rs:116` appelle `crate::runique_test::builder::record(...)`, tandis que `runique_test` dépend de `db`.
   - **Remède** : petit hook/callback ou `task_local` d'enregistrement SQL défini dans `db/test_db.rs` (déjà sous `feature = "test-utils"`), lu par `runique_test`.

10. **Cycle interne `forms/fields/file.rs <-> forms/fields/media.rs`**
    - Cassé par l'extraction de `forms/fields/upload.rs` (§2.1).

---

## 5. Ordre des étapes (chacune compilable et testable seule)

Chaque étape laisse la crate compilable avec toutes les combinaisons de features (`default`, `--no-default-features`, `sqlite`/`postgres`/`mysql`, `admin`, `acme`, `subprocess`, `test-utils`, `all-databases`) et **aucun changement de comportement** :

1. **Étape 1 — Assainir les primitives de `security/` et `db/` (sans déplacement d'API publique)**
   - Extraire `db/error.rs` (`sqlx_database_error`, `is_foreign_key_violation`) et l'utiliser dans `forms/database_error.rs` et `auth/gate/write.rs`.
   - Déplacer `verify_token`, `csrf_required`, `is_csrf_exempt`, `rotate_csrf_token` et `log_refusal` vers `security/csrf.rs` (les anciens emplacements les réimportent).
   - Déplacer `PasswordService::auto_process` vers `forms/fields/text.rs` (ou laisser un wrapper déprécié si public — voir §6) et rapatrier `utils/hashed.rs` dans `security/password/`.
   - *Casse les cycles `security <-> forms` et `forms <-> middleware`.*

2. **Étape 2 — Casser les petits cycles utilitaires (`http`, `engine`, `acme`, `utils::aliases`)**
   - Remplacer `crate::prelude::HostPolicy` dans `utils/aliases/definition.rs` par le chemin direct.
   - Déplacer `public_link_base` (`auth/password.rs`) et `resolve_og_image` (`http/og_image.rs`, avec `pub use`) vers `config/server/listen/` (ou `utils/`).
   - Changer `Forms::sent_by(&self, prisme: &Prisme)` dans `forms/form.rs` (fonction `pub(crate)`).
   - Factoriser `print_startup_banner` dans `app/runique_app.rs` et inverser `acme/serve.rs` en fonction libre appelée depuis `RuniqueApp::run`.
   - *Casse les cycles `engine <-> http`, `http <-> auth`, `forms <-> http`, `app <-> acme`.*

3. **Étape 3 — Nettoyer `utils/` et unifier `subprocess/`**
   - Passer `src/subprocess.rs` en `src/subprocess/mod.rs` et découper `headers.rs` / `proxy.rs`.
   - Déplacer `utils/owned_port/` et `utils/free_port.rs` dans `subprocess/`, `utils/atomic.rs` depuis `src/atomic.rs` (après vérification §6), et isoler les 5 helpers `#[cfg(test)]` dans `utils/test_support/`.
   - Rapatrier les helpers mono-domaine de `utils/` (`files_or_answer`, `read_text_field`, `render_group`, `upload_failed`, `ticked_boxes`, `with_primary_key`, `tera_error_template`, `dev_templates`) dans leurs thèmes respectifs.
   - Ajouter `utils/lock.rs` (mutex résilient au poison) si partagé par `guard`, `rate_limit`, `multipart`, `cleaning_store`.

4. **Étape 4 — Casser `config <-> middleware`**
   - Déplacer les structs pures de politique (`CspConfig`/`SecurityPolicy`, `CorsConfig`, `HostConfig`/`HostPolicy`, `PermissionsPolicyConfig`/`PermissionsPolicy`, `TrustedProxiesConfig`/`TrustedProxies`, `CompressionConfig`) dans `config/server/` et réexporter dans `middleware::config` et `middleware::security`.
   - Déplacer `middleware/config/extensions.rs` vers `middleware/extensions.rs`.

5. **Étape 5 — Casser `auth <-> middleware` et `security <-> auth`**
   - Extraire le thème `session/` (`cleaning_store`, `session_db`, `freed_memory`) avec `pub use` dans `middleware::session` (qui ne garde que `auth.rs` et `ttl_upgrade.rs`).
   - Corriger le doublon `db_snapshot` dans `cleaning_store.rs` et découper `shards.rs`.
   - Déplacer `security/reset_token/` vers `auth/reset_token/` avec `pub use` dans `security/mod.rs`.
   - Unifier le store expirant entre `auth/guard.rs` et `middleware/security/rate_limit.rs`.

6. **Étape 6 — Découper les migrations et dédupliquer le cœur `auth/`**
   - Transformer `auth/migrations_table.rs` en `db/migrations/` (6 fichiers) avec `pub use` à `auth::migrations_table` et `runique::migrations_table`.
   - Unifier `TableRight` / `within` / `from_rows` dans `auth/permissions/` et `RANK_FLAGS` dans `auth/constants.rs`.
   - Découper `auth/password.rs` (et factoriser `render_reset_form`), `auth/gate/save.rs` (`handover`/`save`/`bulk` + `save_tests.rs`), `security/password.rs` (en dossier `security/password/`).

7. **Étape 7 — Casser `admin <-> app` et `router <-> app`, puis découper `admin/`**
   - Déplacer `app/staging/admin.rs` → `admin/staging.rs` (avec `pub use` dans `app::staging`) et `app/staging/subprocess.rs` → `subprocess/staging.rs`.
   - Découper `admin/router/context.rs`, `admin/router/routes.rs` (sortir `AdminCachePolicy` dans `admin/middleware/cache.rs`), `admin/router/permission/rights.rs` (factoriser le POST), `admin/middleware/access.rs` (factoriser le refus non-admin), `admin/template/trial.rs` (`samples.rs`), et sortir les gros blocs `#[cfg(test)]` de `admin/builder/{model_admin,list,registered}.rs`.

8. **Étape 8 — Découper `forms/`, `db/`, `http/`, `middleware/errors/`, `templates/`, `log/`**
   - Extraire `forms/fields/upload.rs` (casse `file.rs <-> media.rs` + unifie les magic bytes dans `media.rs`), factoriser `datetime.rs` / `number.rs`, découper `forms/prisme/staging.rs` et `forms/form.rs`.
   - Découper `db/config.rs` (`db/url.rs`), `middleware/errors/error.rs`, `http/request.rs`, `templates/loader.rs`, `log/mod.rs`, `flash/extractor.rs`, `macros/database/` (`ok_or_404`).
   - Optionnel en fin de parcours : découpler `schema <-> forms` (voir §6) et `db <-> runique_test`.

---

## 6. Ce dont je ne suis pas sûr (à vérifier avant d'exécuter)

1. **Chemins référencés par `derive_form` et `runique_cli`** : je n'ai eu accès qu'à `src/` (pas aux crates `derive_form/`, `runique_cli/`, `doc-tests/`, ni aux tests d'intégration `tests/`). Avant de déplacer ou renommer des symboles publics, il faut vérifier par recherche sur tout le workspace :
   - Si `runique::atomic` est jamais référencé hors de `src/` (il est `pub mod atomic;` dans lib.rs:46 mais ne contient que des `pub(crate) use`).
   - Si `PasswordService::auto_process` (security/password.rs:550) est appelé par du code généré ou utilisateur, ou seulement en interne. S'il fait partie de l'API publique utilisée dehors, le retirer casserait la compatibilité ; il faudrait alors soit le garder derrière un trait, soit le laisser sur `TextField` avec une redirection.
   - Si `ColumnDef::to_form_field` et `ModelSchema::to_forms` sont appelés directement par le code généré par `model!{}` / `extend!{}` (probablement oui). En Rust, on peut garder `impl ColumnDef { pub fn to_form_field(...) }` dans `forms/` tout en définissant `ColumnDef` dans `schema/`, **mais** cela change seulement le fichier source, pas le graphe au niveau du module si `schema` doit rester compilable sans `forms` ; il faut donc arbitrer si casser le cycle `schema <-> forms` vaut l'introduction d'un trait d'extension (qui obligerait les appelants à importer le trait s'ils n'utilisent pas le `prelude`).
   - Si `http::og_image::resolve_og_image` ou `middleware::config::extensions` sont importés directement par des utilisateurs ou des `doc-tests/`.
2. **Emplacement de `SiteLangs`** : aujourd'hui dans `middleware/lang/routes.rs`, mais stocké dans `RuniqueConfig.site_langs` (config/app.rs:54) et dans `AdminSite.site_langs` (admin/builder/site.rs:36), tout en étant `#[doc(hidden)] pub use`. Je n'ai pas lu `middleware/lang/routes.rs` en entier : il faut vérifier s'il dépend d'Axum (`Request`/`Response`) avant de décider s'il va dans `config/` ou s'il faut séparer la struct de données `SiteLangs` du middleware Axum `lang_route_middleware`.
3. **Extraction des `#[cfg(test)]` vers des fichiers `*_tests.rs`** : le codebase utilise déjà les deux styles (`component/*_tests.rs` et `subprocess/*_tests.rs` d'un côté, gros `mod tests` en fin de fichier dans `auth/gate/` et `admin/builder/` de l'autre). Il faut confirmer avec le mainteneur s'il préfère systématiser `*_tests.rs` pour alléger la lecture des gros modules, ou garder les tests inline.
4. **Rôle exact de `utils/row_key.rs` et `utils/by_field_name.rs`** : `key_fields` et `field_name` sont utilisés par `forms/database_error.rs`, `auth/gate/check.rs` et `admin/builder/`, tandis que `join_key`/`read_key`/`key_in_row`/`by_field_name` sont surtout `admin`/`gate`. À arbitrer avec Claude : soit laisser un petit `utils/row_key.rs` débarrassé de sa dépendance à `auth::gate::PkOf` (en écrivant directement `<<E as EntityTrait>::PrimaryKey as PrimaryKeyTrait>::ValueType`) et à `forms::data::column_value`, soit le placer dans `db/` ou `schema/`.
5. **Divergence mineure repérée dans la bannière de démarrage** : dans app/runique_app.rs, l'affichage de `hint::STOP` est à l'intérieur de `#[cfg(feature = "orm")]`, alors que dans acme/serve.rs il est à l'extérieur. À confirmer lors de la factorisation (`STOP` hors `cfg(feature = "orm")` semble être l'intention réelle, mais cela change la sortie stdout sans la feature `orm`).

copie inchangée

[exited with code 0]
