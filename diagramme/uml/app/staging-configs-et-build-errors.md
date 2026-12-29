# UML — App : erreurs de build & config builders (staging)

Complément de [builder-staging.md](builder-staging.md).

## Validation au boot — `BuildError` / `CheckReport`

[`errors/types/build_error.rs`](../../../runique/src/errors/types/build_error.rs)

```mermaid
classDiagram
    class BuildError {
        +BuildFailure failure
        +Option~String~ context
        +validation(msg) BuildError
        +check(report: CheckReport) BuildError
        +template(err) BuildError
        +database_missing() BuildError
        +with_context(context) BuildError
    }
    class BuildFailure {
        <<enum>>
        ValidationFailed(String)
        CheckFailed(CheckReport)
        TemplateLoadFailed(String)
        DatabaseMissing
        ComponentNotReady(String)
    }
    class CheckReport {
        +Vec~CheckError~ errors
        +new() CheckReport
        +add(error: CheckError)
        +has_errors() bool
        +count() usize
    }
    class CheckError {
        +String component
        +String message
        +Option~String~ suggestion
        +new(component, message) CheckError
        +with_suggestion(suggestion) CheckError
    }
    BuildError *-- BuildFailure
    BuildFailure ..> CheckReport
    CheckReport *-- "*" CheckError
```

`validate()` ([`app/builder/checks.rs`](../../../runique/src/app/builder/checks.rs)) appelle
`cross_validate()`. Hors dev, celle-ci remplit un `CheckReport` et renvoie
`BuildError::check(report)` s'il contient au moins une erreur :

| Composant | Condition |
| --- | --- |
| `Security` | `secret_key_is_weak(SECRET_KEY)` : vide, valeur par défaut ou moins de 32 caractères |
| `PublicUrl` | reset de mot de passe ou admin actif, sans URL publique |
| `Mailer` | reset de mot de passe actif, sans mailer dans le `.env` |
| `ACME` (feature `acme`) | ACME actif, sans domaine ou sans email |

En dev (`config.dev`), `cross_validate()` ne vérifie rien.

## Config builders (staging)

[`config/server/`](../../../runique/src/config/server/), dans le dossier de son thème (`headers`,
`domains`, `delivery`) : chaque builder reçoit sa valeur par défaut dans une closure de [`MiddlewareStaging`](../../../runique/src/app/staging/middleware_staging.rs),
elle-même passée à `.middleware(|m| ...)`.

```mermaid
classDiagram
    class CspConfig~State~ {
        -SecurityPolicy policy
        -Vec~String~ conflicts
        +strict(f) CspConfig~Set~
        +permissive(f) CspConfig~Set~
        +none() CspConfig~Set~
        +get_policy() SecurityPolicy
    }
    class CspThemes {
        -SecurityPolicy policy
        -Vec~String~ conflicts
        +scripts / styles / images / fonts / media
        +connections / forms / objects / workers / manifest / framing
        +upgrade_insecure(bool) / report_only(bool)
    }
    class HostConfig {
        -Vec~String~ hosts
        -Option~bool~ enabled
        +host(h) Self
        +hosts(v) Self
        +enabled(bool) Self
    }
    class CorsConfig {
        -Vec~String~ origins
        -bool allow_credentials
        -u64 max_age_secs
        +origin(o) Self
        +any_origin() Self
        +allow_credentials(bool) Self
        +max_age(secs) Self
        ~layer() CorsLayer
    }
    class PermissionsPolicyConfig {
        -PermissionsPolicy inner
        +deny(feature) Self
        +allow_self(feature) Self
        +allow_any(feature) Self
        +allow(feature, origins) Self
        ~build() PermissionsPolicy
    }
    class TrustedProxiesConfig {
        -Vec~IpAddr~ exact
        -Vec~(IpAddr, u8)~ cidrs
        +private_networks() Self
        +proxy(ip) Self
        +cidr(cidr) Self
        +none() Self
        ~build() TrustedProxies
    }
    class CompressionConfig {
        -bool enabled
        -u64 min_size
        -CompressionLevel level
        +enabled(bool) Self
        +min_size(bytes) Self
        +level(CompressionLevel) Self
        ~layer() Option~CompressionLayer~
    }
    CspConfig ..> CspThemes
    CspConfig ..> SecurityPolicy
    CspThemes ..> SecurityPolicy
    HostConfig ..> HostPolicy
    PermissionsPolicyConfig ..> PermissionsPolicy
    TrustedProxiesConfig ..> TrustedProxies
```

| Méthode de `MiddlewareStaging` | Ce qui est rangé |
| --- | --- |
| `with_csp(f)` | `headers.content_security_policy = csp.policy` ; `headers.csp_conflicts = csp.conflicts` |
| `with_allowed_hosts(f)` | `domains.accepted_hosts = hosts` ; `domains.check_hosts = enabled` (`None` : en production dès qu'un hôte est listé) |
| `with_cors(f)` | `headers.cross_origin = Some(..)` |
| `with_permissions_policy(f)` | `headers.permissions_policy = config.build()` |
| `with_trusted_proxies(f)` | `domains.trusted_proxies = config.build()` |
| `with_compression(f)` | `delivery.compression = ..` |

`with_csp(f)` passe un `CspConfig~Unset~` à la closure : une posture (`strict`, `permissive`
ou `none`) est choisie une fois — en déclarer deux ne compile pas (typestate `Unset`/`Set`) —
puis les thèmes de `CspThemes` ajustent le préréglage. Un élément posé aux deux valeurs
opposées dans la même posture est rangé dans `csp_conflicts`, que `HeadersConfig::validate()`
transforme en `BuildError` au boot.

Tout est écrit dans `ServerConfig`. Au `build()`
([`app/builder/build.rs`](../../../runique/src/app/builder/build.rs)), `complete_csp` retire
`upgrade-insecure-requests` en dev et ajoute les hashes HTMX si l'admin est actif, puis
`SecurityPolicies::prepared(&config.server, config.dev)` prépare les hôtes, les hôtes liés et
l'en-tête CSP. Les autres politiques se lisent directement dans la config.

Ces structs runtime sont décrites dans [../middleware/securite.md](../middleware/securite.md).

## Anomalies / flux suspects

### ✅ CFG1 — clé secrète faible : corrigé

`secret_key_is_weak()` ([`config/server/security/mod.rs`](../../../runique/src/config/server/security/mod.rs)) couvre vide,
valeur par défaut et moins de 32 caractères ; `cross_validate()` refuse le boot hors dev.
`SecurityConfig::from_env` affiche en plus un avertissement (`SECRET_KEY_DEFAULT`) quand
`SECRET_KEY` manque ou vaut la valeur par défaut, en dev comme en prod. Une clé présente mais
trop courte n'est signalée qu'hors dev, par `cross_validate()`.

### 🟢 Boot validation

`BuildError` + `CheckReport` donnent des échecs de démarrage explicites, avec suggestion.
