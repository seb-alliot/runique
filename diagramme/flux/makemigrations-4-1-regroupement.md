# Migrations : statuts, refus, ordre, questions

Réécrit le 2026-12-19 d'après le code. Chemins relatifs à
[runique_cli/src/migration/](../../runique/runique_cli/src/migration/).
Les cas par moteur sont dans [makemigrations-4-1-cas.md](makemigrations-4-1-cas.md).

## Statut d'une migration, face à chaque commande

`MigrationStatus` ([utils/migration_status/file_status.rs](../../runique/runique_cli/src/migration/utils/migration_status/file_status.rs))
croise trois faits : le module est dans `lib.rs`, la base l'a inscrit, le fichier porte la marque
d'attente.

| Statut | `lib.rs` | base | marque | `makemigrations` | `up` | `down` |
|---|---|---|---|---|---|---|
| `NeverApplied` | oui | non | oui | refus | appliquée, puis terminée | pas défaite ; le fichier reste (A1) |
| `NotAppliedHere` | oui | non | non | refus | appliquée, rien à terminer | idem |
| `NotFinished` | oui | oui | oui | refus | terminée (snapshot, marque) | défaite en base |
| `Finished` | oui | oui | non | sert de point de départ | rien | défaite en base ; snapshot et fichier restent (A1) |
| `Unknown` | non | oui | | refus | refus | refus |

## Modèle et snapshot

| Modèle | Snapshot | Issue |
|---|---|---|
| géré | présent | comparaison |
| géré | absent | création, ou renommage si `changed_from` nomme un snapshot sans modèle |
| `managed: false` | présent ou non | table ignorée et rappelée en fin de commande |
| absent | présent | suppression, avec question |
| absent | absent | rien : la table n'est pas connue de Runique |
| table `eihwaz_*` | | jamais lue comme modèle ni supprimée ; seul un bloc `extend!{}` la change |
| bloc `extend!{}` retiré | présent | ses colonnes sont supprimées |

## Refus de `makemigrations`

Ils s'appliquent aussi avec `--force`, sauf le premier. Rien n'est écrit, hors la raison.

| Refus | Étape |
|---|---|
| changements destructeurs sans terminal ni `--force` | organizer |
| fichier, modèle, bloc ou snapshot illisible ou mal nommé | lecture |
| deux `model!{}` dans un fichier, deux fichiers d'entité du même nom | lecture |
| deux tables du même nom, ou qui ne diffèrent que par les majuscules | lecture |
| enum déclaré par plusieurs modèles | lecture |
| `belongs_to` vers un modèle inconnu | lecture |
| deux migrations parties du même point pour une même table | lecture |
| migration appliquée absente de `lib.rs` | lecture |
| migration pas appliquée sur cette base, ou pas terminée | lecture |
| deux tables renommées depuis la même | variante `rename` |
| clé primaire changée | variante `update` |
| nom de clé ou d'index trop long | variantes `rename` et `create` |
| deux colonnes d'une table renommées depuis la même | variante `rename` |
| valeur d'enum retirée sans `changed_from` alors qu'une colonne l'emploie | organizer |
| unicité, index ou clé sur une colonne que le moteur n'indexe pas (texte long, octets et JSON sous MySQL, `json` sous PostgreSQL) | organizer |
| fichier de migration déjà présent | avant l'écriture |

## Question par table

Posée dans l'ordre des fichiers, une fois par table. « Non » met la table en pause pour ce
lancement, avec celles qui en dépendent (`follows_pause`) et celles qui lui prennent ou lui laissent
un nom, et le plan est recalculé.

| Élément (`DestructiveItem`) | Valeur demandée |
|---|---|
| `DropTable`, `DropColumn`, `DropKey`, `DropEnumType` | non |
| `AddCascadeKey` | non |
| `ChangeType`, `EnterEnum`, `LeaveEnum` | non |
| `NarrowLength`, `NarrowDecimal` | non |
| `MergeEnumValue` | non, `changed_from` la donne |
| `MakeRequired` | oui, s'il n'y a pas de défaut et qu'une même valeur peut convenir à toutes les lignes |
| `AddRequired` | oui ; si aucune valeur commune ne convient (unique, octets), la table est mise en pause |

Ne sont pas annoncés : une unicité ajoutée (les doublons font échouer le `up`) et une clé sans
`CASCADE` (une ligne orpheline fait échouer le `up`).

## Ordre des fichiers d'un lancement (`Stage`)

| Rang | Étape | Fichiers |
|---|---|---|
| 1 | `CreateEnums` | `create_<enum>_enum` |
| 2 | `RenameEnums` | `rename_<enum>_enum` |
| 3 | `AddEnumValues` | `extend_<enum>_enum` : valeurs ajoutées, et renommées sous PostgreSQL |
| 4 | `RenameTables` | `rename_<table>_table`, dans l'ordre qui libère chaque nom |
| 5 | `Tables` | créées (`create_`), existantes (`alter_`), blocs (`extend_<table>_table`) |
| 6 | `EnumValues` | `alter_<enum>_enum` : valeurs fusionnées, et renommées sous MySQL et SQLite |
| 7 | `DropTables` | `drop_<table>_table`, celle qui vise avant celle qui est visée |
| 8 | `DropEnums` | `drop_<enum>_enum` |

## Ordre dans un fichier (`Order`)

Le `down` lit cette liste à l'envers et remplace chaque instruction par son inverse. Une colonne
renommée reprend donc son ancien nom avant que ses index et sa clé reviennent.

| Rang | `up` | Inverse |
|---|---|---|
| 1 | `CreateEnumTypes` | type supprimé |
| 2 | `RenameEnumTypes` | renommage inverse |
| 3 | `CreateEnumValues` | valeur retirée, ses lignes prennent une ancienne valeur |
| 4 | `RenameTable` | renommage inverse |
| 5 | `CreateTable` | table supprimée |
| 6 | `RenameIndexes` | renommage inverse |
| 7 | `RenameKeys` | renommage inverse |
| 8 | `DeleteKeys` | clé recréée |
| 9 | `DeleteIndexes` | index recréé |
| 10 | `RenameColumns` | renommage inverse |
| 11 | `ModifyColumns` | définition d'avant, lignes à `NULL` remplies si elle redevient obligatoire |
| 12 | `CreateColumns` | colonne supprimée |
| 13 | `CreateIndexes` | index retiré |
| 14 | `CreateKeys` | clé retirée |
| 15 | `CreateCycleKeys` | clés retirées |
| 16 | `RenameEnumValues` | renommage inverse |
| 17 | `DeleteEnumValues` | valeur rendue au type, pas aux lignes |
| 18 | `DeleteColumns` | colonne recréée sans ses valeurs, lignes remplies si elle est obligatoire |
| 19 | `DeleteTable` | table recréée vide, par son propre fichier |
| 20 | `DeleteEnumTypes` | type recréé |

## Commandes en même temps

Les verrous sont dans [utils/project_lock.rs](../../runique/runique_cli/src/utils/project_lock.rs). Une commande
bloquée le dit et attend ; elle n'est pas refusée.

| | `makemigrations` | `up`, `down` | `status` | `create-superuser` | `runique test` |
|---|---|---|---|---|---|
| `makemigrations` | attend | attend | attend | ensemble | ensemble |
| `up`, `down` | attend | attend | attend | attend | attend |
| `status` | attend | attend | attend | ensemble | ensemble |
| `create-superuser` | ensemble | attend | ensemble | attend | ensemble |
| `runique test` | ensemble | attend | ensemble | ensemble | attend |

## Échec et coupure

| Moment | Ce qui reste | Suite |
|---|---|---|
| `makemigrations` coupé pendant l'écriture | un lot journalisé | repris par la commande suivante (`recover`) |
| `up` échoue, PostgreSQL ou SQLite | rien | corriger et relancer |
| `up` échoue, MySQL | les migrations terminées ; celle qui échoue est défaite, sauf ses lignes | corriger et relancer |
| `up` réussi, coupé avant l'écriture des fichiers | migrations `NotFinished` | terminées par le `up` suivant |
| `down` échoue, PostgreSQL ou SQLite | rien | corriger et relancer |
| `down` échoue, MySQL | les migrations déjà défaites, fichiers compris ; celle qui échoue est remise, sauf ses lignes | corriger et relancer |
