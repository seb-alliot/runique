# `makemigrations` : ce que Runique fait autrement que Django

Établi le 2026-12-19. Côté Django, lu dans la source de la 6.1.4 (`django/db/`) ; côté Runique, dans
[runique_cli/src/migration/](../../runique/runique_cli/src/migration/). Rien n'est corrigé ici : la
liste sert à décider, cas par cas, une fois tout codé.

## Cas que Django migre et que Runique refuse

| Cas | Django | Runique |
|---|---|---|
| clé primaire : type ou nom changé | migré ; un changement de type suit dans les clés qui la visent (`_alter_field`) | refus (`PRIMARY_KEY_CHANGED`) |
| nom d'index ou de clé trop long | raccourci, avec une empreinte (`_create_index_name`, `truncate_name`) | refus, avec la longueur de chaque nom |
| migrations parties du même point | `makemigrations --merge` | refus, sans commande de fusion |
| base injoignable | un avertissement, les fichiers sont écrits | refus : les statuts se lisent dans la base |
| index sur un texte long ou un JSON, sous MySQL | avertissement `fields.W162`, l'index n'est pas créé | refus (`COLUMN_NOT_INDEXED`) |
| `unique` sur un texte long, sous MySQL | fichier écrit, la base refuse au `migrate` | refus à `makemigrations` |

## Même cas, autre manière

| Cas | Django | Runique |
|---|---|---|
| renommage d'une table ou d'une colonne | deviné si la définition est la même, puis confirmé en console ; sans console, suppression et création | déclaré dans le modèle par `changed_from` |
| renommage avec une autre modification | pas reconnu : suppression et création | les deux sont migrés |
| noms échangés | pas reconnu : aucun des deux noms n'a disparu | migré |
| perte de données (suppression, type, longueur) | fichier écrit sans question | une question par table, ou `--force` |
| colonne obligatoire ajoutée sans défaut | question ; sans console, arrêt | question, ou table en pause ; avec `--force`, colonne ajoutée sans remplir les lignes |
| colonne `nullable` rendue obligatoire sans défaut | question, avec le choix de ne rien remplir ; sans console, fichier écrit sans valeur | question, ou table en pause |
| `default` d'un champ | appliqué par Python ; la base ne le garde qu'avec `db_default` | gardé par la base, et migré quand il change |
| index d'une clé étrangère sous MySQL | laissé à InnoDB | créé par la migration, comme sur les autres moteurs |
| table supprimée sous PostgreSQL | `DROP TABLE … CASCADE` | clés retirées avant, jamais de `CASCADE` |
| migration jamais appliquée, modèle changé entre-temps | une autre migration s'écrit à la suite : la comparaison se fait sur les fichiers de migration | elle est recalculée et remplacée : la comparaison se fait sur les snapshots, écrits par `migration up` |
| fichiers | un par application et par lancement, toutes les opérations ensemble | un par table et par enum |
| `managed: false` | une opération est écrite, sans effet sur la base | la table est ignorée |

## Cas qui n'existent pas chez Django

Les `choices` de Django ne vont pas dans la base (`non_db_attrs`). Un enum de Runique est un type
sous PostgreSQL, et ses valeurs sont migrées sur les trois moteurs. Runique refuse donc :

| Cas | Pourquoi |
|---|---|
| valeur retirée qu'une colonne emploie, sans `changed_from` | rien ne dit ce que ses lignes deviennent |
| même enum déclaré par deux modèles | deux listes de valeurs pour un seul type |
| deux valeurs qui échangent leurs noms | refusé par le DSL : une valeur encore présente ne peut pas être renommée |

Refus liés à `changed_from`, que Django n'a pas : deux tables, ou deux colonnes d'une table, issues
de la même.

## Au retour

| Cas | Django | Runique |
|---|---|---|
| colonne obligatoire sans défaut, recréée dans une table qui a des lignes | la base refuse | `migration down` demande la valeur avant de toucher à la base ; sans réponse, rien n'est annulé |
| colonne `nullable` qui redevient obligatoire, avec des lignes à `NULL` | la base refuse sans défaut | défaut de la colonne, sinon valeur demandée |
| valeur ajoutée à un `choices` ou à un enum | rien en base, les lignes la gardent | la valeur sort de l'enum, ses lignes prennent une des anciennes valeurs, demandée |
