# Fonctionnement interne de Makemigrations

La commande `runique makemigrations` fait le pont entre vos entités Rust (`model!{}`, `extend!{}`) et le schéma de base de données. Elle compare vos déclarations au dernier état enregistré et écrit les migrations SeaORM qui font passer la base de l'un à l'autre.

---

## Le pipeline de génération

### Phase 1 : lecture du DSL

`makemigrations` lit les fichiers `src/entities/*.rs` sans les compiler, avec **le même parseur que la macro `model!{}`** : la crate `runique_dsl`. Un modèle refusé par la macro est refusé par la CLI, au même endroit et avec le même message :

- une erreur (type ou attribut inconnu, action de clé étrangère inconnue, règle de nullabilité non respectée…) arrête la commande avec le **fichier, la ligne et la colonne** ;
- un fichier qui n'est pas du Rust valide, ou qui déclare deux `model!{}`, est une erreur, jamais un fichier ignoré en silence ;
- **seuls les attributs décident** : le nom d'une colonne (`created_at`, `cache_key`…) n'a aucun effet.

Les cibles de `belongs_to` sont ensuite résolues comme le fait la macro : par le nom du module (le fichier `cible.rs`) ou d'une table du framework. La clé étrangère vise la vraie table et la vraie clé primaire de la cible ; une cible introuvable est une erreur. Un `belongs_to` sur plusieurs colonnes vise celles que nomme `to (…)`, qui doivent être uniques ensemble dans la cible. Chaque colonne de `belongs_to` reçoit un index `idx_<table>_<colonne>` (sauf si elle est déjà `unique` ou en tête d'un index de `meta`), et chaque champ liste (`multichoice` / `checkbox`) sa table `{table}_{champ}`.

### Phase 2 : diff et snapshots

Runique conserve dans `migration/src/snapshots/tables/` l'état de chaque table **telle qu'elle a été appliquée**, sous forme d'un fichier de migration relu à chaque passage. Ce fichier est écrit par `runique migration up`, une fois la migration appliquée ; `makemigrations` ne l'écrit jamais. Le diff détecte :

- les tables ajoutées, et les colonnes ajoutées ou supprimées ;
- les **tables à supprimer** : une table que Runique a migrée (elle a son snapshot) et qu'aucun modèle ne produit plus (voir « Supprimer une table » plus bas) ;
- les **renommages de colonne** via `[changed_from: "ancien"]` : un `RENAME COLUMN` au lieu d'un `DROP` + `ADD` (sans cet indice, l'outil non interactif ne peut pas deviner l'intention) ;
- les changements de type, de nullabilité, d'unicité, de **valeur par défaut** et de **longueur** (`max_length`) ; un défaut retiré est mis à `NULL` sous PostgreSQL et part avec la colonne redéfinie sous MySQL ; sous SQLite aucune colonne n'est redéfinie (le fichier le dit) ;
- les valeurs d'enum ajoutées ou supprimées, et celles renommées ou fusionnées par `[changed_from: "ancienne"]` sur la valeur qui reste (un renommage est **une seule** opération ; rien n'est deviné d'après l'ordre des valeurs) ;
- les clés étrangères et index ajoutés ou supprimés.

Un snapshot écrit avant la 3.0 ne contient pas les longueurs de colonne : `makemigrations` reprend celles du modèle, sans produire de migration. Le `runique migration up` suivant le réécrit une fois depuis le modèle, même s'il n'a aucune migration à terminer ; à partir de là, un changement de longueur est suivi. De même, un enum connu seulement par les snapshots de ses tables (projet migré avant que les enums aient leur propre snapshot) reçoit le sien au `migration up` suivant, avec les valeurs de la base.

### Phase 3 : génération

Le diff devient des instructions SeaQuery (`Table::create()`, `Table::alter()`, `Index::create()`…) écrites dans de nouveaux fichiers `migration/src/m<horodatage>_*.rs`, enregistrés dans le `Migrator` de `lib.rs`.

1. **Ordre** : les nouvelles tables sont triées pour qu'une table référencée soit créée avant celles qui la référencent ; l'ordre est déterministe.
2. **Clés étrangères** : déclarées dans le `CREATE TABLE`. Pour un **cycle** de tables nouvelles qui se référencent l'une l'autre, la clé qui ferme le cycle reste dans le `CREATE TABLE` sous SQLite (qui ne vérifie une clé qu'à l'écriture des lignes), et est ajoutée par un `ALTER TABLE` sous Postgres et MySQL, une fois la table visée créée.
3. **Tables du framework** : `eihwaz_users`, les sessions, les tables de l'admin et les jetons de réinitialisation ont leurs migrations dans Runique ; `makemigrations` les place en tête de `lib.rs`. Une table `eihwaz_*` déclarée dans `src/entities/` n'est jamais recréée ; on l'étend avec `extend!{}`.

### Un fichier, tous les moteurs

Un fichier de migration est écrit une fois et doit pouvoir s'appliquer sur n'importe quel moteur. Ce qui ne concerne qu'un moteur est donc **choisi à l'exécution**, dans le fichier, plutôt qu'à la génération :

- **Enums** : `CREATE TYPE … AS ENUM` sous Postgres uniquement ; `VARCHAR` ailleurs. Un renommage de valeur devient `ALTER TYPE … RENAME VALUE` sous Postgres et un `UPDATE` des données ailleurs.
- **Clés d'un cycle** : voir plus haut.
- **`auto_now` / `auto_now_update`** : aucun trigger. L'entité remplit ces colonnes elle-même (`ActiveModelBehavior::before_save`), de la même façon sur tous les moteurs ; la migration ajoute seulement `DEFAULT CURRENT_TIMESTAMP`.
- **Modification de colonne sous SQLite** : SQLite ne sait pas modifier une colonne existante ; le fichier le signale par un commentaire et applique la modification sur les autres moteurs.

---

## Commit atomique & garde destructif

Les phases ci-dessus ne font que *calculer* un plan en mémoire. Rien n'est écrit tant que le plan complet (changements `model!{}` plus changements `extend!{}`) n'est pas assemblé et validé :

1. **Garde destructif** : demandés table par table (une table refusée est mise en pause pour le lancement), appliqués sans question avec `makemigrations --force`, refusés sans terminal :
    - `DROP COLUMN` ;
    - changement de type de colonne ;
    - passage `nullable → not null` ;
    - **réduction de longueur** (`max_length` plus petit, ou longueur ajoutée à une colonne qui n'en avait pas) ;
    - suppression de clé étrangère ;
    - ajout d'une clé `ON DELETE CASCADE` sur une table existante ;
    - les types enum d'une table supprimée (listés avec elle, sans question à eux : ils restent quand la table est mise en pause).

   Le contrôle couvre les changements `model!{}` comme `extend!{}`. Une valeur d'enum retirée qu'une colonne emploie, sans `changed_from` qui dise quelle valeur ses lignes prennent, arrête le lancement à elle seule, après les questions, et `--force` ne lève pas ce refus.

   > **Exception, changement de type de colonne** : `--force` débloque l'exécution de la commande, mais ne génère **jamais** l'`ALTER` réel pour un changement de type (`String → Decimal`, etc.). Le fichier généré contient uniquement un commentaire `// Manual migration required.`, à écrire vous-même. La console le signale en jaune après la génération, colonne par colonne. Les autres catégories destructives génèrent le vrai SQL dès que `--force` est passé. Cette exception est volontaire : une conversion de type générique n'a pas de règle de cast fiable inter-moteurs (Postgres exige un `USING` explicite, MySQL convertit selon son mode SQL, SQLite ne supporte pas `ALTER COLUMN TYPE` du tout).
2. **Écriture protégée** : les migrations, `lib.rs` et les dossiers créés pour eux sont écrits en un seul lot. En cas d'erreur d'écriture, tout est annulé : les fichiers générés sont retirés, et `lib.rs` revient à son état précédent. Un arrêt brutal (coupure, `kill -9`) est réparé au lancement suivant, à partir du journal laissé dans `migration/src/`. Voir [Écriture atomique des fichiers](/docs/fr/architecture/atomic).

---

## Pourquoi des snapshots maison ?

`makemigrations` compare vos modèles au **dernier état qu'il a lui-même généré**, enregistré dans les snapshots. Le résultat est donc le même sur toutes les machines de l'équipe, et ne dépend pas d'une base qui aurait pu être modifiée à la main.

Depuis la 4.1, la commande **se connecte d'abord à la base** (celle du `.env`, comme l'application) et s'arrête avec une erreur si elle ne répond pas, avant d'avoir lu ou écrit quoi que ce soit. Elle n'y écrit rien : seul `runique migration up` applique une migration.

Elle y lit la liste des migrations appliquées (`seaql_migrations`) : si l'une d'elles est inconnue de `lib.rs`, la commande s'arrête avant tout calcul. Une base qui n'a encore rien appliqué (table absente) est un cas normal.

## Supprimer une table

Retirer un modèle supprime sa table. La règle : une table a un snapshot dans `migration/src/snapshots/tables/` (Runique l'a donc migrée) et plus aucun modèle ne la produit.

```
$ runique makemigrations

Table `menus`, changements destructifs :
  menus : DROP TABLE (perte de données)
? Les appliquer ? Sinon, la table est mise en pause pour ce lancement. ›
  oui
❯ non
```

Avec « non », la table est mise en pause pour ce lancement, les autres changements continuent. Avec « oui », ou avec `--force`, `makemigrations` écrit une migration `m…_drop_menus_table.rs` :

- `up` fait un `DROP TABLE IF EXISTS` : une table déjà absente ne fait pas échouer `runique migration up` ;
- `down` recrée la table d'après son snapshot. Elle revient **vide** : les lignes sont perdues dès que la suppression est appliquée.

Le snapshot reste tant que la suppression n'est pas appliquée ; `runique migration up` le retire ensuite. Entre-temps, `makemigrations` s'arrête sur cette migration en attente (voir « Relancer avant d'appliquer »). Si vous remettez le modèle après l'avoir appliquée, la table est créée de nouveau par une migration à part, vide.

**Ce qui compte comme un modèle retiré.** Le lecteur ne voit que les fichiers `.rs` du premier niveau de `src/entities/`, hors `mod.rs`. Un modèle mis en commentaire, déplacé dans un sous-dossier ou dans `mod.rs`, ou dont le fichier change d'extension, est absent pour lui : sa table est proposée à la suppression. Le blocage sans `--force` est le seul filet : lisez la liste avant de forcer. Pour garder le modèle sans que sa table soit touchée, utilisez `managed: false` (section « Mettre une table en pause », plus bas).

**Ce qui est supprimé aussi.** La table d'un champ liste (`checkbox`, `multichoice`) part avec son modèle, ou seule si le champ est retiré. Un type enum PostgreSQL de la table n'est supprimé que si plus aucune colonne ne s'en sert : un enum partagé par deux tables reste jusqu'à la dernière.

**Ce qui n'est jamais supprimé.** Les tables du framework (`eihwaz_*`), et toute table de la base que Runique n'a pas migrée lui-même : sans snapshot, elle est ignorée.

**L'ordre.** Les suppressions ferment le lancement. Entre elles, la table qui en vise une autre part la première : la table d'un champ liste avant celle de son modèle, par exemple. PostgreSQL et MySQL refusent de supprimer une table tant qu'une clé étrangère pointe dessus, même si les deux tables sont vides.

**Quand une table qui reste pointait sur la table supprimée.**

- Vous avez gardé son `belongs_to` : la commande s'arrête en erreur, avec ou sans `--force`. Mettre vos modèles en accord est votre travail, et le projet ne compilerait pas de toute façon.
- Vous avez retiré son `belongs_to` : sa migration retire la clé, puis la table visée est supprimée. Sous SQLite, ce retrait de clé n'est pas encore pris en charge : la migration est refusée avant d'avoir rien modifié (voir [les limites](/docs/fr/installation/migrations)).

> Changer le nom de table d'un modèle (`table: "…"`) sans `changed_from` revient à supprimer l'ancienne et créer la nouvelle : les lignes sont perdues. Les deux sont bloqués sans `--force`. Voir « Renommer une table », juste après.

## Renommer une table

Changer `table:` en disant d'où vient la table, avec `changed_from`, la renomme sans rien perdre :

```rust
model! { Magasin, table: "boulangerie", changed_from: "magasin", pk: id => i32, { ... } }
```

`makemigrations` écrit une seule migration pour la table, sous son nouveau nom
(`m…_alter_boulangerie_table.rs`), sans `--force`. Dans l'ordre, `up` :

1. renomme la table ;
2. recrée sous leur nouveau nom les index dont le nom contenait l'ancien (`idx_magasin_ville` devient `idx_boulangerie_ville`) : le nouveau est créé, puis l'ancien supprimé ;
3. donne leur nouveau nom aux clés étrangères de la table (`magasin_proprietaire_id_…_fkey` devient `boulangerie_proprietaire_id_…_fkey`). Une clé nommée par `as "nom"` garde son nom.

`down` fait le chemin inverse et rend son ancien nom à la table en dernier.

**Les tables qui pointent dessus.** Leurs lignes n'ont pas à changer : le moteur fait suivre la clé quand la table est renommée. Seul le nom de la clé contenait l'ancien nom de table. Chaque table concernée reçoit donc sa propre migration, qui passe après le renommage et renomme sa clé (`produits_magasin_id_magasin_fkey` devient `produits_magasin_id_boulangerie_fkey`). Vos autres modèles ne changent pas : `belongs_to: magasin` désigne le fichier `magasin.rs`.

**Selon le moteur.** PostgreSQL et MySQL n'ont pas d'instruction pour renommer une clé : elle est retirée puis remise, ce qui fait revérifier les lignes de la table. Sous SQLite, une clé suit sa table et son nom ne sert jamais à la désigner : rien n'est fait, et le renommage passe même quand la table a des clés.

**Les tables liste.** La table d'un champ liste (`boulangerie_genres`) suit le renommage de son modèle, avec ses index et sa clé. Renommer le champ se déclare sur le champ : `styles: checkbox [enum(Genre), changed_from: "genres"]`.

**Quand la déclaration compte.** Comme pour une colonne, `changed_from` n'est retenu que si la table de l'ancien nom a un snapshot, que plus aucun modèle ne la produit, et que le nouveau nom n'a pas encore de snapshot. Une fois `runique migration up` passé, le snapshot est sous le nouveau nom, celui de l'ancien est retiré, et le `changed_from` est retiré du fichier du modèle, dans le même lot de fichiers : tout est écrit, ou rien. Seule la directive part, avec sa virgule ; le reste du fichier est conservé tel quel. Cela vaut pour tous les `changed_from` du modèle ou du bloc `extend!{}` dont la table vient d'être migrée, colonnes comprises. Si une coupure de courant interrompt ce lot, le prochain `makemigrations` remet les fichiers dans leur état d'avant, ceux des modèles compris. Une faute dans l'ancien nom n'est pas silencieuse : `makemigrations` voit une table à supprimer et s'arrête sans `--force`.

**Dans le même lancement.** Un renommage et d'autres changements de la même table (colonne ajoutée, index retiré) vont dans le même fichier. Une seule combinaison est refusée : donner à la table renommée une **nouvelle** clé vers une table créée ou renommée dans ce même lancement. Faites le renommage, `runique migration up`, puis la clé. Deux modèles ne peuvent pas se dire renommés depuis la même table.

**Entre les deux commandes.** Dès que vous avez changé `table:`, votre code vise le nouveau nom alors que la base a encore l'ancien : les requêtes sur cette table échouent jusqu'à `runique migration up`, comme après l'ajout d'une colonne.

## Nommer un index

Le nom d'un index de `meta` est construit depuis la table et ses colonnes (`{table}_{colonnes}_uniq` pour `unique_together`, `idx_{table}_{colonnes}` pour `indexes`). S'il dépasse 63 caractères, `makemigrations` s'arrête en le nommant, avec ou sans `--force`, et n'écrit rien. Sans renommer la table ni une colonne, donnez à l'index un nom plus court avec `as` :

```rust
meta: {
    unique_together: [(guild_id, date_key, user_id, target_user_id) as "member_interactions_key"],
}
```

Au lancement suivant, pour un index déjà migré :

- **seul le nom change** (ajout, retrait ou changement du `as`) : l'index est créé sous son nouveau nom, puis l'ancien est supprimé ;
- **les colonnes ou l'unicité changent sous le même nom** : l'index est supprimé, puis recréé. `down` remet le précédent ;
- **une de ses colonnes est renommée** avec `changed_from` : le moteur fait suivre l'index, qui garde son nom. Rien n'est recréé.

Un nom construit suit le renommage de sa table ; un nom donné avec `as` ne change pas. La syntaxe complète est dans [le DSL](/docs/fr/model/dsl).

## Mettre une table en pause : `managed: false`

Pour que `makemigrations` laisse une table tranquille sans que vous retiriez son modèle, déclarez-le dans son `meta` :

```rust
model! {
    Menu,
    table: "menus",
    pk: id => i32,
    { titre: text [required] },
    meta: { managed: false }
}
```

Tant que la clé vaut `false` :

- rien n'est généré pour la table : ni création, ni modification, même si vous changez le modèle ;
- la table n'est pas supprimée, avec ou sans `--force` ;
- les tables de ses champs liste (`checkbox`, `multichoice`) sont en pause avec elle ;
- son snapshot, si elle en a un, reste tel quel ;
- une migration encore en attente pour elle reste telle quelle : appliquez-la avant de relancer `makemigrations`.

Le modèle reste un modèle comme les autres dans votre code : l'entité est générée, les requêtes et les formulaires fonctionnent, et un `belongs_to` d'un autre modèle vers lui produit sa clé étrangère normalement. Si la table n'existe pas en base, c'est à vous de la créer.

Chaque lancement rappelle les tables en pause :

```
$ runique makemigrations
Tables en pause (`managed: false`), ignorées par makemigrations : menus
```

Pour reprendre, retirez la clé (ou écrivez `managed: true`) : `makemigrations` compare le modèle au snapshot et génère la différence, comme pour n'importe quelle table. Sans snapshot, il génère la création.

`managed` n'accepte que `true` ou `false`. Un modèle égale une table : deux modèles pour la même table sont refusés, que l'un soit en pause ou non.

C'est la seule façon de mettre une table en pause. Un modèle mis en commentaire ou déplacé est absent pour le lecteur, et sa table est proposée à la suppression (voir « Supprimer une table », plus haut).

## Relancer avant d'appliquer

Tant que `runique migration up` n'est pas passé, les migrations écrites sont **en attente** (elles portent la ligne `// runique: waiting migrate up`) et leurs tables n'ont pas de snapshot. `makemigrations` ne compare donc rien tant qu'il en reste une : il s'arrête, nomme les migrations en attente et renvoie vers `runique migration up`. Aucun fichier n'est écrit ni modifié, avec ou sans `--force`, que les modèles aient changé ou non.

`makemigrations` n'écrit jamais par-dessus une migration : ni une migration appliquée, ni une migration en attente, même retouchée à la main. Chaque changement fait après `runique migration up` donne une migration de plus, à côté des précédentes.

Trois états arrêtent la commande :

- la migration est écrite et **n'a jamais été appliquée** (elle porte encore sa première ligne) ;
- la migration a été **appliquée sur une autre base** que celle de votre `.env` (sa première ligne est retirée, mais cette base ne la connaît pas) ;
- la migration est **appliquée mais ses fichiers ne sont pas terminés** (`runique migration up` a été coupé entre la base et les fichiers).

Dans les trois cas, `runique migration up` remet le projet d'aplomb.

> Pour revenir sur une migration que vous n'avez pas encore appliquée, supprimez son fichier et ses deux lignes dans `lib.rs` (`mod …;` et `Box::new(…::Migration)`), puis relancez `makemigrations`.

## Deux migrations écrites en parallèle

Sous le tag, chaque migration générée porte une seconde ligne qui dit d'où elle part pour sa table :

```rust
// runique: waiting migrate up
// runique: from m20261120_101500_create_menus_table
```

C'est la dernière migration déjà en place qui touche cette table, ou `none` pour la première. `runique migration up` retire le tag et laisse cette ligne.

Avant tout calcul, `makemigrations` refuse de continuer si deux migrations de `lib.rs` partent du même point pour la même table : elles ont été écrites chacune de leur côté (deux développeurs sur la même table, puis leurs travaux réunis), et Runique ne peut pas savoir laquelle la table doit suivre. Le message nomme la table et les deux migrations ; rien n'est écrit. Il n'y a pas de commande pour les réunir : c'est au développeur de n'en garder qu'une.

Les migrations écrites avant la 4.1 n'ont pas cette ligne et ne sont pas concernées par ce contrôle.

La contrepartie : un snapshot signifie « déjà migré ». Des snapshots copiés d'un autre projet sans leurs fichiers de migration font croire à `makemigrations` que les tables existent ; il ne génère alors rien pour elles.

### Logique `extend!{}`

Quand vous utilisez `extend! { table: "eihwaz_users", ... }`, `makemigrations` :
1. Identifie la table framework ciblée.
2. Stocke l'extension dans un dossier de snapshot dédié.
3. Génère un `ALTER TABLE` au lieu d'un `CREATE TABLE`.

Retirer un champ du bloc retire sa colonne. Retirer le bloc entier, ou le laisser sans champ, retire toutes les colonnes qu'il avait ajoutées : `makemigrations` le voit par le snapshot de l'extension, même quand le projet n'a plus aucun bloc. Dans les deux cas c'est un retrait de colonne, refusé sans `--force` puisque ses données sont perdues. Une fois le retrait appliqué par `migration up`, le snapshot d'une extension qui n'a plus de champ est supprimé. La table du framework, elle, n'est jamais supprimée.

---

## Exemples concrets

### Renommer une colonne sans perte de données

Renommer un champ directement produit un `DROP` + `ADD` → données perdues. L'indice `changed_from` signale l'intention à l'outil non interactif :

```rust
model! {
    Employe,
    table: "employes",
    pk: id => i32,
    {
        // avant :  job_title: text,
        title: text [changed_from: "job_title"],
    }
}
```

`makemigrations` émet alors `ALTER TABLE employes RENAME COLUMN job_title TO title` (PostgreSQL, MySQL, SQLite). L'attribut est une directive de migration uniquement : aucun effet sur l'entité ou le formulaire générés. Garde-fou : si l'ancienne colonne existe encore dans le snapshot (hint périmé), aucun rename n'est émis.

La colonne peut être modifiée dans le même lancement (`title: text [required, changed_from: "job_title"]`) : elle est comparée à ce qu'elle était sous son ancien nom, et la migration la renomme puis la modifie. La modification suit les règles habituelles : rendre obligatoire une colonne facultative demande `--force`.

### Étendre une table framework avec `extend!{}`

Pour ajouter des colonnes à `eihwaz_users` (ou `eihwaz_groupes`) sans toucher au framework :

```rust
use runique::prelude::*;

extend! {
    table: "eihwaz_users",
    fields: {
        bio:         textarea [nullable],
        avatar:      image    [nullable, upload_to: "avatars/"],
        website:     url      [nullable],
        is_verified: bool     [default: false],
    }
}
```

Au prochain `makemigrations`, ces champs deviennent un `ALTER TABLE eihwaz_users ADD COLUMN …` (jamais un `CREATE TABLE`). Les champs d'`extend!{}` suivent les mêmes types, options et règles de nullabilité que `model!{}`, `changed_from` compris.

### Générer, appliquer, annuler

```bash
# Détecte le diff et écrit les fichiers de migration
runique makemigrations

# Les changements destructifs sont bloqués par défaut. Pour les autoriser :
runique makemigrations --force
# NB : pour un changement de type de colonne, --force débloque juste
# l'exécution — le fichier généré reste un commentaire "Manual migration
# required.", jamais un vrai ALTER (voir l'encart plus haut).

# Chemins personnalisés (défauts : src/entities et migration/src)
runique makemigrations --entities src/entities --migrations migration/src

# Appliquer les migrations générées
runique migration up

# Annuler les N dernières / voir l'état
runique migration down -n 1
runique migration status
```

---

← [**Architecture**](/docs/fr/architecture) | [**Modèles**](/docs/fr/model) →
