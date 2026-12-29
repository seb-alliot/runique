# UML — Extensions de requête, réglages des middlewares, helpers Tera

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

## Réglages qui allument un middleware

Il n'y a plus de `MiddlewareConfig` : chaque réglage est dans son thème de
[`ServerConfig`](../../../runique/src/config/server/server_config.rs), et
[`middleware_stack.rs`](../../../runique/src/app/staging/middleware_stack.rs) le lit.

| Réglage | Méthode | Par défaut | Effet |
| --- | --- | --- | --- |
| `domains.check_hosts` | `with_allowed_hosts(…)` | `None` : en production dès qu'un hôte est listé, jamais en dev | HostValidation |
| `delivery.error_pages` | `with_debug_errors(bool)` | `true` | ErrorHandler ; `config.debug` décide du contenu |
| `delivery.browser_cache` | `with_cache(bool)` | `None` : oui en production, non en dev | NoCache quand il vaut non |
| `session.one_device_at_a_time` | `with_exclusive_login(bool)` | `false` | une connexion ferme les autres sessions du compte |
| `tls.redirect_to_https` | `ENFORCE_HTTPS` | `false` | HttpsRedirect, hors ACME |
| `security.anti_bot_field` | `with_anti_bot()` | `false` | AntiBot |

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

Les balises sont réécrites par `templates/preprocess.rs`, les filtres et fonctions des fichiers
enregistrés par `register_asset_filters` (`templates/filters/assets.rs`).
`{% static "x" %}` reçoit son `integrity` au chargement du template, le chemin étant écrit en
toutes lettres. `add_js` donne une liste connue au rendu : `js.html` passe par `| static` et
`| static_integrity`. Ce filtre est enregistré à vide par `register_asset_filters`, puis remplacé
par `TemplateLoader` une fois les fichiers hachés : Tera refuse un template nommant un filtre
inconnu. Modifier un de ces fichiers demande un redémarrage. En développement
(`RUNIQUE_ENV=dev`) les pages n'ont pas de SRI ; le boot calcule quand même les hashes.

`display_time` (et `display_datetime` côté Rust) : une seule mise en forme
(`2026-11-06 14:58:32`) pour les listes, fiches et l'historique de l'admin ; toute autre
valeur ressort inchangée. `register_time_zone` réenregistre `display_time` avec le fuseau du site.

Le refus des formulaires d'un autre site n'a pas d'option.

## Anomalies / flux suspects

### ✅ CX2 — drapeaux de sécurité morts : retirés (2026-09-21)
`security_headers_middleware` (slot 80 : HSTS/X-Frame/COOP/CORP + CSP avec nonce) tourne
**sans condition** dans `middleware_stack.rs`. Les drapeaux qui prétendaient le piloter
(`enable_csp`/`enable_header_security`, `with_header_security()`, `strict_csp`/`STRICT_CSP`)
ne lisaient rien et ont été supprimés. **HSTS reste conditionné** à `should_emit_hsts()`
(`TlsConfig`) → pas de verrouillage HTTPS sur un déploiement HTTP. Tests :
`config/server/tls/tests/`.

### Rappel CX1 — couplage extraction ↔ slots
`AEngine`, `Session` et `CsrfToken` doivent être posés, sinon `Request::from_request` → 500
(cf. [request-pipeline.md](request-pipeline.md)).
