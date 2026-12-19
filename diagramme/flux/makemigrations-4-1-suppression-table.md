# Flux : la suppression de table

Réécrit le 2026-12-19 d'après le code : `find` dans
[data/table/delete/](../../runique/runique_cli/src/migration/data/table/delete/), ordre dans
[drop_order.rs](../../runique/runique_cli/src/migration/orchestrator/builder_order/treat/order/drop_order.rs).

Une table est supprimée quand son snapshot existe et qu'aucun modèle ne la produit. Sont laissées
de côté : les tables `eihwaz_*`, les tables en pause, l'ancien nom d'une table renommée. Un champ
liste retiré suit la même règle pour sa table `<table>_<champ>`.

```mermaid
sequenceDiagram
    actor D as Dev
    participant MM as makemigrations
    participant UP as migration up
    participant DB as Base
    participant F as Fichiers

    D->>MM: runique makemigrations, modèle retiré
    MM->>D: DROP TABLE, appliquer ?
    alt non
        MM->>MM: table en pause pour ce lancement
    else oui, ou --force
        MM->>F: alter des tables qui la visaient, clé retirée
        MM->>F: drop_TABLE_table, en dernière étape
    end
    D->>UP: runique migration up
    UP->>DB: clés d'un cycle retirées, DROP TABLE IF EXISTS
    UP->>DB: types enum qui ne servent plus, par leur propre fichier
    UP->>F: snapshot de la table supprimé
```

## L'ordre

| Situation | Ordre |
|---|---|
| une table qui reste visait la table supprimée | sa clé part dans son propre fichier, avant le `drop` |
| un modèle encore présent la vise | `belongs_to` vers un modèle inconnu : refus à la lecture |
| deux tables supprimées, l'une vise l'autre | celle qui vise d'abord |
| tables supprimées en cycle | la clé qui ferme le cycle est retirée avant (PostgreSQL, MySQL) ; sous SQLite, les clés sont coupées pendant le lancement |
| table supprimée visée par une table en pause | mise en pause aussi |

## Le retour

Le fichier `drop` écrit son propre `down` depuis le snapshot : table, index, clés. Ses types enum
sont revenus avant elle, par leur fichier. La table revient vide. Le snapshot, lui, n'est pas remis par `migration down` (A1).
