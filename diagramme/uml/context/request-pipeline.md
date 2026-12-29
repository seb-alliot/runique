# UML / Flux — Pipeline d'extraction `Request`

Construction du contexte handler via `FromRequest` (body-consuming → **dernier** paramètre).
[`http/request.rs`](../../../runique/src/http/request.rs)

```mermaid
sequenceDiagram
    participant A as Axum
    participant FR as Request::from_request
    participant EX as Extensions (posées par middlewares)
    participant P as prisme_pipeline

    A->>FR: from_request(req, state)
    FR->>EX: get AEngine / CsrfToken / Session (obligatoires)
    Note over FR: absent → 500 (middleware non monté)
    FR->>EX: get CspNonce / CurrentUser / HoneypotFieldName / AdminConstraint (optionnels)
    FR->>FR: notices.get_all() → messages flash
    FR->>FR: build tera::Context (debug, dev, lang, csrf_token masqué, timezone,<br/>csp_nonce, static_runique, messages, current_user,<br/>icon_image, og_image, current_path)
    FR->>FR: extract path_params, raw_query, query_params
    FR->>P: prisme_pipeline(req, state)
    P-->>FR: Prisme { data, csrf_valid }
    FR-->>A: Request complet
```

## Dépendances (qui pose quoi)

| Extension | Posée par (slot) | Lue par `Request` |
|-----------|------------------|-------------------|
| `AEngine` | Extensions (0) | obligatoire |
| `Session` | Session (100) | obligatoire |
| `CsrfToken` | CSRF (110) | obligatoire |
| `CspNonce` | SecurityHeaders/CSP (80) | optionnel |
| `CurrentUser` | Auth (107) ; remplacé par `load_admin_user` sous l'admin | optionnel |
| `HoneypotFieldName` | AntiBot (115) | optionnel |
| `AdminConstraint` | `admin_access` / `declared_route_access` (admin) | optionnel |

Slots : [`app/staging/middleware_stack.rs`](../../../runique/src/app/staging/middleware_stack.rs).

## Anomalies / flux suspects

### 🟡 CX1 — Couplage fort extraction ↔ slots middleware
`Request` exige `AEngine`/`Session`/`CsrfToken` en extensions → si l'un des slots
correspondants est désactivé/réordonné, **toute** extraction `Request` renvoie 500.
Le contrat (quels slots sont obligatoires) est implicite. Documenté ici ; à garder en tête
lors de toute modification de l'ordre des slots ([../app/builder-staging.md](../app/builder-staging.md)).

### Rappels (déjà listés)
- **C1/C3** (corrigés) : le pipeline Prisme parse le multipart ; commit désormais en staging.
- **C2** (corrigé, 2.1.21) : `Prisme::data` est `pub(crate)` ; le corps se lit via `request.form("nom")` ou `req.prisme.checked_data()` (fail-closed CSRF). Plus d'accès brut hors CSRF côté code tiers.

## Méthodes de `Request` liées au pipeline

- `form::<T>(nom)` : construit le formulaire (`T: RuniqueForm`), ne le remplit que si le nom revient.
- `db_atomic()` : ouvre une transaction à passer à `save`/`delete`.
- `render(template)` : ajoute `csrf.js` une seule fois quand la page contient un champ
  `csrf_token` (`with_csrf_script`).
