# External process: `with_subprocess`

`with_subprocess` serves a site prefix (`/api`) with a TypeScript process (Node, Bun, Deno…) that Runique starts, supervises and stops along with the application. Runique serves the pages; everything under the prefix is forwarded to the process.

Each request first goes through Runique's whole middleware stack (CSRF, sessions, CSP and security headers, allowed hosts, rate limiting), then Runique forwards it.

---

## Requirements

- `subprocess` feature: without it, `with_subprocess` and `runique::subprocess` do not exist.
- **Linux or Windows** only: the `subprocess` feature does not compile elsewhere (before each connection, Runique checks that the port belongs to the process it started, and that check is only written for these two systems).
- The program (`node` by default) must be able to run the entry file as is: Runique runs `program [arguments] file`, with no compilation step.

```toml
[dependencies]
runique = { version = "...", features = ["sqlite", "subprocess"] }
```

A single database engine among `sqlite`, `postgres` and `mysql`.

### Watch out: the Node of Linux distributions

With `node` (the default program), Runique runs `node server/main.ts`: you need a Node that runs TypeScript without compiling it. The official Node does so since version 22.18. **But the `nodejs` package of some distributions is built without that support**, whatever its version number: this is the case on Ubuntu (package `22.22.1+dfsg…-1ubuntu1`, installed by `apt` in `/usr/bin/node`).

The symptom, when the application starts (here with the logs in English):

```text
TypeError [ERR_UNKNOWN_FILE_EXTENSION]: Unknown file extension ".ts" for …/server/main.ts
subprocess: upstream process stopped for good, its routes answer 503
Error: BuildError { failure: ValidationFailed(…"node server/main.ts"…), … }
```

Check your Node before starting:

```sh
node -p process.features.typescript
# strip (or transform) → this Node runs .ts files, nothing to do
# false                 → this Node cannot start server/main.ts
```

With `false`, adding `--experimental-strip-types` changes nothing: this Node answers `ERR_NO_TYPESCRIPT`. The fixes:

- install an official Node (nodejs.org, or a version manager such as `nvm`) that comes before `/usr/bin/node` in the `PATH`:

  ```sh
  curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.41.0/install.sh | bash
  source ~/.bashrc
  nvm install --lts
  node -p process.features.typescript   # must print strip
  ```

- or run the file with Bun or Deno, which run TypeScript themselves: `.program("bun")`, `.program("deno")`.

The process receives the `PATH` of the terminal that starts Runique: that `PATH` decides which `node` is used. `NODE_OPTIONS`, on the other hand, does not reach it (see [Environment](#environment)): a Node option is passed with `.arg(...)`.

---

## Minimal example

### Layout

```text
my_app/
├── Cargo.toml
├── .env
├── src/
│   └── main.rs
└── server/
    └── main.ts
```

### src/main.rs

```rust
use runique::prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    password_init(PasswordConfig::auto_with(Manual::Argon2));
    let config = RuniqueConfig::from_env();
    let db = DatabaseConfig::from_env()?.build().connect().await?;

    RuniqueApp::builder(config)
        .with_subprocess("/api", |ts| ts)   // node server/main.ts
        .with_database(db)
        .build()
        .await?
        .run()
        .await?;

    Ok(())
}
```

That's all on the Rust side: no route to declare, no process to manage.

### server/main.ts

```ts
import { createServer, type IncomingMessage } from 'node:http';
import { timingSafeEqual } from 'node:crypto';

const secret = Buffer.from(process.env.RUNIQUE_SUBPROCESS_SECRET ?? '');

// True only for a request that came through Runique.
function fromRunique(req: IncomingMessage): boolean {
  const sent = Buffer.from(String(req.headers['x-runique-subprocess-secret'] ?? ''));
  return secret.length > 0 && sent.length === secret.length && timingSafeEqual(sent, secret);
}

const server = createServer((req, res) => {
  if (!fromRunique(req)) {
    res.writeHead(403).end();
    return;
  }
  const user = req.headers['x-runique-user-id']
    ? {
        id: req.headers['x-runique-user-id'],
        username: decodeURIComponent(String(req.headers['x-runique-username'])),
        rank: req.headers['x-runique-rank'],
      }
    : null;
  res.writeHead(200, { 'Content-Type': 'application/json' });
  res.end(JSON.stringify({ path: req.url, method: req.method, user }));
});

server.listen(Number(process.env.RUNIQUE_SUBPROCESS_PORT), '127.0.0.1');

// Runique stops (or is killed): stdin closes. Finish the requests in flight,
// then exit. Past shutdown_timeout, Runique kills the process.
process.stdin.on('close', () => server.close(() => process.exit(0)));
process.stdin.resume();
```

Three rules for this file:

- **Listen on `RUNIQUE_SUBPROCESS_PORT` and `127.0.0.1`**: the port is chosen by Runique and changes at every start, restarts included.
- **Check the secret with `timingSafeEqual`**, never with `===`: a comparison that stops at the first wrong character lets the secret be guessed from the response time. The secret protects the process from another program on the machine calling it directly, without going through Runique.
- **Exit when stdin closes**, after `server.close`: that is Runique's stop signal, whether it stops cleanly or is killed abruptly. Without this line, the process is killed after `shutdown_timeout`.

---

## Settings

The closure receives a `TypeScriptStaging` already filled with the defaults; each method replaces one.

```rust
use std::time::Duration;

.with_subprocess("/api", |ts| ts
    .program("bun")                            // default: "node"
    .entry("api/index.ts")                     // default: "server/main.ts"
    .arg("--smol")                             // argument placed before the file
    .env("API_TOKEN", "...")                   // variable given to the process
    .accept_header("X-Api-Version")            // project header accepted from the client
    .timeout(Duration::from_secs(60))          // default 30 s per request, then 504
    .ready_timeout(Duration::from_secs(20))    // default 10 s to start
    .shutdown_timeout(Duration::from_secs(10)) // default 5 s to exit on stop
    .max_restarts(5))                          // default 3 restarts in a row
```

| Method | Default | Role |
| --- | --- | --- |
| `.program(p)` | `"node"` | Program that runs the entry file (`bun`, `deno`…) |
| `.entry(path)` | `server/main.ts` | File to run, relative to the folder the application is started from |
| `.executable(path)` | — | Standalone program, with no entry file: a compiled executable (`bun build --compile`, `deno compile`). Replaces `program` and removes `entry` |
| `.arg(a)` | none | Argument added before the entry file (`run`, `--watch`…); can be repeated |
| `.env(name, value)` | none | Variable given to the process; can be repeated |
| `.accept_header(name)` | none | Header of the project's own that the client may send; can be repeated (see [What is removed or replaced](#what-is-removed-or-replaced)) |
| `.websockets()` | refused | Forwards WebSockets (see [WebSockets](#websockets)) |
| `.timeout(d)` | 30 s | Maximum wait for the response headers; past it: 504 |
| `.ready_timeout(d)` | 10 s | Maximum wait for the process to listen at startup |
| `.shutdown_timeout(d)` | 5 s | Time the process gets to exit on stop; past it: killed |
| `.max_restarts(n)` | 3 | Successive restarts after an unexpected exit; `0` = none |

### Several prefixes

One `.with_subprocess(...)` per prefix, each with its own process:

```rust
RuniqueApp::builder(config)
    .with_subprocess("/api", |ts| ts)
    .with_subprocess("/jobs", |ts| ts.program("bun").entry("jobs/main.ts"))
```

### Compiled executable

```rust
.with_subprocess("/api", |ts| ts.executable("./bin/api"))
```

### Configuration in a separate module

The closure can be a function, which keeps `main.rs` short:

```rust
// src/typescript.rs
use std::time::Duration;
use runique::app::staging::TypeScriptStaging;

pub fn config(ts: TypeScriptStaging) -> TypeScriptStaging {
    ts.program("node")
        .entry("server/main.ts")
        .timeout(Duration::from_secs(10))
}

// src/main.rs
.with_subprocess("/api", typescript::config)
```

---

## What `build()` does

1. **Checks the prefix.** `api`, `/api` and `/api/` all give `/api`. Refused: `/` alone, an empty segment, `.` or `..`, any character other than letters, digits, `-`, `_`, `.` and `~` (so no `{id}` or `*rest` route pattern), a prefix that contains another one or is contained in it (`/api` and `/api/v2`), or that overlaps the static files URL, the media URL or the admin. `/staticky` is accepted next to `/static`.
2. **Checks the settings.** Empty program, empty entry, null byte in the program, the entry or an argument; `timeout` or `ready_timeout` set to zero; empty variable name or one containing `=`; a `RUNIQUE_SUBPROCESS_SECRET` or `RUNIQUE_SUBPROCESS_PORT` variable passed through `.env(...)` (Runique sets them itself); `.accept_header(...)` with an invalid or reserved name (`X-Runique-*`, `X-Forwarded-*`, `Remote-User`…): build error.
3. **Picks a free port** on the machine and gives it to the process (`RUNIQUE_SUBPROCESS_PORT`): no port to set, no collision.
4. **Starts the process**, from the folder the application is started from. Program not found: build error.
5. **Waits for it to listen** (`ready_timeout`), and for it to really be that process, or one of its descendants, listening where the connections go: another program holding the port does not count. No listening in time, or a process that exits and uses up its restarts before: build error, Runique does not start.
6. **Mounts `/api` and `/api/{*path}`** before the middlewares, which therefore all apply.

All these errors happen at `build()`, before the server accepts a single request.

---

## What the process receives

| Variable or header | Content |
| --- | --- |
| `RUNIQUE_SUBPROCESS_PORT` (env) | Port to listen on, chosen by Runique |
| `RUNIQUE_SUBPROCESS_SECRET` (env) | Secret drawn at startup |
| `X-Runique-Subprocess-Secret` | The same secret, on every forwarded request |
| `X-Runique-User-Id` | Id of the signed-in user (absent for a visitor) |
| `X-Runique-Username` | Their name, URL-encoded: `decodeURIComponent` |
| `X-Runique-Rank` | `lambda`, `admin`, `dirigeant` or `superuser` |
| `X-Forwarded-For` | Visitor's address, established by Runique |

### Environment

The process environment is **rebuilt from scratch**: it only inherits what the system needs to start a program, plus the variables passed through `.env(...)`, plus the port and the secret.

| System | Inherited variables |
| --- | --- |
| Linux | `PATH`, `LANG`, `LC_ALL`, `LC_CTYPE`, `TMPDIR` |
| Windows | `PATH`, `SYSTEMROOT`, `WINDIR`, `TEMP`, `TMP`, `PATHEXT`, `COMSPEC` |

`SECRET_KEY`, `DATABASE_URL` and any other variable from `.env` reach it **only** if you pass it explicitly with `.env(...)`.

### What is removed or replaced

- **Client headers**: only the standard ones pass (`Accept`, `Accept-Language`, `Authorization`, `Content-Type`, `If-*`, `Range`, `Origin`, `Referer`, `User-Agent`, `Sec-Fetch-*`, `Sec-CH-*`…), with `X-CSRF-Token` and those declared with `.accept_header(...)`. Every other one is removed, and its name is logged at the `DEBUG` level.
- **Identity and address**: `X-Runique-*` and `X-Forwarded-For` only come from Runique. They can't be declared, nor can the headers a proxy writes (`X-Forwarded-*`, `X-Real-IP`, `Remote-User`, `X-Original-URL`, `X-HTTP-Method-Override`…).
- **A declared header is still written by the client**: it can carry a version or a key the process checks, never say who the user is. Read `X-Runique-User-Id` for that.
- **Session cookie**: Runique's session cookie is never forwarded; other cookies are.
- **Connection headers** (hop-by-hop, and those named by `Connection`): removed in both directions.

### What the response cannot do

- Replace the session cookie: a `Set-Cookie` aimed at it is removed, the others are kept.
- Set CORS headers (`Access-Control-*`) or `X-CSRF-Token`: only Runique decides those, they are removed from the response.
- Send back an `X-Runique-*` header: it is removed, so the secret never reaches the client that way.

---

## CSRF

The process does **not** have to check CSRF: a write (anything but `GET`/`HEAD`) only reaches the process with an `X-CSRF-Token` header already checked by the CSRF middleware. The fallback on a `csrf_token` form field, accepted elsewhere in Runique, is closed here: nothing behind Runique would check that field. A form without the header therefore gets 403.

Paths declared in `csrf_exempt` go through without a check. If the CSRF middleware is missing, writes are refused (fail closed).

A visitor without a session only gets one, with its token, when the token is handed to it: by an HTML page served by the process (a successful `text/html` response, outside `csrf_exempt`), by a Runique page with a form, or by a project route calling `masked()` on the token. A forwarded JSON response or file opens no session. Once the session is open, every forwarded response carries the `x-csrf-token` header.

On the client side, read the token from the `x-csrf-token` header of the page, or of a later `GET` response, then send it back:

```ts
await fetch('/api/items', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json', 'X-CSRF-Token': token },
  body: JSON.stringify({ a: 1 }),
});
```

---

## WebSockets

Refused by default: the process then gets an ordinary `GET`. `.websockets()` forwards them, with the same identity headers as the other requests.

Neither CSRF nor CORS covers a WebSocket: any site can open one with the visitor's cookies. The process must check the `Origin` header, forwarded as it came, before accepting.

---

## Forwarding response codes

| Code | Cause |
| --- | --- |
| 403 | Write without a checked `X-CSRF-Token` |
| 413 | Body larger than Runique's limit (`max_body_mb`), declared or cut off on the way |
| 502 | Process unreachable (stopped, or port held by another program) |
| 503 | Process (re)starting, or declared out of service |
| 504 | No response before `timeout` |

---

## While the application runs

### Crash

A process that exits is restarted after 1 s, then 2 s, then 4 s…, each time on a **new port**: the freed port may have been taken by another program on the machine. Between two starts, and as long as the new process is not listening, the prefix answers 503. After `max_restarts` failed restarts in a row, it is declared out of service: the prefix answers 503, the rest of the site keeps going. The count starts over once the process has held for 30 s, so that an occasional crash does not end up cutting everything off.

Each connection to the process is checked when it opens: if it does not reach the process started by Runique (or a descendant), it is closed before the first byte (neither request nor secret is sent), and Runique answers 502.

Logs (they follow the configured language; here in English):

| Event | Message |
| --- | --- |
| Process exited | `subprocess: upstream process exited` |
| Restart | `subprocess: restarting the upstream process (1/3) in 1s` |
| Out of service | `subprocess: upstream process stopped for good, its routes answer 503` |
| Killed on stop | `subprocess: the upstream process did not stop within 5s, killed` |
| Port held by another program | `subprocess: the port is held by a process Runique did not start, connection refused` |

A process that is alive but stuck (no longer listening and not exiting) is not detected: its requests get 504, with no restart.

### Launchers (`npx`, `npm run`)

The process and everything it starts are held together (process group on Linux, job on Windows): a launcher such as `npx` or `npm run` leaves no orphan server behind.

```rust
.with_subprocess("/api", |ts| ts.executable("npm").arg("run").arg("start"))
```

Use `.executable(...)`, not `.program(...)`: with `.program(...)`, the entry file (`server/main.ts` by default) is always added after the arguments, which would give `npm run start server/main.ts`.

### Stop

When Runique stops (Ctrl+C or SIGTERM), in this order:

1. Runique stops accepting connections and finishes the requests in flight, including those forwarded to the process;
2. it closes the process's stdin (the "stop" signal);
3. it gives the process `shutdown_timeout` to exit;
4. past that delay, it kills the process and its descendants, and logs it.

The process is started in a group separate from Runique's: the terminal's Ctrl+C does not reach it directly, so it does not stop before Runique has finished the requests it forwards to it.

If Runique is killed by force (`kill -9`, crash, task manager), the process and its descendants are killed: on Linux by a "guardian" process that leads their group and kills it when Runique disappears, on Windows by the job that holds them, closed along with Runique.

---

## Checking by hand

```sh
cargo run
```

In another terminal (on Windows, `curl.exe` ships with the system):

```sh
# Forwarded: a JSON response, without a session or a token
curl -s -D - "http://127.0.0.1:3000/api/x?y=1"
#    → 200, {"path":"/api/x?y=1",...}

# A page with a form (a Runique page, or an HTML page served by the process) opens the session
curl -s -c jar.txt -o /dev/null -D - "http://127.0.0.1:3000/<page with a form>"
#    → 200, set-cookie: id=..., header x-csrf-token: <token>

# Form without a token: refused by Runique
curl -s -o /dev/null -w "%{http_code}\n" -b jar.txt -X POST -d "a=1" http://127.0.0.1:3000/api/items
#    → 403

# JSON with the token: forwarded
curl -s -b jar.txt -X POST -H "Content-Type: application/json" \
     -H "X-CSRF-Token: <token>" -d '{"a":1}' http://127.0.0.1:3000/api/items
#    → {"path":"/api/items","method":"POST","user":null}
```

---

## See also

| Section | Description |
| --- | --- |
| [Builder](/docs/en/configuration/builder) | Programmatic configuration |
| [CSRF](/docs/en/middleware/csrf) | Token, `X-CSRF-Token` header, `csrf_exempt` |
| [Trusted proxies](/docs/en/middleware/trusted-proxies) | Visitor's address (`X-Forwarded-For`) |

## Back to summary

- [Configuration](/docs/en/configuration)
