# UML — Forms : tous les types de champs, options, validator

Complément de [formulaires.md](formulaires.md) (Forms, GenericField, traits). Tous les champs
implémentent `FormField` et portent un `FieldConfig` de base (`base`).

## Champs concrets (un par fichier de `forms/fields/`)

```mermaid
classDiagram
    class FormField { <<trait>> }
    class TextField {
        +TextConfig config
        +TextFormat format
        +bool hash_password  « true par défaut »
        ~bool submitted
        -Option~String~ hashed
    }
    class TextFormat { <<enum>> None/Email/Url/Password/RichText/Csrf/Phone }
    class NumericField {
        +NumericConfig config
        +min_digits / max_digits / max_integer_digits
        +min_message / max_message
        +Option~(i128, i128)~ int_range
        +min / max (f64) · min_i64 / max_i64 (entiers exacts)
    }
    class BooleanField
    class ChoiceField { +Vec~ChoiceOption~ }
    class RadioField { +Vec~ChoiceOption~ }
    class CheckboxField { +Vec~ChoiceOption~ }
    class ChoiceOption { +String value +String label +bool selected }
    class DateField
    class TimeField
    class DateTimeField
    class DurationField
    class FileField { +FileType field_type +Upload upload }
    class FileType { <<enum>> None/Document/Any }
    class MediaField { +MediaType media_type +Upload upload +max_width +max_height }
    class MediaType { <<enum>> Image/Audio/Video }
    class Upload {
        +AllowedExtensions allowed_extensions
        +FileUploadConfig upload_config
        +model_max_size +max_files +prev_value
        +bool replace
        -pending_uploads / published_uploads
        ~check(base) UploadCheck
        ~finalize / publish / rollback / complete
    }
    class AllowedExtensions { images()/audio()/video()/documents()/any() +is_allowed(nom) }
    class FileSize { u64 · bytes/kb/mb/gb }
    class FileUploadConfig { +UploadPathFn upload_to +Option~u64~ max_size }
    class BinaryField { +Option~u64~ max_size }
    class HiddenField
    class FormNameField
    class HoneypotField
    class ColorField
    class SlugField
    class UUIDField
    class JSONField
    class IPAddressField

    TextField ..|> FormField
    NumericField ..|> FormField
    BooleanField ..|> FormField
    ChoiceField ..|> FormField
    RadioField ..|> FormField
    CheckboxField ..|> FormField
    DateField ..|> FormField
    TimeField ..|> FormField
    DateTimeField ..|> FormField
    DurationField ..|> FormField
    FileField ..|> FormField
    MediaField ..|> FormField
    HiddenField ..|> FormField
    HoneypotField ..|> FormField
    ColorField ..|> FormField
    SlugField ..|> FormField
    UUIDField ..|> FormField
    JSONField ..|> FormField
    IPAddressField ..|> FormField
    BinaryField ..|> FormField
    FormNameField ..|> FormField
    TextField *-- TextFormat
    ChoiceField *-- "*" ChoiceOption
    FileField *-- FileType
    FileField *-- Upload
    MediaField *-- Upload
    MediaField *-- MediaType
    Upload *-- FileUploadConfig
    Upload *-- AllowedExtensions
```

`FileField` et `MediaField` partagent `Upload` : quota, extension, taille, déplacement et
retour arrière. `.replace()` (champ à un seul fichier) supprime l'ancien fichier une fois le
nouveau écrit ; sans lui, l'ancien est gardé. Quelle que soit la liste d'extensions (`any()` compris), `ACTIVE_CONTENT`
est toujours refusé : `.svg`, `.svgz`, `.html`, `.htm`, `.xhtml`, `.xht`, `.shtml`, `.xml`,
`.js`, `.mjs` — ce qu'un navigateur ouvre comme document du site une fois servi depuis
`MEDIA_ROOT` (la CSP des médias ajoute `form-action 'none'`). Un upload qui ne peut pas
s'écrire montre au visiteur `upload_failed` (phrase traduite), le chemin et l'erreur OS
restant dans le journal (`forms/fields/upload/upload_failed.rs`). Un plafond de form au-delà de celui du modèle
est refusé par un message traduit (`MAX_SIZE_ABOVE_MODEL`). `MediaField` vérifie en plus le
contenu : signature (`has_av_signature` pour l'audio et la vidéo ; `check_image` pour l'image,
avec les bornes de `max_dimensions(width, height)`). `FileField::image()` n'existe
plus. DSL : `image`, `audio`, `video` donnent `MediaField` ; `document`, `file` donnent `FileField`.

## Options & validation

```mermaid
classDiagram
    class FieldConfig {
        +name / label / value / placeholder
        +BoolChoice is_required
        +BoolChoice readonly
        +BoolChoice disabled
        +Option~String~ error
        +type_field
        ~FieldKey component
        +StrMap html_attributes
        +JsonMap extra_context
        -bool is_password
        +Option~ColumnType~ column_type
        +Option~&str~ form_name
        ~Option~String~ csp_nonce
        +new(name, type_field, Field)$
        +is_password() bool
        +mark_password()
    }
    class Limit~T~ { +T value +Option~String~ message }
    class BoolChoice { +bool choice +Option~String~ message }
    class TextConfig { +Option~Limit~u32~~ max_length / min_length }
    class NumericConfig {
        <<enum>> Integer(min,max i64)/Float(MinMax?)/Decimal(MinMax?)/
        Percent(MinMax)/Range(MinMax,default,step)
    }
    class ValidationError {
        <<enum>> StackOverflow / FieldValidation(StrMap) / GlobalErrors(Vec~String~)
    }
    class FormValidator
    class FieldKey { <<enum>> Open(Field) / Hidden / Honeypot / FormName / Csrf }
    class Field {
        <<enum, ComponentKey>> Text/Number/Boolean/Checkbox/Radio/Select/
        Datetime/File/Color/Special/Errors
    }
    FieldConfig *-- FieldKey
    FieldKey o-- Field
    FieldConfig *-- BoolChoice
    TextConfig *-- Limit
```

Rendu ([`component/keys/form.rs`](../../../runique/src/component/keys/form.rs)) : `FieldKey::render` appelle le
composant Tera du champ (`form.component.*`, ou `form.internal.*` pour ceux que le projet ne peut
pas remplacer). `FieldKey::Csrf` rend le gabarit `csrf.html`, partagé avec `{% csrf %}`.

| Clé | Champs |
| --- | --- |
| `Text` | `TextField` |
| `Number` | `NumericField` |
| `Boolean` / `Checkbox` / `Radio` / `Select` | `BooleanField` / `CheckboxField` / `RadioField` / `ChoiceField` |
| `Datetime` | `DateField`, `TimeField`, `DateTimeField`, `DurationField` |
| `File` | `FileField`, `MediaField`, `BinaryField` |
| `Color` | `ColorField` |
| `Special` | `SlugField`, `UUIDField`, `JSONField`, `IPAddressField` |
| `Errors` | les erreurs globales, rendues par `FormRenderer` |

Bornes numériques :
- `MinMax` sérialise une borne non déclarée (`f64::MIN` / `f64::MAX`, ou les limites de `f32`) en
  `null` : le composant n'écrit alors ni `min` ni `max`.
- `Integer` garde des bornes `i64` exactes (`min_i64` / `max_i64`, utilisées par le code
  généré d'un `bigint`) : au-delà de 2^53 un `f64` les arrondissait.
- `Decimal` : une borne non posée n'est plus comparée (`.min()` seul ou `.max()` seul).
- Colonne `float` (32 bits) : `apply_column_type` borne le champ à `±f32::MAX`, l'erreur
  tombe à la validation et non à l'écriture.
- `JSONField` : une valeur faite d'espaces est vide à la validation comme à l'écriture.
- Champ non fichier : un fichier envoyé sous son nom (valeur = chemin de staging,
  `is_staged_path` dans `traits/form_field.rs`) est ignoré avec un `warn`, jamais pris pour la
  saisie ni réaffiché. `BinaryField` passe par `is_staged_upload`.
- `TextField` : un `password` venu de la requête est
  haché même s'il a la forme d'un hash ; le texte riche d'un `<textarea>` est échappé une
  seule fois ; le filtre de protocoles (`javascript:`, `data:`…) n'agit qu'en début de texte
  ou après un séparateur.

## Anomalies / flux suspects

### 🟢 Champs = Strategy par type (audit clean)
Chaque type implémente `FormField` (validate/render propres). Dispatch unifié via
`GenericField`/`GeneratedField`. Architecture saine — c'est le bon endroit pour la logique
spécifique par champ (cf. discussion GoF). Rien à corriger.

### 🟡 Rappel — `HoneypotField` / `force_invalid`
Le middleware AntiBot (slot 115) ne pose que `HoneypotFieldName` ; c'est `Request::form()` qui
rend le champ (`set_honeypot`) et, sur une méthode à CSRF où le champ est rempli, pose
`force_invalid` sur le `Forms`. L'ordre vs `fill`/`is_valid`
est traité dans [../../flux/requete-csrf-upload.md](../../flux/requete-csrf-upload.md) (C-series).
