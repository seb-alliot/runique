# UML : types lus, variantes, instructions

Réécrit le 2026-12-19 d'après
[runique_cli/src/migration/](../../../runique/runique_cli/src/migration/).

## Types lus (`data/`)

```mermaid
classDiagram
    class ParsedSchema {
        +String table_name
        +Option~ParsedColumn~ primary_key
        +Vec~ParsedColumn~ columns
        +Vec~ParsedFk~ foreign_keys
        +Vec~ParsedIndex~ indexes
    }
    class ParsedColumn {
        +String name
        +ColumnType col_type
        +bool nullable, unique, ignored
        +bool has_default_now
        +Option~String~ default_value
        +Option~String~ enum_name
        +Vec~String~ enum_string_values
        +Option~u32~ max_length
        +Option decimal_len
        +Option~String~ changed_from
        +Vec~NameChange~ enum_changes
        +Option~String~ fill
    }
    class ParsedFk {
        +String from_column, to_table, to_column
        +FkAction on_delete, on_update
    }
    class ParsedIndex {
        +String name
        +Vec~String~ columns
        +bool unique
    }
    class ParsedEnum {
        +String name
        +Vec~String~ values
        +Vec~EnumPlace~ places
        +Vec~NameChange~ changes
    }
    class EnumPlace {
        +String table
        +String column
    }
    ParsedSchema *-- ParsedColumn
    ParsedSchema *-- ParsedFk
    ParsedSchema *-- ParsedIndex
    ParsedEnum *-- EnumPlace
```

`changed_from`, `enum_changes` et `fill` ne vont jamais dans un snapshot : les deux premiers
viennent du modèle, le dernier de la console.

## Les variantes

Chacune suit `collect_data` → `treat` → `validate` → `apply` : `Found`, `Placed`, `Checked`,
`Answer`.

| Variante | Couples | Refuse |
|---|---|---|
| `Rename`, la première | `Table`, `Column`, `Key`, `Index`, `EnumType`, `EnumValue` | deux tables ou deux colonnes issues d'une, nom trop long |
| `Create` | `Table`, `Column`, `Key`, `Index`, `EnumType`, `EnumValue` | nom trop long |
| `Update` | `Column`, `EnumColumn` | clé primaire changée |
| `Delete` | `Table`, `Column`, `Key`, `Index`, `EnumType`, `EnumValue` | rien |

`Delete::EnumType` vient d'un enum qu'un snapshot a et qu'aucun modèle ne déclare plus.

## Les instructions d'un fichier

```mermaid
classDiagram
    class ExecutionPlan {
        +Vec~RunFile~ files
        +Vec~String~ refused
        +Vec~Followed~ followed
    }
    class RunFile {
        +String module
        +String from
        +FileChanges changes
    }
    class FileChanges {
        <<enum>>
        CreateEnum
        RenameEnum
        AddEnumValues
        RenameTable
        CreateTable
        AlterTable
        EnumValues
        DropTable
        DropEnum
    }
    class BuilderPlan {
        -Option~EnumStorage~ storage
        -Vec~Instruction~ instructions
        +up() String
        +down() String
        +build() String
    }
    class Instruction {
        <<enum>>
        Create
        Delete
        Modify
        Rename
        +order() Order
        +inverse() Option~Instruction~
        +runs_on(storage) bool
    }
    ExecutionPlan *-- RunFile
    RunFile *-- FileChanges
    FileChanges ..> BuilderPlan : content()
    BuilderPlan *-- Instruction
```

`down` n'est pas écrit à part : c'est le `up` lu à l'envers, chaque instruction remplacée par son
inverse. `None` pour une valeur d'enum ajoutée (`M-B6`) et pour une table supprimée, dont le
fichier écrit lui-même son retour.

## Ce qui dépend du moteur

| Type | PostgreSQL | MySQL | SQLite |
|---|---|---|---|
| `EnumStorage` | `Database` | `Text` | `Text` |
