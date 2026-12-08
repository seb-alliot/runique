# TypeScript API with Node

An application-side recipe for writing the `/api/*` routes in TypeScript while Runique serves the pages.

## How it works

This is not a Runique feature: the proxy and the code that starts Node belong to your application.

```text
Browser → Runique :3000 ─┬─ pages   → Rust views + Tera
                         └─ /api/*  → Node 127.0.0.1:3001 (TypeScript)
```

This recipe targets Runique 4.1.0-preview and Node 24 or later. It has not been tested on other versions.

Node runs TypeScript directly, with no build. It only strips the types:

- no `enum` and no parameter properties;
- imports keep the `.ts` extension;
- types are not checked at run time: run `tsc --noEmit` separately.

---

## Cargo.toml

```toml
[dependencies]
hyper-util = { version = "0.1", features = ["client-legacy", "http1", "tokio"] }
```

---

## src/api.rs

`start` launches Node, `proxy` forwards requests to it.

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
    // ... the other routes
    "/api/{*path}" => any(crate::api::proxy),
}
```

`any` comes from the prelude. `{*path}` needs at least one character: `/api` and `/api/` are not forwarded to Node.

---

## src/main.rs

The lines to add, starting from the [minimal application](/docs/en/exemple/minimal):

```rust
mod api;

// In main()
let config = RuniqueConfig::from_env();
let _api = api::start();

// On the builder, only for a route called without a CSRF token
.middleware(|m| m.csrf_exempt(vec!["/api/contact"]))
```

- **Order matters**: `from_env()` loads the `.env`, so `api::start()` comes after it.
- **`let _api`, never `let _`**: `let _` drops the `Child` right away, and `kill_on_drop` kills Node.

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

The stdin pipe stops Node even if Runique is killed abruptly. Without it, Node would be left orphaned on its port. `RUNIQUE_CHILD` is a name chosen by this recipe, the framework does not read it.

---

## Environment variables

- `PORT` is already used by Runique, hence `API_PORT` (3001 by default).
- Node inherits Runique's whole environment, `.env` included, and so secrets such as `SECRET_KEY`. To withhold one, add `.env_remove("SECRET_KEY")` to the command in `start`.
- Each instance on the same machine needs its own `API_PORT`: otherwise the second Node fails to start and its Runique talks to the first one's API.

---

## CSRF

Runique's [CSRF](/docs/en/middleware/csrf) middleware runs before the proxy:

| Request to `/api/*` | Effect |
| --- | --- |
| JSON POST with a valid `X-CSRF-Token` | forwarded to Node |
| JSON POST without `X-CSRF-Token` | **403** |
| Form POST (`urlencoded`, `multipart`) without `X-CSRF-Token` | forwarded to Node **without a token check**, unless the browser reports another site |
| Path in `csrf_exempt` | forwarded to Node, unchecked |

A form's token is normally checked by `request.form()`, which the proxy does not call. Two rules on the Node side:

- **Refuse write requests whose `Content-Type` is not `application/json`.**
- **An exempt route checks the `Origin` itself**, against the site's public address written in your configuration.

`csrf_exempt` only matches exact paths, and a second call replaces the first: put every path in the same list.

---

## Visitor IP address

The proxy overwrites `X-Forwarded-For` with `ClientIp`, the address Runique worked out: a visitor cannot impose their own. Node can therefore read `req.headers['x-forwarded-for']` as is.

The result depends on which proxies Runique trusts. With or without a reverse proxy in front of the application, check that setting: [Trusted Proxies](/docs/en/middleware/trusted-proxies).

---

## Errors and request size

- **Runique's size limit does not apply** to the body forwarded by the proxy: the proxy sets its own, 1 MiB (`MAX_BODY`), and answers 413 above it.
- **If Node does not answer** within 30 seconds (`API_TIMEOUT`), the proxy answers 504.
- **At startup**, `/api/*` answers 502 until Node is listening.

---

## Development and production

- Runique does not restart Node if it crashes. A change to the TypeScript means running `cargo run` again.
- Node must be installed on the production server.
- Start the application from the project root: `server/main.ts` is a relative path.

---

## Browser JavaScript

It has nothing to do with this setup. Browser code goes in `static/js/`, as JavaScript: a browser does not run TypeScript.

```html
<script type="module" src='{% static "js/app.js" %}'></script>
```

Imports between these files are relative: `./shared.js`, not `/shared.js`.

---

## See also

| Section | Description |
| --- | --- |
| [CSRF](/docs/en/middleware/csrf) | Token, AJAX and exempt paths |
| [Trusted Proxies](/docs/en/middleware/trusted-proxies) | The visitor's real address |
| [Routing macros](/docs/en/routing/macros) | `urlpatterns!` and HTTP methods |

## Back to summary

- [Examples](/docs/en/exemple)
