# UML — Extensions de requête, MiddlewareConfig, helpers Tera

## RequestExtensions — injection des extensions

[`http/extension.rs`](../../../runique/src/http/extension.rs)

```mermaid
classDiagram
    class RequestExtensions {
        +Option~AEngine~ engine
        +Option~CsrfToken~ csrf_token
        +Option~CspNonce~ csp_nonce
        +Option~CurrentUser~ current_user
        +new()
        +with_engine/with_csrf_token/with_csp_nonce/with_current_user()
        +inject_request(req)
    }
    note for RequestExtensions "Pose dans req.extensions les valeurs que\nRequest::from_request lira (cf. context/request-pipeline)"
```

C'est le **producteur** des extensions que `Request` consomme : le contrat slot→extension de
[request-pipeline.md](request-pipeline.md) passe par ce builder.

## MiddlewareConfig — toggles

[`middleware/config/mod.rs`](../../../runique/src/middleware/config/mod.rs)

```mermaid
classDiagram
    class MiddlewareConfig {
        +bool enable_host_validation
        +bool enable_debug_errors
        +bool enable_cache
        +bool exclusive_login
        +default() / custom() / from_env() / production() / development()
        +with_debug_errors(bool) / with_cache(bool)
    }
```

| Constructeur | `enable_host_validation` | `enable_debug_errors` | `enable_cache` | `exclusive_login` |
| --- | --- | --- | --- | --- |
| `default()` / `custom()` / `production()` | true | true | true | false |
| `from_env()` | false | true | `RUNIQUE_ENV` ≠ dev | false |
| `development()` | false | true | false | false |

`enable_debug_errors` vaut toujours true : le handler d'erreurs est toujours monté, `config.debug`
décide du contenu. En pratique, `MiddlewareStaging::with_allowed_hosts` recalcule
`enable_host_validation` (voir [../app/staging-configs-et-build-errors.md](../app/staging-configs-et-build-errors.md)).

`enable_csp`/`enable_header_security` ont été retirés (2026-09-21) : plus rien ne les lisait
dans le pipeline (`applicator.rs`). Voir CX2 ci-dessous.

## Helpers Tera & cache dev (fonctions)

[`templates/`](../../../runique/src/templates/) · [`middleware/dev/cache.rs`](../../../runique/src/middleware/dev/cache.rs)

```mermaid
flowchart LR
    subgraph Tera helpers
      F["{% form.nom %} / {% form.nom.champ %} → filtre form"]
      S["{% static #quot;...#quot; %} / {% runique_static %}"]
      M["{% media var %}"]
      U["{% link #quot;name#quot; %} → fonction link (reverse)"]
      C["{% csrf %} / {% messages %} / {% csp %} → include"]
      I["filtre static_integrity<br/>(hash SRI d'un chemin connu au rendu)"]
      DT["filtre display_time<br/>(date-heure / heure lisible, sans T ni fraction)"]
      O["autres filtres : markdown, sanitize, plaintext, mask,<br/>format_date, humanize, csrf_field, urlencode(_strict)"]
    end
    DEV["dev_no_cache_middleware<br/>(Cache-Control: no-store en dev)"]
```

Les balises sont réécrites par le préprocesseur de `templates/loader.rs`, les filtres et
fonctions enregistrés par `register_asset_filters` (`templates/static_tera.rs`).
`{% static "x" %}` reçoit son `integrity` au chargement du template, le chemin étant écrit en
toutes lettres. `add_js` donne une liste connue au rendu : `js.html` passe par `| static` et
`| static_integrity`. Ce filtre est enregistré à vide par `register_asset_filters`, puis remplacé
par `TemplateLoader` une fois les fichiers hachés : Tera refuse un template nommant un filtre
inconnu. Modifier un de ces fichiers demande un redémarrage. En développement
(`RUNIQUE_ENV=dev`) les pages n'ont pas de SRI ; le boot calcule quand même les hashes.

`display_time` (et `display_datetime` côté Rust) : une seule mise en forme
(`2026-11-06 14:58:32`) pour les listes, fiches et l'historique de l'admin ; toute autre
valeur ressort inchangée. `register_time_zone` réenregistre `display_time` avec le fuseau du site.

Le refus des formulaires d'un autre site n'a pas d'option : aucun drapeau dans `MiddlewareConfig`.

## Anomalies / flux suspects

### ✅ CX2 — drapeaux de sécurité morts : retirés (2026-09-21)
`security_headers_middleware` (slot 80 : HSTS/X-Frame/COOP/CORP + CSP avec nonce) tourne
**sans condition** dans `applicator.rs`. Les drapeaux qui prétendaient le piloter
(`enable_csp`/`enable_header_security`, `with_header_security()`, `strict_csp`/`STRICT_CSP`)
ne lisaient rien et ont été supprimés. **HSTS reste conditionné** à `should_emit_hsts()`
(`SecurityConfig`) → pas de verrouillage HTTPS sur un déploiement HTTP. Tests : `hsts_tests`
(`config/security.rs`).

### Rappel CX1 — couplage extraction ↔ slots
`AEngine`, `Session` et `CsrfToken` doivent être posés, sinon `Request::from_request` → 500
(cf. [request-pipeline.md](request-pipeline.md)).
