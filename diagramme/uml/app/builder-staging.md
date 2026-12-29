# UML — App : builder, staging, pipeline middleware

[`app/builder/app_builder.rs`](../../../runique/src/app/builder/app_builder.rs),
[`app/runique_app.rs`](../../../runique/src/app/runique_app.rs),
[`app/staging/middleware_stack.rs`](../../../runique/src/app/staging/middleware_stack.rs)

## Builder & staging (pattern Builder)

Relu contre le code le 2026-12-29.

```mermaid
classDiagram
    class RuniqueAppBuilder~S~ {
        -RuniqueConfig config
        -CoreStaging core
        -MiddlewareStaging middleware
        -StaticStaging statics
        -Option~Router~ router
        -bool root_free
        -AdminStaging admin  «feature admin»
        -Option~PasswordResetStaging~ password_reset
        -Vec~SubProcessStaging~ subprocesses  «feature subprocess»
        -PhantomData~S~ state
        +new(config) Self
        +core(f) / middleware(f) / with_admin(f) / statics()
        +with_database(db) / with_public_url(url) / with_password_reset(f)
        +with_subprocess(..) «feature subprocess»
        +with_component(key, content) / with_block(key, parts) / with_tera(f)
        +routes(router) / build() RuniqueApp
    }
    class RuniqueApp {
        +AEngine engine
        +Router router
        +Vec~WorkerGuard~ _log_guards
        +run()
        -run_http()
        -run_with_acme() «feature acme, acme/serve.rs»
    }
    class CoreStaging
    class MiddlewareStaging {
        ~ServerConfig server  « prêtée par le builder »
        +new(server) / server()
        +with_csp / with_allowed_hosts / with_cors / with_lang / with_anti_bot ...
        +add_custom(f)
        ~apply_middleware(router, engine) Result~Router~
    }
    class StaticStaging
    class AdminStaging
    RuniqueAppBuilder *-- CoreStaging
    RuniqueAppBuilder *-- MiddlewareStaging
    RuniqueAppBuilder *-- StaticStaging
    RuniqueAppBuilder *-- AdminStaging
    RuniqueAppBuilder ..> RuniqueApp : build()
```

Le paramètre d'état `S` du builder suit, au typage, ce qui est déjà fixé : `with_public_url` ne
s'appelle qu'une fois (doctest `compile_fail,E0277` dans `app/builder/app_builder.rs`).

Collecte différée : chaque `.core()/.middleware()/.with_admin()` **stocke** sans exécuter ;
`build()` assemble (ordre indépendant de l'ordre d'appel du dev).

Mode : `RUNIQUE_ENV` (`dev` ou `prod`) donne `config.dev`, qui règle ce que le dev n'a pas fixé :
la validation des hôtes, le cache du navigateur, le cookie partagé, l'URL publique, le SRI. `DEBUG`
ne règle que les pages d'erreur détaillées.

## `build()` — étapes

[`app/builder/build.rs`](../../../runique/src/app/builder/build.rs),
[`app/builder/templates.rs`](../../../runique/src/app/builder/templates.rs),
[`app/builder/routes.rs`](../../../runique/src/app/builder/routes.rs)

```mermaid
flowchart TB
    L[1 start_logging, traductions du projet, check_timezone] --> V[2 validate + all_ready]
    V --> D[3 core.connect : connexion DB]
    D --> X[links_to_this_machine : en dev, public_url = http://127.0.0.1:PORT]
    X --> A1{admin activé ?}
    A1 -- oui --> A2[add_admin_models : closed::check_files, puis ce que chaque modèle change]
    A1 -- non --> T
    A2 --> T[load_templates : check_contents, TemplateLoader::init_with_integrity, check_signatures, check_bodies]
    T --> A3{admin activé ?}
    A3 -- oui --> A4[check_admin_models : Calls::check_models]
    A3 -- non --> P
    A4 --> P[password_init + sign_in_dummy_hash, avertissements HSTS / debug en prod]
    P --> S[session_stores : store mémoire + store base partagé]
    S --> E[RuniqueEngine + add_urls]
    E --> RT[routes : page d'accueil, reset, admin : delete_rights_of_removed_resources, feuilles de style + integrity, pages rendues une fois si un composant a changé]
    RT --> TS[with_subprocess montés avant les middlewares «subprocess»]
    TS --> MW[apply_middleware : tri par slot]
    MW --> ST[statiques, limite du corps, no-store de l'admin]
    ST --> R[RuniqueApp]
```

Les contrôles de l'admin refusent le démarrage **dans tous les environnements** : aucune variable
d'env ne les désactive. Détail :
[../admin/admin-complements.md](../admin/admin-complements.md#contrôles-des-surcharges-au-boot).

Les composants (`with_component`) sont contrôlés dans `load_templates` : `check_contents` avant le
chargement (clé en double, composant non défini), puis `check_signatures`, qui compare chaque
remplacement à la signature de Runique, et `check_bodies` (variable lue sans être déclarée,
`{% csrf %}` sans `@csrf_token`). Pendant le chargement, `component::registry::refuse_file` refuse un fichier
du projet qui porte l'ancien nom d'un composant.

## ACME — renouvellement à chaud

[`acme/serve.rs`](../../../runique/src/acme/serve.rs),
[`acme/renewal.rs`](../../../runique/src/acme/renewal.rs)

```mermaid
sequenceDiagram
    participant R as run_with_acme
    participant O as obtain_and_store
    participant LE as Let's Encrypt
    participant TLS as RustlsConfig

    R->>R: key.pem présent et cert_needs_renewal(cert.pem, domaine) faux ?
    alt absent, illisible, autre domaine ou moins d'un tiers de vie
        R->>O: obtain_and_store(domain, email, store, certs_dir)
        O->>LE: HTTP-01
        O->>O: écrit cert.pem, key.pem en 0600 par private_file
    end
    R->>TLS: from_pem
    loop toutes les 12 h
        R->>R: renew_if_due(cert.pem, domaine)
        opt à renouveler
            R->>O: obtain_and_store
            O-->>TLS: reload_from_pem (sans redémarrage)
            Note over R: échec → warn, certificat courant gardé
        end
    end
```

## Pipeline middleware par slots (ordre réel exécuté)

[`app/staging/middleware_stack.rs`](../../../runique/src/app/staging/middleware_stack.rs) (`SLOT_*`, `apply_middleware`).
`apply_middleware` vérifie les slots (`check_slots`), les trie, puis les applique. Ordre
**extérieur → intérieur** (un slot bas = plus externe, exécuté en premier) :

```mermaid
flowchart TB
    R[Requête] --> S0[0 Extensions : engine]
    S0 --> S10[10 TrustedProxies : vraie IP client]
    S10 --> S20[20 Compression, si configurée]
    S20 --> S30[30 CORS, si configuré : preflight OPTIONS hors CSRF]
    S30 --> S40[40 Lang, si with_lang : pages d'erreur dans la langue du visiteur]
    S40 --> S50[50 ErrorHandler : enveloppe toute la stack]
    S50 --> S52[52 LangRoute, si with_lang : son 404 a la page d'erreur]
    S52 --> S55[55 HostValidation : rejet avant le coût session/auth/CSRF]
    S55 --> S57[57 HttpsRedirect : ENFORCE_HTTPS, hors ACME]
    S57 --> S60[60 middlewares du dev, add_custom]
    S60 --> S70[70 OpenRedirect : toujours]
    S70 --> S80[80 SecurityHeaders + CSP + nonce : toujours]
    S80 --> S90[90 NoCache, si le cache est désactivé]
    S90 --> S100[100 Session]
    S100 --> S105[105 SessionUpgrade TTL]
    S105 --> S107[107 Auth : relit le compte, injecte CurrentUser]
    S107 --> S110[110 CSRF : toujours]
    S110 --> S115[115 AntiBot, si with_anti_bot : honeypot]
    S115 --> S120[120 middlewares du dev, add_custom_after_session]
    S120 --> H[Handler]
```

## Anomalies / flux suspects

### ✅ AP1 — `RuniqueEngine::attach_middlewares` : code mort supprimé (2026-09-21)
Le pipeline réel est `MiddlewareStaging::apply_middleware`. En creusant, un bug du chemin vivant
était apparu : `csp_middleware` (ancien slot 31) écrasait l'en-tête CSP porteur du nonce posé par
`security_headers_middleware`. `csp_middleware` a été retiré le même jour ; il ne reste que
`security_headers_middleware` (slot 80), toujours actif.

### 🟡 AP2 — ErrorHandler (slot 50) monté selon `delivery.error_pages`
Problème de **nom**, pas de logique (E1 dans [anomalies.md](../../anomalies.md)) : `with_debug_errors(false)`
met ce réglage, `true` par défaut, à `false` et retire toutes les pages d'erreur.

### 🟢 AP3 — Ordre des slots : cohérent et justifié (pas d'anomalie)
CORS (30) **hors** ErrorHandler (50) pour que le preflight OPTIONS n'atteigne jamais CSRF ;
Lang (40) hors ErrorHandler pour qu'une page d'erreur soit aussi dans la langue du visiteur ;
HostValidation (55) juste après ErrorHandler, avant le coût Session/Auth/CSRF ; HttpsRedirect (57)
construit sa redirection sur un Host déjà vérifié ; Session (100) avant SessionUpgrade (105),
Auth (107) et CSRF (110), qui en dépendent. `check_slots` refuse deux entrées sur le même slot.

### ✅ AP4 — Commentaires périmés dans l'ancien `applicator.rs` : corrigés (2026-12-13)
L'en-tête du module liste maintenant les slots réels (0 à 115), les middlewares du dev sont
situés entre HttpsRedirect et OpenRedirect (slots 60+), et le renvoi à l'entrée E3 retirée
d'`anomalies.md` a été supprimé.
