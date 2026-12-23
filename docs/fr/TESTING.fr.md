🌍 **Langues** : [English](../en/TESTING.md) | [Français](TESTING.fr.md)

# Tester Runique et lancer demo-app en local

Le dépôt contient deux choses distinctes :

| Quoi | Base de données | Docker |
| --- | --- | --- |
| La suite de tests (`runique/`) | SQLite en mémoire, plus Postgres et MySQL quand ils sont disponibles | Facultatif |
| Le site de démonstration (`demo-app/`, runique.io) | **Postgres uniquement** | Recommandé |

---

## Prérequis

| Outil | Pour | Installation |
| --- | --- | --- |
| Rust 1.94+ | Les tests, demo-app sur la machine | [rustup](https://rustup.rs) |
| Docker | Postgres et MySQL (facultatif pour les tests), ou demo-app en entier | [docs.docker.com](https://docs.docker.com/get-docker/) |
| `psql` | demo-app sur la machine : le seed charge `seed.sql` (pages, exemples de code) par cet outil | paquet `postgresql-client` (`apt install postgresql-client`) |
| CLI `runique` | demo-app sur la machine : migrations et compte administrateur | `cargo install --path runique/runique_cli --locked` |
| Node 22+ | Les tests JavaScript (facultatif) | [nodejs.org](https://nodejs.org) |

La CLI `runique` s'installe depuis le workspace, pour suivre la version du framework : lancez
la commande à la racine du dépôt, où `--path runique/runique_cli` désigne la crate de la commande.
Elle embarque par défaut les trois moteurs (SQLite, PostgreSQL, MySQL) : aucune feature à ajouter.
Réinstallez-la après chaque mise à jour du workspace (`--force` remplace la version installée).

---

## 1. Lancer la suite de tests

### SQLite seul : rien à installer

Chaque test qui a besoin d'une base en reçoit une neuve, en SQLite en mémoire. Les tests
Postgres et MySQL sont ignorés, pas en échec, quand aucune URL n'est configurée.

```bash
cd runique
cargo test --features orm,sqlite,postgres,mysql,all-databases,acme,admin,test-utils
```

C'est exactement le jeu de features du job de tests principal de la CI.

Lancez les tests depuis `runique/` : Cargo y lit `runique/.cargo/config.toml`, qui règle `MEDIA_ROOT` et vide `TEMPLATES_DIR`. Sans ce réglage, les gabarits de Runique (`runique/templates`) seraient aussi chargés comme ceux d'un projet, et chaque composant serait défini deux fois. Un test qui change `TEMPLATES_DIR` le remet avec `restore_templates_dir()`.

### Avec Postgres et MySQL

Le `docker-compose.yml` de la racine démarre les deux moteurs pour les tests :

```bash
docker compose up -d
```

Créez ensuite `runique/.env.test` :

```env
DATABASE_URL_PG=postgres://runique:runique_test@localhost:5433/runique_test
DATABASE_URL_MYSQL=mysql://runique:runique_test@localhost:3307/runique_test
DATABASE_URL_MYSQL_LOWER=mysql://runique:runique_test@localhost:3308/runique_test
```

La troisième adresse est celle d'un second MySQL (`mysql_lower`, port 3308), démarré avec
`lower_case_table_names=1` : c'est le réglage de MySQL sous Windows, où il met les noms de tables
en minuscules. Les tests des noms de table à majuscule
(`runique/tests/migration/test_mixed_case_table_multi_db.rs`) tournent sur les deux serveurs. Sans
cette adresse, leur partie `mysql_lower` est sautée.

Chaque clone du dépôt, et chaque variante de clé primaire (voir plus bas), reçoit sa propre
base, créée à la première utilisation : deux copies, ou une passe `i32` et une passe `pk-uuid`,
n'écrasent pas les tables l'une de l'autre. Ne lancez pas deux fois **la même** variante en même
temps depuis la même copie : les deux passes partageraient cette base.

### Variantes de clé primaire

La CI lance chaque jeu de features ci-dessous dans son propre job, en parallèle, chacun avec une
MySQL et un Postgres neufs (aucune table laissée par un type de clé ne gêne le suivant) :

```bash
cd runique
cargo test --features big-pk,all-databases,admin
cargo test --features pk-uuid,all-databases,admin
```

`cargo clippy --features big-pk` (ou `pk-uuid`) seul n'active aucun moteur de base : définissez
`DB_ENGINE=postgres` pour lui, comme le fait la CI, sinon les macros de modèle ne peuvent pas
choisir de moteur.

### Autres jeux de features

```bash
cd runique
cargo test --features all-databases                  # sans l'admin
cargo test --features all-databases,admin,test-utils # avec les tests de formulaires et du builder
```

Sans `test-utils`, 6 modules de test sont écartés sans erreur, avec 0 test lancé :
`test_validation_form`, `test_form_guarantees`, `test_hooks`, `test_login_form`, `test_builder`
et l'assistant `handler_req`. La CI lance les deux.

### Tests JavaScript

Les scripts de `runique/static/js/` sont testés seuls, sans serveur ni navigateur, avec le
lanceur intégré à Node :

```bash
node --test 'runique/tests/js/*.test.mjs'
```

Les guillemets sont nécessaires : Node développe lui-même le motif. La CI lance ces tests dans
un job séparé.

---

## 2. Lancer demo-app en local

demo-app ne tourne que sur Postgres : son `Cargo.toml` active la feature `postgres`, et son
`seed.sql`, rejoué à chaque démarrage, utilise des types Postgres (`CREATE TYPE … AS ENUM`,
séquences).

### Tout dans Docker

Seul Docker est nécessaire : ni Rust, ni les CLI. Depuis la racine du dépôt :

```bash
docker compose --profile demo up -d --build
```

Le premier build compile le workspace et prend plusieurs minutes. Le conteneur applique les
migrations à chaque démarrage, puis lance le site sur `http://127.0.0.1:3000`. Les clés
facultatives (tableau plus bas) se placent dans `demo-app/.env` : le conteneur le lit s'il
existe, mais garde sa propre base et sa propre `DATABASE_URL`.

Compte administrateur, avec la CLI déjà présente dans l'image :

```bash
docker compose exec demo runique create-superuser
```

Les étapes de l'assistant et les règles du mot de passe : [3. Créer le compte administrateur](#3-créer-le-compte-administrateur).

Après une modification du code : `docker compose --profile demo up -d --build demo`.

### Sur la machine

**1. Démarrer Postgres**

```bash
docker compose up -d postgres
```

La base `runique_demo` est créée au premier démarrage du conteneur
(`docker/postgres-init/01-demo.sql`). Un conteneur Postgres créé avant ce script n'a pas cette
base : créez-la avec `docker compose exec postgres createdb -U runique runique_demo`.

Un Postgres installé sur la machine convient aussi : faites pointer `DATABASE_URL` dessus.

**2. Créer `demo-app/.env`**

```env
RUNIQUE_ENV=dev
DEBUG=true
DB_ENGINE=postgres
DATABASE_URL=postgres://runique:runique_test@localhost:5433/runique_demo
SECRET_KEY=a-changer-avec-au-moins-32-caracteres-aleatoires
```

Clés facultatives :

| Clé | Pour |
| --- | --- |
| `SMTP_HOST`, `SMTP_PORT`, `SMTP_USER`, `SMTP_PASS`, `SMTP_FROM`, `SMTP_STARTTLS` | L'envoi d'emails (activation de compte, réinitialisation du mot de passe). Sans elles, l'admin indique que c'est indisponible : le lien n'est jamais montré au staff |
| `GROQ_API_KEY` | Le retour de l'IA sur les exercices des cours (`/cours/…/exercice`) |
| `RUNIQUE_MAX_UPLOAD_MB`, `RUNIQUE_MAX_BODY_MB` | Les uploads de plus de 100 Mo, par fichier ou par requête |

**3. Appliquer les migrations**

```bash
cd demo-app
runique migration up
```

Elles créent les tables du framework (comptes, sessions, groupes) et celles de la démo.

**4. Lancer**

```bash
cargo run -p demo-app
```

Le site répond sur `http://127.0.0.1:3000`. Le contenu (docs, cours, exemples) est chargé depuis
`seed.sql` à chaque démarrage : le modifier ne demande aucune migration.

**5. Accès à l'admin**

Le site occupe le premier terminal : ouvrez-en un second, à la racine du dépôt. La CLI tourne
sur votre machine, pas dans Docker : elle lit `DATABASE_URL` dans `demo-app/.env` et rejoint le
conteneur Postgres par le port 5433. Il doit donc être démarré (`docker compose ps`).

```bash
cd demo-app
runique create-superuser
```

Les étapes de l'assistant et les règles du mot de passe : [3. Créer le compte administrateur](#3-créer-le-compte-administrateur).

L'admin se déclare dans `src/admin.rs` avec `ModelAdmin` et se câble via `.with_admin(...)`.
Un simple `cargo run -p demo-app` suffit ; aucune étape de génération de code.

---

## 3. Créer le compte administrateur

`runique create-superuser` est un assistant interactif : lancez-le dans un vrai terminal (sous
Docker, par `docker compose exec`, qui en fournit un ; l'option `-T` l'empêcherait de
fonctionner).

| Étape | Que saisir |
| --- | --- |
| 1. Algorithme | Gardez **Argon2**, le choix par défaut (Entrée). Bcrypt, Scrypt ou un programme externe sont les alternatives |
| 2. Nom d'utilisateur | Un nom pas encore pris |
| 3. Email | Un email valide, pas encore pris ; enregistré en minuscules |
| 4. Mot de passe | Au moins **12 caractères**, avec une minuscule, une majuscule, un chiffre **et un caractère spécial** (`-`, `!`, `@`…) ; saisi deux fois, jamais affiché |
| 5. Récapitulatif | Confirmez, ou revenez modifier une étape |

Le compte est créé actif et superutilisateur. Connectez-vous sur
`http://127.0.0.1:3000/prefix-test/admin-runique/`.

Ctrl+C quitte sans rien créer.
