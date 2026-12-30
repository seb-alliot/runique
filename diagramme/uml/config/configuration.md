# UML — config & db

## config — `RuniqueConfig` et sous-configs

[`config/`](../../../runique/src/config/)

```mermaid
classDiagram
    class RuniqueConfig {
        +ServerConfig server
        +PasswordConfig password
        +StaticConfig static_files
        +RuniqueLog log
        +String base_dir
        +bool debug  « DEBUG : pages d'erreur détaillées »
        +bool dev    « RUNIQUE_ENV=dev »
        +String timezone
        +Option~String~ lang
        +Replacements components  « with_component, with_block »
        +Vec tera_libraries  « with_tera »
        +Option~SiteLangs~ site_langs  « posé par build »
        +from_env() Self
    }
    class ServerConfig {
        +ListenConfig listen
        +DomainsConfig domains
        +SessionConfig session
        +CsrfConfig csrf
        +HeadersConfig headers
        +TlsConfig tls
        +SecurityConfig security
        +RequestSizeConfig request_size
        +DeliveryConfig delivery
        +from_env() / validate() Result
        ~session_cookie(dev) / host_policy(dev)
    }
    class ListenConfig {
        +String ip_address
        +u16 port
        +Option~String~ public_url
        +address() String
    }
    class DomainsConfig {
        +Vec~String~ accepted_hosts
        +Option~bool~ check_hosts
        +Vec~String~ hosts_sharing_session
        +TrustedProxies trusted_proxies
        +checks_host(dev) bool
    }
    class SessionConfig {
        +Duration signed_in_duration / visitor_duration
        +usize cleanup_starts_at_bytes
        +usize new_sessions_refused_at_bytes
        +u64 cleanup_every_seconds
        +bool one_device_at_a_time
    }
    class CsrfConfig { +Vec~String~ exempt_paths }
    class HeadersConfig {
        +SecurityPolicy content_security_policy
        +PermissionsPolicy permissions_policy
        +Option~CorsConfig~ cross_origin
    }
    class TlsConfig {
        +bool redirect_to_https
        +CertificateConfig certificate
        +StrictTransportConfig strict_transport
        +should_emit_hsts() / hsts_header_value()
    }
    class CertificateConfig {
        +bool automatic
        +Option~String~ domain / contact_email
        +String folder
    }
    class StrictTransportConfig {
        +u64 max_age_seconds
        +bool include_subdomains / preload
        +preload_misconfigured() bool
    }
    class SecurityConfig {
        +String secret_key  « *** dans Debug »
        +bool anti_bot_field
    }
    class RequestSizeConfig {
        +u64 uploaded_file_mb / whole_request_mb
        +usize text_field_kb / form_without_file_kb
    }
    class DeliveryConfig {
        +CompressionConfig compression
        +Option~bool~ browser_cache
        +bool error_pages
        +lets_browser_cache(dev) bool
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
        +from_env()
    }
    RuniqueConfig *-- ServerConfig
    ServerConfig *-- ListenConfig
    ServerConfig *-- DomainsConfig
    ServerConfig *-- SessionConfig
    ServerConfig *-- CsrfConfig
    ServerConfig *-- HeadersConfig
    ServerConfig *-- TlsConfig
    ServerConfig *-- SecurityConfig
    ServerConfig *-- RequestSizeConfig
    ServerConfig *-- DeliveryConfig
    TlsConfig *-- CertificateConfig
    TlsConfig *-- StrictTransportConfig
    RuniqueConfig *-- StaticConfig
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
        ~Option fallback  « adresse des clés DB_* »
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
(mot de passe masqué). Si l'adresse de `DATABASE_URL` échoue, celle des clés `DB_*`
(`fallback`) est essayée, avec les réglages de cette même config.

## Anomalies / flux suspects

### ✅ CFG1 — `SecurityConfig.secret_key` faible : corrigé
`secret_key_is_weak()` (vide ‖ défaut ‖ < 32 car., plancher HMAC-SHA256) ;
`cross_validate` refuse le démarrage hors dev pour toute clé faible. `SecurityConfig::from_env`
avertit quand `SECRET_KEY` manque ou vaut la valeur par défaut ; une clé présente mais trop courte
n'est signalée qu'hors dev. Tests : module `secret_key_tests` de `config/server/security/`.

### 🟢 CFG2 — `from_env` par sous-config (pas d'anomalie)
Chaque sous-config charge ses propres variables → séparation claire, défauts documentés.
`request_size.uploaded_file_mb` = garde-fou DoS streaming, distinct du `max_size` par champ ;
`request_size.whole_request_mb` borne le corps de requête.
