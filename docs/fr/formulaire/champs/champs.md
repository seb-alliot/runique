# Types de champs

[← Helpers de conversion](/docs/fr/formulaire/helpers)

---

## TextField : champs texte

Le `TextField` gère 6 formats spéciaux via l'enum `TextFormat` :

```rust
// Texte simple
form.field(&TextField::text("username").label("Nom").required());

// Email — validé via `validator::ValidateEmail`
form.field(&TextField::email("email").label("Email").required());

// URL — absolue, en `http` ou `https` uniquement
form.field(&TextField::url("website").label("Site web"));

// Formulaire d'inscription / modification — hachage automatique dans finalize()
form.field(
    &TextField::password("password")
        .label("Mot de passe")
        .required()
        .min_length(8, "Min 8 caractères"),
);

// Formulaire de connexion (login) — .no_hash() obligatoire
// Sans .no_hash(), finalize() hache le mot de passe soumis avant la comparaison
// → verify(hash, stored_hash) échoue toujours silencieusement
form.field(
    &TextField::password("password")
        .label("Mot de passe")
        .no_hash()
        .required(),
);

// Textarea
form.field(&TextField::textarea("summary").label("Résumé"));

// RichText — du HTML écrit à la main, nettoyé avant validation (voir plus bas)
form.field(&TextField::richtext("content").label("Contenu"));

// Phone — chiffres/espaces/tirets/parenthèses, '+' en tête uniquement, 7 à 15 chiffres
form.field(&TextField::phone("telephone").label("Téléphone"));
```

**Options du builder :**

```rust
TextField::text("nom")
    .label("Mon champ")              // Label affiché
    .placeholder("Entrez...")        // Placeholder
    .required()                       // Obligatoire (message par défaut)
    .min_length(3, "Trop court")     // Longueur min avec message
    .max_length(100, "Trop long")    // Longueur max avec message
    .readonly("Lecture seule")       // Lecture seule
    .disabled("Désactivé")          // Désactivé
```

Les longueurs sont aussi écrites dans le HTML (`minlength`, `maxlength`).

**Lecture seule sur les autres champs.** HTML ignore `readonly` sur les cases, les radios, les listes, les fichiers, les curseurs et le sélecteur de couleur : en lecture seule, Runique les rend avec `disabled`. Un champ verrouillé n'est jamais lu depuis la requête et garde la valeur posée par le code.

**Comportements automatiques par format :**

| Format | Validation | Transformation |
| --- | --- | --- |
| `Email` | `validator::ValidateEmail` | Conversion en lowercase |
| `Url` | URL absolue en `http` ou `https`, lue comme un navigateur la lit (`javascript:`, `data:`, `file:`, `ftp:`, `mailto:` et les URL relatives sont refusées) | — |
| `Password` | Standard | Hachage auto dans `finalize()` si config `Auto` et pas `.no_hash()`, valeur vidée au `render()` |
| `RichText` | Standard | Sanitisation XSS (`sanitize()`) avant validation |
| `Csrf` | Token session | — |
| Texte (`text`, `textarea`) | Standard | Balises HTML retirées, le reste est gardé tel que saisi |
| `Phone` | Caractères autorisés (chiffres/espaces/`-`/`()`), `+` en première position uniquement, 7 à 15 chiffres | — |

**Le champ `richtext` attend du HTML écrit à la main**

Runique ne fournit pas d'éditeur visuel. Le champ est rendu comme une zone de texte (`<textarea class="richtext-editor">`) et sa valeur est du HTML, nettoyé à chaque enregistrement. Un éditeur JavaScript de votre choix peut se brancher sur la classe `richtext-editor`.

Un texte sans balises est gardé tel quel : ses retours à la ligne ne produisent ni paragraphes ni listes, et le navigateur l'affiche d'un seul bloc. Pour le structurer, écrivez les balises :

```html
<h2>Titre</h2>
<p>Un paragraphe avec un <strong>mot important</strong> et un <a href="https://exemple.fr" target="_blank">lien</a>.</p>
<ul>
<li>Premier point</li>
<li>Second point</li>
</ul>
```

Ce que le nettoyage garde. Une balise absente de cette liste est retirée et son texte est conservé ; le contenu d'une balise `<script>` ou `<style>` est supprimé :

| | Autorisé |
| --- | --- |
| Texte | `p`, `br`, `hr`, `strong`, `em`, `b`, `i`, `u`, `del`, `s`, `sub`, `sup`, `code`, `a`, `img` |
| Titres | `h1` à `h6` |
| Blocs et listes | `ul`, `ol`, `li`, `blockquote`, `pre` |
| Tableaux | `table`, `thead`, `tbody`, `tr`, `th`, `td` |
| Attributs | `a` : `href`, `title`, `target` · `img` : `src`, `alt`, `title` · `code` : `class` |

- Les adresses des liens et des images doivent être absolues, en `http` ou `https` : une adresse relative ou d'un autre schéma (`javascript:`, `data:`) est retirée.
- `target` n'accepte que `_blank`, et `rel="noopener noreferrer"` est ajouté à chaque lien.
- Ni attribut `style`, ni gestionnaire d'événement (`onclick`…), ni commentaire HTML.

Dans un template, la valeur s'affiche avec `{{ article.contenu | safe }}` : sans `| safe`, Tera échappe les balises et le visiteur les voit en clair. N'utilisez `| safe` que sur un champ `richtext`, jamais sur un champ texte ordinaire.

**Utilitaires mot de passe :**

Le hachage et la vérification sont délégués à `PasswordConfig`, initialisé au démarrage via `password_init()` :

```rust
use runique::prelude::{hash, verify};

// Hacher manuellement (ex: création de compte hors formulaire)
let hashed = hash("mon_mot_de_passe")?;

// Vérifier un mot de passe clair contre un hash stocké en DB (ex: connexion)
let ok = verify("mdp_clair", &user.password);
if !ok {
    // mot de passe incorrect
}
```

> Une valeur **saisie** par le visiteur est toujours hachée par `finalize()`, même si elle ressemble à un hash : stockée telle quelle, elle imposerait des paramètres de coût choisis par lui. Seule une valeur posée par le code (`add_value`, `set_value`) et déjà reconnue comme un hash (Argon2 `$argon2id$`/`$argon2i$`/`$argon2d$`, bcrypt `$2`, scrypt `$scrypt$`) est gardée telle quelle. Avec un hacheur personnel (`Manual::Custom`), c'est son `is_hash` qui reconnaît ses propres hashs. Un mot de passe que `finalize()` a déjà haché ne l'est jamais une seconde fois.
>
> Dans un formulaire de **connexion**, `finalize()` hacherait donc le mot de passe saisi avant la comparaison, et la connexion échouerait toujours. C'est pourquoi `.no_hash()` est obligatoire sur le champ password d'un formulaire de connexion. Validez avec `try_form`, puis passez le mot de passe à `authenticate_user` (qui le vérifie en temps constant, même pour un nom inconnu).
>
> Voir → [Configuration des mots de passe](/docs/fr/configuration/password) pour tous les modes (`Auto`, `Manual`, `Delegated`, `Custom`) et la configuration dans `main.rs`.

---

## NumericField : champs numériques

5 variantes via l'enum `NumericConfig` :

```rust
// Entier avec bornes
form.field(
    &NumericField::integer("age")
        .label("Âge")
        .min(0.0, "Min 0")
        .max(150.0, "Max 150"),
);

// Nombre flottant
form.field(&NumericField::float("price").label("Prix"));

// Nombre décimal avec précision
form.field(
    &NumericField::decimal("amount")
        .label("Montant")
        .digits(2, 4),  // min 2, max 4 chiffres après la virgule
);

// Pourcentage (0–100 par défaut)
form.field(&NumericField::percent("rate").label("Taux"));

// Range slider avec min, max, valeur par défaut
form.field(
    &NumericField::range("volume", 0.0, 100.0, 50.0)
        .label("Volume")
        .step(5.0),
);
```

**Options :** `.min(val, msg)`, `.max(val, msg)`, `.min_i64(val, msg)` / `.max_i64(val, msg)` (borne entière exacte, utile au-delà de 2^53), `.step(val)` (Type `range` uniquement), `.digits(min, max)`, `.label(l)`, `.placeholder(p)`

Les bornes déclarées, 0 compris, sont écrites dans `min` et `max`. Un pourcentage affiche une aide traduite avec ses bornes réelles.

---

## BooleanField : cases à cocher / radio simple

```rust
// Checkbox simple
form.field(
    &BooleanField::new("accept_terms")
        .label("J'accepte les conditions")
        .required(),
);
```

> **Note sur le `.required()`** : sur un `BooleanField`, `.required()` signifie **« doit être cochée »** (CGU, consentement) : une case non cochée est une erreur. Une case répond toujours (`true` ou `false`), donc une colonne NOT NULL n'a besoin d'aucun `required` : dans le DSL, `actif: bool` suffit, et `cgu: bool [required]` force à cocher. `required` avec `default: true` est refusé à la compilation : une case pré-cochée ne serait pas un consentement. La case n'accepte que la valeur qu'elle envoie (`"true"`, ou celle de `.checked_value(..)`) : toute autre valeur est une erreur.

```rust
// Radio simple (oui/non)
form.field(&BooleanField::radio("newsletter").label("Newsletter"));

// Pré-coché
form.field(&BooleanField::new("remember_me").label("Se souvenir").checked());
```

---

## ChoiceField : select / dropdown

```rust
use runique::forms::fields::choice::ChoiceOption;

let choices = vec![
    ChoiceOption::new("fr", "France"),
    ChoiceOption::new("be", "Belgique"),
    ChoiceOption::new("ch", "Suisse"),
];

// Select simple
form.field(
    &ChoiceField::new("country")
        .label("Pays")
        .choices(choices.clone())
        .required(),
);

// Select multiple
form.field(
    &ChoiceField::new("languages")
        .label("Langues")
        .choices(choices)
        .multiple(),
);
```

> La validation vérifie automatiquement que la valeur soumise fait partie des choix déclarés.
>
> `ChoiceOption::new(…).selected()` marque le choix initial : une valeur envoyée ou posée par le code le remplace. Une liste multiple envoyée sans aucun choix est vide.

---

## RadioField : boutons radio

```rust
form.field(
    &RadioField::new("gender")
        .label("Genre")
        .choices(vec![
            ChoiceOption::new("m", "Masculin"),
            ChoiceOption::new("f", "Féminin"),
            ChoiceOption::new("o", "Autre"),
        ])
        .required(),
);
```

---

## CheckboxField : checkboxes multiples

```rust
form.field(
    &CheckboxField::new("hobbies")
        .label("Loisirs")
        .choices(vec![
            ChoiceOption::new("sport", "Sport"),
            ChoiceOption::new("musique", "Musique"),
            ChoiceOption::new("lecture", "Lecture"),
        ]),
);
```

> Les valeurs soumises sont au format `"val1,val2,val3"`. La validation vérifie que chaque valeur existe dans les choix.
>
> Un groupe de cases ou de radios envoyé sans aucun choix est vide : valide s'il est facultatif, sinon l'erreur est celle de `required`.

---

## DateField, TimeField, DateTimeField : date / heure

```rust
use chrono::NaiveDate;

// Date (format: YYYY-MM-DD)
form.field(
    &DateField::new("birthday")
        .label("Date de naissance")
        .min(NaiveDate::from_ymd_opt(1900, 1, 1).unwrap(), "Trop ancien")
        .max(NaiveDate::from_ymd_opt(2010, 12, 31).unwrap(), "Trop récent"),
);

// Heure (format: HH:MM)
form.field(&TimeField::new("meeting_time").label("Heure du RDV"));

// Date + Heure (format: YYYY-MM-DDTHH:MM)
form.field(&DateTimeField::new("event_start").label("Début de l'événement"));
```

---

## DurationField : durée

```rust
form.field(
    &DurationField::new("timeout")
        .label("Délai (secondes)")
        .min_seconds(60, "Minimum 1 minute")
        .max_seconds(3600, "Maximum 1 heure"),
);
```

L'aide « Durée en secondes », traduite, s'affiche sous le champ.

---

## FileField et MediaField : upload de fichiers

Deux champs partagent le même mécanisme d'upload (dossier temporaire, déplacement entre l'écriture et le commit, taille, nombre, destination) :

- **`MediaField`** : images, audio et vidéo : `MediaField::image()`, `::audio()`, `::video()`. Le **contenu** de chaque fichier est vérifié (sa signature), pas seulement son extension : un fichier texte renommé en `.mp4` est refusé.
- **`FileField`** : documents et autres fichiers : `FileField::document()`, `::any()`. Seuls l'extension, la taille et le nombre sont vérifiés.

| Constructeur | Extensions acceptées par défaut | Contenu vérifié |
| --- | --- | --- |
| `MediaField::image` | jpg, jpeg, png, gif, webp, avif | signature + dimensions (`max_dimensions`) |
| `MediaField::audio` | mp3, ogg, oga, wav, m4a, flac, aac | signature (MP3, Ogg, WAV, FLAC, MP4/M4A, AAC) |
| `MediaField::video` | mp4, webm, mov, ogv | signature (MP4/MOV, WebM, Ogg) |
| `FileField::document` | pdf, doc, docx, txt, odt | non |
| `FileField::any` | toutes sauf les extensions actives (`.svg`, `.html`, `.js`…) | non |

La taille maximale par défaut est de 10 Mo pour tous ; pour l'audio et la vidéo, réglez `.max_size()`. Deux limites globales s'appliquent aussi, et l'emportent sur `.max_size()` : `RUNIQUE_MAX_UPLOAD_MB` par fichier et `RUNIQUE_MAX_BODY_MB` pour la requête entière, tous fichiers cumulés (100 Mo par défaut chacune). Valeurs, combinaisons et comportement au dépassement : [Assets & médias](/docs/fr/env/assets).

```rust
// Image avec contraintes complètes — dossier explicite
form.field(
    &MediaField::image("avatar")
        .label("Photo de profil")
        .upload_to("uploads/avatars")   // → {MEDIA_ROOT}/uploads/avatars/
        .max_size(FileSize::mb(5))
        .max_files(1)
        .max_dimensions(1920, 1080)
        .allowed_extensions(vec!["png", "jpg", "jpeg", "webp", "avif"]),
);

// Image — dossier automatique depuis MEDIA_ROOT (.env)
// Les fichiers vont dans {MEDIA_ROOT}/{nom_du_champ}/  ex: media/photo/
form.field(
    &MediaField::image("photo")
        .label("Photo")
        .upload_to_env()
        .max_size(FileSize::mb(5)),
);

// Sans upload_to — fichiers stockés directement dans MEDIA_ROOT
form.field(
    &MediaField::image("image")
        .label("Image")
        .max_size(FileSize::mb(5)),
);

// Audio et vidéo : le contenu est vérifié comme pour une image
form.field(
    &MediaField::audio("podcast")
        .label("Épisode")
        .upload_to("podcasts")
        .max_size(FileSize::mb(50)),
);
form.field(
    &MediaField::video("bande_annonce")
        .label("Bande-annonce")
        .upload_to("videos")
        .max_size(FileSize::mb(200)), // au-delà de 100 Mo : RUNIQUE_MAX_UPLOAD_MB=200 dans le .env
);

// Document
form.field(
    &FileField::document("cv")
        .label("CV")
        .upload_to("uploads/cv")
        .max_size(FileSize::mb(10)),
);

// Toute extension, sauf celles qu'un navigateur exécute (.svg, .html, .js…). Le contenu n'est pas vérifié :
// ce que le fichier est, et comment il est servi, est à la charge de l'application.
form.field(
    &FileField::any("attachments")
        .label("Pièces jointes")
        .max_files(5),
);
```

L'aide du champ donne, dans la langue du visiteur, les extensions acceptées, la taille maximale (en o, Ko ou Mo selon sa valeur), le nombre de fichiers si `.max_files()` est déclaré et les dimensions si `.max_dimensions()` l'est. L'erreur d'un fichier trop gros emploie la même unité.

> **Note :** `.max_size()` sur le champ fixe son plafond. Pour un formulaire tiré d'un modèle (`#[form(schema = …)]`, formulaire généré par `model!{}`), le `max_size` du modèle est réappliqué après `customize()` : le formulaire peut le resserrer, jamais le dépasser. Pour un formulaire manuel, c'est la valeur de `.max_size()` du champ ; `form.max_size(nom, taille)` dans le handler ne peut que descendre en dessous (voir [Trait RuniqueForm](/docs/fr/formulaire/trait)).

**Destination des fichiers :**

| Méthode | Destination |
| --- | --- |
| `.upload_to("uploads/images")` | `{MEDIA_ROOT}/uploads/images/` (relatif à `MEDIA_ROOT`) |
| `.upload_to_env()` | `{MEDIA_ROOT}/{nom_du_champ}/` |
| *(aucune)* | `MEDIA_ROOT` directement (pas de sous-dossier) |

`finalize()` prépare le chemin relatif, mais garde le fichier dans son dossier temporaire, sous `MEDIA_ROOT`, nommé `{uuid}.extension`. Avec `ValidationForm::save`, Runique écrit la ligne, déplace le fichier vers sa destination, puis valide la transaction. Tant que la ligne n'est pas validée, personne d'autre ne la voit : aucun lecteur ne tombe sur un chemin dont le fichier n'est pas encore en place. Une écriture refusée (valeur déjà prise, clé étrangère…) laisse le fichier dans le dossier temporaire, supprimé à la fin de la requête ; seul un échec du commit lui-même retire le fichier déjà déplacé. La destination doit être relative à `MEDIA_ROOT` et ne peut contenir de composant `.` ou `..`, de séparateur Windows ni de préfixe de volume. Le dossier est créé automatiquement s'il n'existe pas encore.

**Le fichier d'une ligne supprimée.** Supprimer une ligne, par votre code ou depuis l'admin, ne supprime pas ses fichiers : Runique ne sait pas si vous devez les garder (archive, obligation légale) ou les effacer (droit à l'effacement). Si le fichier doit disparaître, lisez son chemin avant la suppression et effacez-le une fois celle-ci validée.

**Le fichier remplacé.** Par défaut, Runique ne supprime pas le fichier qu'un nouvel envoi remplace : il peut encore vous servir (historique, archive). Pour qu'il soit supprimé, déclarez le champ avec `.replace()` :

```rust
MediaField::image("avatar").upload_to("avatars").replace()
```

Quand le formulaire modifie une ligne qui avait déjà un fichier, l'ancien est supprimé une fois le nouveau enregistré et l'écriture validée. Ce qui borne `.replace()` :

- **un seul fichier** : sans effet sur un champ qui en accepte plusieurs (`max_files` au-dessus de 1), où rien ne dit lequel un nouveau fichier remplace ;
- **seulement après un nouvel envoi** : un formulaire renvoyé sans nouveau fichier garde le sien ;
- **seulement si la colonne est réellement écrite** : un champ verrouillé, ou une colonne que le compte n'a pas le droit de modifier (admin), garde son fichier ;
- **jamais bloquant** : si l'ancien fichier est absent ou ne peut pas être supprimé, la requête réussit quand même, et l'échec est tracé ;
- **sous `MEDIA_ROOT` uniquement** : un chemin qui en sortirait n'est jamais supprimé.

**Sans `save`.** Un formulaire sans modèle (simple dépôt de fichier) ou une sauvegarde écrite à la main gère le fichier lui-même : `form.forms_mut().publish_uploads().await` dans votre transaction, après l'écriture et avant le `commit()`, puis `complete_uploads().await` une fois validé, ou `rollback_uploads().await` si le commit échoue. Sans écriture en base, `publish_uploads()` puis `complete_uploads()` suffisent.

**Dans une transaction du handler** ([`request.db_atomic()`](/docs/fr/orm/avance)), le fichier est déplacé au moment du `save`. Si le handler sort sans `commit()`, la ligne est annulée (rollback) mais le fichier reste sur le disque, orphelin.

> **Limite** : le disque ne participe pas à la transaction, et Runique ne peut pas l'y faire participer. Un arrêt brutal du processus entre le déplacement du fichier et la validation en base, ou un échec du commit qu'on ne peut rattraper, peut laisser un fichier orphelin sous `MEDIA_ROOT`, mais jamais une ligne qui pointe vers un fichier absent. De même, si `rollback_uploads()` ne parvient pas à supprimer un fichier déjà déplacé, l'échec est tracé (niveau `error`) et le fichier reste.
>
> Les fichiers encore en attente, eux, ne restent pas : ils sont reçus dans un dossier `.staging-*` sous `MEDIA_ROOT`, supprimé à la fin de la requête. Celui d'un processus arrêté est retiré par un envoi de fichier suivant, dès qu'il ne contient plus de fichier de moins d'une heure.

> **Sécurité** : les extensions qu'un navigateur ouvre comme une page du site sont **toujours refusées : `.svg`, `.svgz`, `.html`, `.htm`, `.xhtml`, `.xht`, `.shtml`, `.xml`, `.js`, `.mjs`** (risque XSS), quelle que soit la liste du champ. `FileField::any` accepte toute autre extension et ne lit pas le contenu : la sécurité de ce champ est à la charge de l'application. Pour un `MediaField`, la validation vérifie le format réel via la signature du fichier (pas seulement l'extension) : image, audio ou vidéo. Avec `max_dimensions`, le crate `image` mesure le fichier : si la mesure échoue, le fichier est refusé, pour tous les formats. Sans cette mesure, le plafond de largeur et de hauteur ne s'appliquerait pas. Sans fichier sélectionné, la contrainte `required` s'applique comme pour tout autre champ.

### Fichiers JS associés

```rust
fn register_fields(form: &mut Forms) {
    // ... champs ...
    form.add_js(&["js/mon_script.js", "js/autre.js"]);
}
```

Les fichiers JS sont inclus automatiquement dans le rendu HTML du formulaire, avec le nonce CSP de la requête et leur hash SRI.

---

## ColorField : sélecteur de couleur

```rust
form.field(
    &ColorField::new("theme_color")
        .label("Couleur du thème")
        .default_color("#3498db"),  // Valide le format #RGB ou #RRGGBB
);
```

Le champ affiche un sélecteur et le code de la couleur, synchronisés dans les deux sens par `js/color_picker.js`. C'est le code qui est envoyé : il accepte `#RGB` et peut rester vide si le champ est facultatif. Le script porte le nonce CSP de la requête.

---

## SlugField : slug URL-friendly

```rust
form.field(
    &SlugField::new("slug")
        .label("Slug")
        .placeholder("mon-article-url")
        .allow_unicode(),  // Optionnel : autorise les caractères unicode
);
```

> Validation : lettres, chiffres, tirets, underscores uniquement. Ne peut pas commencer ou finir par un tiret.

---

## UUIDField

```rust
form.field(
    &UUIDField::new("external_id")
        .label("ID externe")
        .placeholder("xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx"),
);
```

---

## JSONField : textarea avec validation JSON

```rust
form.field(
    &JSONField::new("metadata")
        .label("Métadonnées")
        .placeholder(r#"{"clé": "valeur"}"#)
        .rows(10),  // Nombre de lignes du textarea
);
```

---

## IPAddressField : adresse IP

```rust
// IPv4 + IPv6
form.field(&IPAddressField::new("server_ip").label("IP du serveur"));

// IPv4 uniquement
form.field(&IPAddressField::new("gateway").label("Passerelle").ipv4_only());

// IPv6 uniquement
form.field(&IPAddressField::new("ipv6").label("Adresse IPv6").ipv6_only());
```

---

## HiddenField : champ caché

Champ invisible dans le formulaire HTML (`<input type="hidden">`). Usage principal : passer des données techniques sans les montrer à l'utilisateur.

```rust
// Champ caché générique (ex: ID d'une entité liée)
form.field(
    &HiddenField::new("entity_id")
        .label("ID entité"),
);
```

> Le champ CSRF est **émis naturellement** par tout `RuniqueForm` (`req.form("nom")` / `form_fields.html` / `{% form.xxx %}`) : pas besoin de `HiddenField::new_csrf()` ni de `{% csrf %}` dans le template. `{% csrf %}` ne sert que pour un `<form>` HTML écrit à la main, hors `RuniqueForm`.

---

## Récapitulatif des types de champs

| Struct           | Constructeurs                                                              | Validation spéciale                                           |
| ---------------- | -------------------------------------------------------------------------- | ------------------------------------------------------------- |
| `TextField`      | `text()`, `email()`, `url()`, `password()`, `textarea()`, `richtext()`, `phone()` | Email via `validator`, URL `http`/`https` uniquement, hachage selon la `PasswordConfig`, sanitisation XSS, `.rows(n)` |
| `NumericField`   | `integer()`, `float()`, `decimal()`, `percent()`, `range()`                | Bornes min/max, précision décimale, `.step(n)` (range uniquement) |
| `BooleanField`   | `new()`, `radio()`                                                         | `required` = doit être cochée ; seule sa valeur est acceptée |
| `ChoiceField`    | `new()` + `.multiple()`                                                    | Valeur dans les choix déclarés                                |
| `RadioField`     | `new()`                                                                    | Valeur dans les choix déclarés                                |
| `CheckboxField`  | `new()`                                                                    | Toutes les valeurs dans les choix                             |
| `DateField`      | `new()`                                                                    | Format `YYYY-MM-DD`, bornes min/max                           |
| `TimeField`      | `new()`                                                                    | Format `HH:MM`, bornes min/max                                |
| `DateTimeField`  | `new()`                                                                    | Format `YYYY-MM-DDTHH:MM`, bornes min/max                     |
| `DurationField`  | `new()`                                                                    | Secondes, bornes min/max                                      |
| `MediaField`     | `image()`, `audio()`, `video()`                                            | Extensions, taille, signature du contenu, dimensions (image), extensions actives refusées |
| `FileField`      | `document()`, `any()`                                                      | Extensions, taille, extensions actives refusées (`.svg`, `.html`, `.js`…) |
| `ColorField`     | `new()`                                                                    | Format `#RRGGBB` ou `#RGB`                                    |
| `SlugField`      | `new()`                                                                    | ASCII/unicode, pas de tiret en début/fin                      |
| `UUIDField`      | `new()`                                                                    | Format UUID valide                                            |
| `JSONField`      | `new()`                                                                    | JSON valide via `serde_json`, `.rows(n)`                      |
| `IPAddressField` | `new()` + `.ipv4_only()` / `.ipv6_only()`                                  | IPv4/IPv6 via `std::net::IpAddr`                              |
| `HiddenField`    | `new()`, `new_csrf()`                                                      | Token CSRF si `name == "csrf_token"`                          |

---

← [**Helpers de conversion**](/docs/fr/formulaire/helpers) | [**Erreurs de base de données**](/docs/fr/formulaire/erreurs) →
