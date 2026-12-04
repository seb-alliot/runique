🌍 **Langues** : [English](../en/KNOWN_ISSUES.md) | [Français](KNOWN_ISSUES.fr.md)

# Problèmes connus

Les défauts connus de chaque version publiée de Runique, leur contournement et la version qui les corrige. Les failles de sécurité sont dans [SECURITY.fr.md](../../SECURITY.fr.md), les corrections dans [CHANGELOG.fr.md](CHANGELOG.fr.md).

## 4.0.0

### L'admin ne peut pas créer de ligne avec une clé UUID (`pk-uuid`)

- **Ce que ça fait** : sur la page de création d'un `model!{}`, l'enregistrement est refusé avec « Action non autorisée », quels que soient les droits du compte. L'admin insère la ligne sans sa clé, et aucune base ne génère une clé UUID.
- **Qui est concerné** : les projets compilés avec la feature `pk-uuid` qui utilisent l'admin. Les clés entières (par défaut et `big-pk`) ne sont pas concernées. La modification et la suppression fonctionnent.
- **Contournement** : créer ces lignes depuis une vue du projet, en fournissant la clé (`Uuid::now_v7()`).
- **Correctif** : Runique 4.1.0. Un modèle à clé UUID reçoit sa clé à l'insertion quand elle est absente.

### L'admin n'enregistre pas les champs liste (`checkbox`, `multichoice`)

- **Ce que ça fait** : les valeurs cochées dans un champ liste ne sont pas enregistrées, sans message d'erreur, et le champ n'apparaît pas sur la page de modification.
- **Qui est concerné** : les projets dont un `model!{}` enregistré dans l'admin déclare un champ `checkbox` ou `multichoice`.
- **Contournement** : écrire ces valeurs depuis une vue du projet, avec la méthode `set_<champ>` du modèle.
- **Correctif** : Runique 4.1.0. L'admin écrit, affiche et trace les champs liste comme les colonnes, avec les mêmes droits.

### Un formulaire refusé avant l'écriture garde le chemin du fichier envoyé

- **Ce que ça fait** : quand `save` refuse un formulaire sans avoir tenté l'écriture, le formulaire rendu garde dans son champ fichier le chemin où l'envoi serait allé (`avatars/photo.png`), alors que le fichier n'a jamais quitté le dossier d'attente. Réaffiché, le formulaire annonce un fichier qui n'existe pas à cet endroit. Rien n'est écrit en base ni déplacé sur le disque.
- **Qui est concerné** : les formulaires de modification qui portent un champ fichier, quand le paramètre de route de la ligne (`{<formulaire>_<clé>}`) est illisible pour le type de clé : `abc` pour une clé entière, un nombre pour une clé UUID. Une ligne absente dont la clé est lisible n'est pas concernée.
- **Contournement** : faire vérifier le paramètre avant le formulaire, en le demandant typé dans le handler (`Path(id): Path<Pk>`) : une valeur illisible est alors refusée avant `save`.
- **Correctif** : Runique 4.1.0. L'envoi est annulé sur tout refus de `save`, de `delete` et de l'écriture par la porte : le champ reprend sa valeur d'avant.

### SQLite : une clé étrangère ajoutée ou retirée sur une table existante fait planter `migration up`

- **Ce que ça fait** : `runique migration up` s'arrête sur un plantage de la bibliothèque SQL (« Sqlite does not support modification of foreign key constraints to existing tables »). Les instructions placées avant dans la même migration sont déjà appliquées.
- **Qui est concerné** : les projets sous SQLite dont une migration ajoute, retire ou modifie un `belongs_to` sur une table déjà créée. PostgreSQL et MySQL ne sont pas concernés. Les migrations qui ne font que créer des tables non plus.
- **Contournement** : sur une base dont les données ne sont pas à garder, effacer la base et les fichiers de migration, puis relancer `runique makemigrations` : les migrations réécrites depuis les modèles ne contiennent que des créations, que SQLite accepte. Sur une base à garder, la table doit être reconstruite à la main.
- **Correctif** : Runique 4.1.0 pour le plantage : la migration est refusée dès sa première instruction, avec un message qui nomme la table, et rien n'est appliqué. Les migrations écrites par la 4.0.0 gardent leur ancien texte et doivent être régénérées pour en profiter. Depuis la 4.1.0 aussi, `makemigrations` refuse le changement avant d'écrire le fichier. La reconstruction de table, qui rendra ce changement possible sous SQLite, n'est pas encore écrite.

### PostgreSQL : renommer une valeur d'un enum utilisé par plusieurs colonnes fait échouer `migration up`

- **Ce que ça fait** : `runique migration up` s'arrête sur une erreur de PostgreSQL qui dit que l'ancienne valeur n'existe pas dans le type. `makemigrations` écrit le renommage une fois par colonne qui utilise l'enum, alors que sous PostgreSQL ces colonnes partagent un seul type : le premier renommage passe, le suivant ne trouve plus l'ancienne valeur.
- **Qui est concerné** : les projets sous PostgreSQL dont un modèle a plusieurs champs sur le même enum (deux champs `checkbox` ou `multichoice`, par exemple, ou un champ `choice` et un champ liste), quand une valeur de cet enum est renommée. MySQL et SQLite ne sont pas concernés : chaque table y met à jour ses propres lignes. L'ajout d'une valeur n'est pas concerné non plus.
- **Contournement** : après `runique makemigrations` et avant `runique migration up`, garder le renommage dans la migration d'une seule des tables concernées et retirer, dans les migrations des autres, le bloc qui renomme la valeur (dans `up` et dans `down`). Ne pas relancer `makemigrations` entre-temps : il réécrirait ces migrations. Ce contournement ne vaut que pour une base PostgreSQL.
- **Correctif** : Runique 4.1.0. Le renommage est écrit une seule fois, dans la migration de l'enum, avec toutes les colonnes qui l'emploient. Les migrations générées avant la 4.1.0 et pas encore appliquées gardent le défaut : supprimez leurs fichiers et leurs lignes dans `lib.rs`, puis relancez `runique makemigrations`, qui les écrit de nouveau.

### Un champ de choix facultatif ne propose pas de choix vide

- **Ce que ça fait** : un champ `choice` d'un `model!{}` déclaré `nullable` est affiché sans option vide. Le navigateur sélectionne la première valeur, et l'utilisateur ne peut pas laisser le champ sans valeur.
- **Qui est concerné** : les projets dont les formulaires générés depuis un modèle ont un champ `choice` qui n'est pas `required`. Les champs qui ont un placeholder ne sont pas concernés : le select affiche alors une option vide.
- **Contournement** : donner un placeholder au champ, `form.field_placeholder("<champ>", "—")` : le select affiche une option vide, envoyée sans valeur. Ne pas déclarer `default: ""` sur le champ : `""` n'est pas une valeur de l'enum, et `model!{}` le refuse à partir de la 4.1.0.
- **Correctif** : pas encore corrigé. Prévu : un champ de choix qui n'est pas requis affiche de lui-même une option vide, avec un libellé traduit.
