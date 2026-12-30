# Flux : les commandes de migration

Réécrit le 2026-12-19 d'après le code. Chemins relatifs à
[runique_cli/src/migration/](../../runique/runique_cli/src/migration/).

| Pour | Fichier |
|---|---|
| tous les cas, par moteur | [makemigrations-4-1-cas.md](makemigrations-4-1-cas.md) |
| statuts, refus, ordre, questions | [makemigrations-4-1-regroupement.md](makemigrations-4-1-regroupement.md) |
| où est le code, quels tests | [makemigrations-4-1-existant.md](makemigrations-4-1-existant.md) |
| la suppression de table | [makemigrations-4-1-suppression-table.md](makemigrations-4-1-suppression-table.md) |

## Les deux sources

| Source | Contenu | Écrit par |
|---|---|---|
| le fichier de migration | le `up` et le `down` d'un changement, sans copie ailleurs | `makemigrations` |
| le snapshot | l'état d'une table, d'un bloc `extend!{}` ou d'un enum une fois la migration appliquée | `migration up`, depuis les modèles |

`makemigrations` compare les modèles aux snapshots, jamais à la structure de la base. Il se
connecte pour lire les migrations appliquées.

## `runique makemigrations`

```mermaid
sequenceDiagram
    actor D as Dev
    participant MA as master
    participant OR as orchestrator
    participant BD as builder_data
    participant BO as builder_order
    participant F as Fichiers
    participant DB as Base

    D->>MA: runique makemigrations [--force]
    MA->>MA: .env, cargo metadata, features, type de Pk, moteur
    MA->>DB: connexion
    MA->>OR: FromMaster
    OR->>F: recover, reprend un lot coupé
    OR->>BD: read
    BD->>F: modèles, extend, lib.rs, fichiers, snapshots
    BD->>DB: migrations appliquées
    BD->>BD: refuse illisible, parallèles, inconnues,<br/>pas appliquées ici ou pas terminées
    BD-->>OR: ReadState
    OR->>BD: rename, puis create, update, delete
    BD->>BD: refuse clé primaire changée, nom trop long, deux noms issus d'un même
    BD-->>OR: réponses et éléments destructeurs
    OR->>BO: plan
    BO->>BO: étapes, ordre des tables, noms des fichiers, point de départ
    loop par table qui perd des données, sans --force
        BO->>D: appliquer ? valeur des lignes ?
        alt oui
            D-->>BO: valeurs données
        else non
            BO->>BO: table en pause, avec celles qui en dépendent
        end
        BO->>BO: plan recalculé
    end
    BO->>BO: refuse valeur d'enum retirée sans changed_from, index que le moteur n'a pas
    BO-->>OR: ExecutionPlan
    OR->>OR: build, up et down de chaque fichier
    OR->>OR: refuse un fichier déjà présent
    OR->>F: un seul lot, migrations et lib.rs
    MA-->>D: fichiers écrits, tables en pause
```

Un refus n'écrit rien d'autre que sa raison, dans `errors/makemigrations/`.

## `runique migration up`

```mermaid
sequenceDiagram
    actor D as Dev
    participant UP as up
    participant CR as crate migration
    participant DB as Base
    participant F as Fichiers

    D->>UP: runique migration up
    UP->>F: recover, reprend un lot coupé
    UP->>DB: statut de chaque migration
    alt une migration de la base manque dans lib.rs
        UP-->>D: refus
    end
    UP->>CR: launch_crate up
    alt PostgreSQL
        CR->>DB: une transaction pour tout le lancement
    else SQLite
        CR->>DB: clés étrangères coupées, une transaction
        CR->>DB: foreign_key_check avant de valider
    else MySQL
        CR->>DB: instruction par instruction, sans transaction
        CR->>DB: index prêtés aux clés retirés
    end
    CR->>DB: seaql_migrations et eihwaz_migration
    UP->>DB: statut relu, même si la crate a échoué
    alt échec
        UP-->>D: l'erreur, et ce que la base a gardé (MySQL)
    else réussite
        UP->>F: un seul lot
        Note over UP,F: marque d'attente retirée, snapshots écrits ou supprimés,<br/>changed_from appliqués retirés des entités
        UP-->>D: migrations terminées
    end
```

Une coupure entre la base et les fichiers laisse la migration au statut `NotFinished` : le `up`
suivant la termine.

## `runique migration down`

```mermaid
sequenceDiagram
    actor D as Dev
    participant DN as down
    participant CR as crate migration
    participant DB as Base

    D->>DN: runique migration down
    DN->>DN: recover, reprend un lot coupé
    DN->>DB: statut des dernières migrations de lib.rs
    alt aucune n'est appliquée
        DN-->>D: rien à faire
    else
        DN->>CR: launch_crate down -n (nombre appliqué)
        CR->>DB: sections down, de la dernière à la première
        DN->>DB: statut relu, ce qui a été défait
    end
    DN->>DN: un lot : snapshots, changed_from, lib.rs, fichiers supprimés
    DN-->>D: migrations défaites
```

Transactions : les mêmes qu'à l'aller, par `run_migrator`.

## `runique migration status`

Reprend un lot coupé, puis lance la crate avec `status` : l'affichage est celui de SeaORM.

## Reste à écrire

| Sujet | État |
|---|---|
| `M-B6`, les valeurs du `down` | décidé le 2026-12-19 : le défaut, sinon une question en console posée par `migration down`, sinon échec ; jamais de repli en `nullable`. Codé, tests verts le 2026-12-19 |
| A1, les fichiers après un `down` | codé le 2026-12-30 : [down/apply](../../runique/runique_cli/src/migration/down/apply/), [builder_rollback](../../runique/runique_cli/src/migration/builder_rollback/) |
| écarts avec Django | listés dans [divergences-django.md](divergences-django.md), à reprendre une fois tout codé |
| clé primaire changée | refusée sur les trois moteurs |
| MySQL, compensation après un échec | codée le 2026-12-30 : la migration qui échoue est défaite, celles d'avant restent. Les lignes ne reviennent pas. [builder_rollback/mysql](../../runique/runique_cli/src/migration/builder_rollback/mysql/) |
| `migration status` | affichage propre à Runique non écrit |
| fichiers « Not written yet » hors de `down/` | six, à écrire ou à supprimer, voir [existant](makemigrations-4-1-existant.md#fichiers-vides) |

## Hors de la 4.1 : `runique import-db`

Décidé le 2026-11-19, prévu en 4.2 ou 4.3, rien n'est écrit. Une commande à part reprend une base
existante : un semblant de modèle par table, dans `src/entities/`, avec les types de la base
recopiés tels quels. `runique_dsl` refuse ces types tant que le développeur ne les a pas repris à
la main. Toutes les tables sont reprises, sauf celles du framework, `seaql_migrations` et, jusqu'à
la 4.2, les tables de liaison. `makemigrations` ne déclenche jamais cette reprise.
