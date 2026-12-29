🌍 **Langues** : [English](https://github.com/seb-alliot/runique/blob/main/docs/en/MIGRATION-4.1.md) | [Français](https://github.com/seb-alliot/runique/blob/main/docs/fr/MIGRATION-4.1.fr.md)

# Passer de Runique 4.0 à 4.1 : les tables du framework

En 4.1, les tables, les colonnes et les clés des groupes et des droits ont des noms anglais. Une base neuve est créée avec ces noms. Une base créée par la 4.0 se convertit avec le script de son moteur, donné plus bas.

---

## Étape par étape

1. **Arrêter** l'application et **sauvegarder** la base.
2. **Clés** : vérifier qu'aucune table du projet n'a une clé réservée (voir [Clés réservées](#clés-réservées)).
3. **Runique** : passer `runique` et `runique-cli` en 4.1.
4. **Base** : lancer le script de votre moteur (voir [Convertir la base](#convertir-la-base)).
5. **Projet** : remplacer les anciens noms (voir [Fichiers du projet](#fichiers-du-projet) et [Code et templates](#code-et-templates)).
6. **Migrations** : lancer `runique makemigrations`, puis `runique migration up`, qui crée les index ajoutés par la 4.1.

Le script passe avant `runique migration up` : cette commande cherche les tables sous leur nouveau nom.

---

## Nouveaux noms

| 4.0 | 4.1 |
|---|---|
| table `eihwaz_groupes` | `eihwaz_groups` |
| table `eihwaz_groupes_droits` | `eihwaz_rights` |
| table `eihwaz_users_groupes` | `eihwaz_users_groups` |
| `eihwaz_users.is_dirigeant` | `is_director` |
| `eihwaz_groupes.nom` | `name` |
| `eihwaz_groupes.responsable_id` | `manager_id` |
| `eihwaz_groupes.repris_par` | `taken_back_by` |
| `groupe_id` | `group_id` |
| `eihwaz_groupes_droits.colonne` | `column_name` |
| clés `groupes`, `droits`, `users_groupes` | `groups`, `rights`, `users_groups` |

---

## Clés réservées

`groups`, `rights` et `users_groups` sont désormais des clés du framework. Un modèle du projet dont la table porte l'un de ces noms ne peut plus être enregistré dans l'admin : ses droits se mélangeraient à ceux du framework. Le script s'arrête s'il en trouve une dans les droits ou dans l'historique, et la nomme.

Avant de passer en 4.1, renommez cette table, puis sa clé. Pour une table `groups` devenue `teams` :

```sql
UPDATE eihwaz_groupes_droits SET resource_key = 'teams' WHERE resource_key = 'groups';
UPDATE eihwaz_history SET resource_key = 'teams' WHERE resource_key = 'groups';
```

---

## Convertir la base

Le script garde les comptes, les groupes, les droits, les appartenances et l'historique. Il garde aussi les colonnes ajoutées par `extend!`.

Dans l'historique, le résumé écrit d'un changement de droits reste tel quel : une ancienne ligne peut encore citer `groupes`.

<details>
<summary>PostgreSQL</summary>

Tout passe dans une transaction : en cas d'erreur, rien n'est modifié.

```sql
BEGIN;

-- Contrôle : arrêt si une table du projet a déjà l'une des nouvelles clés.
DO $$
DECLARE taken TEXT;
BEGIN
    SELECT string_agg(DISTINCT resource_key, ', ') INTO taken
    FROM (SELECT resource_key FROM eihwaz_groupes_droits
          UNION ALL SELECT resource_key FROM eihwaz_history) AS used
    WHERE resource_key IN ('groups', 'rights', 'users_groups');
    IF taken IS NOT NULL THEN
        RAISE EXCEPTION 'cle deja prise par une table du projet: %', taken;
    END IF;
END $$;

-- Tables et colonnes
ALTER TABLE eihwaz_groupes_droits
    DROP CONSTRAINT eihwaz_groupes_droits_group_never_framework;
ALTER TABLE eihwaz_users RENAME COLUMN is_dirigeant TO is_director;
ALTER TABLE eihwaz_groupes RENAME TO eihwaz_groups;
ALTER TABLE eihwaz_groups RENAME COLUMN nom TO name;
ALTER TABLE eihwaz_groups RENAME COLUMN responsable_id TO manager_id;
ALTER TABLE eihwaz_groups RENAME COLUMN repris_par TO taken_back_by;
ALTER TABLE eihwaz_groupes_droits RENAME TO eihwaz_rights;
ALTER TABLE eihwaz_rights RENAME COLUMN groupe_id TO group_id;
ALTER TABLE eihwaz_rights RENAME COLUMN colonne TO column_name;
ALTER TABLE eihwaz_users_groupes RENAME TO eihwaz_users_groups;
ALTER TABLE eihwaz_users_groups RENAME COLUMN groupe_id TO group_id;

-- Données : l'ancien et le nouveau nom, par table et par action de l'historique.
CREATE TEMPORARY TABLE runique_names (
    resource_key VARCHAR(255) NOT NULL,
    action VARCHAR(255) NOT NULL,
    old_name VARCHAR(255) NOT NULL,
    new_name VARCHAR(255) NOT NULL
) ON COMMIT DROP;
INSERT INTO runique_names VALUES
    ('users', '', 'is_dirigeant', 'is_director'),
    ('users', 'rank', 'rang', 'rank'),
    ('users', 'rights', 'droits', 'rights'),
    ('users', 'groups', 'groupes', 'groups'),
    ('groupes', '', 'nom', 'name'),
    ('groupes', '', 'responsable_id', 'manager_id'),
    ('groupes', '', 'repris_par', 'taken_back_by'),
    ('groupes', 'rights', 'droits', 'rights'),
    ('groupes', 'transfer', 'droits', 'rights'),
    ('groupes', 'transfer', 'responsable', 'manager'),
    ('droits', '', 'groupe_id', 'group_id'),
    ('droits', '', 'colonne', 'column_name'),
    ('users_groupes', '', 'groupe_id', 'group_id');
UPDATE eihwaz_rights AS r SET column_name = n.new_name
    FROM runique_names AS n
    WHERE n.action = '' AND n.resource_key = r.resource_key AND n.old_name = r.column_name;
UPDATE eihwaz_history AS h SET summary = (
        SELECT jsonb_object_agg(COALESCE(n.new_name, field.key), field.value)::TEXT
        FROM jsonb_each(h.summary::JSONB) AS field
        LEFT JOIN runique_names AS n
            ON n.resource_key = h.resource_key
            AND n.action IN ('', h.action)
            AND n.old_name = field.key)
    WHERE h.resource_key IN ('users', 'groupes', 'droits', 'users_groupes')
        AND h.summary <> '{}';
UPDATE eihwaz_history
    SET summary = REPLACE(REPLACE(summary, '"Lambda"', '"Member"'), '"Dirigeant"', '"Director"')
    WHERE resource_key = 'users' AND action = 'rank';
UPDATE eihwaz_rights SET resource_key = CASE resource_key
        WHEN 'groupes' THEN 'groups'
        WHEN 'droits' THEN 'rights'
        ELSE 'users_groups'
    END
    WHERE resource_key IN ('groupes', 'droits', 'users_groupes');
UPDATE eihwaz_history SET resource_key = CASE resource_key
        WHEN 'groupes' THEN 'groups'
        WHEN 'droits' THEN 'rights'
        ELSE 'users_groups'
    END
    WHERE resource_key IN ('groupes', 'droits', 'users_groupes');

-- Contraintes recréées avec les nouveaux noms
ALTER TABLE eihwaz_rights
    ADD CONSTRAINT eihwaz_rights_group_never_framework CHECK (
        group_id IS NULL
        OR resource_key NOT IN ('users', 'groups', 'rights', 'users_groups'));

-- Noms des contraintes, des index et des séquences, y compris les clés étrangères du projet vers les groupes
CREATE FUNCTION pg_temp.runique_new_name(old_name TEXT, of_runique BOOLEAN) RETURNS TEXT
LANGUAGE plpgsql AS $$
DECLARE new_name TEXT := old_name;
BEGIN
    new_name := REPLACE(new_name, 'eihwaz_users_groupes', 'eihwaz_users_groups');
    new_name := REPLACE(new_name, 'eihwaz_groupes_droits', 'eihwaz_rights');
    new_name := REPLACE(new_name, 'eihwaz_groupes', 'eihwaz_groups');
    IF of_runique THEN
        new_name := REPLACE(new_name, 'groupe_id', 'group_id');
        new_name := REPLACE(new_name, 'eihwaz_rights_groupe', 'eihwaz_rights_group');
        new_name := REPLACE(new_name, 'eihwaz_rights_colonne', 'eihwaz_rights_column_name');
        new_name := REPLACE(new_name, 'eihwaz_groups_nom', 'eihwaz_groups_name');
        new_name := REPLACE(new_name, 'responsable_id', 'manager_id');
        new_name := REPLACE(new_name, 'repris_par', 'taken_back_by');
        new_name := REPLACE(new_name, 'is_dirigeant', 'is_director');
    END IF;
    RETURN new_name;
END $$;
DO $$
DECLARE
    item RECORD;
    of_runique REGCLASS[] := ARRAY['eihwaz_users', 'eihwaz_groups', 'eihwaz_rights', 'eihwaz_users_groups'];
BEGIN
    FOR item IN
        SELECT conname AS old_name, conrelid::REGCLASS AS place,
            pg_temp.runique_new_name(conname, conrelid = ANY (of_runique)) AS new_name
        FROM pg_constraint
        WHERE connamespace = current_schema()::REGNAMESPACE AND conrelid <> 0
    LOOP
        IF item.new_name <> item.old_name THEN
            EXECUTE format('ALTER TABLE %s RENAME CONSTRAINT %I TO %I',
                item.place, item.old_name, item.new_name);
        END IF;
    END LOOP;
    FOR item IN
        SELECT c.relname AS old_name, c.relkind AS kind,
            pg_temp.runique_new_name(c.relname, d.refobjid = ANY (of_runique)) AS new_name
        FROM pg_class AS c
        JOIN pg_depend AS d
            ON d.classid = 'pg_class'::REGCLASS AND d.objid = c.oid
            AND d.refclassid = 'pg_class'::REGCLASS AND d.refobjsubid <> 0
            AND d.deptype IN ('a', 'i')
        WHERE c.relnamespace = current_schema()::REGNAMESPACE AND c.relkind IN ('i', 'S')
        GROUP BY c.relname, c.relkind, d.refobjid
    LOOP
        IF item.new_name <> item.old_name THEN
            EXECUTE format('ALTER %s %I RENAME TO %I',
                CASE item.kind WHEN 'S' THEN 'SEQUENCE' ELSE 'INDEX' END,
                item.old_name, item.new_name);
        END IF;
    END LOOP;
END $$;

COMMIT;
```

</details>

<details>
<summary>MySQL</summary>

MySQL n'annule pas un `ALTER TABLE` : en cas d'erreur à mi-parcours, repartez de la sauvegarde. À lancer avec le client `mysql`, qui lit `DELIMITER`. Le compte a besoin du droit `CREATE ROUTINE`.

```sql
DROP PROCEDURE IF EXISTS runique_check_keys;
DROP PROCEDURE IF EXISTS runique_rename_keys;
DELIMITER $$

-- Contrôle : arrêt si une table du projet a déjà l'une des nouvelles clés.
CREATE PROCEDURE runique_check_keys()
BEGIN
    DECLARE taken TEXT;
    DECLARE refusal VARCHAR(128);
    SELECT GROUP_CONCAT(DISTINCT resource_key SEPARATOR ', ') INTO taken
    FROM (SELECT resource_key FROM eihwaz_groupes_droits
          UNION ALL SELECT resource_key FROM eihwaz_history) AS used
    WHERE resource_key IN ('groups', 'rights', 'users_groups');
    IF taken IS NOT NULL THEN
        SET refusal = CONCAT('cle deja prise par une table du projet: ', taken);
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = refusal;
    END IF;
END $$

-- Noms des clés étrangères, y compris celles du projet vers les groupes
CREATE PROCEDURE runique_rename_keys()
BEGIN
    DECLARE finished BOOL DEFAULT FALSE;
    DECLARE next_statement TEXT;
    DECLARE statements CURSOR FOR SELECT content FROM runique_statements ORDER BY id;
    DECLARE CONTINUE HANDLER FOR NOT FOUND SET finished = TRUE;

    CREATE TEMPORARY TABLE runique_statements (
        id INT AUTO_INCREMENT PRIMARY KEY,
        content TEXT NOT NULL
    );
    INSERT INTO runique_statements (content)
        SELECT CONCAT(
            'ALTER TABLE `', place, '` DROP FOREIGN KEY `', old_name,
            '`, ADD CONSTRAINT `',
            IF(of_runique,
                REPLACE(REPLACE(REPLACE(new_name, 'groupe_id', 'group_id'),
                    'responsable_id', 'manager_id'), 'repris_par', 'taken_back_by'),
                new_name),
            '` FOREIGN KEY (', own_columns, ') REFERENCES `', target, '` (', target_columns,
            ') ON DELETE ', on_delete, ' ON UPDATE ', on_update)
        FROM (
            SELECT k.TABLE_NAME AS place, k.CONSTRAINT_NAME AS old_name,
                k.REFERENCED_TABLE_NAME AS target,
                k.TABLE_NAME IN ('eihwaz_groups', 'eihwaz_rights', 'eihwaz_users_groups') AS of_runique,
                REPLACE(REPLACE(REPLACE(k.CONSTRAINT_NAME,
                    'eihwaz_users_groupes', 'eihwaz_users_groups'),
                    'eihwaz_groupes_droits', 'eihwaz_rights'),
                    'eihwaz_groupes', 'eihwaz_groups') AS new_name,
                GROUP_CONCAT(CONCAT('`', k.COLUMN_NAME, '`') ORDER BY k.ORDINAL_POSITION) AS own_columns,
                GROUP_CONCAT(CONCAT('`', k.REFERENCED_COLUMN_NAME, '`') ORDER BY k.ORDINAL_POSITION) AS target_columns,
                r.DELETE_RULE AS on_delete, r.UPDATE_RULE AS on_update
            FROM information_schema.KEY_COLUMN_USAGE AS k
            JOIN information_schema.REFERENTIAL_CONSTRAINTS AS r
                ON r.CONSTRAINT_SCHEMA = k.CONSTRAINT_SCHEMA
                AND r.CONSTRAINT_NAME = k.CONSTRAINT_NAME AND r.TABLE_NAME = k.TABLE_NAME
            WHERE k.CONSTRAINT_SCHEMA = DATABASE()
                AND (k.CONSTRAINT_NAME LIKE '%eihwaz\_groupes%'
                    OR k.CONSTRAINT_NAME LIKE '%eihwaz\_users\_groupes%')
            GROUP BY k.TABLE_NAME, k.CONSTRAINT_NAME, k.REFERENCED_TABLE_NAME, r.DELETE_RULE, r.UPDATE_RULE
        ) AS foreign_keys;

    OPEN statements;
    run: LOOP
        FETCH statements INTO next_statement;
        IF finished THEN LEAVE run; END IF;
        SET @runique_statement = next_statement;
        PREPARE prepared FROM @runique_statement;
        EXECUTE prepared;
        DEALLOCATE PREPARE prepared;
    END LOOP;
    CLOSE statements;
    DROP TEMPORARY TABLE runique_statements;
END $$

DELIMITER ;

CALL runique_check_keys();
DROP PROCEDURE runique_check_keys;

-- Tables et colonnes
ALTER TABLE eihwaz_users DROP CHECK eihwaz_users_one_rank_at_most;
ALTER TABLE eihwaz_groupes_droits
    DROP CHECK eihwaz_groupes_droits_one_holder,
    DROP CHECK eihwaz_groupes_droits_group_never_framework,
    DROP CHECK eihwaz_groupes_droits_column_row_flags;
ALTER TABLE eihwaz_users RENAME COLUMN is_dirigeant TO is_director;
RENAME TABLE eihwaz_groupes TO eihwaz_groups,
    eihwaz_groupes_droits TO eihwaz_rights,
    eihwaz_users_groupes TO eihwaz_users_groups;
ALTER TABLE eihwaz_groups
    RENAME COLUMN nom TO name,
    RENAME COLUMN responsable_id TO manager_id,
    RENAME COLUMN repris_par TO taken_back_by,
    RENAME INDEX nom TO name;
ALTER TABLE eihwaz_rights
    RENAME COLUMN groupe_id TO group_id,
    RENAME COLUMN colonne TO column_name,
    RENAME INDEX uq_eihwaz_groupes_droits_groupe TO uq_eihwaz_rights_group,
    RENAME INDEX uq_eihwaz_groupes_droits_user TO uq_eihwaz_rights_user;
ALTER TABLE eihwaz_users_groups RENAME COLUMN groupe_id TO group_id;

CALL runique_rename_keys();
DROP PROCEDURE runique_rename_keys;

-- Données : l'ancien et le nouveau nom, par table et par action de l'historique.
CREATE TEMPORARY TABLE runique_names (
    resource_key VARCHAR(255) NOT NULL,
    action VARCHAR(255) NOT NULL,
    old_name VARCHAR(255) NOT NULL,
    new_name VARCHAR(255) NOT NULL
);
INSERT INTO runique_names VALUES
    ('users', '', 'is_dirigeant', 'is_director'),
    ('users', 'rank', 'rang', 'rank'),
    ('users', 'rights', 'droits', 'rights'),
    ('users', 'groups', 'groupes', 'groups'),
    ('groupes', '', 'nom', 'name'),
    ('groupes', '', 'responsable_id', 'manager_id'),
    ('groupes', '', 'repris_par', 'taken_back_by'),
    ('groupes', 'rights', 'droits', 'rights'),
    ('groupes', 'transfer', 'droits', 'rights'),
    ('groupes', 'transfer', 'responsable', 'manager'),
    ('droits', '', 'groupe_id', 'group_id'),
    ('droits', '', 'colonne', 'column_name'),
    ('users_groupes', '', 'groupe_id', 'group_id');
UPDATE eihwaz_rights AS r
    JOIN runique_names AS n
        ON n.action = '' AND n.resource_key = r.resource_key AND n.old_name = r.column_name
    SET r.column_name = n.new_name;
UPDATE eihwaz_history AS h SET h.summary = (
        SELECT JSON_OBJECTAGG(
            COALESCE(n.new_name, field.name),
            JSON_EXTRACT(h.summary, CONCAT('$.', JSON_QUOTE(field.name))))
        FROM JSON_TABLE(JSON_KEYS(h.summary), '$[*]'
            COLUMNS (name VARCHAR(255) PATH '$')) AS field
        LEFT JOIN runique_names AS n
            ON n.resource_key = h.resource_key
            AND n.action IN ('', h.action)
            AND n.old_name = field.name)
    WHERE h.resource_key IN ('users', 'groupes', 'droits', 'users_groupes')
        AND h.summary <> '{}';
UPDATE eihwaz_history
    SET summary = REPLACE(REPLACE(summary, '"Lambda"', '"Member"'), '"Dirigeant"', '"Director"')
    WHERE resource_key = 'users' AND action = 'rank';
UPDATE eihwaz_rights SET resource_key = CASE resource_key
        WHEN 'groupes' THEN 'groups'
        WHEN 'droits' THEN 'rights'
        ELSE 'users_groups'
    END
    WHERE resource_key IN ('groupes', 'droits', 'users_groupes');
UPDATE eihwaz_history SET resource_key = CASE resource_key
        WHEN 'groupes' THEN 'groups'
        WHEN 'droits' THEN 'rights'
        ELSE 'users_groups'
    END
    WHERE resource_key IN ('groupes', 'droits', 'users_groupes');
DROP TEMPORARY TABLE runique_names;

-- Contraintes recréées avec les nouveaux noms
ALTER TABLE eihwaz_users
    ADD CONSTRAINT eihwaz_users_one_rank_at_most CHECK (
        (CASE WHEN is_superuser THEN 1 ELSE 0 END)
      + (CASE WHEN is_director THEN 1 ELSE 0 END)
      + (CASE WHEN is_admin THEN 1 ELSE 0 END) <= 1);
ALTER TABLE eihwaz_rights
    ADD CONSTRAINT eihwaz_rights_one_holder CHECK (
        (group_id IS NULL AND user_id IS NOT NULL)
        OR (group_id IS NOT NULL AND user_id IS NULL)),
    ADD CONSTRAINT eihwaz_rights_group_never_framework CHECK (
        group_id IS NULL
        OR resource_key NOT IN ('users', 'groups', 'rights', 'users_groups')),
    ADD CONSTRAINT eihwaz_rights_column_row_flags CHECK (
        column_name = ''
        OR (NOT can_read_own AND NOT can_update_own AND NOT can_delete AND NOT can_delete_own));
```

</details>

<details>
<summary>SQLite</summary>

À lancer avec `sqlite3 -bail base.db < script.sql`. Sans `-bail`, `sqlite3` continue après une erreur et enregistre une conversion incomplète.

À adapter avant de lancer : le type de `user_id` dans `eihwaz_rights`, `integer` par défaut, devient `bigint` avec `big-pk` et `uuid_text` avec `pk-uuid`, comme `eihwaz_users.id`.

```sql
BEGIN IMMEDIATE;

-- Contrôle : arrêt si une table du projet a déjà l'une des nouvelles clés.
CREATE TEMPORARY TABLE runique_taken_keys (resource_key TEXT);
CREATE TEMPORARY TRIGGER runique_refuse_groups BEFORE INSERT ON runique_taken_keys
    WHEN NEW.resource_key = 'groups'
    BEGIN SELECT RAISE(ABORT, 'cle deja prise par une table du projet: groups'); END;
CREATE TEMPORARY TRIGGER runique_refuse_rights BEFORE INSERT ON runique_taken_keys
    WHEN NEW.resource_key = 'rights'
    BEGIN SELECT RAISE(ABORT, 'cle deja prise par une table du projet: rights'); END;
CREATE TEMPORARY TRIGGER runique_refuse_users_groups BEFORE INSERT ON runique_taken_keys
    WHEN NEW.resource_key = 'users_groups'
    BEGIN SELECT RAISE(ABORT, 'cle deja prise par une table du projet: users_groups'); END;
INSERT INTO runique_taken_keys
    SELECT resource_key FROM eihwaz_groupes_droits
    UNION ALL SELECT resource_key FROM eihwaz_history;
DROP TABLE runique_taken_keys;

-- Tables et colonnes
ALTER TABLE eihwaz_users RENAME COLUMN is_dirigeant TO is_director;
ALTER TABLE eihwaz_groupes RENAME TO eihwaz_groups;
ALTER TABLE eihwaz_groups RENAME COLUMN nom TO name;
ALTER TABLE eihwaz_groups RENAME COLUMN responsable_id TO manager_id;
ALTER TABLE eihwaz_groups RENAME COLUMN repris_par TO taken_back_by;
ALTER TABLE eihwaz_users_groupes RENAME TO eihwaz_users_groups;
ALTER TABLE eihwaz_users_groups RENAME COLUMN groupe_id TO group_id;

-- Données : l'ancien et le nouveau nom, par table et par action de l'historique.
CREATE TEMPORARY TABLE runique_names (
    resource_key TEXT NOT NULL,
    action TEXT NOT NULL,
    old_name TEXT NOT NULL,
    new_name TEXT NOT NULL
);
INSERT INTO runique_names VALUES
    ('users', '', 'is_dirigeant', 'is_director'),
    ('users', 'rank', 'rang', 'rank'),
    ('users', 'rights', 'droits', 'rights'),
    ('users', 'groups', 'groupes', 'groups'),
    ('groupes', '', 'nom', 'name'),
    ('groupes', '', 'responsable_id', 'manager_id'),
    ('groupes', '', 'repris_par', 'taken_back_by'),
    ('groupes', 'rights', 'droits', 'rights'),
    ('groupes', 'transfer', 'droits', 'rights'),
    ('groupes', 'transfer', 'responsable', 'manager'),
    ('droits', '', 'groupe_id', 'group_id'),
    ('droits', '', 'colonne', 'column_name'),
    ('users_groupes', '', 'groupe_id', 'group_id');

-- La table des droits est recopiée : SQLite ne modifie pas une contrainte CHECK.
CREATE TABLE eihwaz_rights (
    id integer NOT NULL PRIMARY KEY AUTOINCREMENT,
    group_id integer NULL,
    user_id integer NULL,
    resource_key varchar NOT NULL,
    column_name varchar NOT NULL DEFAULT '',
    can_create boolean NOT NULL DEFAULT FALSE,
    can_read boolean NOT NULL DEFAULT FALSE,
    can_read_own boolean NOT NULL DEFAULT FALSE,
    can_update boolean NOT NULL DEFAULT FALSE,
    can_update_own boolean NOT NULL DEFAULT FALSE,
    can_delete boolean NOT NULL DEFAULT FALSE,
    can_delete_own boolean NOT NULL DEFAULT FALSE,
    FOREIGN KEY (group_id)
        REFERENCES eihwaz_groups (id) ON DELETE CASCADE,
    FOREIGN KEY (user_id)
        REFERENCES eihwaz_users (id) ON DELETE CASCADE,
    CONSTRAINT eihwaz_rights_one_holder CHECK (
        (group_id IS NULL AND user_id IS NOT NULL)
        OR (group_id IS NOT NULL AND user_id IS NULL)),
    CONSTRAINT eihwaz_rights_group_never_framework CHECK (
        group_id IS NULL
        OR resource_key NOT IN ('users', 'groups', 'rights', 'users_groups')),
    CONSTRAINT eihwaz_rights_column_row_flags CHECK (
        column_name = ''
        OR (NOT can_read_own AND NOT can_update_own AND NOT can_delete AND NOT can_delete_own))
);
INSERT INTO eihwaz_rights (
        id, group_id, user_id, resource_key, column_name, can_create, can_read,
        can_read_own, can_update, can_update_own, can_delete, can_delete_own)
    SELECT d.id, d.groupe_id, d.user_id,
        CASE d.resource_key
            WHEN 'groupes' THEN 'groups'
            WHEN 'droits' THEN 'rights'
            WHEN 'users_groupes' THEN 'users_groups'
            ELSE d.resource_key
        END,
        COALESCE(n.new_name, d.colonne), d.can_create, d.can_read,
        d.can_read_own, d.can_update, d.can_update_own, d.can_delete, d.can_delete_own
    FROM eihwaz_groupes_droits AS d
    LEFT JOIN runique_names AS n
        ON n.action = '' AND n.resource_key = d.resource_key AND n.old_name = d.colonne;
DROP TABLE eihwaz_groupes_droits;
CREATE UNIQUE INDEX uq_eihwaz_rights_group
    ON eihwaz_rights (group_id, resource_key, column_name);
CREATE UNIQUE INDEX uq_eihwaz_rights_user
    ON eihwaz_rights (user_id, resource_key, column_name);

-- Historique
UPDATE eihwaz_history SET summary = (
        SELECT json_group_object(COALESCE(n.new_name, field.key), json(field.value))
        FROM json_each(eihwaz_history.summary) AS field
        LEFT JOIN runique_names AS n
            ON n.resource_key = eihwaz_history.resource_key
            AND n.action IN ('', eihwaz_history.action)
            AND n.old_name = field.key)
    WHERE resource_key IN ('users', 'groupes', 'droits', 'users_groupes')
        AND summary <> '{}';
UPDATE eihwaz_history
    SET summary = REPLACE(REPLACE(summary, '"Lambda"', '"Member"'), '"Dirigeant"', '"Director"')
    WHERE resource_key = 'users' AND action = 'rank';
UPDATE eihwaz_history SET resource_key = CASE resource_key
        WHEN 'groupes' THEN 'groups'
        WHEN 'droits' THEN 'rights'
        ELSE 'users_groups'
    END
    WHERE resource_key IN ('groupes', 'droits', 'users_groupes');
DROP TABLE runique_names;

COMMIT;
```

</details>

---

## Fichiers du projet

Dans `src/entities/` et `migration/src/`, remplacez le nom des trois tables : `eihwaz_users_groupes` et `eihwaz_groupes_droits` d'abord, puis `eihwaz_groupes`. Remplacez aussi leurs colonnes là où votre code les cite. Une colonne `nom` ou `groupe_id` de vos propres tables ne change pas. Sont concernés :

- les modèles avec une relation vers les groupes et les blocs `extend! { table: "eihwaz_groupes", … }` ;
- le contenu des migrations et des snapshots, noms des clés étrangères compris (`…_eihwaz_groupes_fkey` devient `…_eihwaz_groups_fkey`) : le script les renomme aussi dans la base ;
- le fichier `migration/src/snapshots/runique/eihwaz_groupes.rs`, s'il existe : il prend le nom de sa table, `eihwaz_groups.rs`.

Ne renommez ni les fichiers de migration ni leurs modules dans `migration/src/lib.rs`, même s'ils contiennent `eihwaz_groupes` : la base garde leur nom.

---

## Code et templates

Le compilateur signale les noms Rust :

| 4.0 | 4.1 |
|---|---|
| `Rang::{Lambda, Dirigeant}` | `Rank::{Member, Director}` |
| `Groupe` | `Group` |
| `CurrentUser::{rang, groupes, droits}` | `CurrentUser::{rank, groups, rights}` |
| `Permission::colonnes`, `ColumnRight::colonne` | `Permission::columns`, `ColumnRight::column_name` |
| `user::Column::IsDirigeant`, champ `is_dirigeant` | `user::Column::IsDirector`, champ `is_director` |

Rien ne signale les suivants, à chercher dans les templates, le SQL écrit à la main et le JavaScript :

- `user.rang`, `user.groupes` et `user.droits` dans un template deviennent `user.rank`, `user.groups` et `user.rights` ;
- la valeur `"Lambda"` devient `"Member"`, `"Dirigeant"` devient `"Director"`. Un test comme `{% if user.rang != "Lambda" %}` est à réécrire ;
- les adresses `/groupes/…` de l'admin deviennent `/groups/…` ;
- la clé `"groupes"` passée à `AdminConfig::resource_order` devient `"groups"`, sinon les groupes perdent leur place dans l'ordre choisi ;
- quatre clés de traduction changent, à reprendre dans `locales/` si votre projet les remplace :

| 4.0 | 4.1 |
|---|---|
| `admin.rank.lambda`, `admin.rank.dirigeant` | `admin.rank.label.member`, `admin.rank.label.director` |
| `admin.list.responsable_pending` | `admin.list.label.manager_pending` |
| `admin.access.still_responsable` | `admin.access.error.still_manager` |
