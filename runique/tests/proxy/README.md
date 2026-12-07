# API TypeScript derrière Runique (`with_typescript`, `runique::proxy`)

Feature `proxy` requise : sans elle, ni le module, ni `with_typescript`, ni ces
tests ne sont compilés.

Runique sert les pages ; tout ce qui commence par un préfixe (`/api`) est servi
par un processus TypeScript (Node, Bun, Deno…) que Runique lance, surveille et
arrête avec l'application. Chaque requête traverse d'abord toute la pile de
middlewares de Runique — CSRF, sessions, CSP et en-têtes de sécurité, hôtes
autorisés, limitation de débit — puis le proxy la relaie.

## Utiliser `with_typescript` dans une application

Les fichiers ci-dessous ont été compilés et lancés tels quels, puis vérifiés
avec `curl` (voir « Lancer et vérifier à la main »).

### Arborescence

```text
mon_app/
├── Cargo.toml
├── .env
├── src/
│   └── main.rs
└── server/
    └── main.ts
```

### Cargo.toml

```toml
[dependencies]
# Clone local de runique, branche proxy-node :
runique = { path = "../runique/runique", features = ["sqlite", "proxy"] }
tokio = { version = "1", features = ["full"] }
```

Un seul moteur de base parmi `sqlite`, `postgres` et `mysql`. Une fois la
branche poussée, on peut remplacer `path` par
`git = "https://github.com/seb-alliot/runique", branch = "proxy-node"`.

### .env

```env
RUNIQUE_ENV=dev
DEBUG=true
DB_ENGINE=sqlite
DATABASE_URL=sqlite://app.db?mode=rwc
SECRET_KEY=<64 caractères aléatoires>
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
        .with_typescript("/api", |ts| ts)   // node server/main.ts
        .with_database(db)
        .build()
        .await?
        .run()
        .await?;

    Ok(())
}
```

C'est tout côté Rust : pas de route à déclarer, pas de processus à gérer.

### Réglages de `with_typescript`

```rust
.with_typescript("/api", |ts| ts
    .program("bun")                         // défaut : "node"
    .entry("api/index.ts")                  // défaut : "server/main.ts"
    .arg("--smol")                          // argument placé avant le fichier
    .env("API_TOKEN", "...")                // variable donnée au processus
    .timeout(Duration::from_secs(60))       // défaut 30 s par requête, puis 504
    .ready_timeout(Duration::from_secs(20)) // défaut 10 s pour démarrer
    .shutdown_timeout(Duration::from_secs(10)) // défaut 5 s pour quitter à l'arrêt
    .max_restarts(5))                       // défaut 3 relances de suite
```

Plusieurs préfixes possibles : un `.with_typescript(...)` par préfixe, chacun
avec son propre processus.

### Ce que fait `build()`

1. **Vérifie le préfixe.** `api`, `/api` et `/api/` donnent `/api`. Refusés :
   `/` seul, un motif de route (`{`, `}`, `*`), un préfixe qui en contient un
   autre ou y est contenu (`/api` et `/api/v2`), ou qui chevauche `/static`,
   `/media` ou l'admin. Erreur de build, avant tout lancement.
2. **Choisit un port libre** de la machine et le donne au processus
   (`RUNIQUE_PROXY_PORT`) : aucun port à fixer, aucune collision.
3. **Lance le processus**, depuis le dossier où l'application est démarrée
   (`server/main.ts` est relatif). Programme introuvable : erreur de build.
4. **Attend qu'il écoute** (10 s par défaut). Pas d'écoute à temps, ou
   processus qui s'arrête et épuise ses relances avant : erreur de build, Runique
   ne démarre pas.
5. **Monte `/api` et `/api/{*path}`** avant les middlewares, qui s'appliquent donc
   tous. `/api/` (barre finale seule) n'est pas couvert : 404.

### Pendant que l'application tourne

- **Plantage du processus** : relancé après 1 s, puis 2 s, puis 4 s. Après la
  3e relance ratée de suite, il est déclaré hors service : le préfixe répond 503,
  le reste du site continue. Le compte repart de zéro si le processus a tenu
  30 s, pour qu'un plantage par jour ne finisse pas par tout couper. Journaux :
  `proxy: upstream process exited`, `restarting the upstream process (1/3) in 1s`,
  `stopped for good, its routes answer 503`.
- **Arrêt de Runique** (Ctrl+C ou SIGTERM), dans cet ordre :
  1. Runique cesse d'accepter des connexions et termine les requêtes en cours,
     y compris celles relayées à Node ;
  2. il ferme le stdin de Node (signal « arrête-toi ») ;
  3. il laisse à Node `shutdown_timeout` (5 s par défaut) pour quitter ;
  4. passé ce délai, il le tue et journalise
     `did not stop within 5s, killed`.

  Node est lancé dans son propre groupe de processus : le Ctrl+C du terminal ne
  lui parvient pas directement, il ne s'arrête donc pas avant que Runique ait
  fini les requêtes qu'il lui relaie. Même chose en mode ACME.
- **Runique tué de force** (`kill -9`, gestionnaire de tâches) : le système ferme
  le stdin de Node, qui quitte aussitôt.

### server/main.ts

```ts
import { createServer, type IncomingMessage } from 'node:http';
import { timingSafeEqual } from 'node:crypto';

const secret = Buffer.from(process.env.RUNIQUE_PROXY_SECRET ?? '');

// Vrai seulement pour une requête passée par Runique.
function fromRunique(req: IncomingMessage): boolean {
  const sent = Buffer.from(String(req.headers['x-runique-proxy-secret'] ?? ''));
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
  res.end(JSON.stringify({ path: req.url, method: req.method, user, pid: process.pid }));
});

server.listen(Number(process.env.RUNIQUE_PROXY_PORT), '127.0.0.1');

// Runique s'arrête (ou est tué) : stdin se ferme. Finir les requêtes en cours,
// puis quitter. Au-delà de shutdown_timeout, Runique tue le processus.
process.stdin.on('close', () => server.close(() => process.exit(0)));
process.stdin.resume();
```

Trois règles pour ce fichier :

- **Écouter sur `RUNIQUE_PROXY_PORT` et `127.0.0.1`** : le port change à chaque
  démarrage.
- **Vérifier le secret avec `timingSafeEqual`**, jamais avec `===` (une
  comparaison qui s'arrête au premier caractère faux laisse deviner le secret
  au temps de réponse). Il protège Node contre un autre programme de la machine
  qui l'appellerait directement, sans passer par Runique.
- **Quitter à la fermeture de stdin**, après `server.close` : c'est le signal
  d'arrêt de Runique, qu'il s'arrête proprement ou soit tué brutalement. Sans
  cette ligne, Node est tué au bout de `shutdown_timeout`.

Node 22.18 ou plus récent exécute ce `.ts` directement (il retire les types sans
les vérifier) ; avec un Node plus ancien, l'écrire en `.mjs` sans annotations.

Ce que le processus reçoit de Runique :

| Variable ou en-tête | Contenu |
| --- | --- |
| `RUNIQUE_PROXY_PORT` (env) | Port d'écoute, choisi par Runique |
| `RUNIQUE_PROXY_SECRET` (env) | Secret tiré au démarrage de Runique |
| `X-Runique-Proxy-Secret` | Le même secret, sur chaque requête relayée |
| `X-Runique-User-Id` | Id de l'utilisateur connecté (absent pour un visiteur) |
| `X-Runique-Username` | Son nom, encodé façon URL : `decodeURIComponent` |
| `X-Runique-Rank` | `lambda`, `admin`, `dirigeant` ou `superuser` |
| `X-Forwarded-For` | Adresse du visiteur, établie par Runique |

Ce qu'il ne reçoit pas : le cookie de session ; les variables héritées
`SECRET_KEY`, `DATABASE_URL` et toute variable dont le nom contient `PASSWORD`,
`SECRET` ou `TOKEN` (sauf passées explicitement par `.env(...)`).

Node n'a pas à vérifier le CSRF : une écriture sans `X-CSRF-Token` valide est
refusée par Runique avant de lui parvenir.

### Lancer et vérifier à la main

```sh
cargo run
```

Dans un autre terminal (sous Windows, `curl.exe` est fourni avec le système) :

```sh
# 1. Le préfixe seul et un chemin dessous : relayés
curl -s http://127.0.0.1:3000/api
#    → {"path":"/api","method":"GET","user":null,"pid":12648}
curl -s -c jar.txt -D - "http://127.0.0.1:3000/api/x?y=1"
#    → 200, en-tête x-csrf-token: <jeton>, {"path":"/api/x?y=1",...}

# 2. Formulaire sans jeton : refusé par Runique
curl -s -o /dev/null -w "%{http_code}\n" -b jar.txt -X POST -d "a=1" http://127.0.0.1:3000/api/items
#    → 403

# 3. JSON avec le jeton reçu à l'étape 1 : relayé
curl -s -b jar.txt -X POST -H "Content-Type: application/json" \
     -H "X-CSRF-Token: <jeton>" -d '{"a":1}' http://127.0.0.1:3000/api/items
#    → {"path":"/api/items","method":"POST","user":null,...}

# 4. Relance : tuer Node (son pid est dans la réponse), attendre 2 s
#    Windows : Stop-Process -Id <pid> -Force    Linux/macOS : kill -9 <pid>
curl -s http://127.0.0.1:3000/api/ping
#    → même réponse, avec un autre pid
```

Arrêt : `Ctrl+C` dans le terminal de `cargo run` : Runique finit ses requêtes,
puis Node quitte. Tuer Runique de force arrête aussi Node.

Vérifié le 07/12/2026 sous Windows avec Node 26 : étapes 1 à 4, relance
journalisée (`restarting the upstream process (1/3) in 1s`), et Node arrêté
après que Runique a été tué de force.

`"user": null` : aucun utilisateur n'est connecté. Pour un utilisateur connecté,
Runique ajoute l'id, le nom et le rang ; ce cas est vérifié par les tests
unitaires, pas par ces essais `curl`.

### Variante sans le builder : `Upstream` à la main

Pour monter le proxy soi-même (route personnalisée, port fixe, service déjà
lancé à part) :

```rust
use std::sync::LazyLock;
use runique::{axum::{extract::Request, response::Response}, proxy::Upstream, tokio::process::Command};

pub static API: LazyLock<Upstream> = LazyLock::new(|| {
    Upstream::local(3001)
        .supervise(|| { let mut c = Command::new("node"); c.arg("server/main.ts"); c }, 3)
        .expect("could not start node")
});

pub async fn proxy(req: Request) -> Response {
    API.forward(req).await
}

// urlpatterns! { "/api/{*path}" => any(proxy), name = "api", }
// main.rs, après RuniqueConfig::from_env() : std::sync::LazyLock::force(&API);
```

`Request` est celui d'axum, pas celui du prélude de Runique. `spawn(command)` à
la place de `supervise(...)` : pas de relance (503 dès que le processus
s'arrête). `Upstream::new(addr)` refuse toute adresse qui n'est pas locale.

## Reproduire les tests

### 1. Prérequis

| Outil | Version | Vérifier |
| --- | --- | --- |
| Rust | 1.94 ou plus récent (`rust-version` du workspace) | `rustc --version` |
| Node.js | 18 ou plus récent (tests de bout en bout seulement) | `node --version` |
| Git | toute version récente | `git --version` |

Aucune base de données, aucun Docker, aucun fichier `.env` : les tests utilisent
SQLite en mémoire et des ports locaux libres choisis par le système.

Installer Node s'il manque :

```sh
# Windows
winget install OpenJS.NodeJS.LTS

# macOS
brew install node

# Linux (Debian/Ubuntu) : la version des dépôts est souvent trop ancienne,
# passer par nvm (https://github.com/nvm-sh/nvm)
nvm install --lts
```

Rouvrir le terminal après l'installation, puis vérifier `node --version`.

### 2. Récupérer le code

```sh
git clone https://github.com/seb-alliot/runique.git
cd runique
git switch proxy-node
```

### 3. Lancer les tests

Depuis la racine du dépôt (mêmes commandes sous Windows, Linux et macOS) :

```sh
# Tests unitaires : proxy, supervision, arrêt, réglages de with_typescript
# (Node requis pour le test d'arrêt de app::builder::typescript seulement)
cargo test -p runique --features "proxy,sqlite" --lib -- proxy:: app::staging::typescript app::builder::typescript

# Tests de bout en bout : vrai processus Node
cargo test -p runique --features "proxy,sqlite" --test mod proxy:: -- --nocapture
```

- `sqlite` : un moteur de base est exigé à la compilation (les features `sqlite`,
  `postgres` et `mysql` s'excluent).
- `--test mod` : la suite d'intégration de `runique/tests/` est un seul binaire,
  `mod` ; le filtre `proxy::` n'y garde que ces tests.
- `--nocapture` : affiche le message de saut si Node est absent (voir plus bas).
- La première compilation prend plusieurs minutes ; les suivantes, quelques secondes.

### 4. Résultat attendu

```text
running 32 tests
...
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; ... filtered out

running 5 tests
test proxy::test_with_typescript::the_build_fails_on_a_missing_program_or_a_taken_prefix ... ok
test proxy::test_with_typescript::the_prefix_is_served_by_node_behind_every_middleware ... ok
test proxy::test_node_proxy::node_behind_runique_gets_only_checked_requests ... ok
test proxy::test_with_typescript::the_build_fails_when_node_cannot_listen ... ok
test proxy::test_with_typescript::node_that_crashes_is_started_again ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; ... filtered out
```

**Attention :** sans Node dans le `PATH`, les tests qui en ont besoin affichent
`node absent: test skipped` et comptent quand même comme `ok`, sans rien avoir
vérifié. Avec `--nocapture`, l'absence de cette ligne prouve que Node a tourné.

### 5. Vérifier que les tests détectent une régression

Un test qui passe toujours ne prouve rien. Pour s'assurer qu'ils mordent, casser
une protection à la main, relancer, constater l'échec, puis annuler :

| Modification | Test(s) qui doivent échouer |
| --- | --- |
| `proxy.rs` : `csrf_refusal` renvoie toujours `None` | `a_form_without_csrf_header_never_reaches_the_upstream`, `without_the_csrf_middleware_a_write_is_refused`, étape 3 de `test_node_proxy` |
| `proxy.rs` : supprimer l'appel à `strip_session_cookie` | `the_upstream_sees_only_what_runique_vouches_for`, `a_visitor_gets_no_identity_and_a_forged_one_is_dropped`, étape 5 de `test_node_proxy` |
| `proxy.rs` : supprimer la boucle qui retire les `x-runique-*` | `a_visitor_gets_no_identity_and_a_forged_one_is_dropped` |
| `proxy.rs` : `Upstream::new` accepte toute adresse | `only_loopback_addresses_are_accepted` |
| `supervise.rs` : `restarts < policy.max_restarts` devient `<=` | `three_restarts_then_the_proxy_answers_503`, `no_restart_allowed_gives_up_at_the_first_stop` |
| `supervise.rs` : supprimer `let stdin = running.stdin.take();` (et le `drop(stdin)`) | les 3 tests de bout en bout qui servent des requêtes (Node s'arrête dès son lancement) |
| `runique_app.rs` : supprimer l'appel à `shutdown_all` dans `serve_until` | `a_stop_lets_the_forwarded_request_finish_then_node_quits_cleanly` |
| `supervise.rs` : tuer le processus juste après `drop(stdin)` | `a_stop_lets_the_forwarded_request_finish_then_node_quits_cleanly`, `a_process_that_ignores_the_stop_is_killed_after_its_grace` |
| `proxy.rs` : `wait_ready` ne regarde plus `is_down()` | `a_process_that_gave_up_is_not_waited_for` |

Chacune de ces modifications a été appliquée puis annulée le 06-07/12/2026, et
fait échouer les tests indiqués.

Retirer seulement `.kill_on_drop(true)` ne fait échouer aucun test : la fermeture
de stdin arrête aussi Node. Les deux mécanismes se couvrent l'un l'autre ;
l'étape 7 de `test_node_proxy` vérifie leur effet commun.

```sh
git diff                      # la modification faite
git checkout -- runique/src   # l'annuler ensuite
```

### 6. En cas de problème

| Symptôme | Cause probable |
| --- | --- |
| `node absent: test skipped` | Node non installé, ou terminal ouvert avant l'installation (`PATH` pas à jour) |
| `node never answered` / `app builds` en échec | Node ne démarre pas à temps : lancer `node --version` ; un antivirus peut bloquer le premier lancement |
| `node never came back` | La relance après plantage ne s'est pas faite en 15 s : le signaler (régression de la supervision) |
| `node still listening after the proxy was dropped` | Node n'a pas été arrêté avec Runique : le signaler |
| `error: feature ... mutually exclusive` | Plusieurs moteurs de base activés : n'en passer qu'un (`sqlite`) |
| `unresolved import runique::proxy` ou `with_typescript` inconnu | Feature `proxy` oubliée dans la commande |

## Ce que vérifient les tests

### Proxy — `runique/src/proxy/tests.rs`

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

### Supervision — `runique/src/proxy/supervise_tests.rs`

Un processus qui s'arrête dès son lancement (`cmd /C exit 1` sous Windows,
`sh -c "exit 1"` ailleurs), chaque lancement compté.

| Test | Ce qui est vérifié |
| --- | --- |
| `three_restarts_then_the_proxy_answers_503` | 1 lancement + 3 relances, puis hors service et 503 |
| `no_restart_allowed_gives_up_at_the_first_stop` | `max_restarts(0)` : hors service au premier arrêt |
| `a_run_long_enough_starts_the_count_again` | Un processus qui a tenu assez longtemps remet le compte à zéro : jamais hors service |
| `a_spawned_process_that_stops_is_not_started_again` | `spawn` (sans supervision) : hors service dès l'arrêt |
| `a_missing_program_fails_at_once` | Programme introuvable : erreur immédiate (`spawn` et `supervise`) |
| `ready_when_something_listens_not_before` | `wait_ready` : vrai dès qu'un port écoute, faux après le délai sinon |
| `a_process_that_gave_up_is_not_waited_for` | `wait_ready` s'arrête tout de suite pour un processus hors service |
| `the_wait_doubles_between_attempts` | Attentes de 1 s, 2 s, 4 s, 8 s |
| `a_stop_closes_stdin_and_waits_for_the_process_to_quit` | Arrêt : stdin fermé, le processus quitte de lui-même avant le délai |
| `a_process_that_ignores_the_stop_is_killed_after_its_grace` | Processus qui ignore stdin : tué une fois le délai écoulé, pas avant |
| `a_second_stop_returns_at_once` | Deuxième demande d'arrêt : retour immédiat |
| `an_upstream_without_process_stops_at_once` | `Upstream` sans processus : l'arrêt ne fait rien |

### Arrêt de l'application — `runique/src/app/builder/typescript.rs`

| Test | Ce qui est vérifié |
| --- | --- |
| `a_stop_lets_the_forwarded_request_finish_then_node_quits_cleanly` | Application complète servie sur un vrai port, requête lente (1,5 s) en cours vers Node, arrêt demandé : la requête reçoit sa réponse, puis Node quitte de lui-même (fichier `stopped.txt` écrit par son `server.close`), sans être tué |

### Réglages — `runique/src/app/staging/typescript.rs`

| Test | Ce qui est vérifié |
| --- | --- |
| `a_prefix_is_written_one_way` | `api`, `/api`, `/api/` donnent `/api` |
| `the_root_and_route_patterns_are_refused` | `/`, vide, `{id}`, `*rest` refusés |
| `a_prefix_may_not_hide_another_nor_a_runique_path` | Doublons, préfixes imbriqués, `/static`, admin refusés ; `/staticky` accepté |
| `the_command_carries_program_args_entry_and_env` | Programme, arguments, fichier et variables passés à la commande |
| `defaults_are_node_server_main_three_restarts` | `node server/main.ts`, 30 s, 10 s, 3 relances |

### Bout en bout avec le builder — `test_with_typescript.rs`

Une application complète construite par `RuniqueApp::builder(...).with_typescript(...)`,
un vrai Node derrière.

| Test | Ce qui est vérifié |
| --- | --- |
| `the_prefix_is_served_by_node_behind_every_middleware` | `/api` et `/api/users/7?x=1` relayés ; en-têtes posés par les middlewares de Runique (`x-content-type-options`, `x-csrf-token`) ; secret reconnu ; formulaire sans jeton : 403 |
| `node_that_crashes_is_started_again` | Node qui quitte en pleine requête : relancé, un autre processus répond |
| `the_build_fails_when_node_cannot_listen` | Script qui quitte à chaque lancement : `build()` échoue sans attendre la fin du délai |
| `the_build_fails_on_a_missing_program_or_a_taken_prefix` | Programme introuvable, préfixe `/static`, préfixe `/` : `build()` échoue |

### Bout en bout avec `Upstream` — `test_node_proxy.rs`

Runique avec ses middlewares CSRF et session devant un vrai Node lancé par
`Upstream::spawn`. Étapes vérifiées, dans l'ordre :

1. GET relayé, secret reconnu par Node, chemin et paramètres intacts.
2. Variable passée explicitement à la commande (`SECRET_KEY`) bien reçue par Node.
3. Formulaire sans `X-CSRF-Token` : 403 du proxy (le middleware CSRF l'aurait laissé passer).
4. JSON avec un jeton forgé : 403 du middleware CSRF.
5. JSON avec le jeton de la session : relayé, corps intact, cookie de session retiré.
6. Appel direct au port de Node, sans Runique : secret refusé.
7. Dernier `Upstream` abandonné : Node arrêté, son port fermé.

## Non couvert par les tests automatiques

- Retrait effectif des variables sensibles héritées : seul le tri des noms est
  testé, modifier l'environnement du processus pendant les tests parallèles
  n'étant pas sûr. À couvrir par un test isolé dans son propre binaire
  (`[[test]]`, comme `admin_no_mailer`).
- Arrêt de Node quand Runique est tué brutalement : vérifié à la main (voir
  « Lancer et vérifier à la main »), pas automatisé.
- Isolation de Node du Ctrl+C du terminal (groupe de processus séparé) : un
  Ctrl+C réel ne peut pas être simulé dans les tests ; le test d'arrêt passe
  par le même chemin (`serve_until`) avec un signal programmé.
- Processus vivant mais bloqué (n'écoute plus, ne quitte pas) : non détecté ;
  les requêtes reçoivent 504 au bout du délai, sans relance.
