# Migrations : les cas, par moteur, à l'aller et au retour

Établi le 2026-12-19 d'après le code de
[runique_cli/src/migration/](../../runique/runique_cli/src/migration/) (arbre de travail).
Séquences des commandes : [makemigrations-4-1-chantier.md](makemigrations-4-1-chantier.md). Écarts
avec Django : [divergences-django.md](divergences-django.md).

| Marque | Sens |
|---|---|
| ✅ | écrit par `makemigrations`, exécuté |
| — | rien à faire sur ce moteur |
| ⛔ | refusé par `makemigrations`, avec un message ; rien n'est écrit |
| 🔶 | l'instruction est écrite ; la base refuse si les lignes ne conviennent pas (voulu, 2026-11-19) |
| ❌ `M-Bn` | cas manquant, décrit en bas de page |

« Question » : la perte est annoncée table par table, sauf avec `--force`.

## Tables

| Action | PostgreSQL | MySQL | SQLite | `down` |
|---|---|---|---|---|
| créée | ✅ | ✅ | ✅ | supprimée |
| créées en cycle de clés | ✅ clé ajoutée après la cible | ✅ idem | ✅ clé dans le `CREATE TABLE` | clés retirées, puis tables |
| supprimée (question) | ✅ | ✅ | ✅ | recréée vide (voulu) |
| supprimées en cycle de clés | ✅ clé retirée avant | ✅ idem | ✅ clés coupées pendant le lancement | recréées vides |
| renommée (`changed_from`) | ✅ fichier `rename_`, clés et index suivent | ✅ idem | ✅ idem, la base fait suivre les clés | ancien nom rendu |
| renommée sans `changed_from` | suppression et création | idem | idem | comme ces deux cas |
| deux tables issues d'une même | ⛔ | ⛔ | ⛔ | |
| renommée, avec une clé neuve vers une table du même lancement | ✅ les renommages passent en premier | ✅ | ✅ | ✅ |
| noms échangés, décalés ou en boucle entre tables | ✅ nom provisoire pour une boucle | ✅ | ✅ | ✅ |
| `managed: false` | ignorée | ignorée | ignorée | |

## Colonnes

| Action | PostgreSQL | MySQL | SQLite | `down` |
|---|---|---|---|---|
| ajoutée, `nullable` ou avec défaut | ✅ | ✅ défaut d'un texte long ou d'un JSON en expression | ✅ | supprimée |
| ajoutée, défaut = date courante | ✅ | ✅ | ✅ table reconstruite | supprimée |
| ajoutée, unique | 🔶 | 🔶 ; ⛔ texte long, octets, JSON | 🔶 table reconstruite | supprimée |
| ajoutée, obligatoire sans défaut (question) | ✅ valeur demandée | ✅ idem | ✅ idem | supprimée |
| idem, unique ou en octets | table en pause : aucune valeur commune | idem | idem | |
| supprimée (question) | ✅ | ✅ | ✅ table reconstruite si elle est unique ou porte une clé | recréée sans ses valeurs ; obligatoire sans défaut : valeur demandée par `migration down` |
| renommée (`changed_from`) | ✅ | ✅ | ✅ | ✅ |
| renommée, dans un index ou `unique_together` | ✅ | ✅ | ✅ | ✅ |
| renommée, portant un `belongs_to` | ✅ clé renommée | ✅ | ✅ | ✅ |
| renommée et modifiée | ✅ | ✅ | ✅ | ✅ |
| noms échangés, décalés ou en boucle entre colonnes | ✅ | ✅ | ✅ | ✅ |
| deux colonnes issues d'une même | ⛔ | ⛔ | ⛔ | |
| type (question) | 🔶 conversion `USING` | 🔶 ; la base refuse tant qu'une clé tient la colonne | ✅ table reconstruite | type d'avant, 🔶 |
| `nullable` → obligatoire (question) | ✅ lignes à `NULL` remplies par le défaut ou la valeur demandée | ✅ | ✅ | `nullable` rendu |
| obligatoire → `nullable` | ✅ | ✅ | ✅ | ✅ les `NULL` prennent le défaut, sinon la valeur demandée |
| longueur, décimale (question si réduite) | 🔶 | 🔶 | ✅ table reconstruite, longueur non contrôlée | valeur d'avant, 🔶 |
| défaut changé ou retiré | ✅ | ✅ | ✅ | défaut d'avant |
| devient unique | 🔶 ; ⛔ `json` | 🔶 ; ⛔ texte long, octets, JSON | 🔶 | unicité retirée |
| cesse d'être unique | ✅ | ✅ | ✅ | unicité remise, 🔶 |

Une colonne ajoutée à un bloc `extend!{}`, retirée, renommée ou modifiée suit les mêmes lignes.
Un bloc retiré en entier fait supprimer toutes ses colonnes, jamais la table du framework.

## Enums

PostgreSQL garde un type ; sous MySQL et SQLite la colonne est un texte.

| Action | PostgreSQL | MySQL | SQLite | `down` |
|---|---|---|---|---|
| enum créé | ✅ type créé | — | — | type supprimé |
| enum renommé | ✅ | — | — | ancien nom rendu |
| valeur ajoutée | ✅ type remplacé, utilisable dans le même lancement | — | — | ✅ retirée, sur les trois moteurs ; ses lignes prennent l'ancienne valeur demandée |
| valeur renommée (`changed_from`) | ✅ avant les tables | ✅ lignes mises à jour, après les tables | ✅ idem | ancienne valeur rendue |
| valeur renommée qui sert de défaut | ✅ | ✅ | ✅ | ✅ |
| valeur fusionnée dans une autre (question) | ✅ | ✅ | ✅ | valeur rendue au type, pas aux lignes (voulu) |
| valeur retirée sans `changed_from`, encore employée | ⛔ même avec `--force` | ⛔ | ⛔ | |
| ordre des valeurs changé | aucun changement (voulu) | idem | idem | |
| colonne qui entre dans un enum (question) | 🔶 | ✅ | ✅ | redevient un texte |
| colonne qui sort d'un enum (question) | ✅ | ✅ | ✅ | ✅ |
| enum que plus aucun modèle ne déclare | ✅ type supprimé, dernier fichier (`drop_<enum>_enum`) | — | — | type recréé en premier |
| colonne qui passe d'un enum à un autre, l'ancien n'ayant plus d'emploi et le nouveau étant neuf | ✅ lu comme un enum renommé | ✅ | ✅ | ✅ |
| idem, l'ancien encore employé ou le nouveau déjà en base | ✅ colonne convertie | ✅ | ✅ | ✅ |
| même enum déclaré par deux modèles | ⛔ | ⛔ | ⛔ | |

## Clés, index, clé primaire

| Action | PostgreSQL | MySQL | SQLite | `down` |
|---|---|---|---|---|
| clé ajoutée à une table existante (question si `CASCADE`) | 🔶 | 🔶 | 🔶 table reconstruite | clé retirée |
| clé retirée (question), action changée | ✅ | ✅ | ✅ table reconstruite | clé d'avant remise, 🔶 |
| index ajouté | ✅ | ✅ ; ⛔ texte long, octets, JSON | ✅ | retiré |
| `unique_together` ajouté | 🔶 | 🔶 ; ⛔ idem | 🔶 | retiré |
| index ou `unique_together` retiré | ✅ | ✅ la clé qui en dépend en reçoit un autre | ✅ | remis |
| index simple d'une clé | ✅ | ✅ | ✅ | retiré |
| clé primaire, nom ou type | ⛔ | ⛔ | ⛔ | |
| nom de clé ou d'index trop long | ⛔ | ⛔ | ⛔ | |

## Ce qui reste

Les valeurs du `down` (`M-B6`) sont écrites : `migration down` lit les fichiers à défaire, compte
les lignes sans valeur, pose ses questions, puis passe les réponses à la crate par
`RUNIQUE_DOWN_VALUES`. Les fichiers appellent `runtime::fill_empty_rows` et
`runtime::remove_enum_value`. Code : [inverse.rs](../../runique/runique_cli/src/migration/utils/treat/down/inverse.rs).

## Le banc d'essai

[tests/cases/](../../runique/runique_cli/src/migration/tests/cases/) : 52 cas, chacun sur les trois
moteurs. Un cas donne des modèles avant et après, et des lignes. Les migrations sont écrites par les
étapes de la commande, rangées dans `generated/` et compilées avec les tests, puis lancées : `up`,
`down`, `up`.

| Après | Vérifié |
|---|---|
| un `up` | la base est la même que si elle avait été créée depuis les modèles ; les lignes ont la valeur attendue |
| un `down` | la base est revenue à ce qu'elle était |

Quand le texte écrit par la commande change, `generated/` se réécrit par :

```
cargo test --lib write_the_migrations_of_every_case -- --ignored
```
