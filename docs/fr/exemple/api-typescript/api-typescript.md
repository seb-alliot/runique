# API TypeScript avec Node

Une recette côté application pour écrire les routes `/api/*` en TypeScript, pendant que Runique sert les pages.

## Principe

Ce n'est pas une fonctionnalité de Runique : le proxy et le lancement de Node sont du code de votre application.

```text
Navigateur → Runique :3000 ─┬─ pages   → vues Rust + Tera
                            └─ /api/*  → Node 127.0.0.1:3001 (TypeScript)
```

Cette recette vise Runique 4.1.0-preview et Node 24 ou plus récent. Elle n'a pas été testée sur d'autres versions.

Node exécute le TypeScript directement, sans build. Il ne fait qu'effacer les types :

- pas d'`enum` ni de parameter properties ;
- les imports gardent l'extension `.ts` ;
- les types ne sont pas vérifiés à l'exécution : lancez `tsc --noEmit` à part.

---

## Cargo.toml

```toml
[dependencies]
hyper-util = { version = "0.1", features = ["client-legacy", "http1", "tokio"] }
```

---

## src/api.rs

`start` lance Node, `proxy` lui transmet les requêtes.

```rust
use std::{process::Stdio, sync::LazyLock, time::Duration};

use hyper_util::{
    client::legacy::{Client, connect::HttpConnector},
    rt::TokioExecutor,
};
use runique::{
    axum::{
        body::{Body, to_bytes},
        extract::{Extension, Request},
        http::{HeaderMap, HeaderValue, StatusCode, Uri, Version, header},
        response::{IntoResponse, Response},
    },
    middleware::ClientIp,
    tokio::{
        process::{Child, Command},
        time::timeout,
    },
};

const MAX_BODY: usize = 1024 * 1024;
const API_TIMEOUT: Duration = Duration::from_secs(30);

static PORT: LazyLock<u16> = LazyLock::new(|| {
    std::env::var("API_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(3001)
});

static CLIENT: LazyLock<Client<HttpConnector, Body>> =
    LazyLock::new(|| Client::builder(TokioExecutor::new()).build_http());

pub fn start() -> Option<Child> {
    Command::new("node")
        .arg("server/main.ts")
        .env("API_PORT", PORT.to_string())
        .env("RUNIQUE_CHILD", "1")
        .stdin(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .inspect_err(|error| eprintln!("Could not start the TypeScript API: {error}"))
        .ok()
}

fn strip_hop_by_hop(headers: &mut HeaderMap) {
    // Headers named by `Connection` are hop-by-hop too.
    let named: Vec<String> = headers
        .get_all(header::CONNECTION)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .map(|name| name.trim().to_ascii_lowercase())
        .collect();
    for name in &named {
        headers.remove(name.as_str());
    }
    for name in [
        "connection",
        "keep-alive",
        "proxy-connection",
        "proxy-authorization",
        "te",
        "trailer",
        "transfer-encoding",
        "upgrade",
    ] {
        headers.remove(name);
    }
}

pub async fn proxy(Extension(ClientIp(ip)): Extension<ClientIp>, mut req: Request) -> Response {
    let path = req.uri().path_and_query().map_or("/", |path| path.as_str());
    let Ok(uri) = format!("http://127.0.0.1:{}{path}", *PORT).parse::<Uri>() else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    *req.uri_mut() = uri;
    *req.version_mut() = Version::HTTP_11;

    let headers = req.headers_mut();
    strip_hop_by_hop(headers);
    for name in [
        "forwarded",
        "x-forwarded-host",
        "x-forwarded-proto",
        "x-forwarded-port",
        "x-real-ip",
    ] {
        headers.remove(name);
    }
    // Replaces whatever the client sent: Node reads a single, checked address.
    headers.remove("x-forwarded-for");
    if let Ok(ip) = HeaderValue::from_str(&ip.to_string()) {
        headers.insert("x-forwarded-for", ip);
    }

    let (parts, body) = req.into_parts();
    let Ok(body) = to_bytes(body, MAX_BODY).await else {
        return StatusCode::PAYLOAD_TOO_LARGE.into_response();
    };
    let req = Request::from_parts(parts, Body::from(body));

    match timeout(API_TIMEOUT, CLIENT.request(req)).await {
        Ok(Ok(mut response)) => {
            strip_hop_by_hop(response.headers_mut());
            response.map(Body::new)
        }
        Ok(Err(error)) => {
            eprintln!("TypeScript API unreachable: {error}");
            StatusCode::BAD_GATEWAY.into_response()
        }
        Err(_) => {
            eprintln!("TypeScript API timed out");
            StatusCode::GATEWAY_TIMEOUT.into_response()
        }
    }
}
```

---

## src/url.rs

```rust
urlpatterns! {
    // ... les autres routes
    "/api/{*path}" => any(crate::api::proxy),
}
```

`any` vient du prelude. `{*path}` demande au moins un caractère : `/api` et `/api/` ne sont pas transmis à Node.

---

## src/main.rs

Les lignes à ajouter, avec l'[application minimale](/docs/fr/exemple/minimal) comme base :

```rust
mod api;

// Dans main()
let config = RuniqueConfig::from_env();
let _api = api::start();

// Sur le builder, seulement pour une route appelée sans jeton CSRF
.middleware(|m| m.csrf_exempt(vec!["/api/contact"]))
```

- **L'ordre compte** : `from_env()` charge le `.env`, donc `api::start()` vient après.
- **`let _api`, jamais `let _`** : `let _` détruit le `Child` tout de suite, et `kill_on_drop` tue Node.

---

## server/main.ts

```ts
import { createServer } from 'node:http';

const server = createServer((req, res) => {
  res.writeHead(200, { 'Content-Type': 'application/json' });
  res.end(JSON.stringify({ ok: true }));
});

server.listen(Number(process.env.API_PORT ?? 3001), '127.0.0.1');

// Started by Runique: stdin closes when it stops, however it stops.
if (process.env.RUNIQUE_CHILD) {
  process.stdin.on('close', () => process.exit(0));
  process.stdin.resume();
}
```

Le pipe stdin arrête Node même si Runique est tué brutalement. Sans lui, Node resterait orphelin sur son port. `RUNIQUE_CHILD` est un nom choisi par cette recette, le framework ne le lit pas.

---

## Variables d'environnement

- `PORT` est déjà pris par Runique, d'où `API_PORT` (3001 par défaut).
- Node hérite de tout l'environnement de Runique, `.env` compris, donc aussi de secrets comme `SECRET_KEY`. Pour en retirer un, ajoutez `.env_remove("SECRET_KEY")` à la commande dans `start`.
- Chaque instance sur une même machine doit avoir son propre `API_PORT` : sinon le second Node ne démarre pas, et son Runique parle à l'API du premier.

---

## CSRF

Le middleware [CSRF](/docs/fr/middleware/csrf) de Runique s'applique avant le proxy :

| Requête vers `/api/*` | Effet |
| --- | --- |
| POST JSON avec un `X-CSRF-Token` valide | transmise à Node |
| POST JSON sans `X-CSRF-Token` | **403** |
| POST de formulaire (`urlencoded`, `multipart`) sans `X-CSRF-Token` | transmise à Node **sans vérification du jeton**, sauf si le navigateur signale un autre site |
| Chemin de `csrf_exempt` | transmise à Node, sans contrôle |

Le jeton d'un formulaire est normalement vérifié par `request.form()`, que le proxy n'appelle pas. Deux règles côté Node :

- **Refusez les requêtes d'écriture dont le `Content-Type` n'est pas `application/json`.**
- **Une route exemptée vérifie elle-même l'`Origin`**, en la comparant à l'adresse publique du site écrite dans votre configuration.

`csrf_exempt` ne reconnaît que des chemins exacts, et un second appel remplace le premier : mettez tous les chemins dans la même liste.

---

## Adresse IP du visiteur

Le proxy écrase `X-Forwarded-For` avec `ClientIp`, l'adresse calculée par Runique : un visiteur ne peut pas imposer la sienne. Node lit donc `req.headers['x-forwarded-for']` tel quel.

Le résultat dépend des proxies auxquels Runique fait confiance. Avec ou sans reverse proxy devant l'application, vérifiez ce réglage : [Trusted Proxies](/docs/fr/middleware/trusted-proxies).

---

## Erreurs et taille des requêtes

- **La limite de taille de Runique ne s'applique pas** au corps transmis par le proxy : celui-ci fixe la sienne, 1 Mio (`MAX_BODY`), et répond 413 au-delà.
- **Si Node ne répond pas** en 30 secondes (`API_TIMEOUT`), le proxy répond 504.
- **Au démarrage**, `/api/*` répond 502 tant que Node n'écoute pas.

---

## Développement et production

- Runique ne relance pas Node s'il plante. Une modification du TypeScript demande de relancer `cargo run`.
- Node doit être installé sur le serveur de production.
- Lancez l'application depuis la racine du projet : `server/main.ts` est un chemin relatif.

---

## JavaScript du navigateur

Rien à voir avec ce montage. Le code du navigateur va dans `static/js/`, en JavaScript : un navigateur n'exécute pas le TypeScript.

```html
<script type="module" src='{% static "js/app.js" %}'></script>
```

Les imports entre ces fichiers sont relatifs : `./shared.js`, pas `/shared.js`.

---

## Voir aussi

| Section | Description |
| --- | --- |
| [CSRF](/docs/fr/middleware/csrf) | Jeton, AJAX et chemins exemptés |
| [Trusted Proxies](/docs/fr/middleware/trusted-proxies) | Adresse réelle du visiteur |
| [Macros de routage](/docs/fr/routing/macros) | `urlpatterns!` et méthodes HTTP |

## Retour au sommaire

- [Exemples](/docs/fr/exemple)
