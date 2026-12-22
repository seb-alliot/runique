# Processus externe : `with_subprocess`

`with_subprocess` sert un préfixe du site (`/api`) par un processus TypeScript (Node, Bun, Deno…) que Runique lance, surveille et arrête avec l'application. Runique sert les pages ; tout ce qui commence par le préfixe est relayé au processus.

Chaque requête traverse d'abord toute la pile de middlewares de Runique (CSRF, sessions, CSP et en-têtes de sécurité, hôtes autorisés, limitation de débit), puis Runique la relaie.

---

## Prérequis

- Feature `subprocess` : sans elle, `with_subprocess` et `runique::subprocess` n'existent pas.
- **Linux ou Windows** uniquement : la feature `subprocess` ne compile pas ailleurs (avant chaque connexion, Runique vérifie que le port appartient bien au processus qu'il a lancé, et cette vérification n'est écrite que pour ces deux systèmes).
- Le programme (`node` par défaut) doit pouvoir exécuter le fichier d'entrée tel quel : Runique lance `programme [arguments] fichier`, sans compilation préalable.

```toml
[dependencies]
runique = { version = "...", features = ["sqlite", "subprocess"] }
```

Un seul moteur de base parmi `sqlite`, `postgres` et `mysql`.

### Attention : le Node des distributions Linux

Avec `node` (le programme par défaut), Runique lance `node server/main.ts` : il faut un Node qui exécute le TypeScript sans compilation. Le Node officiel le fait depuis la version 22.18. **Mais le paquet `nodejs` de certaines distributions est compilé sans ce support**, quel que soit son numéro de version : c'est le cas d'Ubuntu (paquet `22.22.1+dfsg…-1ubuntu1`, installé par `apt` dans `/usr/bin/node`).

Le symptôme, au démarrage de l'application :

```text
TypeError [ERR_UNKNOWN_FILE_EXTENSION]: Unknown file extension ".ts" for …/server/main.ts
subprocess : processus amont arrêté définitivement, ses routes répondent 503
Error: BuildError { failure: ValidationFailed("`with_subprocess` : « node server/main.ts » n'écoutait pas sur le port … au bout de 10s"), … }
```

Vérifier son Node avant de commencer :

```sh
node -p process.features.typescript
# strip (ou transform) → le Node exécute les .ts, rien à faire
# false                 → ce Node ne peut pas lancer server/main.ts
```

Avec `false`, ajouter `--experimental-strip-types` n'y change rien : ce Node répond `ERR_NO_TYPESCRIPT`. Les solutions :

- installer un Node officiel (nodejs.org, ou un gestionnaire de versions comme `nvm`), qui passe devant `/usr/bin/node` dans le `PATH` :

  ```sh
  curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.41.0/install.sh | bash
  source ~/.bashrc
  nvm install --lts
  node -p process.features.typescript   # doit afficher strip
  ```

- ou lancer le fichier avec Bun ou Deno, qui exécutent le TypeScript eux-mêmes : `.program("bun")`, `.program("deno")`.

Le processus reçoit le `PATH` du terminal qui lance Runique : c'est ce `PATH` qui décide quel `node` est utilisé. En revanche, `NODE_OPTIONS` ne lui parvient pas (voir [Environnement](#environnement)) : une option de Node se passe avec `.arg(...)`.

---

## Exemple minimal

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

C'est tout côté Rust : pas de route à déclarer, pas de processus à gérer.

### server/main.ts

```ts
import { createServer, type IncomingMessage } from 'node:http';
import { timingSafeEqual } from 'node:crypto';

const secret = Buffer.from(process.env.RUNIQUE_SUBPROCESS_SECRET ?? '');

// Vrai seulement pour une requête passée par Runique.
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

// Runique s'arrête (ou est tué) : stdin se ferme. Finir les requêtes en cours,
// puis quitter. Au-delà de shutdown_timeout, Runique tue le processus.
process.stdin.on('close', () => server.close(() => process.exit(0)));
process.stdin.resume();
```

Trois règles pour ce fichier :

- **Écouter sur `RUNIQUE_SUBPROCESS_PORT` et `127.0.0.1`** : le port est choisi par Runique et change à chaque démarrage, y compris à chaque relance.
- **Vérifier le secret avec `timingSafeEqual`**, jamais avec `===` : une comparaison qui s'arrête au premier caractère faux laisse deviner le secret au temps de réponse. Le secret protège le processus contre un autre programme de la machine qui l'appellerait directement, sans passer par Runique.
- **Quitter à la fermeture de stdin**, après `server.close` : c'est le signal d'arrêt de Runique, qu'il s'arrête proprement ou soit tué brutalement. Sans cette ligne, le processus est tué au bout de `shutdown_timeout`.

---

## Réglages

La closure reçoit un `TypeScriptStaging` déjà rempli des valeurs par défaut ; chaque méthode en remplace une.

```rust
use std::time::Duration;

.with_subprocess("/api", |ts| ts
    .program("bun")                            // défaut : "node"
    .entry("api/index.ts")                     // défaut : "server/main.ts"
    .arg("--smol")                             // argument placé avant le fichier
    .env("API_TOKEN", "...")                   // variable donnée au processus
    .accept_header("X-Api-Version")            // en-tête du projet accepté du client
    .timeout(Duration::from_secs(60))          // défaut 30 s par requête, puis 504
    .ready_timeout(Duration::from_secs(20))    // défaut 10 s pour démarrer
    .shutdown_timeout(Duration::from_secs(10)) // défaut 5 s pour quitter à l'arrêt
    .max_restarts(5))                          // défaut 3 relances de suite
```

| Méthode | Défaut | Rôle |
| --- | --- | --- |
| `.program(p)` | `"node"` | Programme qui exécute le fichier d'entrée (`bun`, `deno`…) |
| `.entry(chemin)` | `server/main.ts` | Fichier exécuté, relatif au dossier où l'application est lancée |
| `.executable(chemin)` | — | Programme autonome, sans fichier d'entrée : exécutable compilé (`bun build --compile`, `deno compile`). Remplace `program` et retire `entry` |
| `.arg(a)` | aucun | Argument ajouté avant le fichier d'entrée (`run`, `--watch`…) ; cumulable |
| `.env(nom, valeur)` | aucune | Variable donnée au processus ; cumulable |
| `.accept_header(nom)` | aucun | En-tête propre au projet que le client a le droit d'envoyer ; cumulable (voir [Ce qui est retiré ou remplacé](#ce-qui-est-retiré-ou-remplacé)) |
| `.websockets()` | refusés | Relaie les WebSockets (voir [WebSockets](#websockets)) |
| `.timeout(d)` | 30 s | Attente maximale des en-têtes de réponse ; au-delà : 504 |
| `.ready_timeout(d)` | 10 s | Attente maximale pour que le processus écoute au démarrage |
| `.shutdown_timeout(d)` | 5 s | Temps laissé au processus pour quitter à l'arrêt ; au-delà : tué |
| `.max_restarts(n)` | 3 | Relances successives après un arrêt inattendu ; `0` = aucune |

### Plusieurs préfixes

Un `.with_subprocess(...)` par préfixe, chacun avec son propre processus :

```rust
RuniqueApp::builder(config)
    .with_subprocess("/api", |ts| ts)
    .with_subprocess("/jobs", |ts| ts.program("bun").entry("jobs/main.ts"))
```

### Exécutable compilé

```rust
.with_subprocess("/api", |ts| ts.executable("./bin/api"))
```

### Configuration dans un module séparé

La closure peut être une fonction, ce qui garde `main.rs` court :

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

## Ce que fait `build()`

1. **Vérifie le préfixe.** `api`, `/api` et `/api/` donnent `/api`. Refusés : `/` seul, un segment vide, `.` ou `..`, tout caractère autre que lettres, chiffres, `-`, `_`, `.` et `~` (donc pas de motif de route `{id}` ou `*rest`), un préfixe qui en contient un autre ou y est contenu (`/api` et `/api/v2`), ou qui chevauche l'URL des fichiers statiques, celle des médias ou l'admin. `/staticky` est accepté à côté de `/static`.
2. **Vérifie les réglages.** Programme vide, entrée vide, octet nul dans le programme, l'entrée ou un argument ; `timeout` ou `ready_timeout` à zéro ; nom de variable vide ou contenant `=` ; variable `RUNIQUE_SUBPROCESS_SECRET` ou `RUNIQUE_SUBPROCESS_PORT` passée par `.env(...)` (Runique les pose lui-même) ; `.accept_header(...)` avec un nom invalide ou réservé (`X-Runique-*`, `X-Forwarded-*`, `Remote-User`…) : erreur de build.
3. **Choisit un port libre** de la machine et le donne au processus (`RUNIQUE_SUBPROCESS_PORT`) : aucun port à fixer, aucune collision.
4. **Lance le processus**, depuis le dossier où l'application est démarrée. Programme introuvable : erreur de build.
5. **Attend qu'il écoute** (`ready_timeout`), et que ce soit bien lui, ou l'un de ses descendants, qui écoute là où vont les connexions : un autre programme qui tiendrait le port ne compte pas. Pas d'écoute à temps, ou processus qui s'arrête et épuise ses relances avant : erreur de build, Runique ne démarre pas.
6. **Monte `/api` et `/api/{*path}`** avant les middlewares, qui s'appliquent donc tous.

Toutes ces erreurs arrivent au `build()`, avant que le serveur n'accepte une requête.

---

## Ce que le processus reçoit

| Variable ou en-tête | Contenu |
| --- | --- |
| `RUNIQUE_SUBPROCESS_PORT` (env) | Port d'écoute, choisi par Runique |
| `RUNIQUE_SUBPROCESS_SECRET` (env) | Secret tiré au démarrage |
| `X-Runique-Subprocess-Secret` | Le même secret, sur chaque requête relayée |
| `X-Runique-User-Id` | Id de l'utilisateur connecté (absent pour un visiteur) |
| `X-Runique-Username` | Son nom, encodé façon URL : `decodeURIComponent` |
| `X-Runique-Rank` | `lambda`, `admin`, `dirigeant` ou `superuser` |
| `X-Forwarded-For` | Adresse du visiteur, établie par Runique |

### Environnement

L'environnement du processus est **reconstruit de zéro** : il n'hérite que de ce dont le système a besoin pour lancer un programme, plus les variables passées par `.env(...)`, plus le port et le secret.

| Système | Variables héritées |
| --- | --- |
| Linux | `PATH`, `LANG`, `LC_ALL`, `LC_CTYPE`, `TMPDIR` |
| Windows | `PATH`, `SYSTEMROOT`, `WINDIR`, `TEMP`, `TMP`, `PATHEXT`, `COMSPEC` |

`SECRET_KEY`, `DATABASE_URL` et toute autre variable du `.env` ne lui parviennent **que** si vous la passez explicitement avec `.env(...)`.

### Ce qui est retiré ou remplacé

- **En-têtes du client** : seuls les en-têtes standard passent (`Accept`, `Accept-Language`, `Authorization`, `Content-Type`, `If-*`, `Range`, `Origin`, `Referer`, `User-Agent`, `Sec-Fetch-*`, `Sec-CH-*`…), avec `X-CSRF-Token` et ceux déclarés par `.accept_header(...)`. Tous les autres sont supprimés, et leur nom est écrit dans les logs au niveau `DEBUG`.
- **Identité et adresse** : `X-Runique-*` et `X-Forwarded-For` ne viennent que de Runique. Ils ne peuvent pas être déclarés, pas plus que les en-têtes qu'un proxy écrit (`X-Forwarded-*`, `X-Real-IP`, `Remote-User`, `X-Original-URL`, `X-HTTP-Method-Override`…).
- **Un en-tête déclaré reste écrit par le client** : il peut porter une version ou une clé que le processus vérifie, jamais dire qui est l'utilisateur. Pour cela, lire `X-Runique-User-Id`.
- **Cookie de session** : le cookie de session de Runique n'est jamais transmis ; les autres cookies le sont.
- **En-têtes de connexion** (hop-by-hop, et ceux que nomme `Connection`) : supprimés dans les deux sens.

### Ce que la réponse ne peut pas faire

- Remplacer le cookie de session : un `Set-Cookie` qui le viserait est supprimé, les autres sont gardés.
- Poser des en-têtes CORS (`Access-Control-*`) ou `X-CSRF-Token` : seul Runique en décide, ils sont supprimés de la réponse.
- Renvoyer un en-tête `X-Runique-*` : il est supprimé, le secret n'atteint jamais le client par ce chemin.

---

## CSRF

Le processus n'a **pas** à vérifier le CSRF : une écriture (tout sauf `GET`/`HEAD`) n'atteint le processus qu'avec un en-tête `X-CSRF-Token` déjà vérifié par le middleware CSRF. Le repli par champ de formulaire `csrf_token`, accepté ailleurs dans Runique, est fermé ici : rien derrière Runique ne vérifierait ce champ. Un formulaire sans en-tête reçoit donc 403.

Les chemins déclarés dans `csrf_exempt` passent sans vérification. Si le middleware CSRF est absent, les écritures sont refusées (échec fermé).

Un visiteur sans session n'en reçoit une, avec son jeton, que lorsque le jeton lui est remis : par une page HTML servie par le processus (réponse `text/html` réussie, hors `csrf_exempt`), par une page Runique avec formulaire, ou par une route du projet qui appelle `masked()` sur le jeton. Une réponse JSON ou un fichier relayés n'ouvrent pas de session. Une fois la session ouverte, chaque réponse relayée porte l'en-tête `x-csrf-token`.

Côté client, récupérer le jeton depuis l'en-tête `x-csrf-token` de la page, ou d'une réponse `GET` suivante, puis le renvoyer :

```ts
await fetch('/api/items', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json', 'X-CSRF-Token': token },
  body: JSON.stringify({ a: 1 }),
});
```

---

## WebSockets

Refusés par défaut : le processus reçoit alors un `GET` ordinaire. `.websockets()` les relaie, avec les mêmes en-têtes d'identité que les autres requêtes.

Ni le CSRF ni le CORS ne couvrent un WebSocket : n'importe quel site peut en ouvrir un avec les cookies du visiteur. Le processus doit vérifier l'en-tête `Origin`, transmis tel quel, avant d'accepter.

---

## Codes de réponse du relais

| Code | Cause |
| --- | --- |
| 403 | Écriture sans `X-CSRF-Token` vérifié |
| 413 | Corps plus grand que la limite de Runique (`max_body_mb`), déclaré ou coupé en route |
| 502 | Processus injoignable (arrêté, ou port tenu par un autre programme) |
| 503 | Processus en cours de (re)démarrage, ou déclaré hors service |
| 504 | Pas de réponse avant `timeout` |

---

## Pendant que l'application tourne

### Plantage

Un processus qui s'arrête est relancé après 1 s, puis 2 s, puis 4 s…, chaque fois sur un **nouveau port** : le port libéré a pu être pris par un autre programme de la machine. Entre deux lancements, et tant que le nouveau processus n'écoute pas, le préfixe répond 503. Après `max_restarts` relances ratées de suite, il est déclaré hors service : le préfixe répond 503, le reste du site continue. Le compte repart de zéro si le processus a tenu 30 s, pour qu'un plantage occasionnel ne finisse pas par tout couper.

Chaque connexion vers le processus est vérifiée à l'ouverture : si elle n'atteint pas le processus lancé par Runique (ou un descendant), elle est fermée avant le premier octet (ni requête ni secret ne part), et Runique répond 502.

Journaux (ils suivent la langue configurée ; ici en français) :

| Événement | Message |
| --- | --- |
| Processus arrêté | `subprocess : le processus amont s'est arrêté` |
| Relance | `subprocess : relance du processus amont (1/3) dans 1s` |
| Hors service | `subprocess : processus amont arrêté définitivement, ses routes répondent 503` |
| Tué à l'arrêt | `subprocess : le processus amont ne s'est pas arrêté en 5s, il a été tué` |
| Port tenu par un autre programme | `subprocess : le port est tenu par un processus que Runique n'a pas lancé, connexion refusée` |

Un processus vivant mais bloqué (qui n'écoute plus et ne quitte pas) n'est pas détecté : ses requêtes reçoivent 504, sans relance.

### Lanceurs (`npx`, `npm run`)

Le processus et tous ceux qu'il lance sont tenus ensemble (groupe de processus sous Linux, job sous Windows) : un lanceur comme `npx` ou `npm run` ne laisse pas de serveur orphelin derrière lui.

```rust
.with_subprocess("/api", |ts| ts.executable("npm").arg("run").arg("start"))
```

Utiliser `.executable(...)` et non `.program(...)` : avec `.program(...)`, le fichier d'entrée (`server/main.ts` par défaut) est toujours ajouté après les arguments, ce qui donnerait `npm run start server/main.ts`.

### Arrêt

À l'arrêt de Runique (Ctrl+C ou SIGTERM), dans cet ordre :

1. Runique cesse d'accepter des connexions et termine les requêtes en cours, y compris celles relayées au processus ;
2. il ferme le stdin du processus (signal « arrête-toi ») ;
3. il laisse `shutdown_timeout` au processus pour quitter ;
4. passé ce délai, il tue le processus et ses descendants, et le journalise.

Le processus est lancé dans un groupe distinct de celui de Runique : le Ctrl+C du terminal ne lui parvient pas directement, il ne s'arrête donc pas avant que Runique ait fini les requêtes qu'il lui relaie.

Si Runique est tué de force (`kill -9`, plantage, gestionnaire de tâches), le processus et ses descendants sont tués : sous Linux par un processus « gardien » qui mène leur groupe et le tue quand Runique disparaît, sous Windows par le job qui les contient, fermé avec Runique.

---

## Vérifier à la main

```sh
cargo run
```

Dans un autre terminal (sous Windows, `curl.exe` est fourni avec le système) :

```sh
# Relayé : une réponse JSON, sans session ni jeton
curl -s -D - "http://127.0.0.1:3000/api/x?y=1"
#    → 200, {"path":"/api/x?y=1",...}

# Une page avec formulaire (page Runique, ou page HTML servie par le processus) ouvre la session
curl -s -c jar.txt -o /dev/null -D - "http://127.0.0.1:3000/<page avec formulaire>"
#    → 200, set-cookie: id=..., en-tête x-csrf-token: <jeton>

# Formulaire sans jeton : refusé par Runique
curl -s -o /dev/null -w "%{http_code}\n" -b jar.txt -X POST -d "a=1" http://127.0.0.1:3000/api/items
#    → 403

# JSON avec le jeton : relayé
curl -s -b jar.txt -X POST -H "Content-Type: application/json" \
     -H "X-CSRF-Token: <jeton>" -d '{"a":1}' http://127.0.0.1:3000/api/items
#    → {"path":"/api/items","method":"POST","user":null}
```

---

## Voir aussi

| Section | Description |
| --- | --- |
| [Builder](/docs/fr/configuration/builder) | Configuration programmatique |
| [CSRF](/docs/fr/middleware/csrf) | Jeton, en-tête `X-CSRF-Token`, `csrf_exempt` |
| [Proxys de confiance](/docs/fr/middleware/trusted-proxies) | Adresse du visiteur (`X-Forwarded-For`) |

## Retour au sommaire

- [Configuration](/docs/fr/configuration)
