# Préversion

## Lire cette page

Préversion **4.1.0**, comparée à la dernière version publiée, **4.0.0**.

À la publication, ces changements passent dans la documentation et le journal des modifications, et cette page repart de zéro.

Cette page est publiée sur runique.io au déploiement du site, qui ne suit pas forcément chaque modification du dépôt. Il peut donc y avoir un écart entre ce qu'affiche runique.io et le dépôt : en cas de doute, le dépôt fait foi.

La préversion n'étant pas publiée, toutes les commandes et lignes d'installation de cette page pointent sur le dépôt GitHub.

## Essayer la préversion

Les trois lignes viennent du dépôt git, branche `main`.

La commande `runique`, qui génère et applique les migrations :

```bash
cargo install --git https://github.com/seb-alliot/runique --branch main runique-cli
```

Le framework, dans le `Cargo.toml` du projet. Mettre votre moteur (`postgres`, `mysql` ou `sqlite`) et vos options dans `features` :

```toml
runique = { git = "https://github.com/seb-alliot/runique", branch = "main", features = ["postgres"] }
```

Le framework et les migrations du framework, dans `migration/Cargo.toml`. Le `lib.rs` généré appelle `runique-cli` :

```toml
runique = { git = "https://github.com/seb-alliot/runique", branch = "main" }
runique-cli = { git = "https://github.com/seb-alliot/runique", branch = "main" }
```

`branch = "main"` suit chaque poussée sur le dépôt. Pour figer un état, remplacer `branch = "main"` par `rev = "<commit>"`.

## Mots de passe et connexion

### `PasswordHasher::is_hash` est obligatoire

**Statut :** Stable

**Avant**

Le trait d'un algorithme personnel (`Manual::Custom`) demandait `hash` et `verify`.

**Après**

Il demande aussi `is_hash(&self, value: &str) -> bool`, qui dit si une valeur est un hash de cet algorithme. Une valeur posée par le code (`add_value`) qu'il reconnaît est enregistrée telle quelle ; un mot de passe tapé est toujours haché. `dummy_hash()` s'ajoute avec une version par défaut.

**Migrer :** implémenter `is_hash` sur votre hacheur, sans jamais répondre `true` pour un mot de passe en clair.

### Un mot de passe vide est toujours refusé

**Statut :** Stable

**Avant**

`AutoConfig::allow_empty` devait autoriser un mot de passe vide dans `PasswordService::hash()` et `auto_process()`, mais Argon2, bcrypt et scrypt refusaient `hash("")` quand même.

**Après**

`allow_empty` est supprimé. `hash("")` et `auto_process` sur un champ vide sont refusés dans tous les modes, hacheur personnel compris. Les formulaires ne changent pas : un champ mot de passe vide n'est jamais haché, et un formulaire d'édition laissé vide garde le hash enregistré.

**Migrer :** retirer `allow_empty` de votre `AutoConfig`.

## Configuration et démarrage

### Connexion à la base : `DATABASE_URL`, puis les clés `DB_*`

**Statut :** Stable

**Avant**

Une `DATABASE_URL` qui ne répondait pas bloquait le démarrage. Des clés `DB_*` sans `DB_ENGINE` étaient ignorées au profit de SQLite.

**Après**

L'application, `makemigrations` et `migration up | down | status` lisent `DATABASE_URL` en premier, puis les clés séparées :

- une `DATABASE_URL` complète qui ne répond pas laisse la place aux clés, avec un avertissement ;
- une `DATABASE_URL` incomplète cède la place aux clés si elles suffisent, sinon le démarrage est refusé, sans retomber sur SQLite ;
- des clés sans `DB_ENGINE` sont une erreur ;
- une clé vide (`DB_USER=`) compte comme absente ;
- l'utilisateur et le mot de passe des clés sont encodés par Runique : un mot de passe avec `@`, `/`, `:` ou `#` s'écrit tel quel dans `DB_PASSWORD`.

**Migrer :** retirer l'encodage fait à la main dans `DB_PASSWORD` ; ajouter `DB_ENGINE` à des clés qui n'en avaient pas ; vérifier qu'un `DB_ENGINE=sqlite` laissé à côté d'une adresse de serveur est voulu, car il servira si le serveur ne répond plus.

### Pool de connexions plus petit par défaut

**Statut :** Stable

**Avant**

Sans réglage, le pool gardait 20 connexions, en ouvrait jusqu'à 100 et attendait 500 ms pour en obtenir une.

**Après**

Les valeurs par défaut sont 2 (`DB_MIN_CONNECTIONS`), 10 (`DB_MAX_CONNECTIONS`) et 5000 ms (`DB_ACQUIRE_TIMEOUT`).

**Migrer :** un site à fort trafic qui comptait sur les anciennes valeurs écrit `DB_MIN_CONNECTIONS=20` et `DB_MAX_CONNECTIONS=100` dans son `.env`.

### MariaDB retiré

**Statut :** Stable

**Avant**

Une feature `mariadb` et la valeur `mariadb` de `DB_ENGINE` existaient, mais SeaORM refuse une adresse `mariadb://` : MariaDB n'a jamais vraiment fonctionné.

**Après**

La feature `mariadb`, `DatabaseEngine::MariaDB` et les valeurs `mariadb` de `DB_ENGINE` et de `DATABASE_URL` sont retirées.

**Migrer :** passer à la feature `mysql`, avec `DB_ENGINE=mysql` et une adresse `mysql://`.

### Le mailer se configure dans le `.env` seulement

**Statut :** Stable

**Avant**

```rust
builder::new(config)
    .with_mailer_from_env()
```

**Après**

`with_mailer()` et `with_mailer_from_env()` sont supprimés. Le mailer lit le `.env` (`EMAIL_BACKEND`, `SMTP_HOST`, `SMTP_USER`, `SMTP_PASS`…) au premier envoi ; s'il manque une variable requise, il est absent. Un mailer absent n'empêche plus de démarrer, sauf en production quand `with_password_reset` est déclaré.

**Migrer :** retirer `.with_mailer_from_env()` ; un projet qui passait un `MailerConfig` à `.with_mailer(…)` met ses valeurs dans le `.env`.

### Des logs qui n'écrivaient rien écrivent

**Statut :** En cours

**Avant**

Ces réglages étaient acceptés, sans effet : `middleware(|m| m.csp(…).cors(…))`, `templates(|t| t.load(…).render(…))` et `DB_LOGGING=true`.

**Après**

- `middleware.csp` : la politique appliquée, au démarrage ;
- `middleware.cors` : les origines autorisées au démarrage, puis chaque origine refusée ;
- `templates.load` : le nombre de templates chargés ;
- `templates.render` : **une ligne par page rendue**, avec sa durée. Un template qui échoue est toujours écrit, en `ERROR`, sans rien régler ;
- `DB_LOGGING=true` : chaque requête SQL, sans ses valeurs, au niveau `DEBUG`.

**Migrer :** retirer `templates(|t| t.render(…))` s'il n'était là que pour les erreurs, et `DB_LOGGING=true` du `.env` s'il y était resté.

### Les lignes de log de Runique ont une cible par thème

**Statut :** En cours

**Avant**

La cible d'une ligne était le module qui l'écrivait : `RUST_LOG=runique::admin=debug`.

**Après**

La cible est `runique::log::<thème>` : `admin`, `auth`, `builder`, `db`, `errors`, `forms`, `mailer`, `middleware`, `session`, `subprocess` ou `templates`. Le fichier et la ligne du code qui l'a demandée sont dans le champ `at`.

**Migrer :** dans `RUST_LOG`, remplacer le module par le thème : `RUST_LOG=runique::log::admin=debug`. Un filtre sur `runique` seul ne change pas.

### `RUNIQUE_ENV=dev` n'affiche plus les lignes `debug` des bibliothèques

**Statut :** En cours

**Avant**

Sans `RUST_LOG`, `RUNIQUE_ENV=dev` affichait toutes les lignes `debug`, même avec `DEBUG=false` : celles des bibliothèques, celles du projet, et le contenu des textes riches lus par `html5ever`.

**Après**

| `.env` | Niveau général |
|---|---|
| `DEBUG=true` | `debug` |
| `RUNIQUE_ENV=dev` et `DEBUG=false` | `info` |
| production et `DEBUG=false` | `warn` |

En dev, un canal réglé sur `DEBUG` dans `with_log` et les requêtes de `DB_LOGGING=true` s'affichent toujours. Sur la console, une requête porte l'étiquette `SQL` à la place de `DEBUG`.

Trois lignes ne sortent plus qu'avec `DEBUG=true`, ou avec leur canal réglé à la main :

- la durée d'un span à sa fermeture (`close time.busy=…`), ceux du projet compris : `errors.request` ;
- une colonne sans champ dédié, affichée en champ texte : `forms.field` ;
- les en-têtes non transmis au processus externe : `subprocess.headers`, un nouveau canal.

**Migrer :** pour revoir les `debug!` du projet en dev, mettre `DEBUG=true`, ou `RUST_LOG=info,mon_projet=debug` pour eux seuls.

### Les fichiers de logs ont un format

**Statut :** En cours

**Avant**

`LogOutput::file` écrivait du JSON pour un fichier `.json` et du texte brut pour tout autre. Avec la console avant lui, un fichier texte contenait les codes couleur de la console autour des champs d'une requête.

**Après**

`LogFormat` nomme les trois formats : `Text`, `Json` et `Markdown`. L'extension en choisit un (`.json`, `.md` ou `.markdown`, texte pour le reste), et `.format(LogFormat::Text)` en impose un autre quel que soit le nom. Un fichier texte ne contient plus aucun code couleur.

**Migrer :** un `LogOutput::File { path, rotation }` écrit à la main a maintenant un troisième champ, `format`. Rien à faire avec `LogOutput::file(…)`, sauf pour un fichier `.md`, désormais écrit en Markdown.

### Aucun proxy n'est cru par défaut

**Statut :** Stable

**Avant**

Sans `with_trusted_proxies`, Runique croyait le `X-Forwarded-For` d'un proxy de la machine ou d'un réseau privé (sauf avec ACME). Dans la closure, les réseaux privés étaient déjà dans la liste : `t.proxy("203.0.113.5")` s'y ajoutait.

**Après**

Sans réglage, aucun proxy n'est cru : l'IP du client est celle de la connexion. La closure part d'une liste vide.

**Migrer :** si l'application tourne derrière un proxy (nginx, Docker, Kubernetes), le déclarer :

```rust
.middleware(|m| m.with_trusted_proxies(|t| t.private_networks()))
```

Une closure qui n'avait que `.proxy(…)` ou `.cidr(…)` ajoute `.private_networks()` si elle comptait dessus. Sans cela, `ClientIp` est l'adresse du proxy, et tous les visiteurs partagent la même limite de débit. `TrustedProxies::default_for_edge` est supprimée.

### La configuration du serveur est rangée par thème

**Statut :** Stable

**Avant**

Les réglages du serveur étaient répartis entre `config.server`, `config.security`, `config.middleware`, `config.static_files` et `engine.features`, parfois en double.

**Après**

Tout est dans `config.server`, un thème par champ : `listen`, `domains`, `session`, `csrf`, `headers`, `tls`, `security`, `request_size`, `delivery`. Les méthodes du builder et les variables du `.env` gardent leurs noms et leurs effets. `MiddlewareConfig`, `config.middleware`, `config.security` et `engine.features` n'existent plus. `SecurityConfig` désigne maintenant le thème `security` (clé secrète, champ anti-robot).

| Avant | Après |
| --- | --- |
| `config.server.ip_server`, `.port`, `.public_url` | `config.server.listen.ip_address`, `.port`, `.public_url` |
| `config.server.domain_server` | `config.server.listen.address()` |
| `config.server.secret_key` | `config.server.security.secret_key` |
| `config.security.enforce_https` | `config.server.tls.redirect_to_https` |
| `config.security.acme_enabled`, `acme_domain`, `acme_email`, `acme_certs_dir` | `config.server.tls.certificate.automatic`, `.domain`, `.contact_email`, `.folder` |
| `config.security.hsts_max_age`, `hsts_include_subdomains`, `hsts_preload` | `config.server.tls.strict_transport.max_age_seconds`, `.include_subdomains`, `.preload` |
| `config.static_files.max_upload_mb`, `max_text_field_kb`, `max_body_mb` | `config.server.request_size.uploaded_file_mb`, `.text_field_kb`, `.whole_request_mb` |
| `engine.features.exclusive_login` | `engine.config.server.session.one_device_at_a_time` |
| `engine.features.enable_cache`, `enable_debug_errors` | `engine.config.server.delivery.lets_browser_cache(dev)`, `.error_pages` |
| `engine.features.enable_host_validation` | `engine.security.hosts.enabled` |

`MiddlewareStaging::new` prend un `ServerConfig`, et `MiddlewareStaging::server()` remplace `features()`, `allowed_hosts()` et `session_duration()`.

**Migrer :** seulement si votre code lit ou écrit ces champs, ou écrit un `RuniqueEngine { … }` à la main : retirer alors `features`.

### Des sous-domaines qui partagent la session

**Statut :** Stable

**Avant**

Chaque hôte avait sa session. Un formulaire envoyé d'un sous-domaine à un autre était refusé.

**Après**

Rien ne change par défaut. Un site réparti sur plusieurs hôtes donne leur liste, domaine parent compris :

```rust
.middleware(|m| m.share_session_between(vec!["example.com", "app.example.com"]))
```

Un visiteur connecté sur l'un l'est sur les autres. Leurs formulaires sont acceptés entre eux, avec le jeton CSRF toujours vérifié, et CORS leur répond avec les cookies. `with_allowed_hosts` les accepte sans les répéter.

- Le navigateur envoie le cookie à tous les sous-domaines du domaine parent, même absents de la liste : aucun ne doit être confié à quelqu'un d'autre.
- Les visiteurs déjà connectés se reconnectent une fois : le cookie partagé porte un autre nom.
- Une page qui appelle un autre hôte doit l'autoriser dans sa CSP (`connect-src`, `form-action`), avec `with_csp`.
- Avec `RUNIQUE_ENV=dev`, chaque hôte garde sa session.
- Le démarrage est refusé si aucun hôte de la liste n'est le parent des autres.

**Migrer :** rien.

### La session gardée quand on arrive d'un autre site

**Statut :** Stable

**Avant**

Le cookie de session était toujours en `SameSite=Strict`. Un visiteur connecté qui suivait un lien depuis un autre site, ou revenait d'une page de connexion ou de paiement externe, arrivait déconnecté.

**Après**

Rien ne change par défaut. Un site qui connecte ses membres par un service externe (Discord, Google) demande un cookie en `SameSite=Lax` :

```rust
.middleware(|m| m.with_session_from_links(true))
```

- Les liens des autres sites portent alors la session. Leurs formulaires et leurs appels ne la portent toujours pas, et le jeton CSRF reste vérifié.
- Une route `GET` ne doit rien modifier : n'importe quel site peut y mener un visiteur connecté.

**Migrer :** rien.

### La limite des formulaires sans fichier se règle

**Statut :** Stable

**Avant**

Un formulaire sans fichier, ou un JSON lu par `Request`, était limité à 2 Mio sans réglage possible.

**Après**

`RUNIQUE_MAX_FORM_KB` fixe cette limite, en Kio. Sans elle, 2048, comme avant. Ce corps est lu en mémoire : une limite haute multiplie la mémoire qu'un envoi peut prendre.

**Migrer :** rien.

### Les grandes pages de Linux se refusent

**Statut :** Stable

**Avant**

Quand `/sys/kernel/mm/transparent_hugepage/enabled` vaut `always`, Linux regroupe la mémoire en pages de 2 Mio et regonfle le processus après le démarrage, même sans visiteur.

**Après**

`RUNIQUE_DISABLE_HUGE_PAGES=true` les refuse pour l'application et pour les programmes qu'elle lance ensuite. Sans cette clé, le système décide, comme avant. Hors de Linux, elle est sans effet.

Mesuré sur un gros site après le même test de charge : 237 Mo au lieu de 325, pour un débit de 0 à 6 % plus bas selon la page.

Pour vérifier : `THP_enabled` vaut 0 dans `/proc/<pid>/status`.

**Migrer :** rien.

### Un `PORT` réservé au système est refusé

**Statut :** Stable

**Avant**

`PORT` acceptait toute valeur de 0 à 65535. Quand l'ouverture du port échouait, le terminal avait déjà annoncé un serveur opérationnel.

**Après**

`.build()` refuse un port réservé au système :

- Linux et macOS : 0 à 1023, sauf 80 et 443 ;
- Windows : 0 et les ports de ses propres services, dont 135, 139, 445, 3389, 5985 et 5986.

Avec `ACME_ENABLED=true` et la feature `acme`, `PORT` n'est pas contrôlé : le serveur écoute sur 80 et 443. Un port déjà pris donne une erreur qui cite l'adresse, `PORT` et `IP_SERVER`, et l'annonce de démarrage ne s'affiche qu'une fois le port ouvert.

**Migrer :** un projet qui écoute sur un port refusé en choisit un autre dans son `.env`, par exemple `PORT=3000`.

### Deux middlewares sur un même emplacement

**Statut :** Stable

**Avant**

Le démarrage s'arrêtait sur un `panic!`.

**Après**

`build()` renvoie une `BuildError`, avec le même message, comme les autres erreurs de configuration.

**Migrer :** rien, sauf un code qui attrapait ce `panic!`.

### Processus externe : `with_subprocess` et la feature `subprocess`

**Statut :** En cours

**Avant**

Runique ne lançait pas d'autre programme : une API Node se démarrait et se sécurisait à part.

**Après**

```toml
runique = { git = "https://github.com/seb-alliot/runique", branch = "main", features = ["postgres", "subprocess"] }
```

```rust
RuniqueApp::builder(config)
    .with_subprocess("/api", |ts| ts)   // node server/main.ts
```

Runique lance le processus, lui transmet les requêtes du préfixe après ses propres middlewares (CSRF, sessions, en-têtes), le relance s'il s'arrête et l'arrête avec l'application. Pour un programme dans un autre langage, `runique::subprocess::Upstream` fait le même relais depuis une route. Linux et Windows seulement.

Du client, le programme ne reçoit que les en-têtes standard et ceux que le projet déclare : `ts.accept_header("X-Api-Version")`. Les autres sont supprimés.

**Migrer :** rien à changer, la feature est désactivée par défaut. Si vous l'utilisez déjà, déclarer les en-têtes propres à vos clients (`X-Api-Key`, `X-Requested-With`…). Voir [Processus externe](/docs/fr/configuration/subprocess).

### Une bibliothèque Tera s'ajoute par `with_tera`

**Statut :** En cours

**Avant**

Les filtres, fonctions et composants Tera d'une crate externe ne pouvaient pas être ajoutés : Tera refusait au démarrage un template du projet qui les appelait.

**Après**

```rust
.with_tera(shop_components::register)
```

`register` est une `fn(&mut Tera) -> TeraResult<()>`. Runique l'appelle avant de charger les templates du projet, et à chaque rendu en développement. Le démarrage est refusé si elle échoue, ou si un de ses composants porte le nom d'un autre. La méthode peut être appelée plusieurs fois.

Les templates de la bibliothèque sont chargés tels quels : les balises de Runique (`{% static %}`, `{% csp %}`…) n'y sont pas réécrites.

**Migrer :** rien à faire.

### La CSP se déclare par posture

**Statut :** En cours

**Avant**

```rust
.with_csp(|c| c.policy(SecurityPolicy::strict()))
```

Une `SecurityPolicy` était passée en entier ; ajuster une directive imposait de reconstruire toute la structure.

**Après**

Une posture est choisie — `strict` (le défaut du framework), `permissive` ou `none` — et en déclarer deux ne compile pas. Dans la closure, des éléments par thème ajustent le préréglage une directive à la fois :

```rust
.with_csp(|c| c.strict(|t| t
    .images(|i| i.data(true))
    .connections(|x| x.from("https://api.example.com"))
    .upgrade_insecure(true)
))
```

Les thèmes sont `scripts`, `styles`, `images`, `fonts`, `media`, `connections`, `forms`, `objects`, `workers`, `manifest` et `framing`, plus `upgrade_insecure` et `report_only`. Les scripts et styles en ligne ne sont pas des éléments : un nonce est toujours émis, et un nonce fait ignorer `'unsafe-inline'` au navigateur.

Un élément posé aux deux valeurs opposées dans la même posture, même en deux appels, est refusé au démarrage par un `BuildError`. Une directive sans repli sur `default-src` (`base-uri`, `form-action`, `frame-ancestors`) est ramenée à `'none'` quand un élément la vide, pour ne jamais perdre sa protection en silence.

Un projet qui n'appelle jamais `.with_csp()` reçoit la posture stricte.

**Migrer :** remplacer `c.policy(SecurityPolicy::strict())` par `c.strict(|t| t)` et `c.policy(SecurityPolicy::permissive())` par `c.permissive(|t| t)`. Le code qui bâtissait une `SecurityPolicy` à la main déplace chaque directive vers son élément, ou vers `.from("…")` pour un hôte nommé.

### En-têtes `Cross-Origin-*` réglables, `X-XSS-Protection` retiré

**Statut :** Stable

**Avant**

Chaque page partait avec `Cross-Origin-Embedder-Policy: require-corp`, `Cross-Origin-Opener-Policy: same-origin`, `Cross-Origin-Resource-Policy: same-origin` et `X-XSS-Protection: 1; mode=block`, sans réglage. `require-corp` bloquait les images, scripts et polices d'un autre site qui ne l'autorisait pas, même permis par la CSP.

**Après**

| En-tête | Méthode | Par défaut |
| --- | --- | --- |
| `Cross-Origin-Embedder-Policy` | `with_embedder_policy` | `EmbedderPolicy::Off`, pas envoyé |
| `Cross-Origin-Opener-Policy` | `with_opener_policy` | `OpenerPolicy::SameOrigin` |
| `Cross-Origin-Resource-Policy` | `with_resource_policy` | `ResourcePolicy::SameOrigin` |

```rust
.middleware(|m| m.with_opener_policy(OpenerPolicy::SameOriginAllowPopups))
```

`SameOriginAllowPopups` garde le lien avec une fenêtre de connexion ou de paiement ouverte par la page. `Off` retire l'en-tête. `X-XSS-Protection` n'est plus envoyé.

**Migrer :** une page qui emploie `SharedArrayBuffer` a besoin de `with_embedder_policy(EmbedderPolicy::RequireCorp)`. Sinon, rien.

## Migrations et commande `runique`

### La commande est dans sa propre crate, `runique-cli`

**Statut :** Stable

**Avant**

```bash
cargo install runique --features postgres --locked
```

La commande décidait du type de clé primaire d'après ses propres features.

**Après**

```bash
cargo install --git https://github.com/seb-alliot/runique --branch main runique-cli
```

La commande s'appelle toujours `runique` et ses sous-commandes ne changent pas. Elle embarque les trois moteurs et lit le type de clé dans le `Cargo.toml` de chaque projet. Le crate `migration` d'un projet dépend de `runique-cli`, qui contient les fonctions que les migrations générées appellent. `runique::cli`, `runique::new_project` et `runique::auth::create_superuser` passent dans `runique-cli` ; `runique::migration` disparaît, et la description des modèles devient `runique::schema`.

**Migrer :** réinstaller la commande depuis le dépôt, et ajouter `runique-cli` au `Cargo.toml` de `migration/`, avec les lignes de [Essayer la préversion](#essayer-la-preversion). Une application qui n'emploie que `model!{}`, le prelude et ses migrations générées n'a rien d'autre à changer.

### `makemigrations` a besoin de la base, et la compare au projet

**Statut :** Stable

**Avant**

`makemigrations` travaillait sans se connecter.

**Après**

La commande :

- se connecte d'abord, et s'arrête si la base ne répond pas, sans rien lire ni écrire ;
- vérifie que le moteur du `.env` fait partie des features de `runique` dans le `Cargo.toml`, comme `migration up`, `down`, `status` et `create-superuser` ;
- refuse une base dont une migration appliquée n'est pas dans `lib.rs` (base d'un autre projet, ou fichier supprimé).

Elle n'écrit toujours rien en base : seul `runique migration up` applique.

**Migrer :** un script ou une tâche de CI qui lançait `makemigrations` sans base doit en fournir une.

### `makemigrations` n'écrit plus le crate de migrations

**Statut :** Stable

**Avant**

Un projet sans dossier `migration/` le recevait à son premier `makemigrations`.

**Après**

Seul `runique new` crée ce crate. `makemigrations` refuse un projet qui ne l'a pas, comme `migration up`, `down` et `status`.

**Migrer :** un projet monté à la main crée son crate `migration/`.

### Les snapshots sont écrits par `migration up`

**Statut :** Stable

**Avant**

`makemigrations` écrivait le snapshot des tables en même temps que la migration. Relancé avant application, il ajoutait une migration de plus.

**Après**

- un snapshot est l'état d'une table appliquée, écrit par `migration up` seulement, après avoir relu les modèles (`--entities`) ;
- relancé avant application, `makemigrations` recalcule et remplace les migrations en attente : une table créée puis modifiée donne une seule création ;
- une migration en attente porte un tag, retiré par `migration up` ; une migration appliquée n'est jamais remplacée ;
- les snapshots des tables ont leur dossier, `snapshots/tables/` ; ceux des enums sont dans `snapshots/enums/`.

**Migrer :** ne pas retoucher une migration en attente à la main, elle serait remplacée au lancement suivant ; ne pas modifier un modèle entre `makemigrations` et `migration up`. Un projet déjà migré n'a rien à faire : le prochain `migration up` déplace les snapshots dans `snapshots/tables/`. Un outil qui lisait `migration/src/snapshots/<table>.rs` lit `migration/src/snapshots/tables/<table>.rs`.

### Refus avant écriture

**Statut :** Stable

**Avant**

Plusieurs cas étaient écrits, puis refusés au moment de `migration up`, ou passaient sans rien dire.

**Après**

`makemigrations` s'arrête sans rien écrire, en nommant la cause, quand :

- deux migrations de `lib.rs` partent du même point pour la même table (écrites en parallèle) ;
- un snapshot est illisible, ou nommé autrement que la table qu'il décrit ;
- deux tables, ou deux colonnes d'une table, viennent de la même par `changed_from` ;
- un champ long (`textarea`, `richtext`) ou JSON est `unique` ou indexé sous MySQL, un champ `json` sous PostgreSQL ;
- deux modèles déclarent un enum du même nom ;
- une valeur d'enum qu'une colonne emploie est retirée sans `changed_from`.

**Migrer :** rien, sauf corriger ce que la commande signale. Un fichier `.rs` rangé à la main dans `snapshots/` qui n'est pas un snapshot doit en sortir.

### Le type d'une colonne est migré, et SQLite redéfinit ses colonnes

**Statut :** Stable

**Avant**

Un changement de type n'écrivait qu'un commentaire, « Manual migration required ». Sous SQLite, une colonne rendue obligatoire, facultative ou unique, ou dont la longueur ou le défaut changeait, restait telle quelle dans la base.

**Après**

La migration est écrite, `up` et `down` :

- PostgreSQL convertit les valeurs et MySQL redéfinit la colonne ; une valeur impossible à convertir arrête `migration up` ;
- SQLite reconstruit la table avec ses lignes, ses index et ses clés, et garde telle quelle une valeur qu'il ne peut pas convertir ; seule exception, une valeur qui n'est pas un uuid, dans une colonne qui devient `uuid`, arrête `migration up`.

Une colonne qui entre dans un enum, ou en sort, suit le même chemin : elle garde son `NOT NULL` et son défaut, que MySQL perdait.

Retirer `unique` d'un champ retire aussi la contrainte sous PostgreSQL et MySQL, où elle restait en place.

`makemigrations` demande toujours l'accord avant un changement de type.

**Migrer :** une migration déjà écrite avec le commentaire reste à compléter à la main. Sous SQLite, une colonne modifiée par une version précédente a gardé son ancienne définition ; sous MySQL, une colonne entrée dans un enum ou qui en est sortie a pu perdre son `NOT NULL` et son défaut. Sous PostgreSQL et MySQL, une colonne qui n'est plus unique dans le modèle peut l'être encore dans la base. Dans tous ces cas, comparer la base aux modèles.

### Une colonne obligatoire s'ajoute à une table qui a des lignes

**Statut :** Stable

**Avant**

Sans `default`, PostgreSQL et SQLite refusaient la migration. MySQL remplissait les lignes avec une valeur vide ou `0`, sans rien dire. SQLite refusait aussi d'ajouter une colonne `unique`, ou une colonne `auto_now` quand la table avait des lignes.

**Après**

`makemigrations` pose la question :

```text
Table `books` : la colonne obligatoire « pages » n'a pas de défaut
> Donner une valeur aux lignes existantes
  Mettre la table en pause pour ce lancement
```

La valeur est vérifiée, puis la migration ajoute la colonne, remplit les lignes et la rend obligatoire. La valeur ne devient pas un défaut. Si la table est mise en pause, le reste est migré.

Une colonne obligatoire et `unique`, ou binaire, n'accepte pas une même valeur partout : sa table est mise en pause. Il faut d'abord ajouter la colonne `nullable`, la remplir, puis la rendre obligatoire.

Sous SQLite, les colonnes `unique` et `auto_now` s'ajoutent en reconstruisant la table.

**Migrer :** sans terminal, `makemigrations` s'arrête sur une telle colonne. Lui donner un `default`, ou passer `--force`, qui ne remplit pas les lignes. Sous MySQL, une colonne obligatoire ajoutée par une version précédente peut contenir des valeurs vides ou `0`.

### Une colonne `nullable` devient obligatoire, même avec des lignes à `NULL`

**Statut :** Stable

**Avant**

Sous PostgreSQL et MySQL, une ligne à `NULL` arrêtait `migration up`, même quand la colonne avait un `default`.

**Après**

Les lignes à `NULL` prennent le défaut. Sans défaut, `makemigrations` demande la valeur :

```text
Table `books` : la colonne obligatoire « pages » n'a pas de défaut
> Donner une valeur aux lignes à NULL
  Mettre la table en pause pour ce lancement
```

Les autres lignes gardent leur valeur. La valeur donnée ne devient pas un défaut.

**Migrer :** une colonne `unique` ou binaire sans défaut n'est pas remplie : remplir ses lignes à `NULL` avant `migration up`. Sans terminal, passer `--force`, qui remplit les lignes seulement si la colonne a un défaut.

### `migration down` demande les valeurs que les lignes n'ont plus

**Statut :** Stable

**Avant**

Recréer une colonne obligatoire sans défaut dans une table qui a des lignes arrêtait le retour sous PostgreSQL et SQLite ; MySQL y mettait une valeur vide ou `0`. Une colonne rendue `nullable` ne redevenait pas obligatoire s'il restait des lignes à `NULL`. Une valeur ajoutée à un enum y restait.

**Après**

Les lignes prennent le défaut de la colonne. Sans défaut, `migration down` demande la valeur, avant de toucher à la base :

```text
Table `books` : la colonne « pages » redevient obligatoire, et 3 ligne(s) n'y ont pas de valeur
> Donner une valeur aux lignes à NULL
  Arrêter : rien n'est annulé
```

Une valeur ajoutée à un enum en sort. Si des lignes la portent, la commande demande laquelle des anciennes valeurs elles prennent. Rien n'est demandé quand aucune ligne n'en a besoin.

Sans réponse ou sans terminal, la commande s'arrête et rien n'est annulé. Même chose si une seule valeur ne peut pas convenir : une colonne `unique` à remplir dans plusieurs lignes.

**Migrer :** rien dans les modèles. Les migrations déjà écrites gardent leur `down` d'avant. Une tâche sans terminal qui lance `migration down` échoue si des lignes ont besoin d'une valeur.

### `migration down` ramène aussi les fichiers du projet

**Statut :** Stable

**Avant**

`migration down` ne touchait que la base. Les snapshots, les fichiers de migration et `lib.rs` restaient tels quels, et la commande ne disait pas ce qu'elle avait annulé.

**Après**

Une fois la base revenue en arrière, la commande écrit en un seul lot, tout ou rien :

- les snapshots, tels qu'ils étaient avant les migrations annulées ;
- `lib.rs` sans ces migrations, et leurs fichiers supprimés ;
- les `changed_from` que `migration up` avait retirés des modèles : le `makemigrations` suivant réécrit le même renommage, au lieu d'une suppression et d'une création.

Elle liste ensuite les migrations annulées :

```text
Migration(s) annulée(s), leurs fichiers sont supprimés :
  m20261230_101500_alter_books_table
```

Le reste des modèles ne change pas : `makemigrations` propose de nouveau ce qui vient d'être annulé.

Une migration écrite à la main garde son fichier et sa place dans `lib.rs`. La commande la nomme, et le `migration up` suivant l'applique de nouveau.

Si Runique ne sait pas lire ce que change une migration à annuler, la commande s'arrête avant de toucher à la base et nomme le fichier. Si le retour échoue en cours de route sous MySQL, les fichiers suivent ce qui a été annulé avant l'erreur.

**Migrer :** rien à faire. Garder dans git les fichiers d'une migration qu'on veut appliquer de nouveau telle quelle après un `migration down`.

### Sous MySQL, une migration qui échoue est défaite

**Statut :** Stable

**Avant**

MySQL valide chaque changement de table dès qu'il est fait. Une migration arrêtée au milieu laissait ses premiers changements en place, et un index déjà créé bloquait la relance.

**Après**

Runique garde la définition des tables avant chaque migration. En cas d'erreur, à l'aller comme au retour, il rend aux tables que la migration a changées leurs colonnes, leurs index et leurs clés étrangères. Les migrations déjà terminées restent appliquées. Le message dit ce qui a été défait :

```text
MySQL garde chaque changement de table dès qu'il est fait : Runique a défait ceux de cette migration. Les tables sont comme avant elle.
Ce que cette migration a fait aux lignes n'est pas annulé, dans : books.title
```

Les lignes ne reviennent pas : une colonne ou une table supprimée est recréée vide, et une valeur déjà écrite par la migration reste. Le message nomme les tables et les colonnes concernées.

Une migration écrite à la main peut contenir une instruction que Runique ne sait pas suivre (une vue, un déclencheur, `execute_unprepared`). Rien n'est alors défait, et le message le dit.

**Migrer :** rien à faire. Une crate `migration` qui n'emploie pas `RuniqueMigrator` garde le comportement de SeaORM.

### Les messages de `migration up` et `down` suivent la langue du projet

**Statut :** Stable

**Avant**

La commande `runique` parlait la langue du `.env`, mais les messages écrits pendant l'exécution des migrations sortaient en anglais.

**Après**

Tous suivent `LANG` du `.env`, sinon celle du système, avec les traductions du dossier `locales/` du projet. Une application qui applique elle-même ses migrations garde la langue qu'elle a choisie.

**Migrer :** rien à faire.

### Les enums ont leurs propres migrations

**Statut :** Stable

**Avant**

Les changements d'un enum étaient écrits dans les fichiers des tables qui l'emploient.

**Après**

Un enum est comparé une fois, pour lui-même, et ses changements vont dans un fichier à lui : `m<date>_create_<enum>_enum.rs`, `m<date>_rename_<enum>_enum.rs`, `m<date>_extend_<enum>_enum.rs` pour les valeurs ajoutées, `m<date>_alter_<enum>_enum.rs` pour les valeurs fusionnées, `m<date>_drop_<enum>_enum.rs` quand plus aucun modèle ne le déclare. Une valeur renommée est dans `extend` sous PostgreSQL, dans `alter` sous MySQL et SQLite. Un enum renommé dans le modèle est reconnu et renommé sur place. Chaque enum a son snapshot, `snapshots/enums/<enum>.rs`.

Une valeur ajoutée passe avant les tables et sert dans le même `migration up`, comme défaut d'une colonne ou dans les lignes. Sous PostgreSQL, qui refusait ce cas, le type est remplacé par un nouveau qui contient la valeur : les tables qui emploient l'enum sont réécrites, et bloquées jusqu'à la fin de `migration up`.

**Migrer :** rien dans les modèles. Un `lib.rs` tenu à la main reçoit ces modules comme les autres. Sous PostgreSQL, une vue créée à la main qui lit une colonne de l'enum fait refuser l'ajout d'une valeur : la retirer avant, la recréer après.

### Clés étrangères et index, sur les trois moteurs

**Statut :** Stable

**Avant**

Sous SQLite, ajouter ou retirer un `belongs_to` sur une table existante arrêtait `migration up`. Sous MySQL, l'index d'un `belongs_to` n'était pas créé, et un index composé qui commence par sa colonne ne pouvait plus être retiré.

**Après**

SQLite reconstruit la table avec la clé, ou sans elle. L'index d'un `belongs_to` est créé sous MySQL comme ailleurs, et tout index peut être retiré.

Une table renommée a sa propre migration, `m<date>_rename_<table>_table.rs`, qui passe avant celles des autres tables. Ses index prennent leur nouveau nom, même quand une clé étrangère vise l'un d'eux.

**Migrer :** rien dans les modèles. Sous SQLite, une migration écrite par une version précédente qui retire une clé par `drop_foreign_key` est refusée. Si elle attend encore, la supprimer, retirer ses deux lignes de `lib.rs`, puis relancer `makemigrations`.

## Modèles et DSL

### `renamed_from` devient `changed_from`

**Statut :** Stable

**Avant**

```rust
username: text [renamed_from: "name"],
```

**Après**

```rust
username: text [changed_from: "name"],
table: "bakery", changed_from: "shop",
```

Même sens : écrit sur l'élément tel qu'il est maintenant, il nomme l'ancien. Deux noms peuvent aussi s'échanger. Sa valeur est un identifiant (lettres, chiffres, `_`, 63 caractères au plus). `renamed_from` est refusé, avec un message qui donne le nouveau mot.

**Migrer :** remplacer `renamed_from` par `changed_from` dans les modèles qui en portent encore un ; `migration up` les retire une fois appliqués.

### Valeurs d'enum : renommage et fusion explicites

**Statut :** Stable

**Avant**

Une valeur qui changeait de nom à la même place de la liste était prise pour un renommage.

**Après**

Rien n'est deviné. La valeur qui prend la place d'une autre le dit : `Novel [changed_from: "Roman"]`. Vers une valeur nouvelle, c'est un renommage ; vers une valeur que l'enum avait déjà, une fusion.

Une fusion est migrée, ce qui n'écrivait qu'un commentaire jusqu'ici. Avec `Roman [changed_from: "Poesie"]` :

- les lignes `Poesie` prennent `Roman` ; dans un champ liste, un propriétaire qui avait les deux n'en garde qu'une ;
- PostgreSQL recrée le type sans la valeur et réécrit les tables qui l'emploient, bloquées jusqu'à la fin de `migration up` ;
- `migration down` rend `Poesie` à l'enum, pas aux lignes : rien ne dit lesquelles l'avaient.

`makemigrations` demande l'accord avant une fusion. Refusée, elle met de côté les tables qui emploient l'enum, et le reste est migré.

**Migrer :** une valeur renommée dans un modèle pas encore migré reçoit son `changed_from`. Une migration déjà écrite avec le commentaire reste à compléter à la main : des lignes peuvent encore porter une valeur retirée.

### Le `default` d'un champ enum est une de ses valeurs

**Statut :** Stable

**Avant**

`default: ""` ou un nom de variante étaient acceptés.

**Après**

`default: "…"` doit être une valeur stockée de l'enum ; sinon, la compilation échoue. Un champ qui peut être vide se déclare `nullable`, sans défaut.

**Migrer :** corriger les défauts que la compilation signale.

### Entités rangées en sous-dossiers

**Statut :** Stable

**Avant**

Seul le premier niveau de `src/entities/` était lu. Un modèle déplacé dans un sous-dossier comptait comme retiré.

**Après**

Les sous-dossiers sont lus, à toute profondeur. `makemigrations` écrit lui-même `src/entities/mod.rs` : chaque fichier d'un sous-dossier y est déclaré par `#[path = "dossier/x.rs"] pub mod x;`, si bien que chaque entité reste `crate::entities::<nom>`. Ces lignes appartiennent à la commande et sont réécrites à chaque lancement ; le reste du fichier est gardé. Deux fichiers du même nom dans l'arbre sont refusés.

**Migrer :** rien pour un projet à plat. Pour ranger un modèle, le déplacer dans un sous-dossier et lancer `runique makemigrations`.

### Index partiels, index de recherche et extensions

**Statut :** Stable

**Avant**

Un index de `meta:` portait sur toutes les lignes, et servait à trier et à comparer. Un index partiel, un index de recherche ou une extension PostgreSQL s'écrivait à la main dans une migration.

**Après**

```rust
meta: {
    unique_together: [(slug) where (deleted_at isnull) as "articles_slug_live"],
    indexes: [
        (title) using icontains as "articles_title_search",
        (body) using full_text("simple") as "articles_body_words",
    ],
    extensions: ["unaccent"],
}
```

- `where (…)` ne garde que les lignes qui passent tous les tests : `isnull`, `not_null`, `eq` et `ne`. La valeur comparée doit être du type du champ ; sinon, la compilation échoue.
- `using contains` et `using icontains` accélèrent les recherches du même nom de `search!`, `using full_text("…")` une recherche plein texte avec la configuration PostgreSQL nommée. Ils ne vont que sur des textes, et jamais dans `unique_together`.
- Un index qui a `where` ou `using` doit avoir un nom, donné par `as`.
- `extensions` active des extensions de la base. `pg_trgm`, dont `contains` et `icontains` ont besoin, est activée sans être citée. `migration down` n'en retire aucune.

`where` est refusé par `makemigrations` sous MySQL ; `using` et `extensions` n'existent que sous PostgreSQL.

**Migrer :** rien. Si le compte de la base n'a pas le droit de créer une extension, `migration up` s'arrête en le disant : un administrateur lance `CREATE EXTENSION` une fois, puis la commande est relancée.

### La clé primaire peut être un texte : `pk-string`

**Statut :** En cours

**Avant**

`Pk` était un `i32`, un `i64` avec `big-pk` ou un `Uuid` avec `pk-uuid`.

**Après**

Avec la feature `pk-string`, `Pk` est un `String`. Une ligne créée sans clé reçoit le texte d'un UUIDv7. Une seule des trois features peut être active.

```toml
runique = { git = "https://github.com/seb-alliot/runique", branch = "main", features = ["postgres", "pk-string"] }
```

Avec la feature `admin`, `pk-string` ne compile pas encore.

**Migrer :** rien. `Pk` n'est alors plus `Copy` : passer `&id` ou `id.clone()` là où il est relu.

### Types renommés

**Statut :** Stable

**Avant / Après**

- `FileKind` → `UploadType` (`runique::schema::UploadType`, une seule définition) ;
- `FormFieldKind` → `FormFieldType` (`runique_dsl`) ;
- `ContextHelper` → `ContextBuilder` ;
- `RequestInfoHelper` → `RequestSnapshot`, et `RuniqueError::with_request_helper` → `with_request_snapshot` ;
- `BuildErrorKind` → `BuildFailure`, et le champ `BuildError::kind` → `failure` ;
- `ColumnDef::kind` et `.kind(…)` → `field_type` et `.field_type(…)` ; `ColumnDef::file_kind` → `upload_type`.

**Migrer :** seulement si votre code nomme l'un de ces types ou champs ; aucun n'est dans le prelude, et `context!{}` et les modèles s'écrivent comme avant.

## Relations

### `belongs_to` : l'action ON DELETE est obligatoire

**Statut :** Stable

**Avant**

Sans action entre crochets, la clé étrangère était créée en `NO ACTION`.

```rust
belongs_to: Cour via cour_id,
```

**Après**

L'action ON DELETE s'écrit toujours : `cascade`, `set_null`, `restrict`, `set_default` ou `no_action`. Sans elle, la macro refuse le modèle.

```rust
belongs_to: Cour via cour_id [cascade],
```

**Migrer :** ajouter `[no_action]` pour garder le comportement d'avant, ou l'action voulue.

### Nom des variantes de `Relation`

**Statut :** Stable

**Avant**

Chaque variante portait le nom du modèle visé : `belongs_to: User via author_id` donnait `Relation::User`. Deux relations vers le même modèle donnaient deux variantes du même nom, et la compilation échouait avec une erreur de Rust.

**Après**

- un `belongs_to` porte le nom de sa colonne : `via author_id` donne `Relation::AuthorId` ;
- un `has_many` ou un `has_one` porte le nom de son `as` : `as comments` donne `Relation::Comments`.

Deux relations vers le même modèle sont donc possibles. Si deux relations donnent le même nom, la macro refuse le modèle avec un message qui le dit.

**Migrer :** renommer les `Relation::<Modèle>` du code en `Relation::<Colonne>` ou `Relation::<As>`.

### `has_many` et `has_one` : `via` et `as` obligatoires

**Statut :** Stable

**Avant**

```rust
has_many: Commentaire,
has_many: Commentaire as commentaires,
has_one: Profil as profil,
```

**Après**

`via` nomme la colonne du modèle visé qui porte le `belongs_to` vers ce modèle ; `as` nomme la relation.

```rust
has_many: Commentaire via article_id as commentaires,
has_one: Profil via user_id as profil,
```

**Migrer :** ajouter `via <colonne>` et `as <nom>` à chaque `has_many` et `has_one`.

### `many_to_many` : `linked` remplace `via`

**Statut :** Stable

**Avant**

`via` nommait la colonne de la jonction vers ce modèle. Elle était lue, puis ignorée. La relation avait une variante dans `Relation`.

```rust
many_to_many: Role through UserRole via user_id,
```

**Après**

`linked` nomme la colonne de la jonction qui pointe vers le modèle visé. `via` ne s'écrit que si la jonction a plusieurs `belongs_to` vers ce modèle, c'est-à-dire pour une relation d'un modèle vers lui-même ; ailleurs, il est refusé.

```rust
many_to_many: Role through UserRole linked role_id,
many_to_many: User through Follow via follower_id linked followed_id,
```

Un `many_to_many` n'a plus de variante dans `Relation`. Il a un type `Linked`, rangé sous `linked::<jonction>::<Colonne>`, ou `linked::<jonction>::<via>::<Colonne>` quand `via` est écrit :

```rust
let roles = user.find_linked(user::linked::user_role::RoleId).all(&db).await?;
let suivis = user.find_linked(user::linked::follow::follower_id::FollowedId).all(&db).await?;
```

Par convention, les jonctions se rangent dans `src/entities/relation/`.

**Migrer :** remplacer `via <colonne vers ce modèle>` par `linked <colonne vers le modèle visé>`, et remplacer les usages de la variante par le `Linked`.

### `Related` : seulement quand il n'y a pas d'ambiguïté

**Statut :** Stable

**Avant**

Chaque relation générait un `Related<Cible>`. Deux relations vers le même modèle donnaient deux `Related` en conflit. Une relation vers le modèle lui-même compilait, mais `find_related` échouait en base : la requête joignait deux fois la même table sans alias.

**Après**

`Related<Cible>`, et donc `find_related(Cible)`, n'est généré que si une seule relation du modèle vise cette cible, et jamais vers le modèle lui-même. Dans les autres cas, on passe par la variante de `Relation` ou par le `Linked`.

**Migrer :** un `find_related` qui ne compile plus se remplace par le `Linked` de la relation, ou par une jointure sur sa variante.

### Relations vers le modèle lui-même

**Statut :** Stable

**Avant**

Pas de `Linked` : `find_related(Entity)` compilait et échouait en base.

**Après**

Un `belongs_to`, `has_many` ou `has_one` vers le modèle lui-même a un `Linked`, nommé comme sa variante : `linked::<Variante>`. Ses jointures passent par des alias, et la requête fonctionne sur les trois moteurs.

```rust
// belongs_to: Category via parent_id [cascade],
// has_many: Category via parent_id as children,
let parent = cat.find_linked(category::linked::ParentId).one(&db).await?;
let enfants = cat.find_linked(category::linked::Children).all(&db).await?;
// chaque catégorie avec son parent, en une requête
let paires = category::Entity::find()
    .find_also_linked(category::linked::ParentId)
    .all(&db)
    .await?;
```

**Migrer :** remplacer `find_related(Entity)` vers soi par le `Linked`.

### Colonnes vérifiées à la compilation

**Statut :** Stable

**Avant**

Une colonne mal écrite dans une relation donnait une erreur de Rust peu parlante, ou rien du tout.

**Après**

Les colonnes qu'une relation prend dans un autre modèle (`via` de `has_many` et `has_one`, `via` et `linked` de `many_to_many`) doivent exister dans ce modèle, écrites exactement comme il les déclare, et y porter un `belongs_to` vers le bon modèle. Sinon, la compilation s'arrête sur un message qui nomme le modèle et la colonne.

**Migrer :** rien, sauf corriger ce que la compilation signale.

## Formulaires

### Un hash dans les données d'un formulaire est refusé

**Statut :** Stable

**Avant**

`admin_from_form` et `admin_partial_update` gardaient tel quel un mot de passe qui ressemblait à un hash.

**Après**

Le mot de passe est toujours haché, et un texte au format Argon2, bcrypt ou scrypt rend `FormDataError::Password`. Un mot de passe que votre règle (`pre_hash_hook`) refuse rend la nouvelle variante `FormDataError::PasswordRefused { field, message }`. Un hash d'un algorithme personnel est haché comme un mot de passe. `form.save()` ne change pas.

**Migrer :** poser un hash déjà fait sur l'`ActiveModel` : `model.password = Set(hash)`.

### Un modèle ne donne plus le hash de ses mots de passe

**Statut :** Stable

**Avant**

Un modèle sérialisé (JSON, template) ou affiché par `Debug` contenait le hash de ses champs `password`.

**Après**

Le champ est absent du JSON et du template, et `Debug` affiche `***`. Il se lit toujours sur le modèle : `row.password`. Un champ `password` ajouté par `extend!{}` n'est plus affiché ni rempli par l'admin.

**Migrer :** lire le hash sur le modèle chargé de la base. Relu depuis son propre JSON, un modèle a un mot de passe inutilisable.

### `cleaned` ne lit plus l'URL

**Statut :** Stable

**Avant**

Quand un champ était vide, `cleaned::<T>("x")` rendait le paramètre de chemin ou de query string du même nom, sans qu'aucune règle du champ ne l'ait validé. `Forms::set_url_params(chemin, query)` donnait l'URL au formulaire.

**Après**

`cleaned::<T>("x")` rend la valeur du champ `x`, et rien d'autre. `Forms::set_url_params(chemin, query)` devient `Forms::set_path_params(chemin)` : la query string n'est plus donnée au formulaire. Un formulaire de recherche envoyé en `GET` ne change pas.

**Migrer :** pour une valeur de l'URL, utiliser `request.get_path("x")`, `request.get_path_as::<T>("x")` ou `request.get_query("x")` ; pour pré-remplir un champ depuis un lien, `form.add_value("x", valeur)`.

### `save()` ne lit plus un simple `{id}`

**Statut :** Stable

**Avant**

Hors de l'admin, `save()` et `delete()` cherchaient la ligne sous `{<nom>_<clé>}`, puis sous `{<clé>}`. Sur `/articles/{id}/comment`, le numéro de l'article était pris pour celui du commentaire.

**Après**

Seul `{<nom>_<clé>}` est lu : `{article_id}` pour `request.form("article")` et une clé nommée `id`. Un simple `{id}` est ignoré, et `save()` crée alors une ligne.

**Migrer :** renommer le paramètre des routes qui modifient ou suppriment une ligne par un formulaire : `/articles/{id}/edit` devient `/articles/{article_id}/edit`. Un simple `{id}` se lit toujours par `request.get_path_as::<T>("id")`.

### Un champ URL ne prend que `http` et `https`

**Statut :** Stable

**Avant**

`TextField::url` acceptait toute URL absolue lisible, `ftp://` et `mailto:` compris.

**Après**

Un autre schéma que `http` ou `https` est refusé, avec le message d'erreur du champ.

**Migrer :** utiliser `TextField::text` pour un champ qui doit recevoir un autre schéma, et contrôler la valeur dans `clean_field`.

### Une borne porte son message : `Limit<T>`

**Statut :** Stable

**Avant**

Les longueurs passaient par `LengthConstraint`, et les messages de `min` / `max` étaient rangés dans `extra_context`.

**Après**

`runique::forms::Limit { value, message }` sert aux longueurs du texte (`Limit<u32>`) et aux bornes des champs date, heure, date-heure et durée : `min_date`, `max_date`, `min_time`, `max_time`, `min_datetime`, `max_datetime`, `min_seconds` et `max_seconds` deviennent des `Option<Limit<…>>`, dont la valeur se lit par `.value`. `NumericField` gagne `min_message` et `max_message`.

**Migrer :** seulement si votre code lit ces champs ou `extra_context["min_message"]` ; écrire un formulaire ne change pas (`.min(date, "")`, `.max_length(100, "Trop long")`).

### `readonly` et `disabled` sont des champs de `FieldConfig`

**Statut :** Stable

**Avant**

`set_readonly` et `set_disabled` rangeaient un JSON dans `extra_context`, sous `"readonly"` et `"disabled"`.

**Après**

Ils écrivent `FieldConfig::readonly` et `FieldConfig::disabled`, de type `BoolChoice`. Les templates lisent toujours `readonly.choice` et `disabled.choice`.

**Migrer :** seulement si votre code lisait ces clés dans `extra_context`.

### Types du moteur de formulaires renommés

**Statut :** Stable

**Avant / Après**

- `CommonFieldConfig` → `FieldAccess` ;
- `SpecialFormat` → `TextFormat` ;
- `FileFieldType` → `FileType` ;
- `Range` (bornes d'un nombre) → `MinMax`.

**Migrer :** seulement si votre code nomme l'un de ces types.

### Les champs sont des composants Tera

**Statut :** Stable

**Avant**

Un fichier `base_string.html` (ou un autre `base_*.html`, ou `form_errors.html`) placé dans les templates du projet remplaçait celui de Runique.

**Après**

Chaque champ est rendu par un composant `form.component.*`, que le builder remplace :

```rust
.with_component(component::form::Field::Text, include_str!("../components/form/text.html"))
```

Le contenu doit définir le composant du même nom, avec une signature compatible : `build()` le vérifie. Un fichier du projet qui porte un ancien nom refuse le démarrage. Tera 2.4 est requis.

**Migrer :** sortir ces fichiers du dossier des templates, les écrire en composants et les donner à `.with_component(…)` ; remplacer les `{% include "base_*.html" %}` par `{% form.x.champ %}`. Clés, paramètres et exemple : [Composants de formulaire](/docs/fr/formulaire/component).

### `FieldConfig` désigne un composant

**Statut :** Stable

**Avant / Après**

- `FieldConfig::new(nom, type, "base_string.html")` → `FieldConfig::new(nom, type, component::form::Field::Text)` ;
- `FieldConfig::template_name` → retiré ;
- `FormField::template_name()` → `component_name()` ;
- `templates::constants::FIELD_TEMPLATES` → retirée ;
- clé `template_name` d'un champ dans le JSON d'un formulaire → `component` ;
- `RuniqueConfig` → un champ de plus, `components`.

**Migrer :** seulement si votre code nomme l'un d'eux.

### `Forms::fields` est privé

**Statut :** Stable

**Avant / Après**

- `form.fields.get("x")` → `form.fields().get("x")` ;
- `form.fields["x"]` → `form.fields()["x"]` ;
- `form.fields.get_mut("x")` → `form.field_mut("x")` ;
- `form.fields.values_mut()` → `form.fields_mut()`, qui rend des paires `(nom, champ)` ;
- `form.fields.insert(…)` → `form.field(&…)`.

**Migrer :** seulement si votre code lit ou modifie `fields` d'un `Forms`. Différences et risques : [Helpers](/docs/fr/formulaire/helpers), section « Accéder aux champs ».

### Champ captcha : `CaptchaField`

**Statut :** En cours

**Avant**

Aucun captcha fourni : contre les robots, seulement le champ caché de `.with_anti_bot()`.

**Après**

Un puzzle à résoudre, déclaré comme les autres champs du formulaire :

```rust
// main.rs
.middleware(|m| m.with_captcha())

// le formulaire
form.field(&CaptchaField::slide("captcha").label("Vérification"));
```

Trois variantes :

- `CaptchaField::slide(…)` : une pièce à glisser jusqu'à son trou ;
- `CaptchaField::place(…)` : une pièce à déposer sur son trou, n'importe où dans l'image ;
- `CaptchaField::rotate(…)` : un disque à tourner jusqu'à retrouver l'image entière.

Le champ est toujours obligatoire. La solution reste sur le serveur, qui vérifie la réponse. Un puzzle résolu sert à un seul envoi et reste résolu si un autre champ est refusé.

- Images : dessinées par Runique, ou prises dans un dossier du projet avec `.with_captcha_images("dossier")`, qui remplace `.with_captcha()` (JPEG, PNG, GIF, WebP). Le démarrage s'arrête si le dossier est vide ou si un fichier n'est pas une image.
- Apparence : composant `form.component.captcha`, remplaçable comme celui des autres champs.
- Limites : 30 puzzles par minute et par adresse IP. Les puzzles sont gardés 15 minutes en mémoire : un redémarrage les perd, et plusieurs instances ne les partagent pas.
- JavaScript est nécessaire pour résoudre le puzzle.

Reste à fixer : la version pour les personnes qui ne voient pas l'image. Aujourd'hui, un son avec des bips à compter.

**Migrer :** rien à changer. Sans `.with_captcha()`, un formulaire qui contient ce champ affiche une erreur à sa place.

## Admin

### Les pages de l'admin se modifient par composants et par blocs

**Statut :** Stable

**Avant**

```rust
.with_admin(|a| a.templates(|t| t
    .with_dashboard("my_theme/dashboard.html")
    .block(Block::ListTable, "my_theme/list_table.html")))
```

`.templates(…)`, sur l'admin ou sur un `ModelAdmin`, remplaçait une page entière ou un bloc par un fichier du dossier des templates. `{% dev_block "nom" %}` plaçait un bloc dans une page.

**Après**

Les pages sont celles de Runique. Ce qu'elles montrent se change sur le builder, avec du HTML compilé dans l'application :

```rust
// src/main.rs
.with_component(component::admin::Component::StatCard, include_str!("../components/stat_card.html"))
.with_block(component::admin::Block::Topbar, vec![
    component::admin::Component::ThemeToggle.into(),
    component::own("shop.component.stock", include_str!("../components/stock.html")),
    component::admin::Component::Logout.into(),
])
```

- `.with_component(clé, contenu)` remplace un composant (`component::admin::Component`) ou le cadre d'un bloc (`component::admin::Block`). Le cadre contient `{% components %}` une seule fois, là où vont ses composants.
- `.with_block(clé, liste)` choisit les composants d'un bloc et leur ordre. `component::own(…)` y ajoute un composant du projet, `component::named(…)` en reprend un déjà défini.

Les deux méthodes existent aussi sur `ModelAdmin`, pour les pages d'un seul modèle :

```rust
// src/admin.rs
ModelAdmin::<note::Entity>::new()
    .with_component(component::admin::Component::ListCard, include_str!("../components/note_card.html"))
```

`build()` vérifie les signatures, puis essaie une fois les pages qui montrent un composant modifié, avec des données d'exemple. Une erreur arrête le démarrage en nommant le composant.

Le démarrage est aussi refusé quand :

- un fichier du projet porte le nom d'un ancien gabarit de l'admin (`admin/list.html`, `admin/blocks/list/table.html`, `admin_base.html`…) : le message donne la clé à employer ;
- un template du projet contient `{% dev_block %}` ;
- un modèle change un composant qu'aucune de ses pages ne montre.

Sont retirés : `AdminTemplate`, `ModelTemplates`, `GlobalBlock`, l'ancien `Block`, `AdminConfig::templates` et les deux méthodes `.templates(…)`. Du prelude, il reste `Page`.

**Migrer :** réécrire chaque bloc remplacé en composant et le donner à `.with_component(…)`. Les clés qui changent :

- `Block::Kebab` → `Component::RowMenu` ;
- `Block::FormFields` → `Component::FormFields` ;
- `Block::FormActions` → `Component::FormActions` ;
- `GlobalBlock::Sidebar` → `Block::Navbar` ;
- `GlobalBlock::DashboardTable` → `Block::DashboardResources` ;
- `GlobalBlock::HistoryActionBadge` → `Component::ActionBadge` ;
- les autres blocs gardent leur nom, dans `component::admin::Block`.

Une page entière ne se remplace plus : répartir son contenu entre ses blocs. La page de détail d'un modèle peut toujours être remplacée par une route (`AdminView::Detail`).

### Feuilles de style de l'admin

**Statut :** Stable

**Avant**

`.block_stylesheet(…)`, `.global_block_stylesheet(…)` et `.page_stylesheet(…)` donnaient la feuille d'un bloc ou d'une page.

**Après**

Un composant nomme sa feuille dans ses métadonnées, après sa signature :

```html
{% component admin.component.stat_card(resource: map, ...rest) {"css": "css/stat_card.css"} %}
```

Le chemin part du dossier static du projet ; une liste en donne plusieurs. Sans `css`, un composant remplacé garde la feuille de Runique ; `"css": ""` la retire. Une feuille introuvable arrête le démarrage.

**Migrer :** écrire le chemin dans les métadonnées du composant ou du cadre du bloc, et retirer les trois méthodes.

### Variables des pages de l'admin

**Statut :** Stable

**Avant**

Un gabarit remplacé lisait les variables de la page : `visible_columns`, `column_labels`, `sort_by`, `filter_values`, `links`, `rank_choices`, `resource_counts`…

**Après**

Un composant reçoit ses valeurs en paramètres, et lit celles de la page en les déclarant avec `@` (`@csrf_token: string`). Les données d'une page sont regroupées, par exemple `columns`, `sorts`, `filters` et `bulk` pour la liste, `actions` et `sheet` pour le détail, `cards` pour le tableau de bord. Les textes traduits (`admin_<page>_<clé>`) gardent leur nom.

**Migrer :** partir du composant de Runique, dans `runique/templates/admin/component/` ou `runique/templates/admin/block/`, dont la signature donne les paramètres.

### Mail de réinitialisation envoyé par l'admin

**Statut :** Stable

**Avant**

`.reset_password_email_template("mails/reset.html")` sur `AdminConfig`.

**Après**

Les deux mails de l'admin sont des composants : `Component::EmailReset` et `Component::EmailWelcome` (compte créé par l'équipe). Ils reçoivent `username`, `reset_url`, `lang`, `t_title`, `t_greeting`, `t_body`, `t_btn` et `t_note`, qui remplace `t_ignore` et `t_validity`.

**Migrer :** écrire le mail en composant et le donner à `.with_component(component::admin::Component::EmailReset, …)`.

### Bascule du tableau de bord retirée

**Statut :** Stable

**Avant**

La route `{admin}/toggle-template` et la clé de session `ADMIN_TEMPLATE_SESSION_KEY` changeaient le gabarit du tableau de bord pour une session.

**Après**

Elles sont supprimées, avec `nav.toggle_template` et la traduction `admin.dashboard.label.toggle_template`.

**Migrer :** retirer les liens vers cette route et le code qui écrit cette clé.

### `admin_page_context` est asynchrone

**Statut :** Stable

**Avant**

```rust
admin_page_context(&mut request, &admin, &site, Page::Detail, "articles");
```

**Après**

```rust
admin_page_context(&mut request, &admin, &site, Page::Detail, "articles").await;
```

**Migrer :** ajouter `.await`. Sans lui, la page s'affiche sans menu ni feuilles de style, et le compilateur le signale par un avertissement.

### La page de suppression est remplacée par une confirmation sur place

**Statut :** Stable

**Avant**

`GET {admin}/{ressource}/{id}/delete` affichait une page de confirmation.

**Après**

La liste, le menu d'une ligne et la page de détail envoient la suppression directement, après confirmation dans une fenêtre de l'admin. La route ne répond plus qu'en `POST` (405 en `GET`) et revient à la liste. Sont retirés : `AdminTemplate::with_delete`, `Page::Delete`, `Block::DeleteWarning`, `Block::DeleteActions`, le template `admin/delete.html` et les traductions `admin.delete.label.*`.

**Migrer :** retirer `.with_delete(…)`, `t.page(Page::Delete, …)` et les remplacements de ces deux blocs. Un lien écrit à la main vers `…/delete` devient un formulaire `POST`, avec le jeton CSRF et `runique_form=admin_delete`, comme dans le composant `admin.component.action_form`.

### L'admin sans mailer ne crée plus de compte

**Statut :** Stable

**Avant**

Sans mailer, l'admin créait le compte sans envoyer de lien : personne ne pouvait l'ouvrir.

**Après**

La création d'un compte et la relance d'un mot de passe sont refusées avant toute écriture, avec un message, quand le mailer n'est pas complet.

**Migrer :** configurer le mailer dans le `.env` pour créer des comptes depuis l'admin.

### Réglages retirés

**Statut :** Stable

**Avant**

`AdminConfig.hot_reload` et `.hot_reload(…)`, et les canaux de log `admin.filter_fn` et `admin.daemon`, existaient mais ne faisaient plus rien.

**Après**

Ils sont supprimés. Les filtres d'une liste apparaissent dans le journal `admin.list`.

**Migrer :** retirer `.hot_reload(…)` de `with_admin`, et `.filter_fn(…)` et `.daemon(…)` de `with_log(|l| l.admin(…))`.

### Constantes de l'admin

**Statut :** Stable

**Avant**

`admin_route` et `admin_form`, dans les constantes de `runique::utils`.

**Après**

`runique::admin::constants` : `route_names` (ex `admin_route`), `form_names` (ex `admin_form`) et `messages` (`ADMIN_MESSAGE_KEYS`, devenu une liste de paires variable de template, clé). Les noms des textes traduits ne changent pas, sauf `admin_dashboard_toggle_template`, retiré, et `admin_list_responsable_pending`, devenu `admin_list_manager_pending`.

**Migrer :** `admin_route::LIST` s'écrit `route_names::LIST`, `admin_form::CREATE` s'écrit `form_names::CREATE`.

### Les droits de deux groupes s'additionnent sans se mélanger

Un membre de deux groupes a les droits des deux, mais chaque colonne garde la portée du groupe qui la donne. Avec un groupe « lire ses lignes, colonne `content` » et un autre « lire toutes les lignes, colonne `title` », il lit `title` partout et `content` sur ses seules lignes. Avant, `content` s'ouvrait sur toutes les lignes. La modification suit la même règle, dans l'édition comme dans une action groupée.

Dans la liste, une colonne lue sur ses seules lignes reste vide sur celles des autres, et la recherche, les filtres et le tri n'en tiennent pas compte.

**Migrer :** `rights_on(…)` rend maintenant `columns` (toutes les lignes) et `own_columns` (ses propres lignes) ; un code qui teste une colonne sur une ligne du compte lit `own_columns`, ou `columns_of(est_a_lui)`. `authorize_view` est asynchrone : ajouter `.await`.

### Cases des grilles et numéros de page

Une case d'une grille de droits, des groupes d'un compte ou d'un transfert compte selon sa valeur : `0`, `off` ou `false` la laisse décochée, une valeur illisible fait refuser le formulaire. Avant, sa seule présence la cochait.

Un numéro de page démesuré dans l'adresse d'une liste ou de l'historique affiche une page vide au lieu de couper la connexion.

**Migrer :** rien.

## Langue et traductions

### La langue du site se choisit par le `.env` ou par le builder

**Statut :** Stable

**Avant**

```rust
set_lang(Lang::Fr);
```

Sans cet appel, l'application restait en anglais ; seule la commande `runique` lisait `LANG`.

**Après**

L'application lit `LANG` dans son `.env`, et `.with_lang("fr")` sur le builder l'impose depuis le code, avec le dernier mot. `set_lang()` quitte le prelude, et `switch_lang` et `set_default_lang` ne sont plus réexportés.

**Migrer :** retirer `set_lang(Lang::Fr);` et mettre `LANG=fr` dans le `.env`, ou écrire `.with_lang("fr")` sur le builder. Un projet qui avait déjà `LANG=fr` dans son `.env` pour la commande voit son application passer en français.

### `Lang::Other`

**Statut :** Stable

**Avant**

`Lang` ne contenait que les langues de Runique.

**Après**

`Lang::Other` désigne une langue du dossier `locales/` du projet. `Lang::code()` n'est plus `const`.

**Migrer :** un `match` sur `Lang` sans cas par défaut en ajoute un.

### Clés de traduction du framework

**Statut :** Stable

**Avant**

```rust
t("forms.required")
```

**Après**

Chaque clé suit `dossier.sujet.nature.clé` (`forms.required` devient `framework.forms.error.required`) et se prend par une constante :

```rust
t(runique::translation::keys::framework::forms::error::REQUIRED)
```

Une clé fausse ne compile plus au lieu de s'afficher telle quelle.

**Migrer :** remplacer les `t("…")` qui visent une clé de Runique par la constante.

## Moteur et requêtes

### Une page sans formulaire n'ouvre plus de session

**Statut :** Stable

**Avant**

Chaque visiteur recevait une session dès sa première requête, pour garder son jeton CSRF, et chaque réponse portait l'en-tête `X-CSRF-Token`.

**Après**

La session s'ouvre quand le jeton part vers le client (formulaire, `{% csrf %}`, page qui contient `{{ csrf_token }}`, `CsrfToken::masked()`) ou quand le handler y range une valeur. Un visiteur sans session ne reçoit ni cookie ni `X-CSRF-Token` sur les autres réponses.

**Migrer :** seulement pour un client JavaScript qui prenait son premier jeton dans l'en-tête d'une réponse quelconque. Le lire sur une page qui le contient, ou le donner depuis un handler avec `request.csrf_token.masked()`.

### `get_or_404` rend une erreur de handler

**Statut :** Stable

**Avant**

```rust
let article = match Article::objects.get_or_404(…).await {
    Ok(a) => a,
    Err(reponse) => return Ok(reponse),
};
```

**Après**

`get_or_404` rend `AppResult<Model>` :

```rust
let article = Article::objects.get_or_404(…).await?;
```

La page envoyée est la même (404 si la ligne manque, 500 si la requête échoue), et l'erreur est journalisée comme les autres.

**Migrer :** remplacer le `match` par `?`.

### Deux champs de `Request` renommés

**Statut :** Stable

**Avant**

`request.query_params` et `request.honeypot_field_name`.

**Après**

`request.query` et `request.honeypot`, des mêmes types.

**Migrer :** renommer ces champs. `request.get_query("x")` ne change pas.

### La clé secrète n'est plus sérialisée

**Statut :** Stable

**Avant**

`ServerConfig`, et `RuniqueConfig` qui la contient, donnaient `secret_key` dans leur JSON et dans `Debug`.

**Après**

La clé est absente du JSON, et `Debug` affiche `***`.

**Migrer :** seulement si votre code relit un `ServerConfig` depuis son JSON : remettre `secret_key`, une clé vide est refusée au démarrage en production.

### `RuniqueEngine` range ses champs

**Statut :** Stable

**Avant / Après**

- `engine.security_hosts` → `engine.security.hosts` (`runique::engine::SecurityPolicies`) ;
- `engine.security_csp`, `csrf_exempt_paths`, `permissions_policy`, `trusted_proxies` → `engine.config.server.headers.content_security_policy`, `.csrf.exempt_paths`, `.headers.permissions_policy`, `.domains.trusted_proxies` ;
- `engine.session_store` → `engine.sessions.memory`, `engine.session_db_store` → `engine.sessions.database` (`runique::engine::SessionStores`) ;
- `engine.config` devient un `Arc<RuniqueConfig>` : `engine.config.debug` s'écrit pareil ;
- `RequestExtensions::with_tera`, `with_config` et `inject` sont retirés, comme les alias `OATera` et `OARuniqueConfig`.

**Migrer :** seulement si votre code lit ces champs ; un littéral `RuniqueEngine { config: … }` prend `Arc::new(config)` et un champ de plus, `page_defaults: PageDefaults::default()` (`runique::engine::PageDefaults`). Un littéral complet de `SecurityPolicies`, `SecurityPolicy`, `DbTracing` ou `ErrorsTracing` finit par `..Default::default()` : ces structures ont gagné des champs.

### `prisme_pipeline` et `aegis` rendent `BodyRefusal`

**Statut :** Stable

**Avant**

`prisme_pipeline` rendait `Result<Prisme, Response>`.

**Après**

Le refus d'un corps de requête est un `runique::forms::prisme::BodyRefusal`, transformé en réponse au moment de l'envoyer.

**Migrer :** seulement pour le code qui appelle ces fonctions directement : `.into_response()` redonne la réponse d'avant.

### Fonctions d'erreur : nouveaux paramètres

**Statut :** Stable

**Avant**

`error_handler_middleware` lisait Tera et la configuration dans les extensions de la requête. La page de debug ne cherchait la source d'un template que dans `templates/`.

**Après**

`error_handler_middleware` lit le moteur (`Extension<AEngine>`). `AppError::map_tera`, `ErrorContext::from_tera_error`, `ErrorContext::from_runique_error` et `read_template_source` prennent un paramètre de plus, en dernier : les dossiers de templates (`&[String]`).

**Migrer :** seulement pour un code qui appelle ces fonctions directement : passer `&engine.config.static_files.templates_dir`, et une couche `Extension(engine)` au middleware.

### Autres signatures changées

**Statut :** Stable

| Avant | Après |
| --- | --- |
| `RuniqueContext::tpl` | `RuniqueContext::request` |
| `anti_bot_middleware(State(engine), …)` | sans `State` : `middleware::from_fn(anti_bot_middleware)` |
| `RequestExtensions::inject_request(&self, …)` | prend `self` par valeur |
| `schema()` de `model!` et `extend!`, `ModelMeta::schema`, `ModelForm::schema` rendent un `ModelSchema` | ils rendent un `&'static ModelSchema` |
| `PasswordHandler::create_field` | supprimé : Runique ne l'appelait jamais |
| `delegate_to_field!` | supprimée |

**Migrer :** seulement pour du code qui emploie l'un de ces noms. Un `schema()` écrit à la main garde sa valeur dans un `LazyLock` et en rend une référence.

## Chemins de modules

Seul un `use` qui écrit l'un de ces chemins est à corriger : le prelude et les macros (`urlpatterns!`, `search!`, `context!`…) s'emploient comme avant. **Statut :** Stable.

### Ce qui quitte `runique::utils`

- `utils::aliases` → `runique::aliases`
- `utils::trad` → `runique::translation`
- `utils::mailer` → `runique::mailer`
- `utils::acme` → `runique::acme`
- `utils::password` → `runique::security::password`
- `utils::crypto::csrf` → `runique::security::csrf`
- `utils::crypto::csp_nonce` → `runique::security::headers::csp_nonce`
- `utils::crypto::session_cipher` → `runique::security::session_cipher`
- `utils::reset_token` → `runique::auth::reset_token`
- `utils::forms::sanitizer` → `runique::security::html::sanitizer`
- `utils::forms::parse_html` → `runique::forms::prisme::multipart`
- `utils::parse_bool` → `runique::forms::data::column_value::parse_bool`
- `utils::private_file` → `runique::atomic::private_file`
- `utils::config::env` → `runique::config::env`
- `utils::config::env::css_token` → `runique::config::asset_token::css_token`
- `utils::config::runique_log`, `utils::config::trace_ext` et `utils::init_error` → `runique::log`
- `utils::config::pk` (`Pk`) → `runique::schema`
- `utils::config::url_params` → `runique::http::url_params`
- `utils::resolve_ogimage` → `runique::config::server::listen::public_url`
- `utils::config::integrity` → `runique::templates::integrity`
- `utils::constante` → réparti chez ses propriétaires : `runique::auth::constants` (clés de session de l'utilisateur, `resource_key`), `runique::security::csrf` (`CSRF_TOKEN_KEY`), `runique::security::html::allowed_html` (`ALLOWED_TAGS`, `ALLOWED_ATTRS`, `RICH_CONTENT_FIELDS`), `runique::forms::constants` (`FORM_NAME_KEY`), `runique::flash::constants` (`FLASH_KEY`), `runique::templates::constants`, `runique::errors::constants`, `runique::admin::constants`
- `ASecurityCsp`, `APermissionsPolicy` et `new_serve` → supprimés

`runique::utils` ne garde que `PkOf`, qui était dans `runique::auth::gate`.

### Requête, contexte et templates

- `runique::context::request` → `runique::http::request`
- `runique::context::request_extensions` → `runique::http::extension`
- `RuniqueContext` → `runique::http::context`
- `AppError` → `runique::errors`
- `runique::context::tera::{contrib, form, static_tera}` → `runique::templates::filters` (les noms courts, `runique::templates::MarkdownFilter`…, restent)
- `runique::context::tera::url` → `runique::templates::url`
- `runique::app::templates` → `runique::templates::preprocess` (`preprocess`)
- `RequestSnapshot` (ex `RequestInfoHelper`) → `runique::errors`

### Routage et base de données

- `runique::macros::routeur` → `runique::router` (`urlpatterns!`, `view!`, `Routes`, `RouterExt`, `reverse`…)
- `runique::macros::bdd` → `runique::macros::database`
- `runique::migration::{column, foreign_key, hooks, index}` → `runique::schema::{column, foreign_key, hooks, index}`
- `runique::migration::primary_key` → `runique::schema::primary_key_def`
- `runique::migration::schema` → `runique::schema`
- `runique::db::runique_db` → `runique::db::test_db`

### Application et middlewares

- `runique::app::error_build` et `runique::errors::error` → `runique::errors` (`runique::app::BuildError` reste réexporté)
- `runique::app::AdminStaging` → `runique::admin::AdminStaging`
- `runique::app::{CorsConfig, CspConfig, PermissionsPolicyConfig}` → `runique::config::server::headers`
- `runique::app::{HostConfig, TrustedProxiesConfig}` → `runique::config::server::domains`
- `runique::middleware::{SecurityPolicy, HTMX_STYLE_HASHES, PermissionsPolicy, PermissionValue}` → `runique::config::server::headers`
- `runique::middleware::{HostPolicy, TrustedProxies}` → `runique::config::server::domains`
- `runique::middleware::{RateLimiter, ClientIp, HoneypotFieldName, CsrfTokenFunction}` et `runique::middleware::security::*` → `runique::security`
- `runique::middleware::rotate_csrf_token` → `runique::security::csrf::rotate_csrf_token`
- `runique::middleware::{CleaningMemoryStore, RuniqueSessionStore}` → `runique::auth::session::store`
- `runique::middleware::errors::error` → `runique::middleware::errors::error_pages`
- `runique::engine::core` → `runique::engine::runique_engine`

### Formulaires

- `forms::base` → `forms::traits::form_field` (`FormField`) et `forms::config::field_config` (`FieldConfig`)
- `forms::options` → `forms::config`
- `forms::field` → `forms::traits::runique_form` (`RuniqueForm`, `FormAccess`)
- `forms::model_form` → `forms::traits::model_form`
- `forms::extractor` → `forms::prisme::extractor` (`Prisme`)
- `forms::column_value`, `forms::form_data` → `forms::data::{column_value, form_data}`
- `forms::generic` → `forms::fields::generic`
- `forms::{renderer, validator}` → `forms::form::{renderer, validator}`
- `forms::fields::file::{AllowedExtensions, FileSize, FileUploadConfig, IntoUploadPath}` → `forms::fields::upload`

Les noms courts (`runique::forms::FormField`, `RuniqueForm`, `Prisme`…) ne changent pas.

### Authentification, admin, flash et tests

- `runique::auth::permissions::{groupe, rang, groupes_droits, users_groupes}` → `{group, rank, group_rights, user_groups}` (le prelude exporte `group` au lieu de `groupe`)
- `runique::auth::permissions::{pull_groupes_db, pull_droits_compte, prune_orphan_droits}` → `{load_user_groups, load_account_rights, delete_rights_of_removed_resources}`
- `runique::auth::{current_user, form, user_trait}` → `runique::auth::user::{current_user, forms, runique_user}`
- `runique::auth::{guard, meta}` → `runique::auth::{login_guard, model_meta}`
- `runique::auth::migrations_table` → `runique::table_runique` (`runique::migrations_table` reste)
- `runique::auth::gate::{check, decide, operation, proof, refusal, rights}` → `runique::auth::gate::decision::*`
- `runique::auth::gate::write` → `runique::auth::gate::write::guarded_write`
- `runique::admin::builder::admin_builder` → `builder::model_admin`
- `runique::admin::router::admin_router` → `router::routes`
- `runique::admin::config::config_admin` → `config::settings`
- `runique::admin::trad` → `runique::admin::translation`
- `runique::flash::{flash_manager, flash_struct}` → `{extractor, message}`
- `runique::runique_test::logic::{builder_test, expect_test, struct_test, transaction_test}` → `{builder, expect, outcome, transaction}`

## Tables du framework

### Noms anglais des groupes et des droits

**Statut :** En cours

**Avant**

```sql
SELECT nom FROM eihwaz_groupes WHERE responsable_id = 1;
```

**Après**

```sql
SELECT name FROM eihwaz_groups WHERE manager_id = 1;
```

| Avant | Après |
| --- | --- |
| `eihwaz_groupes`, `eihwaz_groupes_droits`, `eihwaz_users_groupes` | `eihwaz_groups`, `eihwaz_rights`, `eihwaz_users_groups` |
| `nom`, `responsable_id`, `repris_par` | `name`, `manager_id`, `taken_back_by` |
| `groupe_id`, `colonne`, `is_dirigeant` | `group_id`, `column_name`, `is_director` |
| clés `groupes`, `droits`, `users_groupes` | `groups`, `rights`, `users_groups` |
| `Rang::{Lambda, Dirigeant}` | `Rank::{Member, Director}` |
| `Groupe`, `GroupeModelForm` | `Group`, `GroupModelForm` |
| `CurrentUser::{rang, groupes, droits}` | `CurrentUser::{rank, groups, rights}` |
| `Permission::colonnes`, `ColumnRight::colonne` | `Permission::columns`, `ColumnRight::column_name` |

`create_eihwaz_groupes_table`, `create_droits_unique_par_groupe` et les autres fonctions de `migrations_table` suivent les mêmes noms. L'admin refuse un modèle du projet dont la table s'appelle `groups`, `rights` ou `users_groups`.

**Migrer :** convertir la base avec le script de son moteur, avant `runique migration up`, puis remplacer les noms dans le projet. Le [guide de la 4.0 à la 4.1](https://github.com/seb-alliot/runique/blob/main/docs/fr/MIGRATION-4.1.fr.md) donne les scripts et l'ordre. Dans un template, un test comme `{% if user.rang != "Lambda" %}` devient `{% if user.rank != "Member" %}` : rien ne signale l'ancien.

### Index des clés étrangères et de l'expiration des jetons

**Statut :** En cours

**Avant**

Sur Postgres et SQLite, plusieurs clés étrangères des tables du framework n'avaient pas d'index : `eihwaz_sessions.user_id`, `eihwaz_groups.manager_id`, `eihwaz_groups.taken_back_by` et `eihwaz_users_groups.group_id`. `eihwaz_reset_tokens.expires_at`, que la purge des jetons expirés filtre, n'en avait sur aucun moteur.

**Après**

Une nouvelle migration du framework, `m000000_000007_runique_eihwaz_indexes`, ajoute :

- un index `idx_{table}_{colonne}` par clé étrangère qu'aucun index ne couvre, sauf sur MySQL, qui indexe déjà chaque clé étrangère ;
- `idx_eihwaz_reset_tokens_expires_at`, sur les trois moteurs.

**Migrer :** lancer `runique makemigrations`, qui ajoute la migration au `lib.rs`, puis `runique migration up`.

## Ajouts, correctifs et sécurité

Cette page ne reprend que ce qui demande de changer du code. Les ajouts, les correctifs et les avis de sécurité de la version sont dans le [changelog de la 4.1.0](/releases?version=4.1.0).
