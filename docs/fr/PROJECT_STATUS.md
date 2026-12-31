# État du projet : 4.1 et 4.2

Ce qui reste à faire pour les deux prochaines versions. Un élément peut passer d'une version à l'autre en cours de route, s'il faut les livrer ensemble. La suite du projet est dans la [feuille de route](https://github.com/seb-alliot/runique/blob/main/docs/fr/ROADMAP.fr.md).

**Dernière mise à jour** : 31 décembre 2026

## 4.1 : infrastructure base de données (en cours)

### Découpage en crates

La commande `runique` décidait du type de clé primaire et du moteur d'après ses propres features, celles avec lesquelles elle avait été installée, alors que c'est le `Cargo.toml` du projet qui les fixe. Pour que `makemigrations` suive le projet, la commande est sortie de `runique` dans sa propre crate, qui lit les features du projet par cargo. Ce qu'elle partage avec le framework est sorti avec elle, pour n'exister qu'à un seul endroit.

| État | Étape |
|:---:|---|
| ✓ | `runique-cli` : la commande `runique` (`new`, `makemigrations`, `migration`, `create-superuser`, `test`) dans sa crate, avec sa propre version ; elle ne dépend plus de `runique` : l'installer ne compile que la commande et les pilotes de base de données (614 dépendances au lieu de 704), et la crate `runique` d'un projet n'embarque plus ce qui ne sert qu'à la commande (`clap`, `syn`, `dialoguer`…) |
| ✓ | Le type de `Pk` et la clé du superutilisateur suivent la feature du projet (`big-pk`, `pk-uuid`), lue dans son `Cargo.toml`, et non celle de la commande installée |
| ✓ | `runique_atomic` : le lot de fichiers en tout ou rien, son journal et sa réparation, partagé par le framework et la commande |
| ✓ | `runique_i18n` : le moteur de traduction et les messages du framework, réexporté par `runique::translation` |
| ✓ | Tests des trois nouvelles crates lancés par la CI |
| ☐ | Pages d'installation mises à jour à la publication (`cargo install runique-cli`) |

### Internationalisation

| État | Étape |
|:---:|---|
| ✓ | Un dossier par langue, quatre dossiers dedans (`framework`, `admin`, `cli`, `crates`), un fichier par sujet ; clés nommées `dossier.sujet.nature.clé`, chacune avec sa constante vérifiée à la compilation |
| ✓ | Traductions du projet dans son dossier `locales/` : sujets à lui, messages de Runique réécrits, langue que Runique n'a pas (fiche `lang.json`) |
| ✓ | Langue du site par `LANG` dans le `.env` ou `.with_lang("fr")` sur le builder, qui a le dernier mot ; `set_lang()` n'est plus exposé aux projets |
| ✓ | Langue de chaque visiteur d'après son navigateur (`.with_lang()`, en-tête `Accept-Language`), pages d'erreur comprises |

### Fuseau horaire

| État | Étape |
|:---:|---|
| ✓ | `TIME_ZONE` du `.env` vérifié au démarrage ; l'administration affiche à l'heure du site les dates des colonnes `timestamp_tz` ; `{{ timezone }}` dans les templates |
| ☐ | Saisie des dates dans les formulaires à l'heure du site |

### makemigrations

| État | Étape |
|:---:|---|
| ✓ | Plan, validation, commit ou rollback atomique |
| ✓ | Renommage simple d'une colonne (`changed_from`) |
| ✓ | Tables ou colonnes qui échangent leurs noms, ou se les passent en chaîne |
| ✓ | Opérations destructives demandées table par table (une table refusée est mise en pause pour le lancement, les tables qui en dépendent la suivent), appliquées avec `--force`, refusées sans terminal : `DROP COLUMN`, changement de type, nullable vers `NOT NULL`, longueur ou décimale réduite, `DROP FK`, nouvelle FK `CASCADE` |
| ✓ | Limite de longueur des noms d'index et de clés étrangères : refus au-delà de 63 caractères, sur tous les moteurs, pour un nom créé ou renommé ; une clé ou un index supprimé n'est jamais refusé pour son nom |
| ✓ | Connexion à la base avant tout calcul : `makemigrations` s'arrête avec une erreur si elle ne répond pas |
| ✓ | Moteur du `.env` comparé aux features du projet et à celles de `migration/Cargo.toml` : un écart arrête la commande |
| ✓ | Le crate `migration/` est obligatoire (écrit par `runique new` seulement) ; un crate `migration/` hors du workspace doit demander à `runique` le moteur du `.env` (un membre compile avec l'application) |
| ✓ | Une seule règle de connexion pour l'application et les commandes : `DATABASE_URL` d'abord, repli sur les clés `DB_*` quand elle est incomplète ou ne répond pas ; clés sans `DB_ENGINE` refusées ; utilisateur et mot de passe des clés encodés |
| ✓ | Refus d'une base qui ne correspond pas au projet : une migration inscrite en base et absente de `lib.rs` arrête la commande |
| ✓ | Contrôle des snapshots avant tout calcul : un snapshot illisible, ou nommé autrement que sa table, arrête la commande |
| ✓ | Migration générée marquée « en attente ». Jamais appliquée, elle est recalculée et remplacée au `makemigrations` suivant, ou gardée telle quelle si rien n'a changé. Pas encore appliquée sur cette base, ou appliquée mais pas terminée, elle arrête la commande, qui la nomme et renvoie vers `runique migration up`. Un fichier du dossier qui porte le nom d'une migration du lancement n'est jamais écrasé |
| ✓ | Deux modifications parallèles d'une même table : refus, avec les tables concernées (chaque migration note celle dont elle part) |
| ✓ | Suppression de table quand le modèle disparaît : demandée d'abord (ou `--force`), `DROP TABLE IF EXISTS` dans `up`, recréation dans `down`, ordre inverse des FK, types enum retirés quand plus aucune colonne ne s'en sert |
| ✓ | `managed: false` dans le `meta` d'un modèle : `makemigrations` ne génère et ne supprime plus rien pour sa table, et rappelle les tables en pause à chaque lancement |
| ✓ | Renommage de table et de champ liste (`changed_from`), avec index, clés et tables liste ; la directive est retirée du modèle après `migration up` |
| ☐ | Changements destructeurs : indiquer ce qu'ils touchent, relations comprises. Fait : chaque ligne nomme la table et la colonne, l'ancien et le nouveau type, la table visée par une clé, toutes les colonnes d'une valeur d'enum fusionnée. Reste : les relations qui pointent vers une table ou une colonne supprimée |
| ✓ | Changement de type d'une colonne, après accord ou `--force` : valeurs converties sous PostgreSQL (`USING`), colonne redéfinie sous MySQL, table reconstruite sous SQLite |
| ✓ | SQLite : table reconstruite quand une colonne est modifiée, ou qu'une clé étrangère est ajoutée ou retirée, avec ses lignes, ses index et ses clés |
| ✓ | SQLite : colonne unique retirée, colonne unique ou `auto_now` ajoutée à une table qui a des lignes, par la reconstruction de la table |
| ✓ | Passage de nullable à `NOT NULL` : les lignes à `NULL` prennent le défaut, sinon la valeur demandée en console |
| ✓ | Champ obligatoire ajouté à une table qui contient déjà des lignes : choix en console, donner la valeur des lignes existantes ou mettre la table en pause pour le lancement |
| ✓ | Colonne à la fois renommée et modifiée : la migration renomme puis modifie, et la modification passe par le garde habituel |
| ✓ | Détection d'un changement de valeur par défaut |
| ✓ | `auto_now` ou `auto_now_update` ajouté ou retiré sur une colonne existante : le défaut écrit ou retiré en base (sous SQLite, avec la reconstruction de la table) |
| ✓ | `unique` retiré d'une colonne : la contrainte retirée en base, sur les trois moteurs |
| ✓ | Clés étrangères nommées par le modèle (`as "nom"`), renommées sur place, ou de plusieurs colonnes ; tables qui se désignent l'une l'autre créées et supprimées dans le bon ordre |
| ✓ | `belongs_to` vérifié avant l'écriture : modèle et colonne qui existent, colonnes visées uniques ensemble |
| ✓ | Index de chaque clé étrangère sur les trois moteurs, et index renommé avec sa table ou ses colonnes |
| ✓ | Index partiels (`where`) sous PostgreSQL et SQLite ; index de recherche (`using`) et extensions sous PostgreSQL |
| ✓ | Refus de ce que le moteur ne sait pas faire : colonne sans index possible (`json`, texte long sous MySQL), liste PostgreSQL, index partiel sous MySQL |
| ✓ | Colonne redéfinie : pas de seconde contrainte d'unicité sous PostgreSQL et MySQL pour une colonne déjà unique ; son défaut est gardé sous MySQL (il est écrit avec la colonne) |
| ✓ | Contrainte `unique` retirée par le nom lu dans la base, sous PostgreSQL et MySQL |
| ☐ | Nom des clés étrangères lu dans la base : la migration emploie celui du modèle (`as "nom"`) ou celui que Runique construit |
| ✓ | Enums : un nom d'enum ne se déclare qu'une fois dans le projet, ou à l'identique avec `as "Nom"`, sinon `makemigrations` s'arrête en nommant l'enum et les modèles |
| ✓ | Deux tables dont les noms ne diffèrent que par les majuscules (`Post` et `post`) sont refusées : sous Windows et macOS, leurs fichiers de migration et leurs snapshots se confondraient. Une majuscule seule reste acceptée |
| ✓ | Une migration appliquée n'est jamais réécrite : un `makemigrations` lancé dans la même seconde, pour la même table, écrit une nouvelle migration au lieu d'écraser la précédente |
| ✓ | Enums : valeur retirée prise en charge, par une fusion vers une valeur qui reste ; sans elle, refus si une colonne emploie l'enum |
| ✓ | Enums : une valeur ajoutée sert dans le même `migration up`, y compris sous PostgreSQL |
| ✓ | Bloc `extend!{}` retiré : ses colonnes sont retirées de la base (avec `--force`), la table du framework reste |
| ✓ | Entités rangées en sous-dossiers : tout l'arbre est lu, et `makemigrations` déclare chaque fichier dans `src/entities/mod.rs` |
| ✓ | Clé primaire changée (nom ou type) : refus avec la liste des tables, en attendant sa vraie migration ; l'alias `Pk` suit la feature du projet, lue dans son `Cargo.toml` |
| ✓ | Dans une migration de modification, le retrait de colonne passe en dernier : c'est la seule instruction qui détruit des données, et `down` commence par remettre la colonne |
| ✓ | Code rangé par objet : pour chaque objet d'une migration (table, colonne, clé, index, clé primaire, type enum, valeur d'enum), une action (créer, renommer, modifier, supprimer) et, pour chacune, ce que la comparaison trouve, son refus, le texte écrit et l'exécution en base ; le texte généré ne change pas |
| ✓ | Une seule entrée pour `makemigrations` et `migration up`, `down`, `status` : le projet est lu, vérifié et connecté une fois, de la même façon pour toutes |
| ✓ | État de chaque migration lu une seule fois (présente dans `lib.rs`, inscrite en base, marquée « en attente »), à la place de trois lectures séparées |
| ✓ | Branches `up` et `down` d'une migration séparées : `down` est `up` à l'envers, chaque instruction remplacée par son inverse |
| ✓ | Étapes de `makemigrations`, `migration up` et `migration down` rangées dans le même ordre : lecture du projet et connexion, traitement, validation, écriture des fichiers en un seul lot |
| ✓ | Refus rendus comme des valeurs et affichés à un seul endroit, une fois la commande finie. Un lancement refusé n'écrit rien au passage, et la lecture va au bout avant de refuser un fichier illisible |
| ✓ | Un `makemigrations` refusé écrit la raison dans `migration/src/errors/makemigrations/`, un fichier par table, par enum ou par fichier en cause ; la console donne le lien du dossier. Le dossier ne décrit que le dernier lancement : un lancement sans erreur le vide. Il est hors de git pour un projet créé par `runique new`. `migration up` et `migration down` font de même dans `errors/up/` et `errors/down/`, avec un message générique qui nomme la commande ; un lancement sans erreur vide le sien |
| ✓ | Enums : une valeur renommée dans un enum que plusieurs colonnes utilisent est écrite une seule fois, dans la migration de l'enum, avec ses endroits |
| ✓ | Valeurs d'enum renommées ou fusionnées seulement par `[changed_from: "ancienne"]` sur la valeur qui reste, jamais devinées d'après leur ordre ; une valeur retirée qu'une colonne emploie est refusée sans cela, `--force` ou non ; le `default` d'un champ enum doit être une de ses valeurs ; `changed_from` remplace `renamed_from` pour les tables, les colonnes et les champs liste |
| ✓ | Les lignes d'une valeur d'enum fusionnée prennent la valeur qui reste, sur les trois moteurs |
| ✓ | Le changement de la valeur par défaut d'une colonne est migré (`SET DEFAULT` ; retirée : `SET DEFAULT NULL` sous PostgreSQL, la colonne redéfinie sous MySQL) ; une colonne enum redéfinie garde le type de son enum |
| ✓ | Fichier de migration absent ou illisible : `makemigrations`, `migration up` et `migration down` s'arrêtent en le nommant, et la raison est écrite dans leur dossier d'erreurs. Avant, un tel fichier comptait comme « sans marque », ce qui pouvait faire passer une migration non terminée pour terminée |
| ✓ | 67 changements de modèles essayés par les tests sur les moteurs concernés : aller, retour, puis aller |

### migration up et down

| État | Étape |
|:---:|---|
| ✓ | `migration up` et `migration down` en tout ou rien sous PostgreSQL et SQLite : si une migration échoue, aucune de celles du lancement ne reste appliquée ou défaite (une transaction autour du lancement) |
| ✓ | SQLite : clés étrangères contrôlées avant la validation du lancement ; une ligne qui ne pointe vers rien annule tout |
| ✓ | MySQL, qui valide chaque changement de table aussitôt : une migration qui échoue, à l'aller ou au retour, est défaite, et ses tables reprennent leur définition d'avant. Les migrations du lancement déjà terminées restent. Les lignes perdues ne reviennent pas, le message nomme les tables et les colonnes |
| ✓ | Snapshots écrits à l'application : `makemigrations` n'en écrit plus, `migration up` écrit celui de chaque table touchée une fois le lancement réussi et retire la marque « en attente » |
| ✓ | `migration up` relit dans la base ce qu'elle a appliqué : seule une migration appliquée perd sa marque et reçoit ses snapshots, migration par migration, en un seul lot de fichiers ; coupé entre la base et ses fichiers, il les termine au lancement suivant sans rejouer la migration ; une migration inscrite en base et absente de `lib.rs` l'arrête avant tout lancement ; il réécrit les snapshots d'avant la 3.0 (`makemigrations` ne les touche plus) ; il affiche les migrations terminées, ou en échec celles que la base a appliquées avant l'erreur |
| ✓ | `migration up`, `down` et `status` réparent un lot de fichiers coupé (courant, processus tué) avant de partir, au lieu de refuser |
| ✓ | Snapshots ramenés en arrière par `migration down`, d'après ce que change chaque migration annulée ; si Runique ne sait pas la lire, la commande s'arrête avant de toucher à la base |
| ✓ | `changed_from` remis dans les modèles par `migration down` ; ceux qu'il ne peut pas remettre sont listés |
| ☐ | Tables déjà présentes en base sans être inscrites : vérifiées, puis inscrites sans être recréées |
| ☐ | `migration status` affiché par Runique, avec l'état lu par les autres commandes ; aujourd'hui, l'affichage est celui de SeaORM |
| ✓ | Table `eihwaz_migration` : les migrations de chaque `migration up` sous un numéro de version, retirées par `migration down` |
| ✓ | Messages écrits pendant l'exécution des migrations dans la langue du projet |
| ✓ | `migration down` : défait la dernière migration, ou les `-n` dernières, puis supprime leurs fichiers et leurs lignes de `lib.rs`, en un seul lot avec les snapshots. Une migration générée et jamais appliquée est retirée de la même façon |
| ✓ | Une migration écrite à la main garde son fichier et sa place dans `lib.rs` : `migration down` la nomme, le `migration up` suivant l'applique de nouveau |
| ✓ | `migration down` qui échoue en route : les fichiers suivent ce que la base a annulé avant l'erreur, et la commande affiche les deux |
| ✓ | `migration down` donne une valeur aux lignes qui n'en ont plus : colonne obligatoire recréée, colonne qui redevient obligatoire, valeur ajoutée à un enum et qui en sort. Le défaut de la colonne, sinon la valeur est demandée en console avant de toucher à la base ; sans réponse ou sans terminal, rien n'est annulé |
| ✓ | Une seule commande `runique` à la fois sur un projet : chaque commande attend son double et celles qui la gêneraient (verrous de `migration/.runique/`, libérés à la fin de la commande, même tuée). Tournent ensemble : `makemigrations` ou `migration status` avec `create-superuser` ou `runique test`, et `create-superuser` avec `runique test`. Un lancement refusé n'écrit rien, sauf ce dossier, créé au premier lancement |

### Requêtes

| État | Étape |
|:---:|---|
| ✓ | `get_or_404` rend l'erreur du handler : `let article = …get_or_404(…).await?;` suffit, 404 si la ligne n'existe pas, 500 si la recherche échoue |
| ☐ | `get_or_create` : récupérer une ligne selon des conditions, ou la créer avec des valeurs par défaut |
| ☐ | `update_or_create` : mettre à jour une ligne selon des conditions, ou la créer |
| ☐ | `exists()` et `last()` |

### Formulaires

| État | Étape |
|:---:|---|
| ✓ | `CaptchaField` : un puzzle à résoudre avant l'envoi (glisser, déposer ou tourner), activé par `.with_captcha()` et vérifié par le serveur |
| ✓ | Images du projet pour les puzzles : `.with_captcha_images("dossier")` |
| ☐ | Captcha pour les personnes qui ne voient pas l'image : version définitive. Fait : un son avec des bips à compter |

### Limiteurs

| État | Étape |
|:---:|---|
| ☐ | Plafond du nombre de clés gardées en mémoire par `RateLimiter` et `LoginGuard` |
| ☐ | Blocage par paliers : une durée qui s'allonge à chaque récidive (5 min, 15 min, 1 h par défaut), chaque palier configurable (`lockout_secs` déprécié, supprimé en 5.0) |

## 4.2 : relations

| État | Étape |
|:---:|---|
| ☐ | Relations nommées comme dans Django : chaque relation porte son propre nom, la colonne pour `belongs_to`, le `as` obligatoire pour `has_many` et `has_one`, le chemin `linked::<jonction>::[<via>::]<Colonne>` pour `many_to_many` ; plusieurs relations vers un même modèle sont acceptées. `via` est obligatoire sur `has_many` et `has_one` ; `many_to_many` déclare sa jonction et sa colonne vers la cible (`through … linked …`), et sa colonne vers ce modèle (`via`) seulement quand la jonction en a plusieurs, ce qui permet le many-to-many vers soi-même. Les colonnes prises dans un autre modèle sont vérifiées à la compilation : elles doivent exister et être un `belongs_to` vers le bon modèle. Fait : le code. Reste : les tests et la documentation |
| ☐ | Création et suppression automatiques des tables de relation du many-to-many (DSL, migrations, macro) |
| ☐ | Respect de `cascade`, `restrict` et `set_null` sur ces tables |
| ☐ | Chargement des relations en une requête, pour le many-to-many |
| ☐ | Méthodes d'accès du many-to-many sur le modèle |
| ☐ | `search!` : groupes ET dans un OU, négation d'une condition ou d'un groupe |

### Admin : many-to-many

| État | Étape |
|:---:|---|
| ☐ | Sélection des valeurs dans le formulaire |
| ☐ | Affichage et filtre dans la liste |
| ☐ | Enregistrement des liens dans la transaction de la ligne, par la porte des droits, tracé dans l'historique |
