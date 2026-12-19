# Migration : organisation des modules

Réécrit le 2026-12-19. Le code des migrations vit dans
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
