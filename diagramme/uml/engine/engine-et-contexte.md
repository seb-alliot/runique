# UML — Engine & contexte de requête

## RuniqueEngine (état runtime partagé)

[`runique/src/engine/core.rs`](../../../runique/src/engine/core.rs)

```mermaid
classDiagram
    class RuniqueEngine {
        +ARuniqueConfig config
        +ATera tera
        +ADb db
        +ARlockmap url_registry
        +MiddlewareConfig features
        +SecurityPolicies security
        +SessionStores sessions
        +HashMap~TypeId, Arc~Any~~ extensions
        +new(config, tera, db) Self
        +extension~T~() / custom_db~T~() Option~Arc~T~~
        +session_store_saturated() bool
        +close_user_sessions(user_id) Result [tous les stores]
        ~forget_user_sessions(user_id)
    }
    class SessionStores {
        +Option~Arc~CleaningMemoryStore~~ memory
        +Option~Arc~RuniqueSessionStore~~ database
    }
    RuniqueEngine "1" *-- "1" SessionStores
    SessionStores "1" o-- "0..1" CleaningMemoryStore : sessions anonymes + CSRF
    SessionStores "1" o-- "0..1" RuniqueSessionStore : sessions authentifiées (DB)
    RuniqueEngine "1" *-- "1" RuniqueConfig
    RuniqueEngine "1" *-- "1" SecurityPolicies
    class SecurityPolicies {
        +ASecurityCsp csp
        +ASecurityHosts hosts
        +ACsrfExemptPath csrf_exempt_paths
        +APermissionsPolicy permissions_policy
        +ATrustedProxies trusted_proxies
    }
    RuniqueEngine "1" o-- "*" Any : extensions (custom_db)
```

## Request (contexte handler, via FromRequest)

[`runique/src/http/request.rs`](../../../runique/src/http/request.rs) ·
[`http/context.rs`](../../../runique/src/http/context.rs)

```mermaid
classDiagram
    class Request {
        +AEngine engine
        +Session session
        +Message notices
        +CsrfToken csrf_token
        +tera::Context context
        +Method method
        +HeaderMap headers
        +StrMap path_params
        +String raw_query
        +StrMap query
        +Option~CurrentUser~ user
        +Prisme prisme
        +Option~String~ honeypot
        ~Option~CurrentUser~ admin_constraint
        +form~T~(nom) T
        +db_atomic() Result~DatabaseTransaction~
        +render(template) AppResult~Response~
    }
    class RuniqueContext {
        +AEngine engine
        +Request tpl
        +Message flash
    }
    Request "1" *-- "1" Prisme : body parsé + CSRF
    Request "1" o-- "1" CurrentUser : si authentifié
    Request ..> RuniqueEngine : Arc partagé
    RuniqueContext ..> Request
```

`Request` est construit par `FromRequest` (body-consuming → dernier paramètre du handler) :
il lit les extensions injectées par les middlewares (engine, CsrfToken, Session, CspNonce,
CurrentUser, HoneypotFieldName, AdminConstraint) puis lance le pipeline Prisme
(détail : [../context/request-pipeline.md](../context/request-pipeline.md)).

## Anomalies / flux suspects

### 🟡 E1 — `enable_debug_errors` : nom trompeur (nommage)
[`app/staging/applicator.rs`](../../../runique/src/app/staging/applicator.rs) monte
`error_handler_middleware` (slot 50) seulement si `features.enable_debug_errors`. Tous les
constructeurs de `MiddlewareConfig` le mettent à `true` et `config.debug` décide du contenu :
le handler est donc toujours monté par défaut. `with_debug_errors(false)` retire **toutes** les
pages d'erreur, pas seulement le détail. Classé « Nommage » dans [`../../anomalies.md`](../../anomalies.md).

### ✅ E2 — Deux chemins d'attache de middleware — RÉSOLU (2026-09-21)
`RuniqueEngine::attach_middlewares` coexistait avec le système de slots de `MiddlewareStaging`
(slots de l'époque). Confirmé code mort (zéro appelant, y compris
en tests d'intégration réels) → fonction + son fichier de tests dédié supprimés. Seul le
système de slots (`applicator.rs`) est câblé au runtime.

### ✅ E3 — Ordre des couches Axum : nonce CSP écrasé — corrigé
Les `.layer()` s'appliquent en ordre **inverse** d'ajout (Tower) : la dernière couche ajoutée
est la plus externe et traite la réponse **en dernier**. L'ancien `csp_middleware` (slot 31)
écrasait ainsi l'en-tête posé au slot 30. Il a été retiré : `security_headers_middleware`
(slot 80) pose seul les en-têtes et la CSP avec nonce. L'entrée E3 a quitté `anomalies.md`
(le renvoi du commentaire de `applicator.rs` a été retiré, voir AP4 dans
[../app/builder-staging.md](../app/builder-staging.md)).

### 🟡 E4 — `session_store`/`session_db_store` en `LazyLock<RwLock<Option<Arc<…>>>>` — ✅ VÉRIFIÉ clean, puis remplacés le 2026-11-28 par `engine.sessions` (`SessionStores`, deux `Option<Arc<…>>` créés avant l'engine, sans verrou)
**Vérifié (2.1.21).** Aucun `unwrap`/`expect` sur ces stores : écritures gardées `if let Ok(write())`,
lectures `.read().ok().and_then()`, init `RwLock::new(None)` infaillible, store non-init → `None`
géré proprement. Pas de panic possible avant init.
