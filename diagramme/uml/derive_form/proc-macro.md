# UML — derive_form + runique_dsl (`model!{}` / `#[form]` / `extend!{}`)

> **3.0.0 (2026-10-06)** — l'AST et le parseur ont quitté `derive_form` pour la crate
> [`runique_dsl/`](../../../runique/runique_dsl/), partagée avec `makemigrations` : la macro et
> la CLI lisent le DSL avec le même code. `derive_form` ne fait plus que générer.

Une seule grammaire de champs pour `model!{}` — bloc anonyme `{ name: SemanticType [options] }`
(la v1 `fields: { name: SqlType }` est supprimée depuis 2026-08). `extend!{}` requiert toujours
`fields:` — ne pas confondre les deux lors d'un audit.

Flux `model!{}` :
`tokens → runique_dsl (impl Parse for ModelInput : FormFieldDecl → form_field_to_field_def() → FieldDef, listes à part) → derive_form/model/ (generate_model) → TokenStream Rust`.

Flux `extend!{}` : `runique_dsl::extend::ExtendDsl` → `derive_form/extend_table/`
(entité complète base + ajouts).

## AST — grammaire DSL (`runique_dsl/src/ast/`)

```mermaid
classDiagram
    class FormFieldDecl {
        +Ident name
        +FormFieldType field_type
        +Vec~FormFieldAttr~ attrs
    }
    class FormFieldType {
        <<enum>> text/email/password/richtext/textarea/url/int/bigint/i8/i16/u32/u64/
        float/f32/decimal/percent/bool/date/time/datetime/timestamp/timestamp_tz/
        image/audio/video/document/file/color/slug/uuid/json/json_binary/binary/var_binary/
        blob/ip/cidr/mac_address/interval/choice/radio/checkbox/multichoice/char/phone
        +is_list() checkbox|multichoice
        +column_type(…) FieldType
    }
    class FormFieldAttr {
        <<enum>> Required/Nullable/NoHash/MaxLength/MinLength/Min/Max/MinF/MaxF/
        MaxDigits/DecimalPlaces/Default/UploadTo/MaxSize/Rows/EnumRef/AutoNow/
        AutoNowUpdate/Unique/Readonly/Label(String)/Skip/ChangedFrom(String)
    }
    class PkDef { +Ident name +PkType ty }
    class PkType { <<enum>> I32/I64/Uuid }
    FormFieldDecl "1" *-- "1" FormFieldType
    FormFieldDecl "1" *-- "*" FormFieldAttr
```

**`Pk` se résout immédiatement au parsing** vers `i32`/`i64`/`Uuid` selon la feature active
(`big-pk`/`pk-uuid`), en position `pk: id => Pk` comme en champ normal (colonne de `belongs_to`).

**Validation au parsing** : nullabilité (`validate_nullability` : NOT NULL par défaut, `required`
+ `nullable` interdit, `nullable` sur `auto_now` interdit, type non texte sans
`required`/`nullable`/`default` interdit), listes (`validate_list` : enum obligatoire, seuls
`required`/`enum`/`label`), enums entiers (`validate_int_values` : une valeur par variante, dans
les limites, sans doublon), `renamed_from` refusé avec un message qui renvoie vers
`changed_from` (`validate_changed_from`), `belongs_to` (action `ON DELETE` obligatoire, `[no_action]` permis s'il
est écrit ; `validate_belongs_to` : colonne déclarée, `set_null` ⇒ `nullable`), `fk(...)` refusé avec un message qui renvoie vers `belongs_to`.

## AST — représentation universelle (ce que le générateur consomme)

```mermaid
classDiagram
    class ModelInput {
        +Ident name
        +String table
        +Option~String~ changed_from
        +PkDef pk
        +Vec~EnumDef~ enums
        +Vec~FieldDef~ fields
        +Vec~FormFieldDecl~ form_fields
        +Vec~FormFieldDecl~ lists
        +Vec~RelationDef~ relations
        +Option~MetaDef~ meta
    }
    class FieldDef {
        +Ident name
        +FormFieldType field_type
        +Option~Ident~ enum_ref
        +Vec~FieldOption~ options
        +column_type() FieldType
    }
    class FieldType {
        <<enum>> String/Text/Char/Varchar(u32)/I8/I16/I32/I64/U32/U64/F32/F64/
        Decimal(Option)/Bool/Date/Time/Datetime/Timestamp/TimestampTz/Uuid/Json/
        JsonBinary/Binary(Option)/VarBinary(u32)/Blob/Enum(Ident)/Inet/Cidr/MacAddress/Interval
    }
    class FieldOption {
        <<enum>> Required/Nullable/Unique/Default/MaxLen/MinLen/Max/Min/MaxF/MinF/
        DecimalLen(max_digits,decimal_places)/AutoNow/AutoNowUpdate/Readonly/
        Label(String)/File(upload_type,upload_to)/MaxSize
    }
    class UploadType { <<enum>> Image/Audio/Video/Document/Any }
    class EnumDef { +Ident name +EnumBackingType backing_type +Vec~EnumVariant~ variants }
    class EnumVariant {
        +Ident name
        +Option~Lit~ value / label
        +Option~String~ changed_from
        +db_str() / int_value() / display_str()
    }
    class EnumBackingType { <<enum>> Auto/I8/I16/I32/I64 }
    class MetaDef {
        +ordering / unique_together / indexes
        +verbose_name / verbose_name_plural
        +Option~Ident~ owner / label
        +bool managed
    }
    class RelationDef {
        <<enum>> BelongsTo(model,via,on_delete,on_update)/HasMany(model,via,as_name)/
        HasOne(model,via,as_name)/ManyToMany(model,through,via,to,as_name)
        +name() Ident
    }
    class FkAction { <<enum>> NoAction/Cascade/SetNull/Restrict/SetDefault }
    ModelInput "1" *-- "*" FieldDef
    ModelInput "1" *-- "*" EnumDef
    ModelInput "1" *-- "*" RelationDef
    ModelInput "1" *-- "1" PkDef
    ModelInput "1" *-- "0..1" MetaDef
    EnumDef *-- EnumBackingType
    EnumDef "1" *-- "*" EnumVariant
    FieldDef "1" *-- "*" FieldOption
    FieldDef ..> FieldType : column_type()
    FieldOption ..> UploadType
    RelationDef ..> FkAction
```

`form_field_to_field_def()` traduit `FormFieldDecl` → `FieldDef` : `Nullable` seulement si
déclaré (NOT NULL par défaut). `lists` ne passent pas par là : pas de colonne, pas de `FieldDef`.

## Pipeline d'expansion

```mermaid
flowchart LR
    SRC[DSL model! bloc anonyme] --> DSL[runique_dsl : ModelInput]
    DSL -->|syn::Error spanné| CE[compile_error! inline]
    DSL --> GEN[derive_form/model]
    GEN --> ENT[Entity SeaORM + Relation écrit à la main]
    GEN --> BEH[ActiveModelBehavior auto_now]
    GEN --> ENU[enums texte/entiers + form_value]
    GEN --> FORM["{Model}ModelForm + admin_from_form / admin_partial_update"]
    GEN --> SCH[schema → ModelSchema]
    GEN --> META[impl ModelMeta]
    GEN --> LST["listes : pub mod {champ} (entité {table}_{champ}),<br/>{champ}() / set_{champ} / load_{champ}, List + HasLists,<br/>admin_save_lists / admin_list_values"]
    REG[framework_columns.rs phantom builtins] --> EXTG

    SRC2[DSL extend! fields:] --> EXT[runique_dsl : ExtendDsl]
    EXT --> EXTG[extend_table/]
    EXTG --> ENT2["Entity SeaORM complet + {Model}ModelForm + impl ModelMeta"]

    DSL -.même parseur.-> CLI[runique makemigrations]
```

`Relation` est écrit à la main (`RelationTrait`) et non dérivé : un `belongs_to` vise la vraie clé
primaire de la cible (lue sur son entité, `PrimaryKey::iter()`), avec ses actions — l'attribut
`to = "…::Column::Id"` de `DeriveRelation` supposait une PK nommée `id`.

`#[form(schema=Path)]` délègue à `Schema::schema()` au **runtime**. Le registre fantôme ne
couvre que les tables builtin `eihwaz_*`.

À la **compilation**, `#[form]` vérifie chaque nom de `fields` / `exclude` (`Path::Column::Variant`)
et refuse la clé primaire dans `fields` : `model!{}`, `extend!{}` et `runique_users` exposent
`pub const PRIMARY_KEY: &str`, et `#[form]` émet pour chaque nom
`assert!(!__same_name(Path::PRIMARY_KEY, "nom"), "…")` dans un `const _` (erreur E0080 sur le
nom). Le refus suit le nom réel de la PK (`pk: numero => i32` refuse `numero`). `__same_name`
(`forms/mod.rs`, `doc(hidden)`) compare deux `&str` en `const`, `==` n'y étant pas utilisable.
C'est la piste « `const` émise par `model!{}` + `const assert!` » de DF1, appliquée à la PK.

## Anomalies / flux suspects

### 🟡 DF1 — Validation des bornes d'override impossible à l'expansion cross-macro
`#[form]` n'a que le `Path` du schéma → un override DSL de `max_size` ne peut pas être
comparé au plafond modèle à la compilation (faute de littéral). Compile-error possible
uniquement via émission d'une `const` par `model!{}` + `const assert!` côté override
(non implémenté). Borne runtime (`set_max_size_bounded`) en place.

### 🟢 DF2 — Erreurs DSL spannées (audit clean)
Le parser émet `syn::Error::new(span, msg)` → `compile_error!` pointé sur le token fautif,
visible inline dans rust-analyzer. Bonne ergonomie, rien à corriger.

### 🟢 DF3 — Générateur : `let _ = write!(buf, …)` = bénins
Les `let _ = write!(…)` du générateur/parsers écrivent dans une `String` (infaillible). Pas des
erreurs avalées. (Le nombre exact n'a pas été recompté.)

### 🟢 DF4 — v1 supprimée, parité v2 fermée (2026-08)
Le retrait de la grammaire v1 a révélé que v2 avait été livrée incomplète : trois vrais bugs
silencieux trouvés et corrigés en l'auditant avant suppression — `json` routé par erreur vers
`FieldType::Text` (mélangé avec `richtext`/`textarea`), six options (`min_length`, `min`, `max`,
`min_f`, `max_f`, `max_size`) parsées sans erreur par `FormFieldAttr` mais jamais transcrites
dans `form_field_to_field_def()` → **aucun effet** sur la validation/le schéma généré, et
`var_binary` retombant sur `VARCHAR` générique dans les deux parseurs de migration. `index` et
`select_as` confirmés morts (jamais lus) plutôt que portés. Détail complet : `CHANGELOG.md [2.2.0]`.

### ✅ CORRIGÉ (2026-10-06) — FK : deux sources qui se contredisaient
La contrainte FK venait de `fk(table.col)` côté macro et de `belongs_to [action]` côté CLI ;
`belongs_to` jetait ses actions dans la macro et visait `Column::Id` en dur. `belongs_to` est
désormais la seule source (contrainte + relation), vers la vraie table et la vraie PK, avec ses
actions ; `fk()` est refusé. L'ancien `table_to_module` (pluriel deviné) et les pivots
implicites ont été supprimés.

### ✅ CORRIGÉ (2026-10-06) — enums entiers sans valeur stockés à 0
`Priority: i32 [Low, High]` donnait `num_value = 0` aux deux variantes (`_ => 0`,
`unwrap_or(0)`) : `High` relu comme `Low`. Refusé à la compilation (`validate_int_values`).

**Colonnes fantômes de `eihwaz_users`** (`extend_table/framework_columns.rs`) : un `extend!{}` de la table des comptes
relit `is_active`, les rangs, `activated_at` et `session_version` (`PhantomType::I32`) sans jamais
les mettre dans un formulaire (`FormWidget::Skip`).
