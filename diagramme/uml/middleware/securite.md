# UML — Sécurité (hors session)

Tout ce qui protège un site est dans [`security/`](../../../runique/src/security/), un dossier par
thème ; les réglages sont dans [`config/server/`](../../../runique/src/config/server/).

| Thème | Middlewares et code | Réglages |
| --- | --- | --- |
| `csrf/` | `csrf_middleware`, jeton, masque, chemins exemptés | `config/server/csrf` |
| `headers/` | en-têtes de sécurité, CSP et nonce, CORS | `config/server/headers` |
| `hosts/` | hôtes autorisés, HTTPS, redirections ouvertes, IP réelle | `config/server/domains` et `tls` |
| `abuse/` | `RateLimiter`, honeypot | `config/server/security` (`anti_bot_field`) |
| `html/` | texte échappé, HTML riche nettoyé | aucun |
| `password/` | hachage et vérification | `RuniqueConfig.password` |

```mermaid
classDiagram
    class SecurityPolicy {
        +default_src / script_src / style_src / img_src / font_src
        +connect_src / object_src / media_src / frame_src
        +frame_ancestors / base_uri / form_action / worker_src / manifest_src
        +bool upgrade_insecure_requests
        +bool report_only
        +bool enabled
        +strict()$ / permissive()$ / disabled()$
        +merge_htmx_hashes()
        +to_header_value(nonce) String
    }
    class HostPolicy {
        +Vec~String~ allowed_hosts
        +bool enabled
        +new(hosts, enabled)
        +is_host_allowed(host) bool
        +validate(headers) Result
    }
    class TrustedProxies {
        -Vec~IpAddr~ exact
        -Vec~(IpAddr,u8)~ cidrs
        +new / none()$
        +is_trusted(ip) bool
        +extract_client_ip(req, conn_ip) IpAddr
    }
    class ClientIp {
        +IpAddr 0
    }
    class RateLimiter {
        -ExpiringCounters store
        +u32 max_requests
        +Duration window
        +Option~Vec~Method~~ methods
    }
    class PermissionsPolicy {
        ~Vec directives  « (feature, PermissionValue) »
        +to_header_value() String
    }
    class HoneypotFieldName {
        +String 0
    }
    class CsrfTokenFunction
    TrustedProxies ..> ClientIp : extract_client_ip
    RateLimiter ..> ClientIp : clé = IP réelle
```

Middlewares correspondants (slots, [`middleware_stack.rs`](../../../runique/src/app/staging/middleware_stack.rs)) :
TrustedProxies(10), CORS(30), HostValidation(55), HttpsRedirect(57), OpenRedirect(70),
SecurityHeaders + CSP(80), CSRF(110), AntiBot(115). Le `RateLimiter` n'a pas de slot : il se pose
sur une route (`rate_limit_middleware`), par exemple le POST de connexion de l'admin.

- `TrustedProxies` : toutes les lignes `X-Forwarded-For` sont lues, dans l'ordre, celle du
  proxy en dernier — un proxy qui ajoute sa propre ligne ne fait plus passer la ligne forgée
  par le client pour l'adresse réelle.
- `HostValidation` (`with_allowed_hosts`) : active en production dès qu'un hôte est listé,
  inactive en développement ; `.enabled(…)` a le dernier mot.
- CORS avec `allow_credentials(true)` : méthodes et en-têtes du préliminaire reflétés au lieu
  du joker `*` (refusé par tower-http avec les identifiants, qui faisait paniquer le boot).
- AntiBot : le nom du honeypot est posé par le middleware ; le champ est vérifié par
  `Request::form` sur les méthodes de `csrf_required` (tout sauf GET et HEAD), plus seulement POST.
`open_redirect::is_safe_redirect` valide les `Location` de redirection contre les hôtes autorisés.

CSRF (`csrf_middleware`) : un formulaire sans `X-CSRF-Token` que le navigateur annonce `cross-site`
ou `same-site` (`Sec-Fetch-Site`, `from_another_site`) reçoit un 403 avant le handler, toujours
actif, hors `csrf_exempt`. Séquence : [../../flux/requete-csrf-upload.md](../../flux/requete-csrf-upload.md).

## Anomalies / flux suspects

### 🟠 SEC1 — `RateLimiter` en mémoire process-local (même famille que AU1)
[`rate_limit.rs`](../../../runique/src/security/abuse/rate_limit.rs)
Le compteur de requêtes vit en mémoire (`ExpiringCounters`). En multi-instance, la limite est
**par instance** → un client réparti sur N instances obtient N× le quota. Cohérent avec le
mono-process actuel, mais à acter (avec AU1 lockout, AU2/AM4 cache : **thème state
process-local** à externaliser le jour du multi-instance).
> Note (2026-07-26) : le **fallback** d'extraction d'IP (`client_ip`, quand l'extension
> `ClientIp` n'est pas posée) lit le **peer réel `ConnectInfo`**, plus le
> `X-Forwarded-For` spoofable (NEW6).

### ✅ SEC2 — `X-Forwarded-For` cru par défaut : corrigé
[`domains_config.rs`](../../../runique/src/config/server/domains/domains_config.rs)
Sans `.with_trusted_proxies(…)`, `DomainsConfig` part de `TrustedProxies::none()` : aucun proxy n'est
cru et l'IP du client est celle de la connexion. Un visiteur du même réseau privé ne peut donc pas
se donner une autre adresse. Une application derrière un proxy le déclare, réseaux privés compris
(`.private_networks()`).
> Rejeté sciemment : gater `X-Forwarded-Proto` sur le peer trusted (SEC2b) — casserait les
> proxies à IP publique (Cloudflare) en boucle de redirection, pour un gain sécurité ≈ 0.

### 🟢 SEC3 — OpenRedirect validé contre les hôtes autorisés (pas d'anomalie)
`is_safe_redirect` empêche les redirections ouvertes en validant l'hôte cible. Sain.
