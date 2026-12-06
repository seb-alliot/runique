# Tests du proxy (`runique::proxy`)

Feature `proxy` requise : sans elle, ni le module ni ces tests ne sont compilés.

```sh
# Tests unitaires (serveur amont axum local)
cargo test -p runique --features "proxy,sqlite" --lib proxy::

# Test de bout en bout (vrai processus Node)
cargo test -p runique --features "proxy,sqlite" --test mod proxy::
```

Le test de bout en bout demande `node` dans le `PATH` (Node 24 ou plus récent).
Sans Node, il affiche `node absent: test skipped` et passe sans rien vérifier.

## Tests unitaires — `runique/src/proxy/tests.rs`

Un petit serveur axum écoute sur un port local libre et renvoie ce qu'il reçoit
(en-têtes, taille du corps) : chaque test vérifie ce qui arrive réellement à l'amont.

| Test | Ce qui est vérifié |
| --- | --- |
| `the_upstream_sees_only_what_runique_vouches_for` | `X-Runique-*`, `X-Forwarded-For`, `X-Real-IP`, `Forwarded` envoyés par le client remplacés ou retirés ; cookie de session `id` retiré, les autres gardés ; identité, secret et IP posés par Runique |
| `a_visitor_gets_no_identity_and_a_forged_one_is_dropped` | Visiteur non connecté : aucun en-tête d'identité, même forgé |
| `a_form_without_csrf_header_never_reaches_the_upstream` | Écriture sans `X-CSRF-Token` (formulaire, multipart, JSON, texte) : 403 |
| `a_checked_csrf_header_or_an_exempt_path_goes_through` | Jeton vérifié ou chemin `csrf_exempt` : transmis |
| `without_the_csrf_middleware_a_write_is_refused` | Middleware CSRF absent : écriture refusée (échec fermé) |
| `a_body_over_the_limit_is_413_declared_or_streamed` | 413 sur `Content-Length` trop grand et sur un flux sans taille coupé en route ; un petit corps passe en entier |
| `a_slow_upstream_is_504_and_a_closed_one_502` | Délai dépassé : 504 ; amont arrêté : 502 |
| `the_upstream_cannot_replace_the_session_cookie` | `Set-Cookie: id=` de l'amont supprimé, les autres gardés ; en-têtes de connexion retirés de la réponse |
| `only_loopback_addresses_are_accepted` | `127.0.0.0/8` et `::1` acceptés ; `0.0.0.0`, réseau local, `::` refusés |
| `each_upstream_draws_its_own_secret_and_never_prints_it` | Secret de 32 octets, différent à chaque `Upstream`, absent du `Debug` |
| `secrets_of_the_environment_are_not_handed_down` | Noms de variables jugés sensibles (`SECRET_KEY`, `DATABASE_URL`, `*PASSWORD*`, `*SECRET*`, `*TOKEN*`) |
| `hop_by_hop_headers_and_those_connection_names_are_dropped` | En-têtes de connexion, y compris ceux que `Connection` nomme |
| `every_rank_has_its_header_value` | Valeur de `X-Runique-Rank` pour les 4 rangs |
| `the_session_cookie_is_matched_by_name_only` | Seul `id` est retiré : `idx`, `uid` gardés |

## Bout en bout — `test_node_proxy.rs`

Runique avec ses middlewares CSRF et session devant un vrai Node lancé par
`Upstream::spawn`. Le script Node (écrit dans un dossier temporaire) vérifie le
secret en temps constant et renvoie ce qu'il a reçu.

Étapes vérifiées, dans l'ordre :

1. GET relayé, secret reconnu par Node, chemin et paramètres intacts.
2. Variable passée explicitement à la commande (`SECRET_KEY`) bien reçue par Node.
3. Formulaire sans `X-CSRF-Token` : 403 du proxy (le middleware CSRF l'aurait laissé passer).
4. JSON avec un jeton forgé : 403 du middleware CSRF.
5. JSON avec le jeton de la session : relayé, corps intact, cookie de session retiré.
6. Appel direct au port de Node, sans Runique : secret refusé.
7. Dernier `Upstream` abandonné : Node arrêté, son port fermé.

## Non couvert

- Retrait effectif des variables sensibles héritées par `spawn` : seul le tri des
  noms est testé, modifier l'environnement du processus pendant les tests
  parallèles n'étant pas sûr. À couvrir par un test isolé dans son propre binaire
  (`[[test]]`, comme `admin_no_mailer`).
- Arrêt de Node quand Runique est tué brutalement (fermeture de stdin) : demande
  un processus Runique séparé à tuer.
- Relance de Node après un plantage : non prise en charge par le proxy.
