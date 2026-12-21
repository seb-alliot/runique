# DSL `model!` & `extend!`

## Macros exposées

- `model! { ... }` : déclare un modèle (entité SeaORM + migrations + formulaire admin)
- `extend! { ... }` : ajoute des colonnes à une table framework existante
- `#[form(...)]` : lie un formulaire Rust à un `model!` (voir [Formulaires & enjeux](/docs/fr/model/formulaires))

Toutes sont disponibles via `use runique::prelude::*`.

---

## Structure du DSL `model!`

Le parseur attend les blocs **dans cet ordre strict** (les blocs optionnels peuvent être absents mais pas réordonnés) :

```rust
model! {
    NomModele,              // 1. Nom (PascalCase)
    table: "nom_table",     // 2. Nom de la table SQL (suivi au besoin de changed_from: "ancien_nom", puis de columns: camelCase,)
    pk: champ => type,      // 3. Clé primaire
    enums: { ... },         // 4. Optionnel — enums locaux
    { ... },                // 5. Champs — bloc anonyme, types sémantiques
    relations: { ... },     // 6. Optionnel — relations SeaORM
    meta: { ... },          // 7. Optionnel — contraintes & tri
}
```

```rust
model! {
    Article,
    table: "articles",
    pk: id => i32,
    {
        titre:      text      [required, max_length: 150],
        contenu:    textarea  [required],
        is_active:  bool      [default: true],
        created_at: datetime  [auto_now],
    }
}
```

> Le bloc de champs est **toujours** un bloc anonyme `{ ... }`, jamais précédé du mot-clé
> `fields:`. Ne pas confondre avec `extend!{}`, qui lui exige `fields:`. Ce sont deux macros
> différentes, avec deux grammaires différentes (voir plus bas).

---

## Clé primaire (`pk`)

```
pk: nom_champ => type
```

| Type   | SQL Postgres          | SQL MySQL               | Auto-incrément | Création                        |
|--------|-----------------------|--------------------------|----------------|----------------------------------|
| `i32`  | `SERIAL`              | `INT AUTO_INCREMENT`     | ✅ Oui          | séquence DB                      |
| `i64`  | `BIGSERIAL`           | `BIGINT AUTO_INCREMENT`  | ✅ Oui          | séquence DB                      |
| `uuid` | `UUID`                | `VARCHAR(36)`            | ❌ Non          | `Uuid::now_v7()` côté Rust        |
| `Pk`   | alias `i32`/`i64`/`Uuid` | idem                   | selon le type   | selon la feature active          |

**L'alias `Pk`** défère au type global de l'application, résolu par feature Cargo. **Une seule**
peut être active à la fois (`compile_error!` si deux sont déclarées ensemble) :

```toml
[dependencies]
# rien de déclaré → Pk = i32 (défaut)
runique = { version = "4.0.0", features = ["postgres", "big-pk"] }    # Pk = i64
runique = { version = "4.0.0", features = ["postgres", "pk-uuid"] }   # Pk = Uuid (généré via Uuid::now_v7())
```

La commande `runique` suit cette même feature : `makemigrations` et `migration up` lisent dans le `Cargo.toml` de votre projet (par cargo) ce que vaut `Pk`, quelle que soit la façon dont la commande a été installée. Une seule installation sert donc un projet en `i32`, un autre en `big-pk` et un troisième en `pk-uuid`. Lancez-la depuis la racine du projet.

Utilisez `big-pk` quand vous anticipez plus de ~2 milliards de lignes dans une table, ou pour interopérer avec un schéma existant utilisant des clés primaires `BIGINT`. Utilisez `pk-uuid` pour des identifiants non séquentiels (multi-tenant, génération côté client, exposition publique des ids sans révéler le volume de lignes).

### Clé de plusieurs champs

Quand aucune colonne seule ne désigne une ligne, la clé est faite de plusieurs champs du modèle,
nommés entre parenthèses :

```rust
model! {
    StatJour,
    table: "stats_jour",
    pk: (guild_id, jour),
    {
        guild_id: text [required],
        jour:     date [required],
        messages: int [required],
    }
}
```

`guild_id` peut se répéter, `jour` aussi, jamais les deux ensemble. La base reçoit une seule clé
primaire, `PRIMARY KEY (guild_id, jour)`, et aucune colonne `id`.

- **Les champs** se déclarent dans le bloc comme les autres, avec leurs options. Leur ordre dans
  `pk:` est celui de la clé, en base et en Rust : `Entity::find_by_id(("111".to_string(), jour))`.
- **2 à 12 champs**, non `nullable`, de type `text`, `email`, `url`, `slug`, `char`, `i8`, `i16`,
  `int`, `bigint`, `u32`, `u64`, `uuid`, `date`, `choice` ou `radio`.
- **À la création**, chaque champ sans `default` doit recevoir sa valeur : Runique n'en invente pas,
  et l'insertion est refusée sans elle. Ensuite, la clé ne change plus : formulaires et admin la
  montrent verrouillée.
- **Dans une route**, il faut un paramètre par champ : `{stat_guild_id}` et `{stat_jour}` pour le
  formulaire `"stat"`. Si l'un manque, la ligne est « introuvable » et rien n'est créé.
- **Dans l'admin**, l'adresse d'une ligne réunit les valeurs (`111~2026-12-20`), et chaque champ de
  la clé a ses droits, comme une autre colonne.
- **Refusés avec une telle clé** : un champ liste (`checkbox`, `multichoice`), `has_many`, `has_one`
  et `many_to_many` dans ce modèle. Ils désignent une ligne par une seule colonne. Un autre modèle
  pointe vers lui en nommant toute la clé : voir
  [`belongs_to` sur plusieurs colonnes](#belongs_to-sur-plusieurs-colonnes).

### `Pk` sur un champ normal (pas seulement la PK)

Le mot-clé `Pk` est aussi utilisable sur un **champ FK ordinaire**, pas uniquement dans
`pk: id => Pk`. C'est la façon recommandée de déclarer une colonne qui référence la clé
primaire d'une autre table : elle suit alors automatiquement la même feature, sans jamais se
désynchroniser si vous changez `big-pk`/`pk-uuid` plus tard.

```rust
model! {
    Chapitre,
    table: "chapitre",
    pk: id => Pk,
    {
        cour_id: Pk [required],   // suit automatiquement le type de Cours.id
        titre:   text [required],
    },
    relations: {
        belongs_to: Cour via cour_id [cascade],
    }
}
```

**À éviter** : déclarer une FK avec un type figé (`cour_id: int [required]`) quand la table
référencée utilise `pk: id => Pk`. Ça compile et fonctionne tant que `Pk` vaut `i32`, mais se
désynchronise silencieusement dès qu'une feature (`big-pk`/`pk-uuid`) change. C'est le même type de
bug que documenté plus bas pour `big-pk`. Utiliser `Pk` sur le champ FK élimine le risque à la
source, sans code de conversion (`.try_into()`) à maintenir.

**Contrainte lors de l'activation de `big-pk`/`pk-uuid`** : chaque colonne FK pointant vers une
clé primaire `Pk` doit rester cohérente avec elle. La forme `cour_id: Pk` (ci-dessus) le garantit
automatiquement ; une colonne figée en `bigint`/`int`/`uuid` doit être mise à jour manuellement
si vous changez de feature après coup.

> **Le choix de `big-pk`/`pk-uuid` doit être fait avant la première migration.**
> Une fois les migrations appliquées, basculer de mode est un changement cassant : les colonnes
> en base ont déjà un type concret, et changer la feature ne modifie que le type Rust ; le
> schéma reste intact. Changer après coup nécessite une migration manuelle pour `ALTER` chaque
> colonne PK et FK, avec un risque de troncature (`big-pk` → défaut) ou d'incompatibilité totale
> de format (`pk-uuid` ↔ n'importe quel type entier). Choisissez un mode au démarrage du projet.
>
> `makemigrations` ne migre pas une clé primaire. Si le nom ou le type de la clé d'une table
> déjà appliquée change, ou les champs d'une clé de plusieurs et leur ordre (dans le modèle, ou par la feature pour une clé écrite `Pk`), la commande
> s'arrête, liste les tables concernées (`users: id (Integer) -> id (Uuid)`) et n'écrit rien,
> avec ou sans `--force`. Remettez la clé d'origine pour continuer.

---

## Types de champs

Le type Rust indiqué est celui d'une colonne NOT NULL ; une colonne `nullable` donne `Option<T>`.

| Type DSL          | Type Rust généré          | Colonne SQL créée par `makemigrations` |
|--------------------|---------------------------|---------------------------------|
| `text`             | `String`                  | `VARCHAR`, ou `VARCHAR(n)` avec `max_length: n` |
| `char`             | `String`                  | `VARCHAR`                       |
| `email`            | `String`                  | `VARCHAR(254)`, format validé  |
| `password`         | `String`                  | `VARCHAR`, haché automatiquement |
| `richtext`         | `String`                  | `TEXT`, HTML écrit dans une zone de texte, nettoyé à l'enregistrement (pas d'éditeur visuel) |
| `textarea`         | `String`                  | `TEXT`, multi-ligne            |
| `url`              | `String`                  | `VARCHAR`, format validé       |
| `slug`             | `String`                  | `VARCHAR`                       |
| `color`            | `String`                  | `VARCHAR`, couleur hex         |
| `phone`            | `String`                  | `VARCHAR(20)`, ou `VARCHAR(n)` avec `max_length: n` |
| `i8`               | `i8`                      | `TINYINT`                       |
| `i16`              | `i16`                     | `SMALLINT`                      |
| `int`              | `i32`                     | `INTEGER`                       |
| `bigint`           | `i64`                     | `BIGINT`                        |
| `u32`              | `u32`                     | `INTEGER UNSIGNED`              |
| `u64`              | `u64`                     | `BIGINT UNSIGNED`               |
| `f32`              | `f32`                     | `FLOAT`                         |
| `float`            | `f64`                     | `DOUBLE`                        |
| `percent`          | `f64`                     | `DOUBLE`, formulaire borné à 0–100 |
| `decimal`          | `Decimal`                 | `DECIMAL(p, s)`, exige `max_digits` et `decimal_places` |
| `bool`             | `bool`                    | `BOOLEAN`                       |
| `date`             | `NaiveDate`                | `DATE`                          |
| `time`             | `NaiveTime`                | `TIME`                          |
| `datetime`         | `NaiveDateTime`            | `DATETIME`                      |
| `timestamp`        | `NaiveDateTime`            | `DATETIME`                      |
| `timestamp_tz`     | `DateTime<Utc>`            | `TIMESTAMP WITH TIME ZONE`      |
| `uuid`             | `Uuid`                     | `UUID`                          |
| `Pk`               | `i32`/`i64`/`Uuid`         | selon la feature, voir ci-dessus |
| `json`             | `serde_json::Value`        | `JSON`                          |
| `json_binary`      | `serde_json::Value`        | `JSON`                          |
| `array(text)`      | `Vec<String>`              | `TEXT[]`, Postgres seulement (voir plus bas) |
| `array(i32)`       | `Vec<i32>`                 | `INTEGER[]`, Postgres seulement (voir plus bas) |
| `array(NomEnum)`   | `Vec<NomEnum>`             | tableau du type de l'enum, Postgres seulement (voir plus bas) |
| `binary`           | `Vec<u8>`                  | `BINARY(n)`, 255 par défaut, `max_length: n` |
| `var_binary`       | `Vec<u8>`                  | `VARBINARY(n)`, 255 par défaut, `max_length: n` |
| `blob`             | `Vec<u8>`                  | `BLOB`                          |
| `ip`               | `String`                   | `VARCHAR`, format validé       |
| `cidr`             | `String`                   | `VARCHAR`                       |
| `mac_address`      | `String`                   | `VARCHAR`                       |
| `interval`         | `String`                   | `VARCHAR`                       |
| `image`            | `String`                   | `VARCHAR`, chemin du fichier   |
| `audio`            | `String`                   | `VARCHAR`, chemin du fichier   |
| `video`            | `String`                   | `VARCHAR`, chemin du fichier   |
| `document`         | `String`                   | `VARCHAR`, chemin du fichier   |
| `file`             | `String`                   | `VARCHAR`, chemin du fichier   |
| `choice`           | `NomEnum`                  | colonne de l'enum, requiert `enum(NomEnum)`, rendu `<select>` |
| `radio`            | `NomEnum`                  | idem `choice`, rendu en boutons radio |
| `multichoice`      | — (liste, voir plus bas)   | table à part `{table}_{champ}`, rendu `<select multiple>` |
| `checkbox`         | — (liste, voir plus bas)   | idem `multichoice`, rendu en cases à cocher |

`VARCHAR` sans longueur prend la valeur par défaut du moteur : illimité sous Postgres,
`VARCHAR(255)` sous MySQL, `TEXT` sous SQLite. `ip`, `cidr`, `mac_address` et
`interval` restent des `VARCHAR` : leurs types natifs n'existent que sous Postgres.

**Limites des moteurs**, refusées à la compilation quand une seule feature de moteur est
active : `i8` et `u32` sous Postgres, `u64` sous Postgres et SQLite (la valeur ne peut pas être
relue dans le type Rust). Sous MySQL, `binary` est une colonne à **longueur fixe**,
complétée par des `0x00` : utilisez `var_binary` pour relire exactement les octets écrits.

**Tableaux, sous Postgres seulement.** `array(text)`, `array(i32)` et `array(NomEnum)` rangent plusieurs
valeurs dans la colonne elle-même :

```rust
role_ids: array(text) [nullable, default: []],
emojis:   array(text) [default: ["👍", "👎"]],
paliers:  array(i32)  [required],
actions:  array(Sanction) [nullable, default: ["BAN"]],
```

- `default:` prend une liste entre crochets, vide ou non.
- `array(NomEnum)` demande un enum texte déclaré dans `enums:` ; son `default:` est fait des valeurs
  stockées de l'enum. Pour une liste sur les trois moteurs, voyez les champs `checkbox` et
  `multichoice`.
- Dans l'admin et les formulaires, la valeur se tape comme une liste JSON : `["a", "b"]`, `[1, 2]`.
- Sous MySQL et SQLite, le modèle est refusé à la compilation et `makemigrations` s'arrête :
  utilisez `json`.
- Passer une colonne `json` déjà migrée en `array(…)` ne convertit pas ses valeurs : Postgres
  refuse la migration.

> **`decimal` exige sa précision et son échelle** : `max_digits` (tous les chiffres) et
> `decimal_places` (ceux après la virgule), sinon erreur de compilation. Sans elles,
> MySQL créeraient `DECIMAL(10, 0)` et arrondiraient chaque valeur à l'entier.
> Bornes : `1 ≤ max_digits ≤ 65`, `decimal_places ≤ 30` et `≤ max_digits`.
>
> ```rust
> prix: decimal [required, max_digits: 10, decimal_places: 2],   // jusqu'à 99999999.99
> ```

---

## Options de champ

Dans un bloc `[...]`, séparées par des virgules, valeur après `:` quand l'option en prend une :

```rust
username: text [required, max_length: 150, unique],
```

| Option                   | Description                                                     |
|--------------------------|-------------------------------------------------------------------|
| `required`               | Champ **obligatoire dans le formulaire**. Ne dit rien de la colonne |
| `nullable`               | Colonne `NULL`, type Rust `Option<T>`                           |
| `unique`                 | Contrainte `UNIQUE`                                              |
| `max_length: n`          | Longueur max : validation **et** taille de colonne (`VARCHAR(n)`, `BINARY(n)`, `VARBINARY(n)`) |
| `min_length: n`          | Longueur min (validation)                                        |
| `min: n` / `max: n`      | Bornes entières (validation), types entiers seulement           |
| `min: n.0` / `max: n.0`  | Bornes flottantes (validation), `float`, `f32`, `decimal` ; une seule borne suffit |
| `max_digits: n`          | `decimal` uniquement, nombre total de chiffres (obligatoire)     |
| `decimal_places: n`      | `decimal` uniquement, chiffres après la virgule (obligatoire)    |
| `default: valeur`        | Valeur par défaut SQL (`true`, `0`, `"draft"`, etc.) ; sur un champ enum, une de ses valeurs stockées |
| `auto_now`               | Rempli à la création, exclu des formulaires                    |
| `auto_now_update`        | Rempli à chaque enregistrement, exclu des formulaires          |
| `readonly`               | Exclu de la migration générée (colonne existe côté Rust, non gérée par `derive_form`) |
| `label: "str"`           | Libellé personnalisé dans les formulaires                        |
| `upload_to: "path"`      | Champ fichier, dossier d'upload                                 |
| `max_size: n MB`         | Champ fichier, taille max (`KB`/`MB`/`GB`)                      |
| `rows: n`                | `textarea` / `richtext` / `json`, hauteur du widget             |
| `enum(NomEnum)`          | Lie le champ à un enum déclaré dans `enums:`                     |
| `changed_from: "x"`      | Renomme la colonne, ou le champ liste (voir plus bas)             |
| `column: "x"`            | Nom exact de la colonne SQL (voir plus bas)                       |
| `skip`                   | Exclu des formulaires générés                                    |
| `no_hash`                | Champs `password` uniquement, désactive le hachage automatique  |

Un attribut inconnu ou non valide pour le type est une **erreur de compilation**, qui nomme le
champ et l'attribut. `makemigrations` lit le DSL avec le même parseur que la macro : un modèle
refusé par l'un est refusé par l'autre, avec le fichier, la ligne et la colonne.

> **Le nom d'une colonne ne décide de rien.** Une colonne `created_at` sans `auto_now` n'a pas de
> valeur par défaut, une colonne `cache_key` est migrée comme les autres : seuls les attributs
> comptent.

> **`readonly`** (DB-level) est distinct du `readonly` de `#[form]`
> (`field_readonly()`, désactive un champ dans le rendu HTML d'une instance de formulaire
> précise). `readonly` sur le champ du modèle exclut la colonne de la migration générée ;
> `field_readonly()` désactive juste un widget au runtime. Les deux peuvent coexister.

### Nullabilité

Une colonne est **NOT NULL**, sauf si elle est déclarée `nullable`. `required` ne concerne que
le formulaire. Le parseur refuse, à la compilation :

- `required` et `nullable` ensemble ;
- `nullable` sur `auto_now` / `auto_now_update` : le framework les remplit toujours ;
- un champ qui n'est pas de type texte (nombre, date, choix, uuid, json…) déclaré sans
  `required`, `nullable` ni `default` : un champ facultatif laissé vide n'aurait rien à
  enregistrer dans une colonne NOT NULL. Les champs texte, fichier, binaire et `bool` sont
  acceptés sans ces attributs.

> **Un champ texte ou fichier laissé vide n'écrit rien dans sa colonne.** Runique n'enregistre pas
> de texte vide. Sur une colonne NOT NULL sans valeur par défaut :
>
> - à la création, la base refuse la ligne (« Une valeur obligatoire est manquante ») ;
> - à la modification, l'ancienne valeur est conservée : vider le champ ne l'efface pas.
>
> Pour un champ réellement facultatif, déclarez-le `nullable` : laissé vide, il vaut `NULL`, à la
> création comme à la modification. Une case `bool` décochée, elle, enregistre `false`.

```rust
{
    titre:      text  [required],          // NOT NULL, obligatoire dans le formulaire
    sous_titre: text,                      // NOT NULL : à remplir à la création (voir l'encadré)
    resume:     text  [nullable],          // facultatif : NULL si laissé vide — Option<String>
    note:       int   [default: 0],        // NOT NULL, 0 si rien n'est saisi
    publie_le:  date  [nullable],          // NULL possible — Option<NaiveDate>
}
```

### `auto_now` / `auto_now_update`

Remplis par l'entité elle-même (`ActiveModelBehavior::before_save`), de la même façon sur tous
les moteurs : `auto_now` à la création s'il n'est pas déjà posé, `auto_now_update` à chaque
enregistrement. La migration ajoute aussi `DEFAULT CURRENT_TIMESTAMP`, pour une insertion faite
hors de SeaORM. Le type Rust est `T` (jamais `Option<T>`), et ces champs sont exclus de
`admin_from_form` et d'`admin_partial_update`.

### Longueurs de colonne

`max_length` donne la taille de la colonne, suivie par les snapshots : l'agrandir produit un
simple `ALTER`, la réduire demande `--force` (des valeurs plus longues seraient tronquées ou
refusées). Un snapshot écrit avant la 3.0 reprend une seule fois les longueurs du modèle, sans
produire de migration.

### Bornes et `customize`

`min_length`, `max_length`, `min` et `max` passent dans les formulaires générés depuis le
modèle. Un formulaire peut les **resserrer** dans `customize`, jamais les **desserrer** : un
`customize` qui allonge un `max_length`, abaisse un `min`, etc. provoque un panic à la
construction du formulaire, avec un message qui nomme le champ et la borne.

### Nommer les colonnes : `columns:` et `column:`

Une colonne porte le nom de son champ. Pour reprendre une base qui existe déjà, avec ses propres
noms, deux options facultatives :

```rust
model! {
    Guild,
    table: "guilds",
    columns: camelCase,                    // toutes les colonnes du modèle
    pk: guild_id => Pk,                    // → "guildId"
    {
        access_type: text,                 // → "accessType"
        kind: text [column: "type"],       // → "type", ce champ seulement
    }
}
```

`columns:` se place après `table:` (et `changed_from:`), avant `pk:`, et accepte `camelCase` ou
`snake_case`. `column:` l'emporte sur `columns:`. La clé primaire suit `columns:`.

**Seul le SQL change.** `via:`, `meta:`, `#[form(fields = [...])]`, les formulaires, les droits et
l'admin gardent le nom du champ (`access_type`). Ce qui s'écrit en SQL prend celui de la colonne :
les migrations, le nom construit d'un index, `Column::AccessType.as_str()`, l'ancien nom donné à
`changed_from`, les colonnes écrites en texte dans `search_cond!(… or("accessType" …))`, et les
clés d'une ligne lue avec `into_json()`.

Refusés à la compilation : une autre valeur pour `columns:`, un nom de colonne invalide (mêmes
règles que `table:`) et deux champs sur la même colonne. Un champ liste (`checkbox`,
`multichoice`) n'a pas de colonne : `column:` y est refusé, et sa table garde `owner_id` et
`value`. `extend!{}` n'accepte ni l'un ni l'autre.

> **Sur une table déjà migrée**, ajouter `columns:` ou `column:` change le nom des colonnes :
> donnez l'ancien avec `changed_from`, sinon `makemigrations` y voit une colonne retirée et une
> colonne ajoutée. `access_type: text [column: "accessType", changed_from: "access_type"]`.
> Une clé primaire déjà migrée ne change pas de nom : `makemigrations` le refuse.

### Renommer une colonne : `changed_from`

Renommer un champ sans cette option produit un `DROP COLUMN` + `ADD COLUMN` → **perte de données**.
L'outil étant non interactif, il ne peut pas deviner l'intention : il faut le signaler explicitement.

```rust
// avant :  job_title: text,
// après :
title: text [changed_from: "job_title"],
```

`makemigrations` génère alors un `ALTER TABLE … RENAME COLUMN job_title TO title` (supporté par
PostgreSQL, MySQL et SQLite), sans perte de données. L'attribut est une directive de
migration uniquement : il n'a aucun effet sur l'entité ou le formulaire générés. Garde-fou : si
l'ancienne colonne existe toujours dans le snapshot (hint périmé), aucun rename n'est émis.

Fonctionne aussi bien dans `model!{}` que dans `extend!{}`.

### Renommer une table ou un champ liste : `changed_from`

Le même mot sert aux tables. Vous écrivez le **nouveau** nom, et `changed_from` dit comment la
table s'appelait :

```rust
// avant :  table: "magasin",
// après :
model! {
    Magasin,
    table: "boulangerie", changed_from: "magasin",
    pk: id => i32,
    { ... }
}
```

`changed_from` se place juste après `table:`, avant `pk:`. `makemigrations` génère alors un
renommage de table, sans perte de données et sans `--force`. Sans lui, changer `table:` revient à
supprimer l'ancienne table et à en créer une autre : c'est bloqué sans `--force`.

Un champ liste (`checkbox`, `multichoice`) range ses valeurs dans une table nommée
`<table>_<champ>`. Elle suit toute seule le renommage de la table du modèle. Pour renommer le
champ lui-même, même attribut que pour une colonne :

```rust
// avant :  genres: checkbox [enum(Genre)],
// après :
styles: checkbox [enum(Genre), changed_from: "genres"],
```

Les autres modèles n'ont rien à changer : un `belongs_to` désigne le fichier du modèle, pas le nom
de sa table. Le détail de ce que fait la migration est dans
[Renommer une table](/docs/fr/architecture/makemigrations).

L'ancien nom n'accepte que des lettres, des chiffres et `_` ; une table `eihwaz_*` ne peut pas
être renommée.

**La directive ne reste pas dans votre fichier.** Une fois le renommage appliqué par
`runique migration up`, Runique retire lui-même le `changed_from` du fichier du modèle (table,
colonne ou champ liste, dans `model!{}` comme dans `extend!{}`). Seule la directive part, avec sa
virgule ; le reste du fichier n'est pas touché. Si Runique ne peut pas la retirer proprement, il
laisse le fichier tel quel et vous le dit : retirez-la alors à la main.

---

## Enums

Les enums se déclarent dans un bloc `enums: { ... }` distinct des champs, puis sont référencés via `enum(NomEnum)`.

> **Un nom d'enum ne se déclare qu'une fois dans le projet.** Sous PostgreSQL, un enum texte est un type de la base, et il n'y en a qu'un par nom : deux modèles qui déclarent chacun un enum `Statut` se disputeraient le même type (sauf s'ils le partagent, voir [Nommer le type](#nommer-le-type-dun-enum)). `makemigrations` s'arrête donc en nommant l'enum et les modèles (`Statut: commandes, factures`), que les valeurs soient identiques ou non, avec ou sans `--force`, et un bloc `extend!{}` compte comme un modèle. Donnez à chacun son nom : `StatutCommande`, `StatutFacture`. Plusieurs champs d'un même modèle peuvent partager son enum. Un enum entier (`NomEnum: i16 [...]`) n'est pas un type de la base et n'est pas concerné.

```rust
model! {
    Commande,
    table: "commandes",
    pk: id => i32,
    enums: {
        StatutCommande: [
            EnAttente  = ("en_attente",  "En attente"),
            EnCours    = ("en_cours",    "En cours"),
            Livree     = ("livree",      "Livrée"),
            Annulee    = ("annulee",     "Annulée"),
        ],
        Priorite: i32 [Basse = 0, Normale = 1, Haute = 2, Urgente = 9],
    },
    {
        statut:   choice [enum(StatutCommande), required],
        priorite: choice [enum(Priorite), required],
    },
}
```

### Quatre formes de variant : à ne jamais confondre

> **Attention, piège fréquent** : `:` et `=` ne font **pas** la même chose. Une seule
> différence de symbole change complètement le comportement, sans erreur de compilation pour
> vous avertir. Toujours vérifier sur ce tableau, ne pas deviner par analogie.

| Syntaxe                              | Valeur stockée en DB | Libellé affiché (`Display`)                  |
|---------------------------------------|----------------------|-----------------------------------------------|
| `Variant`                             | `"Variant"` (le nom)  | `"Variant"`, retombe sur la valeur DB         |
| `Variant: "Libellé"`                  | `"Variant"` (**inchangé**) | `"Libellé"`                               |
| `Variant = "valeur_db"`               | `"valeur_db"`         | `"valeur_db"`, retombe sur la valeur DB, **pas** sur `Variant` |
| `Variant = ("valeur_db", "Libellé")`  | `"valeur_db"`         | `"Libellé"`                                    |

Résumé de la règle :
- `:` (deux-points) ne touche **que l'affichage** : la valeur stockée reste toujours le nom du variant.
- `=` seul (sans parenthèses) ne touche **que la valeur stockée** : l'affichage retombe dessus, jamais sur le nom du variant.
- `= (a, b)` fixe les deux indépendamment. C'est la seule forme qui permet un nom de variant, une valeur DB et un libellé tous différents.

**Le libellé est purement cosmétique.** Il n'affecte :
- ni le stockage réel (`#[sea_orm(string_value = ...)]` / `#[sea_orm(num_value = ...)]` utilisent toujours la valeur DB, jamais le libellé),
- ni la comparaison de parsing (`FromStr` compare en priorité contre la valeur DB et le nom du variant Rust ; le libellé n'est accepté qu'en repli, seulement s'il diffère des deux autres).

Changer un libellé (`Published: "Publié"` → `Published: "Mis en ligne"`) n'a donc **aucun** impact sur les données stockées ni sur le code qui compare des valeurs d'enum.

> **La valeur DB est stockée exactement telle qu'écrite.** Aucune transformation automatique.

### Changer une valeur : `changed_from`

Une valeur d'un enum texte se renomme, ou se fond dans une autre, en disant sur la valeur qui
reste ce qu'elle était avant. Runique ne devine jamais : une valeur qui change sans
`changed_from` est une valeur retirée et une valeur ajoutée.

```rust
enums: {
    Genre: [
        Novel [changed_from: "Roman"],     // renommée : "Novel" est nouvelle
        Crime,
        Essay [changed_from: "Poetry"],    // fusionnée : "Essay" existait déjà
    ],
},
```

| Ce que `changed_from` nomme | La valeur qui le porte | Ce que fait la migration |
|---|---|---|
| une valeur que l'enum n'a plus | nouvelle | **renommage** : les lignes suivent, sous PostgreSQL le type est renommé sur place |
| une valeur que l'enum n'a plus | déjà dans l'enum | **fusion** : les lignes de l'ancienne valeur doivent prendre celle-ci, puis l'ancienne valeur part |

L'ancienne valeur s'écrit telle qu'elle est stockée (`= "…"` si elle en avait une). Après une
variante de n'importe quelle forme : `Essay = ("essay", "Essai") [changed_from: "poetry"]`.
Refusés à la compilation : une valeur que l'enum a encore, la même ancienne valeur sur deux
variantes, et un enum entier (ses nombres ne sont pas suivis par les migrations). Une fois la
migration de l'enum appliquée par `runique migration up`, la directive est retirée du fichier du
modèle (il reste `[]`, lu comme rien).

**Une valeur retirée qu'une colonne emploie.** Sans `changed_from`, `makemigrations` s'arrête et
nomme les colonnes : Runique ne décide pas de ce que deviennent leurs lignes. `--force` ne lève
pas ce refus. Le `default` du champ n'y sert pas : il ne donne que la valeur des lignes insérées
plus tard. Une valeur qu'aucune colonne n'emploie part sans rien à déclarer. L'`UPDATE` des lignes
d'une fusion n'est pas encore écrit : d'ici là, le fichier contient un avertissement qui nomme la
valeur que les lignes doivent prendre.

**Un enum vit tant qu'un champ l'emploie.** Déclaré dans `enums:` sans champ, il n'existe pas en
base. Quand le dernier champ qui l'emploie part (le champ, ou tout son modèle), l'enum part avec
lui : sous PostgreSQL son type est supprimé, et `runique migration up` retire son snapshot. Ses
valeurs ne sont gardées nulle part : déclaré de nouveau plus tard, il est recréé. Avant de retirer
le dernier champ d'un enum, assurez-vous que ses valeurs ne servent plus.

**Le `default` d'un champ enum** est toujours une de ses valeurs stockées : `default: "Crime"`.
Tout autre texte (`default: ""`, un nom de variante dont la valeur stockée diffère) est refusé à
la compilation. Un champ qui peut ne rien contenir se déclare `nullable`, sans défaut.

### Nommer le type d'un enum

Sous PostgreSQL, le type d'un enum porte son nom en minuscules : `StatutCommande` crée `statutcommande`.
`as "Nom"`, facultatif, lui donne un autre nom, majuscules comprises. Un projet reprend ainsi les types
d'une base existante :

```rust
enums: {
    VerificationLevel as "VerificationLevel": [Low = "LOW", High = "HIGH"],
},
```

- Le nom suit les règles d'un nom de table : lettres, chiffres et `_`, 63 caractères au plus.
- MySQL et SQLite n'ont pas de types d'enum : le nom y est sans effet.
- Un enum entier n'a pas de type à lui : `as` y est refusé à la compilation.
- Sur un enum déjà migré, ajouter `as` renomme son type, sans toucher aux lignes.

**Partager un enum entre plusieurs modèles.** Des modèles qui donnent le même `as "Nom"` et les mêmes
valeurs, dans le même ordre, emploient le même type : il est créé une fois, et supprimé avec le dernier
champ qui l'emploie. Chaque modèle garde son propre enum Rust. Si les valeurs diffèrent,
`makemigrations` s'arrête en nommant l'enum et les modèles : une valeur s'ajoute ou se renomme dans tous
les modèles à la fois.

### Types de backing

| Syntaxe              | Stockage DB                                     |
|----------------------|--------------------------------------------------|
| `NomEnum: [A, B]`     | `ENUM` natif (Postgres) ou `VARCHAR` (MySQL/SQLite) |
| `NomEnum: i8 [...]`   | `TINYINT`, refusé sous Postgres                  |
| `NomEnum: i16 [...]`  | `SMALLINT`                                        |
| `NomEnum: i32 [...]`  | `INTEGER`                                         |
| `NomEnum: i64 [...]`  | `BIGINT`                                          |

Pour un enum entier, `=` fixe la valeur numérique stockée, et **chaque variante doit en avoir
une** (`Basse = 0` ou `Basse = (0, "Basse")`), dans les limites du type, sans doublon. Sinon,
c'est une erreur de compilation : deux variantes avec la même valeur seraient relues l'une pour
l'autre.

### Méthodes générées

| Méthode | Retour | Description |
|---------|--------|-------------|
| `.to_string()` | `String` | Libellé d'affichage |
| `.db_value()` | `&'static str` / `i8` … `i64` | Valeur exacte en base |
| `.form_value()` | `&'static str` | Valeur envoyée par un formulaire (valeur stockée pour un enum texte, nom de la variante pour un enum entier) |
| `::from_str(s)` / `.parse()` | `Result<Self, ()>` | Parsing depuis valeur DB, libellé, ou nom variant |
| `::iter()` | `impl Iterator<Item = Self>` | Itération sur tous les variants |

```rust
use sea_orm::Iterable;

let s = StatutCommande::EnAttente;
s.db_value()   // → "en_attente"
s.to_string()  // → "En attente"

// Pour un <select>
let options: Vec<(String, String)> = StatutCommande::iter()
    .map(|v| (v.db_value().to_string(), v.to_string()))
    .collect();

// Parser depuis une valeur DB
let statut: Option<StatutCommande> = "en_attente".parse().ok();
```

**Dans les templates Tera**, la valeur de comparaison doit correspondre **exactement** à ce qui est stocké en base (sensible à la casse).

---

## Champs fichier

```rust
model! {
    Article,
    table: "articles",
    pk: id => i32,
    {
        image:        image    [upload_to: "media/articles"],
        fichier:      document [upload_to: "docs/"],
        piece_jointe: file     [upload_to: "media/uploads"],
    },
}
```

| Type      | Extensions autorisées              | Champ de formulaire                       |
|-----------|------------------------------------|-------------------------------------------|
| `image`   | `jpg jpeg png gif webp avif`       | `MediaField::image`, contenu vérifié     |
| `audio`   | `mp3 ogg oga wav m4a flac aac`     | `MediaField::audio`, contenu vérifié     |
| `video`   | `mp4 webm mov ogv`                 | `MediaField::video`, contenu vérifié     |
| `document`| `pdf doc docx txt odt`             | `FileField::document`                     |
| `file`    | aucun filtre (sauf extensions actives : `.svg`, `.html`, `.js`…) | `FileField::any`                          |

`upload_to:` est obligatoire pour ces cinq types. Le chemin est relatif à `MEDIA_ROOT`. Voir [Champs](/docs/fr/formulaire/champs) pour le contrôle du contenu.

---

## Relations

```rust
relations: {
    belongs_to: Cour via cour_id [cascade],                        // clé étrangère
    has_many: Commentaire via article_id as commentaires,          // l'inverse d'un belongs_to
    has_one: Profil via user_id as profil,
    many_to_many: Role through UserRole linked role_id,            // par une table de jonction
}
```

| Type             | Contrainte DB   | Description                  |
|------------------|-----------------|-------------------------------|
| `belongs_to`     | ✅ `FOREIGN KEY` + index | Relation N-1             |
| `has_many`       | ❌ code seul     | Relation 1-N, l'inverse d'un `belongs_to` de la cible |
| `has_one`        | ❌ code seul     | Relation 1-1, l'inverse d'un `belongs_to` de la cible |
| `many_to_many`   | ❌ code seul     | Relation N-N par une table de jonction déclarée à part |

Seul `belongs_to` crée quelque chose en base. Les trois autres sont des chemins de requête
construits sur des `belongs_to` déjà déclarés : celui de la cible pour `has_many` et `has_one`,
les deux de la table de jonction pour `many_to_many`.

### `belongs_to` : la clé étrangère

`belongs_to: cible via colonne [on_delete, on_update] as "nom"` est la **seule** façon de déclarer une
clé étrangère. Elle produit à la fois la contrainte SQL et la relation SeaORM :

- **`cible`** est le module de l'entité visée (le fichier `cible.rs` de `src/entities/`) ou une
  table du framework (`eihwaz_users`, …). Le nom du modèle en PascalCase est accepté aussi :
  `Cour` est converti en `cour`. La clé vise la **vraie table et la vraie clé
  primaire** de ce modèle, quel que soit son nom (`pk: code => i32` compris). Une cible
  introuvable est une erreur de `makemigrations`.
- **`colonne`** est un champ déclaré du modèle (de préférence `Pk`, voir plus haut) ou sa clé
  primaire : `pk: guild_id => Pk` avec `belongs_to: Guild via guild_id [cascade]` donne une ligne au
  plus par `Guild`, sous la même clé. La clé se donne alors à la création, et doit exister dans la
  table visée : ni la base ni Runique n'en inventent une, et une insertion sans elle est une erreur.
  Les formulaires et l'admin la demandent quand on crée la ligne, puis la montrent sans la laisser
  modifier.
- **Actions** entre crochets : la première pour `ON DELETE`, la seconde (facultative) pour
  `ON UPDATE` : `cascade`, `set_null`, `restrict`, `set_default`, `no_action`. L'action `ON DELETE`
  est obligatoire : sans elle, erreur de compilation. Sans action `ON UPDATE`, c'est `no_action`. Une
  action inconnue est une erreur de compilation, et `set_null` exige une colonne `nullable`.
- **Index** : `makemigrations` crée un index `idx_<table>_<colonne>` sur chaque colonne de
  `belongs_to`, comme Django, sauf si la colonne est la clé primaire ou le premier champ de celle-ci, déjà `unique` ou en tête d'un
  index déclaré dans `meta`.
- **Nom** : `as "nom"`, facultatif, donne à la contrainte le nom écrit, tel quel. Sans lui, elle
  s'appelle `<table>_<colonne>_<table visée>_fkey`. Il sert pour une base dont les clés ont déjà un
  nom, ou quand le nom construit dépasse les 63 caractères de PostgreSQL. Il suit la règle des noms
  d'index : 1 à 63 lettres, chiffres ou tirets bas, sans chiffre au début. L'ajouter, le changer ou
  l'enlever renomme la clé en base ; renommer une table n'y touche pas.
- **Cycles** : deux nouvelles tables qui se référencent l'une l'autre sont gérées. Sous SQLite,
  la clé reste dans le `CREATE TABLE` ; sous Postgres et MySQL, celle qui ferme le cycle est
  ajoutée par un `ALTER TABLE` une fois l'autre table créée.

> Depuis la 3.0, l'ancienne option de champ `fk(table.col, action)` n'existe plus : elle produit
> une erreur de compilation qui renvoie vers `belongs_to`.

### `belongs_to` sur plusieurs colonnes

Quand une ligne n'est connue que par plusieurs colonnes ensemble, le `belongs_to` les nomme
entre parenthèses, et `to (…)` donne celles de la cible :

```rust
// membre.rs
model! {
    Membre,
    table: "membres",
    pk: id => Pk,
    {
        guild_id: text [required],
        user_id:  text [required],
    },
    meta: {
        unique_together: [(guild_id, user_id)],
    }
}

// combat.rs
relations: {
    belongs_to: Membre via (guild_id, joueur_id) to (guild_id, user_id) [cascade],
}
```

Chaque colonne va avec celle du même rang : `guild_id` désigne `guild_id` de `Membre`, `joueur_id`
désigne `user_id`. La base reçoit une seule clé étrangère.

- **2 à 12 colonnes**, autant des deux côtés, écrites par le nom de leur champ. `to` est
  obligatoire ici, et refusé avec une seule colonne, qui vise toujours la clé primaire.
- **Les colonnes de `to`** sont la [clé primaire](#clé-de-plusieurs-champs) de la cible ou l'un de
  ses `unique_together`, dans le même ordre. Sinon, `makemigrations` s'arrête et le dit. Une table du
  framework ne peut pas être visée ainsi.
- **Actions et nom** s'écrivent comme pour une colonne. `set_null` les vide toutes : elles doivent
  toutes être `nullable`. Si l'une d'elles est vide, la ligne ne pointe vers rien.
- **Index et nom par défaut** réunissent les colonnes : `idx_combats_guild_id_joueur_id` et
  `combats_guild_id_joueur_id_membres_fkey`.
- **En Rust**, la variante aussi : `Relation::GuildIdJoueurId`. `find_related(membre::Entity)` marche
  comme d'habitude. `has_many` et `has_one` ne prennent qu'une colonne : ils ne suivent pas cette
  relation dans l'autre sens.
- **Deux migrations** quand les deux tables existent déjà : créez d'abord le `unique_together`, puis le
  `belongs_to`. Pour les retirer, l'ordre inverse. `makemigrations` refuse de faire les deux à la fois.
- **Renommer une colonne visée** : la clé suit, à condition que le `unique_together` ait un nom
  (`as "…"`). Sans nom, son index change de nom avec la colonne, et `makemigrations` refuse.

### `has_many` et `has_one` : l'inverse d'un `belongs_to`

`has_many: cible via colonne as nom` (et `has_one`, même forme) :

- **`colonne`** est la colonne de la cible qui pointe vers ce modèle : celle de son `belongs_to`.
- **`as nom`** nomme la relation. `via` et `as` sont obligatoires.

```rust
// article.rs
relations: {
    has_many: Commentaire via article_id as commentaires,
}

// commentaire.rs
relations: {
    belongs_to: Article via article_id [cascade],
}
```

**Vers une table du framework** (`eihwaz_users`, …), dont l'entité est écrite à la main dans
`runique` : `has_many` et `has_one` génèrent la relation SeaORM classique
(`has_many(entité)`, `has_one(entité)`), et la colonne `via` n'est pas vérifiée.

### `many_to_many` : par une table de jonction

`many_to_many: cible through jonction linked colonne` :

- **`through jonction`** est la table de jonction : un modèle ordinaire, que vous écrivez, avec un
  `belongs_to` vers chaque côté. Comme tout modèle, son fichier porte son nom (`user_role.rs`) et se range où vous voulez sous `src/entities/`.
- **`linked colonne`** est la colonne de la jonction qui pointe vers la cible. Elle donne aussi
  son nom au chemin (voir plus bas).
- **`via colonne`** est la colonne de la jonction qui revient vers ce modèle. Elle ne s'écrit
  que si la jonction a plusieurs `belongs_to` vers ce modèle, c'est-à-dire dans une relation
  d'un modèle vers lui-même. Dans les autres cas, elle est déduite, et l'écrire est refusé.

```rust
// user_role.rs
model! {
    UserRole,
    table: "user_roles",
    pk: id => Pk,
    {
        user_id: Pk [required],
        role_id: Pk [required],
    },
    relations: {
        belongs_to: User via user_id [cascade],
        belongs_to: Role via role_id [cascade],
    },
    meta: { unique_together: [(user_id, role_id)] }
}

// user.rs
relations: {
    many_to_many: Role through UserRole linked role_id,
}
```

Un modèle relié à lui-même (abonnements entre utilisateurs) écrit `via` :

```rust
// user.rs : la jonction Follow a deux belongs_to vers User
relations: {
    many_to_many: User through Follow via follower_id linked followed_id,
}
```

Un `many_to_many` génère, dans le module du modèle, un type `Linked` par chemin, rangé sous
`linked::<jonction>::<Colonne>`, ou `linked::<jonction>::<via>::<Colonne>` quand `via` est écrit :

```rust
let roles = user.find_linked(user::linked::user_role::RoleId).all(&db).await?;
let suivis = user.find_linked(user::linked::follow::follower_id::FollowedId).all(&db).await?;
```

Le nom reprend chaque mot du chemin : deux chemins différents ont toujours deux noms différents.
Un même chemin déclaré deux fois est refusé.

### Noms et `Related`

- Chaque `belongs_to`, `has_many` et `has_one` est une variante de l'enum `Relation` du modèle :
  `belongs_to` porte le nom de sa colonne (`via author_id` → `Relation::AuthorId`), `has_many` et
  `has_one` celui de leur `as` (`as commentaires` → `Relation::Commentaires`). Deux relations qui
  donneraient la même variante sont refusées. Un `many_to_many` n'a pas de variante : on
  l'atteint par son `Linked`.
- `Related<Cible>` n'est généré que pour une cible visée par une seule relation du modèle ;
  `find_related(Cible)` marche alors aussi, `many_to_many` compris. Pour deux relations vers la
  même cible, il ne saurait pas laquelle suivre : passez par la variante de `Relation` ou par le
  `Linked`.
- Une relation d'un modèle vers lui-même n'a jamais de `Related` : `find_related` ne met pas
  d'alias sur ses jointures, et la même table apparaîtrait deux fois dans la requête.
  `find_related(Entity)` vers soi est donc refusé à la compilation. Ces relations passent par un
  `Linked`, que `find_linked` joint sous un alias : celui de son chemin pour un `many_to_many`, et
  pour un `belongs_to`, un `has_many` ou un `has_one`, `linked::<Variante>`, du nom de sa variante
  dans `Relation` :

  ```rust
  // belongs_to: Category via parent_id, has_many: Category via parent_id as children
  let parent = cat.find_linked(category::linked::ParentId).one(&db).await?;
  let children = cat.find_linked(category::linked::Children).all(&db).await?;
  // chaque catégorie avec son parent, en une requête
  let pairs = category::Entity::find()
      .find_also_linked(category::linked::ParentId)
      .all(&db)
      .await?;
  ```

### Vérifié à la compilation

Les colonnes qu'une relation prend dans un autre modèle (`via` de `has_many` et `has_one`, `via`
et `linked` de `many_to_many`) doivent exister dans ce modèle et y porter un `belongs_to` vers le
bon modèle. Pour `many_to_many`, `via` manquant alors qu'il faut choisir, ou écrit alors qu'il est
inutile, arrête aussi la compilation. Chaque refus donne un message qui dit quoi corriger.

---

## Champs liste : `multichoice` et `checkbox`

Un champ liste contient **plusieurs valeurs d'un enum**. `multichoice` est rendu en
`<select multiple>`, `checkbox` en cases à cocher ; les deux se stockent et s'utilisent de la
même façon.

```rust
model! {
    Livre,
    table: "livres",
    pk: id => Pk,
    enums: { Genre: [Roman, Policier, Jeunesse = ("jeunesse", "Jeunesse")] },
    {
        titre:  text [required],
        genres: checkbox [enum(Genre), required],   // required = au moins une valeur
    }
}
```

- **Stockage** : pas de colonne dans `livres`, et pas de champ `genres` dans le `Model`. Les
  valeurs vivent dans une table `livres_genres`, créée par `makemigrations` : `id`, `owner_id`
  (FK `ON DELETE CASCADE` vers la ligne propriétaire), `value` (la colonne de l'enum), un index
  unique `(owner_id, value)` et un index `(value, owner_id)` pour les filtres.
- **Attributs** : l'enum est obligatoire ; seuls `required`, `enum(...)`, `label` et `changed_from` sont
  acceptés (une liste vide suffit à dire « rien »). Un champ liste ne peut pas être référencé
  dans `meta` ni par `belongs_to`, et n'est pas accepté dans `extend!{}`. Un nom qui masquerait
  une méthode de SeaORM (`get`, `set`, `delete`, `find_related`…) est refusé.

### Lire et écrire

```rust
let genres: Vec<Genre> = livre.genres(&db).await?;          // dans l'ordre d'enregistrement
livre.set_genres(&db, [Genre::Roman, Genre::Policier]).await?; // remplace, en transaction, sans doublon
let par_livre = livre::Model::load_genres(&db, &livres).await?; // une page entière : 1 requête
```

### Filtrer

```rust
search!(livre::Entity => Genres has Genre::Roman)
search!(livre::Entity => Genres has_any [Genre::Roman, Genre::Policier])
search!(livre::Entity => Genres has_all [Genre::Roman, Genre::Policier])
search!(livre::Entity => !Genres has Genre::Roman, Titre icontains "nuit")

livre::Entity::objects.filter(livre::List::Genres.has(Genre::Roman))   // sans search!
```

Les filtres sont des sous-requêtes portables (Postgres, MySQL, SQLite) et sont typés :
passer une valeur d'un autre enum ne compile pas.

### Postgres : lignes et listes en une requête

Avec la feature `postgres`, `fetch_with` renvoie les lignes d'une requête **avec** leur liste,
en un seul aller-retour (filtre et ordre de la requête conservés) :

```rust
let page: Vec<(livre::Model, Vec<Genre>)> =
    livre::List::Genres.fetch_with(&db, livre::Entity::find().limit(50)).await?;
```

Sur un autre moteur, elle renvoie une erreur ; utilisez `load_genres` après avoir lu la page.

### Formulaires et admin

**Dans l'admin**, le champ est affiché (cases ou sélection multiple), enregistré avec sa ligne dans
la même transaction, et pré-rempli sur la page de modification. Il suit les droits de son nom,
comme une colonne : affiché si le compte peut le lire, verrouillé s'il ne peut pas le modifier.
L'historique trace une liste modifiée comme une colonne, avec ses valeurs avant et après, et la
grille des droits d'un admin propose les champs liste à la suite des colonnes.

Une limite : `.form(|f| f.fields([...]))` ne prend que des colonnes. Un modèle qui déclare ainsi
ses champs n'affiche pas ses champs liste.

**Hors de l'admin**, `save()` n'écrit pas la liste : elle vit dans sa propre table, pas dans une
colonne. Écrivez-la depuis votre vue. Dans un formulaire, les valeurs cochées se lisent avec
`cleaned_enums::<Genre>("genres")`, puis s'enregistrent avec `set_genres` (voir « Lire et
écrire » plus haut) :

```rust
let genres = form.cleaned_enums::<Genre>("genres");
livre.set_genres(&db, genres).await?;
```

---

## Meta

```rust
meta: {
    ordering: [-created_at, titre],
    unique_together: [(slug, lang)],
    indexes: [(lang, sort_order)],
    verbose_name: "Article",
    verbose_name_plural: "Articles",
}
```

| Clé                   | Syntaxe               | Effet                                       |
|-----------------------|-----------------------|---------------------------------------------|
| `ordering`            | `[champ, -champ]`     | Tri par défaut, `-` = `DESC`                |
| `unique_together`     | `[(col1, col2)]`, `[(col1, col2) as "nom"]` | Contrainte `UNIQUE` multi-colonnes |
| `indexes`             | `[(col1, col2)]`, `[(col1, col2) as "nom"]` | Index simple multi-colonnes |
| `verbose_name`        | `"chaîne"`            | Nom singulier dans l'interface admin        |
| `verbose_name_plural` | `"chaîne"`            | Nom pluriel dans l'interface admin          |
| `owner`               | `champ`               | Colonne du propriétaire de la ligne : un `belongs_to` vers `eihwaz_users` (vérifié à la compilation). Ouvre les droits `can_update_own` / `can_delete_own`, et l'admin l'impose à la création |
| `label`               | `champ`               | Colonne par laquelle une ligne est nommée dans l'historique de l'admin (sinon sa clé) |
| `managed`             | `true` / `false`      | `false` met la table en pause : `makemigrations` ne génère et ne supprime plus rien pour elle (vrai par défaut). Voir [Mettre une table en pause](/docs/fr/architecture/makemigrations) |

**Nommer un index.** Sans `as`, le nom est construit : `{table}_{colonnes}_uniq` ou `idx_{table}_{colonnes}`. Au-delà de 63 caractères, `makemigrations` le refuse : donnez-en un plus court.

```rust
unique_together: [(group_id, source_message_id, relayed_channel_id) as "group_messages_origin_key"],
```

Le nom a 1 à 63 caractères (lettres, chiffres, tirets bas, sans chiffre au début). Sous PostgreSQL et SQLite, il doit être unique dans toute la base (le schéma, pour PostgreSQL), pas seulement dans la table : deux modèles qui donnent le même nom font échouer `migration up`.

---

## `extend!{}` : extension des tables framework

Ajoute des colonnes à une table Runique et génère une entité SeaORM complète sur cette table.

`extend!{}` produit deux choses :

1. **Schema SQL** : `makemigrations` détecte le bloc et génère des instructions `ALTER TABLE ADD COLUMN`
2. **Entité complète** : `Model`, `Column`, `Entity`, `Form`, `admin_from_form`, `admin_partial_update` couvrant **toutes** les colonnes de la table (colonnes de base + colonnes étendues)

```rust
// src/entities/user_profile.rs
use runique::prelude::*;

extend! {
    table: "eihwaz_users",
    fields: {
        bio:         textarea [nullable],
        avatar:      image    [nullable, upload_to: "avatars/"],
        website:     url      [nullable],
        phone:       phone    [nullable],
        birth_date:  date     [nullable],
        is_verified: bool     [default: false],
    }
}
```

> `extend!{}` exige **toujours** le mot-clé `fields:` avant le bloc de champs, contrairement à
> `model!{}` (bloc anonyme direct). Ce sont deux macros différentes, deux grammaires
> différentes ; ne pas transposer la syntaxe de l'une à l'autre.

Tables autorisées : `eihwaz_users`, `eihwaz_groupes`. Tout autre nom provoque une erreur à la compilation.

Les champs déclarés dans `extend!{}` utilisent les mêmes types, options et règles de nullabilité que `model!` (y compris `changed_from`). Les colonnes ajoutées à une table existante seront remplies pour les lignes déjà présentes : déclarez-les `nullable` ou avec un `default`. Pas de bloc `relations:` ni de champ liste (`multichoice`/`checkbox`) dans `extend!{}`.

### Enums dans `extend!{}`

`extend!{}` accepte un bloc `enums: { ... }` optionnel (entre `table:` et `fields:`), identique à celui de `model!`. La colonne `choice [enum(NomEnum)]` génère le type Rust enum, la colonne typée et le `ChoiceField` peuplé :

```rust
extend! {
    table: "eihwaz_users",
    enums: {
        Seniority: [Junior="junior", Mid="mid", Senior="senior", Lead="lead"],
    },
    fields: {
        job_title: text [nullable],
        seniority: choice [enum(Seniority), nullable],
    }
}
```

`makemigrations` émet la colonne (sur PostgreSQL, un `CREATE TYPE … AS ENUM` ; ailleurs, un `VARCHAR`/`ENUM` natif).

### Workflow complet

```bash
# 1. Déclarer l'extension dans src/entities/
# 2. Générer la migration
runique makemigrations

# 3. Appliquer
runique migration up

# 4. Enregistrer avec ModelAdmin (src/admin.rs)
```

```rust
use runique::admin::ModelAdmin;
use crate::entities::user_profile;

fn user_profiles() -> ModelAdmin<user_profile::Entity> {
    use user_profile::Column::*;
    ModelAdmin::new()
        .title("Profils utilisateurs")
        .list(|l| {
            l.display([Username, Bio, IsVerified])
        })
        .form(|f| f.fields([Bio, Avatar, Website, Phone, BirthDate, IsVerified]))
}

// dans site() : l'extension des comptes passe par accounts_users, pas par register
// (enregistrer un modèle sous la clé des comptes refuse le démarrage)
site.accounts_users(user_profiles())
```

### Ce qui est généré

| Symbole | Description |
| ------- | ----------- |
| `Model` | Struct avec toutes les colonnes (base + étendues) |
| `Column` | Enum SeaORM pour les colonnes |
| `Entity` | `EntityTrait` complet, utilisable avec `search!` |
| `Form` | Formulaire du modèle (`{Table}ModelForm`) couvrant toutes les colonnes |
| `admin_from_form` | Construit un `ActiveModel` depuis les données du formulaire |
| `admin_partial_update` | Construit un `ActiveModel` partiel pour la mise à jour |

### Requêtes depuis les vues

L'entité générée est un `EntityTrait` SeaORM standard, donc `search!` fonctionne directement :

```rust
// Tous les profils vérifiés
let profiles = search!(user_profile::Entity => IsVerified eq true).all(&db).await?;

// Recherche multi-colonnes
let results = search!(user_profile::Entity => or(Username icontains q, Bio icontains q)).all(&db).await?;
```

### Relations vers une table du framework

Une entité pointe vers une table du framework par son nom de table, dans le bloc `relations:` habituel de `model!{}` :

```rust
model! {
    Article,
    table: "articles",
    pk: id => Pk,
    { auteur_id: Pk [required] },
    relations: {
        belongs_to: eihwaz_users via auteur_id [cascade],
    }
}
```

---

## Voir aussi

| Section | Description |
| --- | --- |
| [Génération & ModelSchema](/docs/fr/model/generation) | Code généré, `schema()`, `ModelSchema` |
| [Formulaires & enjeux](/docs/fr/model/formulaires) | `#[form(...)]`, liaison modèle/formulaire |

## Retour au sommaire

- [Models](/docs/fr/model)
