# UML — config & db

## config — `RuniqueConfig` et sous-configs

[`config/`](../../../runique/src/config/)

```mermaid
classDiagram
    class RuniqueConfig {
        +ServerConfig server
        +MiddlewareConfig middleware
        +SecurityConfig security
        +PasswordConfig password
        +StaticConfig static_files
        +RuniqueLog log
        +String base_dir
        +bool debug  « DEBUG : pages d'erreur détaillées »
        +bool dev    « RUNIQUE_ENV=dev »
        +String timezone
        +Option~String~ lang
        +Vec~BlockDispatch~ block_dispatch  « blocs admin, posé par build »
        +Replacements components  « posé par with_component »
        +from_env() Self
    }
    class ServerConfig {
        +String ip_server / domain_server
        +u16 port
        +String secret_key
        +Option~String~ public_url
        +from_env()
    }
    class SecurityConfig {
        +bool enforce_https
        +bool acme_enabled
        +Option~String~ acme_domain / acme_email
        +String acme_certs_dir
        +u64 hsts_max_age
        +bool hsts_include_subdomains / hsts_preload
        +from_env()
        +should_emit_hsts() / hsts_header_value()
        +hsts_preload_misconfigured() bool
    }
    class StaticConfig {
        +String base_dir
        +String static_runique_path / static_runique_url
        +String media_runique_path / media_runique
        +String templates_runique
        +Vec~String~ templates_dir
        +String staticfiles_dirs / staticfiles
        +String media_root / static_url / media_url
        +String og_image
        +u64 max_upload_mb / max_body_mb
        +usize max_text_field_kb
        +from_env()
    }
    RuniqueConfig *-- ServerConfig
    RuniqueConfig *-- SecurityConfig
    RuniqueConfig *-- StaticConfig
    RuniqueConfig *-- MiddlewareConfig
    RuniqueConfig *-- PasswordConfig
    RuniqueConfig *-- RuniqueLog
```

## db — connexion SeaORM

[`db/`](../../../runique/src/db/)

```mermaid
classDiagram
    class DatabaseConfig {
        +String url
        +DatabaseEngine engine
        +u32 max_connections / min_connections
        +Duration connect_timeout / acquire_timeout
        +Duration idle_timeout / max_lifetime
        +bool sqlx_logging
        ~Option fallback  « config des clés DB_* »
        ~Option~Notice~ notice
        +from_url(url) Result~DatabaseConfigBuilder~
        +from_env() Result~DatabaseConfigBuilder~
        +from_lookup(get) Result~DatabaseConfigBuilder~
        +connect() async
        +connect_resolved() async
        +pool(max, min)
    }
    class DatabaseConfigBuilder {
        ~DatabaseConfig config
        +max_connections / min_connections / pool_size
        +connect_timeout / logging
        +build() DatabaseConfig
    }
    class DatabaseEngine {
        <<enum>>
        PostgreSQL
        MySQL
        SQLite
        +detect_from_url(url) / from_keyword / from_lookup
        +name()
    }
    DatabaseConfig ..> DatabaseConfigBuilder : from_url / from_env
    DatabaseConfigBuilder ..> DatabaseConfig : build()
    DatabaseConfig *-- DatabaseEngine
```

`connect()` = `connect_resolved()` sans la config retenue. `connect_resolved()` affiche d'abord
la `Notice` éventuelle (URL incomplète, fichier SQLite par défaut), vérifie le driver
(`verify_database_driver`, feature Cargo) puis connecte ; l'erreur passe par `redact_url`
(mot de passe masqué). Si l'adresse de `DATABASE_URL` échoue, la config des clés `DB_*`
(`fallback`) est essayée.

## Anomalies / flux suspects

### ✅ CFG1 — `ServerConfig.secret_key` faible : corrigé
`secret_key_is_weak()` (vide ‖ défaut ‖ < 32 car., plancher HMAC-SHA256) ;
`cross_validate` refuse le démarrage hors dev pour toute clé faible. `ServerConfig::from_env`
avertit quand `SECRET_KEY` manque ou vaut la valeur par défaut ; une clé présente mais trop courte
n'est signalée qu'hors dev. Tests : module `secret_key_tests` de `config/server.rs`.

### 🟢 CFG2 — `from_env` par sous-config (pas d'anomalie)
Chaque sous-config charge ses propres variables → séparation claire, défauts documentés.
`max_upload_mb` (StaticConfig) = garde-fou DoS streaming, distinct du `max_size` par champ ;
`max_body_mb` borne le corps de requête.
