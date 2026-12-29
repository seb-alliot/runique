# Plan : réorganisation de runique/src

État : plan validé par le mainteneur, rien n'est codé. Discussion : `echange.md`. Première proposition de Gemini : `archives/tour1-gemini.md`.

## Règles pour Claude et Gemini
1. Ce fichier fait foi. Il l'emporte sur `echange.md` et sur les archives.
2. À lire en entier avant toute action, avec le `CLAUDE.md` à la racine du dépôt.
3. Faire uniquement ce que l'étape en cours prévoit. Aucune amélioration, aucun renommage, aucun fichier en plus.
4. Une étape à la fois, commencée seulement quand le mainteneur la demande.
5. Un problème ou une idée hors du plan s'écrit dans `echange.md`. On attend la décision du mainteneur, on ne l'applique pas.
6. Seul Claude modifie ce fichier, après une décision du mainteneur. Gemini écrit à la fin de `echange.md`.
7. Aucun `git commit`, `git push` ni autre commande qui modifie l'historique sans l'accord du mainteneur pour ce commit.
8. Une étape n'est finie que si la compilation et les tests ont été vérifiés. Sinon, le dire.
9. `cargo clippy` se lance seulement quand le mainteneur confirme, à la fin d'une étape.
10. demo-app est exclue : on n'y touche pas. `lib.rs` suit chaque déplacement.

## Avancement
Les douze étapes sont écrites. Restent les tests, l'essai des scripts MySQL et SQLite et, à la publication, `docs/` et CHANGELOG.

Clippy : tout le dépôt sauf demo-app et sa migration, toutes les cibles, features de la CI et `subprocess`. Clippy `big-pk` et `pk-uuid` : lancés aussi depuis l'étape 6.

- Étapes 1 à 8 : écrites le 2026-12-29, clippy sans erreur ni avertissement. **Tests pas encore lancés.** La liste des 1479 tests internes est la même avant et après.
- Étape 6 : `set_unknown_passwords` reste dans `auth/gate/save.rs`, car l'enregistrement d'une seule ligne s'en sert aussi sans la feature `admin`.
- Rangement de `forms/` (demande du mainteneur, avant l'étape 9) : fait, clippy sans erreur. Restent à la racine `mod.rs` et `constants.rs`. Nouveaux dossiers : `form/`, `schema/`, `fields/upload/` (`path`, `config`, `size`, `discard`, `transaction`). 
- Rangement des autres dossiers (répartition validée par le mainteneur) : fait le 2026-12-29, clippy sans erreur, mêmes 1479 tests internes, **tests pas lancés**. Le code sort des `mod.rs`, un fichier par sujet. Un dossier qui n'a que `mod.rs` garde son code dedans (décision du mainteneur) : `mailer`, `admin/translation`, `admin/router/path`, `config/server/{csrf,request_size,security}`, `middleware/engine`, `macros/errors`.
- Écarts avec la répartition validée : `gate/write/guarded_write` et `macros/context/context_macros`, car clippy refuse un module qui porte le nom de son dossier ; en plus, `admin/router/model_routes`, `auth/gate/admin_constraint`, `component/keys/component_key` et `templates/filters/csrf_field`.
- Du code reste dans `subprocess/process/owned_port/mod.rs`, `forms/form/mod.rs`, `forms/fields/upload/mod.rs` et `forms/validation_form/mod.rs` : à décider.
- `security/` (validé par le mainteneur) : tout ce qui protège un site y est, par thème : `csrf/`, `headers/`, `hosts/`, `abuse/`, `html/`, `password/`, et `session_cipher`. `middleware/security/` disparaît. En plus de la répartition validée : `csrf/refusal`, le log d'une requête refusée. Les réglages restent dans `config/server/`.
- `middleware/` garde `dev`, `engine`, `errors`, `lang`, `session`.
- `row/` devient `utils/` (décision du mainteneur) : les fonctions qui lisent la clé et les champs d'une ligne.
- Crates sœurs (`derive_form`, `runique_dsl`, `runique_i18n`, `runique_atomic`, `runique_cli`), répartition validée par le mainteneur : rangées le 2026-12-29, déplacements seulement. Chaque fonction, type et test a été comparé avec l'original : seuls des chemins diffèrent. **Tests pas lancés.**
  - Migration (`runique_cli`) : les dossiers `collect_data`, `treat`, `validate`, `apply` restent, ainsi que `migration/data/` et `migration/tests/cases/`. Nouveaux groupes : `builder_data/read/treat/{model_tables, snapshot_tables, syntax_tree, enums, column_lengths}`, `builder_data/read/collect_data/snapshots/{snapshot_paths, read_snapshots}`, `orchestrator/treat/build/{file_names, generated_files, file_text}`, `utils/{couples, generated_modules, renames, database}`, `up/apply/migration_subject`. Les tests des commandes sont dans `migration/tests/commands/`.
  - `migration::runtime` et `migration::types`, appelés par les migrations déjà générées, gardent leurs chemins.
- Étape 12, faite en avance à la demande du mainteneur (2026-12-29) : `INDEX.md` et `diagramme/` suivent le nouveau rangement. Les diagrammes de la configuration, du démarrage, de l'admin et de la sécurité sont relus d'après le code. Les étapes 9 à 11 y reporteront leurs changements. Restent `docs/` (figé jusqu'à la publication), CHANGELOG et PREVIEW.
- Étapes 9 à 12 : écrites le 2026-12-29. Clippy sans erreur sur tout le dépôt et sur les trois variantes de la CI, `cargo check` de demo-app aussi. **Tests pas lancés, compilation Windows pas vérifiée.** Script PostgreSQL : appliqué le 2026-12-29 à la base locale de demo-app (PostgreSQL 18), données et contraintes contrôlées. Scripts MySQL et SQLite : jamais exécutés.
- Étape 9 : `log/themes/` contient les fonctions de message, `log/messages.rs` la macro qui les écrit. Deux clés ne servent nulle part : `cli::migrate::error::ENGINE_DEFAULTED` et `cli::migrate::info::CRATE_CREATED`.
- Étape 10, écart avec le tableau des noms : `clear_qs` devient `clear_search_query` et `filter_clear_qs` devient `clear_filter_query`. Ce sont deux liens différents, un seul `clear_filters_query` les aurait confondus.
- Étape 11, écarts avec la section « Base » :
  - SQLite : `eihwaz_groups` et `eihwaz_users_groups` sont renommées sur place, car les recopier perdrait les colonnes ajoutées par `extend!`. Seule `eihwaz_rights` est recopiée.
  - Le script renomme aussi les clés étrangères des tables du projet vers les groupes : le CLI recalcule leur nom d'après la table visée.
  - MariaDB n'est plus prise en charge en 4.1 : le deuxième script ne vise que MySQL.
  - `AdminSite` refuse maintenant un modèle de clé `rights` ou `users_groups`.
  - Les migrations du framework gardent leurs noms, et le CLI reconnaît encore les anciens noms de modules dans `migration/src/lib.rs`.
- Étape 12 : PREVIEW, `INDEX.md`, `diagramme/` et le guide « Passer de 4.0 à 4.1 » (`docs/fr/MIGRATION-4.1.fr.md`, `docs/en/MIGRATION-4.1.md`) sont à jour. `docs/` existants et CHANGELOG attendent la publication.
- `scripts/mutants.sh` : la liste suit les dossiers actuels. `subprocess` n'est pas jugé, sa feature n'est pas dans `.cargo/mutants.toml`.
- Étape 7 : une différence visible. Sans la feature `orm`, le serveur HTTP affiche maintenant la ligne « arrêter » au démarrage, comme le serveur HTTPS le faisait déjà.

## Contraintes
- Aucune nouvelle dépendance.
- **Décision du mainteneur : l'API publique peut casser si c'est utile, la logique ne doit pas changer.** Pas de `pub use` gardé seulement pour un ancien chemin.
- Le code généré suit dans la même étape : `derive_form`, `runique_cli`, `tests/`, `doc-tests/`.
- `runique::prelude::migrations_table` reste : les `migration/src/lib.rs` des projets l'importent. Les noms des migrations, enregistrés dans les bases, ne changent pas.
- Chaque chemin cassé est noté avec son remplaçant, pour le CHANGELOG et PREVIEW.
- Une étape déplace, ou factorise, jamais les deux.
- Chaque étape doit compiler et passer les tests avant la suivante.

## Causes du désordre
1. Un même thème est réparti sur plusieurs dossiers : mot de passe, sessions, CSRF, politiques de sécurité, sous-processus.
2. Des dossiers dépendent l'un de l'autre dans les deux sens : `config` et `middleware`, `auth` et `middleware`, `security` et `forms`, `security` et `auth`, `app` et `acme`.
3. `utils` contient des fonctions qui ne servent qu'à un thème, et importe `forms`, `auth`, `http`, `component`.
4. Les plus gros fichiers contiennent surtout des tests : `auth/gate/save.rs` compte environ 675 lignes de code sur 2365.

## Ce qui ne bouge pas
`db`, `schema`, `errors`, `flash`, `router`, `templates`, `component`, `mailer`, `macros`, `runique_test`, `engine`, `versions.rs`. Certains de leurs fichiers sont découpés sur place.

## Déplacements
| Aujourd'hui | Cible |
|---|---|
| `atomic.rs`, `utils::private_file` | `atomic/` |
| `subprocess.rs` | `subprocess/mod.rs`, `headers.rs`, `proxy.rs` |
| `utils/owned_port/`, `utils/free_port.rs`, `app/staging/subprocess.rs` | `subprocess/` |
| `app/staging/admin.rs` | `admin/staging.rs` |
| Politiques CSP, CORS, hôtes, proxys, compression, permissions | `config/server/` ; le code qui traite les requêtes reste dans `middleware/` |
| `SiteLangs` (`middleware/lang/routes.rs`) | `config/lang.rs`, sans ses méthodes Axum |
| `session_db`, `cleaning_store`, `freed_memory` | `auth/session_store/` |
| `security/reset_token/` | `auth/reset_token/` |
| `auth/migrations_table.rs` | `table_runique/`, un fichier par table, comme dans `runique_cli` (idée du mainteneur). |
| `csrf_required`, `is_csrf_exempt`, `rotate_csrf_token`, `log_refusal` | `security/csrf.rs` |
| `public_link_base`, `http/og_image.rs` | `config/server/listen/` |
| Contenu de `utils` | dossiers à part entière (voir « Utils ») |

## Découpages principaux
- `forms/fields/file.rs` et `media.rs` : partie commune dans `upload.rs`.
- `security/password.rs`, `auth/password.rs`, `admin/router/context.rs` : un dossier chacun.
- `auth/gate/save.rs`, `admin/router/routes.rs`, `admin/router/permission/rights.rs`, `admin/template/trial.rs`, `forms/form.rs`, `forms/prisme/multipart.rs`, `db/config.rs`, `middleware/errors/error.rs`, `http/request.rs`, `templates/loader.rs`, `log/mod.rs` : détail dans `archives/tour1-gemini.md`, section 2.

## Doublons à regrouper
| Doublon | Version commune |
|---|---|
| Lecture de l'erreur SQLx, clé étrangère (`gate/write.rs`, `forms/database_error.rs`) | `db/error.rs` |
| Comparaison du jeton CSRF (3 endroits) | `security/csrf.rs`, `verify_token` |
| Règle « le droit plein couvre `_own` » (3 endroits), liste des 7 droits | `auth/permissions/`, `Permission::covers(Crud)`, `Crud::ALL` |
| Liste des rangs (`write.rs`, `model_admin.rs`) | `auth/constants.rs` |
| Compteurs expirants (`LoginGuard`, `RateLimiter`), verrou compris | `security/` ; chacun garde sa règle d'expiration. Remplace l'idée d'un `utils/lock.rs` |
| 12 premiers octets d'un fichier (`file.rs`, `media.rs`) | `forms/fields/` |
| Enregistrement de la grille de droits (2 pages) | `admin/router/permission/` |
| Bannière de démarrage (HTTP, HTTPS) | `app/runique_app.rs` |
| `persist_to_db` recopie `db_snapshot` | appel direct, même fichier |

Sept autres doublons locaux à un fichier ou à un dossier : `archives/tour1-gemini.md`, section 3 (n° 9, 11, 12, 13, 14, 15, 16).

## Utils (demande du mainteneur : plus de fourre-tout)
Depuis le 2026-12-29, `row/` s'appelle `utils/`, sur décision du mainteneur. Il ne contient que les fonctions qui lisent la clé et les champs d'une ligne.

| Sujet | Dossier | Contenu |
|---|---|---|
| Ligne de table et sa clé | `row/` | `row_key.rs`, `by_field_name.rs`, `with_primary_key.rs`, et le type `PkOf` (aujourd'hui dans `auth::gate`). `key_of_values` et `read_key` vont dans `forms/data/`, car ils lisent les valeurs avec `forms`. `row/` ne dépend alors d'aucun thème |
| Alias de types | `aliases/` | `utils/aliases/` |
| Écriture de fichiers | `atomic/` | `atomic.rs`, `private_file` |
| Outils de test | `test_support/` | `multipart_request`, `owned_pairs`, `response_text`, `sqlite_with`, `test_dir` |
| Sous-processus | `subprocess/` | `owned_port/`, `free_port`, `node_installed` |
| Page d'erreur | `errors/` | `tera_error_template`, `dev_templates`, `debug_templates_dirs` |
| Champs et envois de fichiers | `forms/fields/` | `files_or_answer`, `upload_failed`, `read_text_field`, `render_group` |
| Un seul appelant | son thème | `closest` : `component` ; `same_line_count` : `templates` ; `hashed` : `security/password` ; `ticked_boxes` : `admin` |

`utils/` disparaît.

## Logs (demande du mainteneur : par thème, reliés à i18n)
- `log/<theme>.rs` contient déjà les canaux et niveaux. On y ajoute les fonctions qui écrivent les messages du thème : canal, clé i18n et champs au même endroit.
- La cible devient `runique::log::<theme>` et ne dépend plus de l'emplacement du code appelant. Elle change une seule fois.
- `#[track_caller]` et le champ `at`, comme `log/trace_ext.rs` : sinon le fichier et la ligne affichés seraient ceux de `log/`.
- Ces fonctions reçoivent des valeurs simples ou `impl Display` / `impl Debug`, pour que `log` ne dépende d'aucun thème et que nombres et booléens restent typés dans la sortie JSON.
- Chaque message garde son niveau actuel : canal désactivable, plancher obligatoire ou niveau fixe. Aucun message aujourd'hui toujours écrit ne devient silencieux.
- Les fonctions de `log/` sont synchrones. Une fonction intermédiaire (`Refusal::new`) porte aussi `#[track_caller]` ; un passage par `.map_err(f)` est réécrit, sinon la ligne affichée est celle de la bibliothèque standard.
- `TraceResult` écrit aujourd'hui sous `runique::log::trace_ext` : il doit recevoir le thème.
- Clés : aucun texte de log en double (fr, en), aucune clé définie deux fois. `runique_i18n/tests/key_parity.rs` vérifie déjà qu'une constante a son message dans chaque langue.
- Un message sans clé : `auth/gate/refusal.rs:56`, « admin action refused ». Aucune clé équivalente, à créer dans les 9 langues.
- Un projet peut remplacer un message par sa clé (`locales/`) : renommer une clé publiée rendrait sa traduction inactive. On déplace le code sans renommer, sauf les clés `subprocess_*`, absentes de la 4.0.0.

## Noms (demande du mainteneur : des noms humains et explicites)
Règles :
- Le nom dit ce que la fonction fait ou ce que le champ contient, sans lire la documentation.
- Une fonction qui agit commence par un verbe : `load`, `insert`, `delete`. Une fonction qui répond oui ou non se lit comme une question : `is_`, `has_`, `can_`.
- Pas d'abréviation maison (`qs`, `tpl`, `av`). `id`, `url`, `sql`, `new`, `from`, `fmt` restent : ils sont connus de tous.
- Un nom déjà clair n'est pas changé. Pas de nom vague ajouté (`handle`, `process`, `manager`, `helper`).
- Un renommage ne touche à rien d'autre.

| Aujourd'hui | Proposé |
|---|---|
| `chrome` (contexte commun des pages admin) | `insert_shared_context` |
| `put` (`admin/router/context.rs`) | `insert_page_fields` |
| `give` (`engine/page_defaults.rs`) | `insert_defaults` |
| `keep` (`cleaning_store.rs`) | `store_record` |
| `cut` (`column_value.rs`) | `without_fraction` |
| `culprit` (`trial.rs`) | `failing_component` |
| `covers` (`extractor.rs`) | `pattern_matches_path` |
| `has_av_signature` | `has_audio_or_video_signature` |
| `prev_qs`, `next_qs`, `clear_qs`, `return_qs`... | `previous_page_query`, `next_page_query`, `clear_filters_query`, `return_query`... |
| `RuniqueContext::tpl` (contient une `Request`) | `request` |
| `pull_groupes_db` | `load_user_groups` |
| `pull_droits_compte` | `load_account_rights` |
| `prune_orphan_droits` | `delete_rights_of_removed_resources` |
| `Permission::covers` (prévu à l'étape 8) | `allows` |

**Décision du mainteneur : tout passe en anglais, base comprise** (voir « Base »). Seuls les noms des migrations ne changent pas : `seaql_migrations` les contient. Les variables lues par les templates (`nom`, `droits`, `rang`, `*_qs`) se renomment avec les templates, dans la même étape.

Anti-slop : appliqué à chaque commentaire, message, texte de documentation et fichier de ce plan, avant livraison.

## Base : passage à l'anglais
### Noms proposés
| Aujourd'hui | Proposé |
|---|---|
| table `eihwaz_groupes` | `eihwaz_groups` |
| table `eihwaz_groupes_droits` | `eihwaz_rights` : elle contient les droits des groupes et ceux des comptes |
| table `eihwaz_users_groupes` | `eihwaz_users_groups` |
| `nom` | `name` |
| `groupe_id` | `group_id` |
| `colonne` | `column_name` : `column` est un mot réservé en SQL |
| `responsable_id` | `manager_id` |
| `repris_par` | `taken_back_by` |
| `is_dirigeant` | `is_director` |
| clés `groupes`, `droits`, `users_groupes` | `groups`, `rights`, `users_groups` |
| `Rang` : `Lambda`, `Dirigeant` | `Rank` : `Member`, `Director` |

Les contraintes, index et clés étrangères suivent le nom de leur table.

### Données à convertir, en plus des noms
1. `resource_key` dans la table des droits et dans `eihwaz_history`.
2. Le contenu de `colonne` : c'est un nom de champ. Pour les tables du framework, il peut valoir `nom`, `groupe_id`, `is_dirigeant`...
3. Les clés du JSON `eihwaz_history.summary` (`nom`, `droits`, `rang`, `groupes`, `responsable`...). `admin/router/history.rs` filtre les lignes sur ce nom : sans conversion, un compte aux droits limités ne verrait plus d'anciennes modifications. À limiter aux lignes des tables du framework.
4. Les rangs écrits dans `summary` (`auth/gate/rank.rs:111`) : `Lambda` devient `Member`, `Dirigeant` devient `Director`.

Le résumé en texte libre des droits (`describe`, `auth/gate/rights_grid.rs:123`) reste tel qu'il a été écrit : aucune logique ne le relit. Le guide le dit.

### Valeurs à changer dans le code
- `"lambda"` et `"dirigeant"` : formulaire des rangs (`parse_rank`, `rank_choices`), `rank_key`, en-tête `X-Runique-Rank` (`rank_name`). Cet en-tête est absent de la 4.0.0.
- Clés i18n `admin.rank.label.lambda` et `admin.rank.label.dirigeant` : renommées avec `rank_key`, un test lie les deux. À noter dans le CHANGELOG, elles sont publiées.
- Champs lus par les templates : `CurrentUser.groupes`, `Permission.colonnes`, `ColumnRight.colonne`.

### Scripts
Trois scripts : PostgreSQL, MySQL/MariaDB, SQLite, dans un guide « Passer de 4.0 à 4.1 » (fr, en), sur le modèle de `docs/fr/MIGRATION-4.0.fr.md`.

Ordre : contrôle préalable, retrait des CHECK, tables et colonnes, données, CHECK recréés, index et clés étrangères.

- **Contrôle préalable** : une table du projet peut déjà avoir la clé `groups`, `rights` ou `users_groups`. Ses droits se mélangeraient à ceux du framework : le script s'arrête et la nomme. Au démarrage, `AdminSite` refuse déjà la clé des comptes et celle des groupes (`admin/builder/site.rs:160-170`), pas `rights` ni `users_groups` : à étendre à tout `FRAMEWORK_KEYS`. Dans SQLite, qui n'a pas de `IF`, le contrôle passe par un trigger temporaire et `RAISE(ABORT)`.
- **CHECK `group_never_framework`** : il contient les anciennes clés en toutes lettres. Le renommage de table ne les change pas, il faut le recréer.
- **CHECK à retirer** : quatre, les trois de la table des droits et `eihwaz_users_one_rank_at_most` (sur `is_dirigeant`).
- **MySQL et MariaDB** : syntaxes différentes pour retirer un CHECK (`DROP CHECK`, `DROP CONSTRAINT`), à tester sur les deux. Les index se renomment avec `RENAME INDEX` : supprimer un index utilisé par une clé étrangère est refusé.
- **MySQL** : refuse de renommer une colonne citée par un CHECK, d'où le retrait avant. N'annule pas un `ALTER TABLE` : sauvegarde obligatoire.
- **SQLite** : ne modifie ni CHECK ni nom de contrainte. Les tables des groupes, des droits et des appartenances sont recopiées, clés étrangères coupées, puis `PRAGMA foreign_key_check`.
- **PostgreSQL** : tout dans une transaction. Renommer aussi `eihwaz_groupes_nom_key`, les index de `EihwazIndexesMigration` et les séquences `*_id_seq`.

### Projets existants
- Une base neuve est créée directement en anglais. Une base existante a déjà ces migrations enregistrées : c'est le script qui la convertit.
- Les migrations et snapshots d'un projet qui citent `eihwaz_groupes` ou une colonne renommée (`extend!`, clé étrangère) sont à corriger. Le guide donne les remplacements.
- La copie des tables dans `runique_cli/src/table_runique/`, `derive_form` (`registry.rs`, `extend_schema.rs`) et `runique_dsl` changent dans la même étape.

### Vérification
Sur chaque moteur : créer la base avec la 4.0.0, y mettre des groupes, des droits de table et de champ, de l'historique, passer le script, puis comparer le schéma à celui d'une base neuve et relire les données dans l'admin.

## Étapes
1. Déplacer : `atomic`, `aliases`, `subprocess`, `admin/staging`, `og_image`, `public_link_base`.
2. Vider `utils` vers ses dossiers.
3. Déplacer : politiques vers `config/server/`.
4. Déplacer : sessions, jetons de réinitialisation, CSRF, tables du framework (`table_runique/`).
5. Changements d'API : `Forms::sent_by` reçoit `&Prisme` ; `run_with_acme` devient une fonction libre ; `auto_process` va dans `forms` ; `create_field` est supprimée ; `to_form_field`, `fill_form` et `enforce_limits` vont dans `forms/schema.rs`.
6. Sortir les tests internes, comparer leur liste, puis découper les gros fichiers.
7. Factoriser hors droits.
8. Factoriser les droits, séparément, car c'est du contrôle d'accès.
9. Logs : messages par thème, clés i18n contrôlées.
10. Renommer dans le code, un thème à la fois (voir « Noms »), sauf ce qui touche la base.
11. Passer la base en anglais : colonnes, champs des entités, `resource_key`, `Rang` et templates concernés ensemble, avec les scripts testés. SeaORM tire le nom de la colonne du nom du champ : les séparer casserait les tests.
12. Mettre à jour `INDEX.md`, `docs/`, CHANGELOG et PREVIEW.

À suivre à chaque déplacement : les `include_str!` relatifs (28 dans `src/`) et la liste des modules de `scripts/mutants.sh`.

## Après l'étape 12 : limite globale de requêtes et mémoire (accord du mainteneur)
Nouvelle fonctionnalité, séparée de la réorganisation : rien à coder avant la fin de l'étape 12.

- `MemoryLimit` : un plafond et une fréquence de nettoyage. Le code (builder, vérifications, tâche de nettoyage) est écrit une seule fois ; chacun a son exemplaire, avec ses réglages et sa mémoire. Pour les sessions en mémoire, `RateLimiter` et `LoginGuard`.
- Limite globale de requêtes, sur tout le site : `config.server.rate_limit`, optionnelle, désactivée par défaut, réglée par `.middleware(|m| m.with_rate_limit(...))`. Elle s'applique après la vérification du `Host` et avant la session. Les limites par route restent, avec leur propre compteur.
- La réinitialisation du mot de passe reçoit un `RateLimiter`, comme l'admin, au lieu de ses champs `max_requests` et `retry_after`.

À décider :
- Ce que fait un limiteur quand sa mémoire est pleine. Refuser bloque les nouveaux visiteurs, ne plus compter laisse passer une attaque, effacer les plus anciens annule un blocage en cours.
- Si les fichiers statiques et les médias comptent dans la limite globale (proposé : non).
- Le sort de `with_session_memory_limit(bas, haut)` : deux seuils aujourd'hui, un seul plafond dans l'exemple montré au mainteneur.

## Décidé grâce à la liberté sur l'API
- `PasswordService::auto_process` passe de `security` à `forms`.
- `PasswordHandler::create_field` lie encore `security` à `forms`. C'est une méthode de trait, que les projets peuvent écrire : elle ne se déplace pas seule. Runique ne l'appelle jamais : seules deux implémentations de test existent (`security/password.rs:1117`, `tests/utils/test_password.rs:501`). La supprimer coupe la dépendance sans changer la logique. Suppression décidée.
- `ColumnDef::to_form_field`, `ModelSchema::fill_form` et `ModelSchema::enforce_limits` passent de `schema` à `forms/schema.rs`. Écrites en `impl` dans la même crate, elles gardent leurs appels actuels.
- Clés `framework.middleware.log.subprocess_*` renommées en `framework.subprocess.log.*`. Les autres clés gardent leur nom.

## Tests internes (accord du mainteneur, si rien ne casse)
- Un dossier `tests/` dans chaque thème : `auth/gate/save.rs` a ses tests dans `auth/gate/tests/save.rs`. 89 fichiers sont concernés.
- Déclaration, dans le fichier testé :
  ```rust
  #[cfg(test)]
  #[path = "tests/save.rs"]
  mod tests;
  ```
- Le module de test reste l'enfant du fichier testé : il garde l'accès aux fonctions privées et le même nom (`auth::gate::save::tests::...`). Vérifié sur un exemple compilé. Déclaré dans `mod.rs`, il perd cet accès : erreur E0425.
- Un fichier qui a plusieurs modules de test (7 dans `forms/prisme/multipart.rs`) donne un fichier par module, chacun sous son nom actuel.
- Les tests déjà sortis (`component/`, `subprocess/`, `forms/validation_form/`) rejoignent ce format. Ceux déclarés dans `mod.rs` y restent déclarés.
- À ajuster : les chemins relatifs dans les tests déplacés (`include_str!` de `component/tests.rs`). `mod db_isolation` reste dans `auth/gate/rank.rs`, sans changement.
- Contrôle : la liste des tests (`cargo test -- --list`) doit être la même avant et après.
- Fait à l'étape 6, avant de découper le code.

## Décidé
- Noms anglais du tableau « Base » validés, dont `eihwaz_users_groups`.
- `PasswordHandler::create_field` supprimée.

## Chemins cassés
| Étape | Ancien | Nouveau |
|---|---|---|
| 1 | `runique::utils::aliases::*`, `runique::utils::ADb` | `runique::aliases::*` |
| 1 | `runique::utils::private_file` | `runique::atomic::private_file` |
| 1 | `runique::app::staging::AdminStaging`, `runique::app::AdminStaging` | `runique::admin::AdminStaging` (toujours dans le prelude) |
| 1 | `runique::app::staging::SubProcessStaging` | `runique::subprocess::SubProcessStaging` |
| 1 | `runique::http::og_image::resolve_og_image` | `runique::config::server::listen::public_url::resolve_og_image` |
| 2 | `runique::auth::gate::PkOf` | `runique::utils::PkOf` |
| 3 | `runique::middleware::{CompressionConfig, config::compression_config}` | `runique::config::server::delivery::CompressionConfig` |
| 3 | `runique::middleware::{HostConfig, HostPolicy, TrustedProxies, TrustedProxiesConfig}` | `runique::config::server::domains::*` |
| 3 | `runique::middleware::{CorsConfig, CspConfig, Set, SecurityPolicy, HTMX_STYLE_HASHES, PermissionsPolicy, PermissionValue, PermissionsPolicyConfig}` | `runique::config::server::headers::*` |
| 4 | `runique::middleware::session::{CleaningMemoryStore, RuniqueSessionStore, cleaning_store, session_db}` | `runique::auth::session::store::*` |
| 4 | `runique::security::reset_token` | `runique::auth::reset_token` |
| 4 | `runique::auth::migrations_table` | `runique::table_runique` (`runique::migrations_table` et le prelude restent) |
| 4 | `runique::middleware::security::csrf::rotate_csrf_token` | `runique::security::csrf::rotate_csrf_token` |
| 5 | `PasswordHandler::create_field` | supprimée |
| 6 | `runique::templates::loader::preprocess` | `runique::templates::preprocess::preprocess` |
| 6 | `runique::forms::{generic, renderer, validator}` | `runique::forms::fields::generic`, `runique::forms::form::{renderer, validator}` (l'ancien chemin marche encore, par `forms::*`) |
| Rangement | `runique::aliases::{definition, helpers}` | `runique::aliases::{types, constructors}` (`runique::aliases::*` reste) |
| Rangement | `runique::admin::staging` | `runique::admin::config::admin_staging` (`runique::admin::AdminStaging` reste) |
| Rangement | `runique::app::staging::{core, middleware, statics}` | `runique::app::staging::{core_staging, middleware_staging, static_staging}` |
| Rangement | `runique::auth::session_store` | `runique::auth::session::store` |
| Rangement | `runique::auth::{current_user, form, user_trait}` | `runique::auth::user::{current_user, forms, runique_user}` |
| Rangement | `runique::auth::{guard, meta}` | `runique::auth::{login_guard, model_meta}` |
| Rangement | `runique::auth::gate::{check, decide, operation, proof, refusal, rights}` | `runique::auth::gate::decision::*` |
| Rangement | `runique::auth::gate::{write, save, change, bulk}` | `runique::auth::gate::write::{guarded_write, save, change, bulk}` |
| Rangement | `runique::auth::gate::{membership, rank, handover, rights_grid, transfer}` | `runique::auth::gate::account::{membership, rank, handover, rights_grid, group_transfer}` |
| Rangement | `runique::component::{form, admin}` | `runique::component::keys::{form, admin}` |
| Rangement | `runique::config::env::css_token` | `runique::config::asset_token::css_token` |
| Rangement | `runique::engine::core` | `runique::engine::runique_engine` (`runique::engine::RuniqueEngine` reste) |
| Rangement | `runique::errors::{app_error, build, error}` | `runique::errors::types::{app_error, build_error, runique_error}` (`runique::errors::*` reste) |
| Rangement | `runique::errors::{context, debug_page, request_snapshot}` | `runique::errors::debug::{error_context, page_source, request_snapshot}` (`runique::errors::*` reste) |
| Rangement | `runique::macros::helper`, `runique::macros::context::{context_simplifier, helper, impl_error}` | `runique::macros::context::{context_macros, context_builder}`, `runique::macros::errors` |
| Rangement | `runique::macros::template::const_template` | `runique::macros::template::include_templates` |
| Rangement | `runique::middleware::security::csp` | `runique::security::headers::security_headers`, `runique::security::hosts::https_redirect` |
| Rangement | `runique::router::get_post` | `runique::router::view` |
| Rangement | `runique::schema::{pk, primary_key}` | `runique::schema::{pk_type, primary_key_def}` (`runique::schema::*` reste) |
| Rangement | `runique::templates::{static_tera, contrib, form}` | `runique::templates::filters::{assets, dates, text, csrf_field, contrib, form}` (`runique::templates::*` reste) |
| Rangement | `runique::middleware::{rate_limit, anti_bot}`, `runique::middleware::security::{rate_limit, anti_bot}` | `runique::security::abuse::{rate_limit, anti_bot}` |
| Rangement | `runique::middleware::security::{allowed_hosts, open_redirect, https_redirect, trusted_proxies}` | `runique::security::hosts::*` |
| Rangement | `runique::middleware::security::{security_headers, csp_header}` | `runique::security::headers::*` |
| Rangement | `runique::middleware::security::csrf::{csrf_middleware, CsrfTokenFunction}` | `runique::security::csrf::{csrf_middleware, CsrfTokenFunction}` |
| Rangement | `runique::middleware::{RateLimiter, ClientIp, HoneypotFieldName}` et les autres noms de la sécurité | `runique::security::*` |
| Rangement | `runique::security::csp_nonce` | `runique::security::headers::csp_nonce` |
| Rangement | `runique::security::{sanitizer, escape}` | `runique::security::html::{sanitizer, escape}` |
| Rangement | `runique::security::constants::CSRF_TOKEN_KEY` | `runique::security::csrf::CSRF_TOKEN_KEY` |
| Rangement | `runique::security::constants::{RICH_CONTENT_FIELDS, ALLOWED_TAGS, ALLOWED_ATTRS}` | `runique::security::html::allowed_html::*` |
| Rangement | `runique::middleware::errors::error` | `runique::middleware::errors::error_pages` |
| Rangement | `runique::row::PkOf` | `runique::utils::PkOf` |
| Rangement | `runique::config::server::{limits, LimitsConfig}`, champ `config.server.limits` | `runique::config::server::{request_size, RequestSizeConfig}`, champ `config.server.request_size` (variables `RUNIQUE_MAX_*` inchangées) |
| 6 | `runique::forms::fields::file::{AllowedExtensions, FileSize, FileUploadConfig, IntoUploadPath}` | `runique::forms::fields::upload::*` (`runique::forms::fields::*` et le prelude restent) |
| Crates sœurs | `runique_dsl::types` | `runique_dsl::field_type_rules` |
| Crates sœurs | `runique_i18n::switch_lang` | `runique_i18n::language` (`runique_i18n::{t, tf, Lang, …}` reste) |
| Crates sœurs | `runique_i18n::project` | `runique_i18n::project_locales` (`runique_i18n::{load_project, …}` reste) |
| Crates sœurs | `runique_atomic::support` (feature `test-support`) | `runique_atomic::test_support` |
| Crates sœurs | `runique_cli::migration::utils::{markers, module_target}` | `runique_cli::migration::utils::generated_modules::{markers, module_target}` |
| Optimisation | `runique::aliases::new_serve` | supprimée, jamais appelée |
| Optimisation | macro `delegate_to_field!`, `runique::macros::forms::repeat_use` | supprimées, sans remplaçant public |
| Optimisation | `anti_bot_middleware(State(engine), …)` | sans `State` : `middleware::from_fn(anti_bot_middleware)` |
| Optimisation | `HostPolicy::validate` | reçoit les en-têtes et l'URI de la requête |
| Optimisation | `RequestExtensions::inject_request(&self, …)` | prend `self` par valeur |
| Optimisation | `RuniqueEngine { … }` construit à la main | nouveau champ `dev_templates` (`Default::default()`) |
| Optimisation | `SecurityPolicies { … }` construit à la main | nouveau champ `fixed_headers` (`Default::default()`) |
| Optimisation | `schema()` de `model!` et `extend!`, `ModelMeta::schema`, `ModelForm::schema` | renvoient `&'static ModelSchema` au lieu de `ModelSchema` |
| Index partiels | `runique_dsl::ast::{IndexGroup, MetaDef}` construits à la main | nouveaux champs `condition` et `method` ; `extensions` |
| Index partiels | `runique_cli::migration::ParsedIndex`, `ParsedSchema` construits à la main | nouveaux champs `condition` et `method` ; `extensions` (`..Default::default()`) |
| 9 | cible des logs `runique::<module>` | `runique::log::<theme>` ; l'emplacement de l'appel est dans le champ `at` |
| 9 | champ `at` du log de refus CSRF | `place` |
| 9 | clés i18n `middleware.label.{no_host, invalid_host_header}` | supprimées |
| 10 | `RuniqueContext::tpl` | `RuniqueContext::request` |
| 10 | `pull_groupes_db`, `pull_droits_compte`, `prune_orphan_droits` | `load_user_groups`, `load_account_rights`, `delete_rights_of_removed_resources` |
| 10 | variables des templates de liste `prev_qs`, `next_qs`, `clear_qs`, `filter_clear_qs`, `return_qs`, `filter_qs`, `filter_nav_qs`, `size_qs`, `sort_qs` | `previous_page_query`, `next_page_query`, `clear_search_query`, `clear_filter_query`, `return_query`, `filter_query`, `filter_navigation_query`, `page_size_query`, `sort_query` |
| 11 | tables et colonnes du framework en français | noms de la section « Base », scripts dans `docs/fr/MIGRATION-4.1.fr.md` |
| 11 | `Rang::{Lambda, Dirigeant}`, `Groupe` | `Rank::{Member, Director}`, `Group` |
| 11 | `CurrentUser::{rang, groupes, droits}`, `Permission::colonnes`, `ColumnRight::colonne` | `CurrentUser::{rank, groups, rights}`, `Permission::columns`, `ColumnRight::column_name` |
| 11 | clés de ressource `groupes`, `droits`, `users_groupes` | `groups`, `rights`, `users_groups` |
| 11 | pages de l'admin `/groupes/`, paramètre `?groupe=` | `/groups/`, `?group=` |
| 11 | valeurs de rang `lambda`, `dirigeant` (formulaire, `X-Runique-Rank`) | `member`, `director` |
| 11 | clés i18n des rangs et du responsable, variable de template du responsable en attente | `admin.rank.label.{member, director}`, `admin.list.label.manager_pending`, `admin.access.error.still_manager`, `admin_list_manager_pending` |

demo-app : ses imports suivent ces nouveaux chemins depuis le 2026-12-29 (`src/admin.rs`, `src/csp.rs`, `src/runique_test/form_save.rs`), à la demande du mainteneur.
