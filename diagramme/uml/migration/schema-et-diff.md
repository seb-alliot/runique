# UML : `ModelSchema`, et la comparaison des migrations

Réécrit le 2026-12-19. Deux ensembles séparés : `ModelSchema` décrit un modèle à l'exécution, pour
les formulaires ; `makemigrations` lit le DSL et compare des `ParsedSchema`
([types-builder-et-parsed.md](types-builder-et-parsed.md)).

## `ModelSchema` ([runique/src/schema/](../../../runique/src/schema/))

```mermaid
classDiagram
    class ModelSchema {
        +String model_name
        +String table_name
        +Option~String~ schema
        +Option~PrimaryKeyDef~ primary_key
        +Vec~ColumnDef~ columns
        +Vec~ForeignKeyDef~ foreign_keys
        +Vec~IndexDef~ indexes
        +Option~HooksDef~ hooks
        +ordering, unique_together
        +verbose_name, verbose_name_plural
        +build() Result
        +fill_form(form, fields, exclude)
        +enforce_limits(form)
        +diff(other) SchemaDiff
    }
    class ColumnDef {
        +String name
        +ColumnType col_type
        +bool nullable, required_declared, unique, ignored
        +Option~Value~ default
        +bool auto_now, auto_now_update
        +Vec~String~ enum_variants, enum_labels
        +min et max : length, value, float
        +bool is_file
        +Option~UploadType~ upload_type
        +Option~u64~ max_size
        +Option~FormFieldType~ field_type
        +Option~String~ label
    }
    class PrimaryKeyDef {
        +String name
        +ColumnType col_type
        +bool auto_increment
    }
    class ForeignKeyDef {
        +String from_column, to_table, to_column
        +ForeignKeyAction on_delete, on_update
    }
    class IndexDef {
        +Vec~String~ columns
        +bool unique
        +Option~String~ name
    }
    class HooksDef {
        +Vec~Hook~ hooks
        +Option~String~ file_path
    }
    class SchemaDiff {
        +String table_name
        +Vec~ColumnDef~ added_columns
        +Vec~String~ dropped_columns
        +Vec modified_columns
    }
    ModelSchema *-- ColumnDef
    ModelSchema *-- PrimaryKeyDef
    ModelSchema *-- ForeignKeyDef
    ModelSchema *-- IndexDef
    ModelSchema *-- HooksDef
    ModelSchema ..> SchemaDiff : diff()
```

`SchemaDiff` ne sert pas à `makemigrations`.

## La comparaison de `makemigrations`

```mermaid
flowchart LR
    M["model! et extend!<br/>(runique_dsl)"] --> P1["ParsedSchema<br/>le modèle"]
    S["snapshots/"] --> P2["ParsedSchema<br/>l'état appliqué"]
    P1 --> R["rename"]
    P2 --> R
    R -->|"ce qui est renommé<br/>n'est ni créé ni supprimé"| C["create"]
    R --> U["update"]
    R --> X["delete"]
    R --> DIFF["Diff"]
    C --> DIFF
    U --> DIFF
    X --> DIFF
    DIFF --> DES["destructive_items"]
```

| Comparé | Identité | Ce qui compte comme un changement |
|---|---|---|
| table | nom, ou `changed_from` | ses colonnes, clés et index ; clé primaire : refus |
| colonne | nom, ou `changed_from` | type, `nullable`, unique, défaut, date courante, longueur, décimale, entrée ou sortie d'un enum |
| clé | colonne, table et colonne visées, actions | une différence donne une autre clé |
| index | nom, qui contient table et colonnes | une différence donne un autre index |
| enum | nom en minuscules | valeurs ajoutées, renommées, retirées ; pas leur ordre |

L'enum d'une colonne compte aussi : une colonne qui passe à un autre enum est redéfinie, sauf quand
c'est l'enum lui-même qui est renommé.
