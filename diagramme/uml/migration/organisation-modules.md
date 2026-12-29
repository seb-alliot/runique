# Migration : organisation des modules

Réécrit le 2026-12-19, rangement mis à jour le 2026-12-29. Le code des migrations vit dans
[runique_cli/src/migration/](../../../runique/runique_cli/src/migration/). Il ne reste dans la
crate `runique` que [schema/](../../../runique/src/schema/) et les migrations des tables du
framework.

```mermaid
flowchart TB
    MASTER["master/<br/>.env, cargo, moteur, connexion"] -->|FromMaster| ORCH
    MASTER --> UP["up/"]
    MASTER --> DOWN["down/"]
    MASTER --> STATUS["status/"]

    subgraph MM["makemigrations"]
        direction LR
        ORCH["orchestrator/"] --> READ["builder_data/read/<br/>ReadState"]
        READ --> VAR["builder_data/<br/>rename, create, update, delete"]
        VAR --> ORDER["orchestrator/builder_order/<br/>ExecutionPlan"]
        ORDER --> BUILD["orchestrator/treat/build/<br/>texte des fichiers"]
        BUILD --> JOURNAL["orchestrator/journalize/<br/>un lot"]
    end

    VAR -->|find| DATA["data/<br/>un dossier par type,<br/>un par action"]
    BUILD -->|write| DATA
    ORDER --> UTILS["utils/treat/<br/>destructive, up, down"]
    BUILD --> UTILS

    UP --> LAUNCH["utils/launch/"]
    DOWN --> LAUNCH
    STATUS --> LAUNCH
    LAUNCH --> CRATE["crate migration/ du projet"]
    CRATE --> RUNTIME["runtime/"]
    RUNTIME -->|execute| DATA
```

| Dossier | Rôle | Écrit des fichiers |
|---|---|---|
| `orchestrator/` | enchaîne les étapes de `makemigrations` | oui, un lot à la fin |
| `builder_data/` | lit le projet, puis répond par variante | non |
| `data/` | chaque type (table, colonne, clé, index, enum) avec ses actions | non |
| `utils/` | statut, reprise, lancement, pertes de données, inverses | reprise d'un lot coupé |
| `runtime/` | fonctions appelées par les migrations générées | non, agit sur la base |
| `up/`, `down/`, `status/` | les trois commandes `migration` | `up` seulement |

Dans `data/`, une action tient en quatre fonctions au plus : `find` (comparer), `write` (texte
généré), `execute` (exécution par moteur), `check` (refus).

## Dans les plus gros dossiers

| Dossier | Contenu |
|---|---|
| `builder_data/read/treat/model_tables/` | un modèle lu dans le source, vers une table |
| `builder_data/read/treat/snapshot_tables/` | un snapshot SeaORM lu, vers une table |
| `builder_data/read/treat/syntax_tree/` | la lecture de l'arbre Rust, commune aux deux |
| `builder_data/read/treat/enums/`, `column_lengths/` | les enums des tables ; les longueurs de colonnes reprises |
| `builder_data/read/collect_data/snapshots/` | `snapshot_paths/` : où sont les fichiers ; `read_snapshots/` : leur lecture |
| `orchestrator/treat/build/` | `file_names/`, `generated_files/`, `file_text/` ; `builder/` et `instruction/` |
| `utils/` | `couples/`, `renames/`, `generated_modules/`, `database/` ; `treat/`, `launch/`, `recover/`, `migration_status/` |
| `up/apply/migration_subject/` | la table ou l'enum dont parle une migration |
| `tests/commands/` | les tests des commandes ; `tests/cases/` : les 52 cas par moteur |

`runtime/` et `types` gardent leurs chemins : les migrations déjà générées les appellent.
