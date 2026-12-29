# Passe d'optimisation

Relevé du 2026-12-29 sur `eafb1a640`. Les 26 points sont appliqués le même jour, à la demande du mainteneur (« optimise tout »), puis V12, V13 et S13 (section 5). Rien n'est commité et les tests n'ont pas encore été lancés.

**Lu** : la pile de middlewares, `Request`, le rendu, les pages d'erreur, les sessions, le CSRF, les en-têtes, les langues, l'accès à l'admin et ses droits, la liste d'admin, le cœur des formulaires, les dépendances.
**Lu ensuite** : la création, la modification, l'historique et le transfert dans l'admin, la garde (`auth/gate`), le proxy de `subprocess`, le schéma produit par `derive_form`. Les nouveaux constats sont en section 5. `component` a été survolé : il ne travaille qu'au démarrage. `runique_dsl` et le reste de `derive_form` ne s'exécutent qu'à la compilation. La CLI de migration est laissée de côté tant que son chantier est ouvert.

Le nombre de requêtes SQL est compté dans le code. Les autres gains de vitesse ne sont pas mesurés.

## 1. Vitesse et mémoire

| N° | Où | Constat | Correction | Gain | État |
|---|---|---|---|---|---|
| V1 | `middleware/session/lifetime_upgrade.rs:17`, `flash/extractor.rs` (`get_all`) | Les deux marquent la session comme modifiée à chaque requête : `tower-sessions` le fait dans `set_expiry` et dans `remove`, même quand la clé est absente. La session est donc réécrite à chaque requête. Pour un compte connecté, c'est un `UPDATE` de `eihwaz_sessions` avec les données sérialisées puis chiffrées. | Dans `CleaningMemoryStore::save`, ne mettre la base à jour que si les données ont changé ou si l'échéance a avancé d'un pas fixé (une minute, par exemple). La mémoire reste mise à jour à chaque requête. | 1 écriture SQL de moins par requête connectée, sauf une par pas | Fait |
| V2 | `auth/session/store/session_db.rs` (`find_by_cookie_id`) | Quand la session est en mémoire, la base ne sert qu'à confirmer qu'elle existe encore. La ligne est pourtant lue en entier, données chiffrées comprises. | Une lecture qui ne prend que `user_id`. La lecture complète reste pour la reprise après un redémarrage. | Moins de données lues à chaque requête connectée | Fait |
| V3 | `auth/session/store/cleaning_store.rs` (`estimate_size`, `db_snapshot`) | À chaque enregistrement, les données sont converties en JSON une fois pour leur taille, puis une seconde fois pour la base. | Une seule conversion, qui sert aux deux. | 1 conversion de moins par enregistrement | Fait |
| V4 | `auth/permissions/load.rs` (`load_rights`) | Pour un compte de rang admin, les droits de ses groupes et sa propre grille sont lus par deux requêtes sur la même table. | Une seule requête, triée ensuite en mémoire. | 1 requête SQL de moins par page d'admin, pour ce rang | Fait |
| V5 | `admin/builder`, `fetch_list` | Chaque filtre de la liste lance un `SELECT DISTINCT` avec conversion en texte, l'un après l'autre. | À choisir : (a) les lancer en même temps ; (b) pour un enum ou un booléen, prendre les valeurs du modèle, sans requête. Avec (b), le filtre montre aussi les valeurs qu'aucune ligne ne porte. | (a) temps d'attente ; (b) 1 requête de moins par filtre concerné | Fait |
| V6 | `security/headers/security_headers.rs` | `Permissions-Policy` et HSTS sont recomposés à chaque réponse alors qu'ils ne changent pas. La CSP est composée même quand elle est désactivée ou que la réponse apporte la sienne. | Les préparer une fois, comme `CspHeader`, et ne composer la CSP que si elle part. | Allocations par réponse | Fait |
| V7 | `middleware/errors/error_pages.rs` (`answer`) | Tous les en-têtes sont copiés à chaque requête. Ils ne servent qu'à la page de débogage. | Ne les copier que si `config.debug` est actif. | 1 copie de `HeaderMap` par requête en production | Fait |
| V8 | `http/request.rs`, `forms/prisme/aegis.rs` | Sur un GET, les paramètres d'URL sont analysés deux fois. | Une seule analyse, partagée. | 1 analyse par GET | Fait |
| V9 | `http/extension.rs` (`inject_request`) | Chaque valeur est copiée depuis une structure jetée juste après. | Prendre la structure par valeur et déplacer. | 1 copie du jeton CSRF et 1 du nonce par requête | Fait |
| V10 | `runique_i18n/src/language/` (`t`) | Chaque message prend deux verrous de lecture, découpe sa clé et descend l'arbre JSON niveau par niveau. Une page d'admin en demande beaucoup. | Une table à plat par langue (clé complète → texte), et un seul accès au registre. | À mesurer | Fait |
| V11 | `http/render.rs` | En développement, tous les templates sont relus et recompilés à chaque rendu. | Ne recharger que si un fichier a changé (date et taille). | Temps de rendu en développement, à mesurer | Fait |

**V1, à savoir :**
- Corriger seulement `get_all` casserait quelque chose. Cette écriture prolonge aujourd'hui la session d'un visiteur, qui dure 5 minutes par défaut. Sans elle, un formulaire serait refusé après 5 minutes de navigation. La correction passe donc par le magasin.
- L'échéance en base peut avoir au plus un pas de retard sur celle de la mémoire. Une session inactive finirait donc au plus un pas trop tôt.
- Une session fermée reste refusée à la requête suivante : `load` vérifie déjà la base.

**Requêtes SQL avant celles de la page elle-même :**

| Compte | Avant | Après V1 et V4 |
|---|---|---|
| Visiteur | 0 | 0 |
| Connecté, page du site | 3 (session, compte, écriture) | 2 |
| Rang admin avec des groupes, page d'admin | 6 (session, compte, groupes, droits des groupes, grille, écriture) | 4 |

## 2. Code plus simple

| N° | Où | Constat | Correction | État |
|---|---|---|---|---|
| S1 | `macros/forms/repeat_use.rs` | Les 19 types de champ sont listés deux fois, en plus de la liste de `define_enum_field!`. | Une seule liste, dont les autres sont tirées. | Fait |
| S2 | `forms/fields/file.rs`, `forms/fields/media.rs` | Cinq blocs identiques qui renvoient à `Upload`. | Les écrire une fois. | Fait |
| S3 | `forms/fields/choice.rs` | `choices` et `add_choice` écrits trois fois. | Les écrire une fois. | Fait |
| S4 | `config/server/headers/csp_config.rs` | `data`, `external` et `from` écrits trois fois (images, polices, médias). | Les écrire une fois ; les noms publics restent. | Fait |
| S5 | `admin/router/permission/rights.rs` | Le chargement d'un groupe et son contrôle sont écrits deux fois. | Une fonction commune. | Fait |
| S6 | `auth/permissions/{group_rights,rights}.rs` | La correspondance entre un droit et sa colonne est écrite deux fois. | Une seule, l'autre passe par elle. | Fait |
| S7 | `forms/fields/datetime.rs` | Même début de validation pour l'heure et la date avec heure. | Une fonction commune. | Fait |
| S8 | `aliases/constructors.rs` (`new_serve`) | Jamais appelée. Publique. | La supprimer, et la noter dans les chemins cassés. | Fait |
| S9 | `security/hosts/allowed_hosts.rs` (`HostPolicy::validate`) | Appelée seulement par des tests : le middleware refait le contrôle de son côté. Publique. | Faire passer le middleware par une seule règle, testée. | Fait |
| S10 | `security/abuse/anti_bot.rs` | Reçoit le moteur sans s'en servir. Fonction publique. | Retirer le paramètre. | Fait |
| S11 | `middleware/session/` | Les commentaires annoncent les slots 55 et 57 ; ce sont 105 et 107. | Corriger les commentaires. | Fait |
| S12 | 45 fonctions de plus de 80 lignes, dont une partie dans la CLI | Les plus longues hors CLI : `generate_form_field_decl` (268), `parse` de `field_decl.rs` (243), `parse_multipart_guarded` (199), `run_with_acme` (191), `validate_form_field_attrs` (187), `ModelAdmin::validate` (185), `handle_password_reset` (176), `detail_view` (175). | Les découper par étape : récupération, traitement, validation, persistance. | Fait |

`db/`, `table_runique/` et le hachage des mots de passe existent dans `runique` et dans `runique_cli`. Pour les tables, le code dit que c'est voulu : la commande ne dépend pas du framework, et un test compare les deux copies. Rien n'est proposé ici.

## 3. Compilation et taille

Un `cargo check` à froid de `runique` (features de la CI sans `test-utils`, 6 tâches) prend **49,8 s**, dont 11,5 s pour `runique` lui-même. Il ne mesure ni la génération de code ni l'édition de liens.

| N° | Où | Constat | Correction | Gain | État |
|---|---|---|---|---|---|
| C1 | `runique/Cargo.toml` | `phone_number`, `country`, `postal-code` et `byte` ne servent nulle part dans le code. | Les retirer. | 15 crates de moins sur 500, dont `syn` 1 | Fait |
| C2 | `image` dans `Cargo.toml` | Tous les formats sont compilés, encodeur AVIF compris. Runique ne lit que les dimensions, et celles d'un AVIF passent déjà par `imagesize`. | `default-features = false`, avec `jpeg`, `png`, `gif` et `webp` : les autres formats acceptés par `MediaField::image`. | 42 crates de moins | Fait |
| C3 | `lettre` dans `Cargo.toml` | Le mail est la seule raison d'avoir OpenSSL (`native-tls`). Le reste utilise `rustls`. | Passer `lettre` à `rustls`. À décider : garder les certificats du système ou les embarquer. | OpenSSL n'est plus à compiler ni à installer | Fait |

## 4. Ce qui change à l'usage

- **V1** : l'échéance en base avance par pas d'une minute (au plus un dixième de la durée restante). Si la ligne d'une session est supprimée pendant une requête qui n'a rien à écrire, la session est refusée à la requête suivante, plus à la fin de celle-ci.
- **V5** : les deux options sont appliquées. Le filtre d'un enum ou d'un booléen montre toutes les valeurs du modèle, dans son ordre, même celles qu'aucune ligne ne porte.
- **V11** : en développement, les templates ne sont relus que si un fichier change (chemin, date ou taille).
- **C3** : les certificats du système sont gardés. `rustls` refuse un serveur SMTP qui n'offre ni TLS 1.3, ni TLS 1.2 avec un échange ECDHE.

**S12** : hors CLI, quatre fonctions dépassent encore 80 lignes. `entries` (la pile de middlewares) et `build` sont des listes d'étapes dont l'ordre compte : elles restent entières. `watch` (`subprocess`) est la boucle de vie du processus, et `obtain_certificate` (`acme`) n'était pas dans la liste.

**À traiter à l'étape 9 du plan** : les clés `NO_HOST` et `INVALID_HOST_HEADER` ne servent plus depuis S9.

## 5. Constats de la seconde lecture

| N° | Où | Constat | Correction | Gain | État |
|---|---|---|---|---|---|
| V12 | `schema()` produit par `derive_form` (`model/schema/table_schema.rs`), `forms/traits/model_form.rs` | Le `ModelSchema` est reconstruit à chaque appel : noms, colonnes, clés étrangères, index. Un formulaire l'appelle deux fois (`fill_form`, puis `enforce_limits`), et chacun recopie ensuite les colonnes. L'admin l'appelle encore à l'enregistrement. | Le construire une fois par modèle et le garder. `schema()` renverrait `&'static ModelSchema` : le type de retour change, donc un chemin cassé de plus. | 1 schéma et 2 copies de colonnes de moins par formulaire | Fait |
| V13 | `subprocess/proxy/forward.rs` (`forward_with`) | `CurrentUser` est copié à chaque requête transmise, groupes et droits compris. Seuls l'identifiant, le nom et le rang servent. | Séparer la requête en deux parties et lire le compte sans le copier. | 1 copie des groupes et des droits par requête transmise | Fait |
| S13 | `auth/gate/write/guarded_write.rs` | Le refus d'une suppression à cause d'une clé étrangère est tracé par deux morceaux de code identiques (`linked_delete_error` et `delete`). | Une fonction commune. | | Fait |
