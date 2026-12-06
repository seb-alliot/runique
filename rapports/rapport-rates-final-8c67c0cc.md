# Mutants ratés de runique : rapport final analysé (392)

<contexte>
Passe cargo-mutants sur la crate `runique` (pas `runique_cli` ni `derive_form`), features de
`.cargo/mutants.toml` : `all-databases`, `test-utils`, `admin`, plus deux passes `big-pk` et
`pk-uuid` sur les fichiers qui en dépendent. Tests lancés sur SQLite, Postgres et MySQL (Docker).
Sources figées le 02/12/2026 12:57 ; commit 8c67c0cc add test after a few pass cargo-mutant + corrections locales des tests pour Windows (reprises depuis dans d386ebb3).
Un mutant **raté** est une modification du code que toute la suite de tests laisse passer : un
comportement que rien ne vérifie. Un mutant en **délai** a fait dépasser le temps limite aux tests,
le plus souvent une boucle qui ne se termine plus.
Chaque bloc `<mutant>` contient désormais une section `<analyse>` (catégorie, pourquoi, à faire),
produite par lecture du code et des tests, sans exécution : c'est un point de départ, à confirmer
avec `rejouer`. Les tests de `runique/tests` et `runique/src` sur main (e3abb7f5) diffèrent peu de
8c67c0cc : seuls `db/config.rs`, `forms/fields/binary.rs`, `forms/fields/file.rs` et
`forms/prisme/multipart.rs` ont changé dans `runique/src`.
Passe faite sous Windows : le code `#[cfg(unix)]` n'y est pas compilé, d'où quelques ratés
propres à Windows (signalés dans leur analyse).
</contexte>

<tache>
Pour chaque bloc `<mutant>` ci-dessous, faire en sorte que la mutation soit attrapée, ou justifier
qu'elle ne peut pas l'être.
</tache>

<methode>
1. Retrouver le code par le nom de fonction et le texte de la mutation : les numéros de ligne sont
   ceux des sources figées et ont pu bouger. Si le code a disparu ou changé au point que la mutation
   n'existe plus, le noter et passer au suivant.
2. Lire les tests existants de cette fonction (`runique/tests/<module>/` et les modules
   `#[cfg(test)]` du fichier) pour comprendre pourquoi aucun ne voit la différence.
3. Si le comportement muté est observable : écrire un test qui échoue avec le diff appliqué et
   passe sans. Il doit vérifier le comportement attendu, pas la forme du code.
4. Si la mutation ne change rien d'observable (mutant équivalent) : l'ajouter à `exclude_re` dans
   `.cargo/mutants.toml`, précédée d'une ligne de commentaire qui dit pourquoi, comme les entrées
   déjà présentes. En cas de doute, préférer un test.
5. Si le mutant révèle un vrai bug (le code muté paraît aussi juste que l'original, ou plus), ne
   pas le masquer par un test : le signaler.
6. Vérifier avec la commande `rejouer` du bloc, depuis la racine du dépôt : le verdict attendu est
   `caught`. Elle demande `docker compose up -d --wait` et `runique/.env.test`.
</methode>

<conventions>
- Tests d'intégration dans `runique/tests/<module>/`, fichiers préfixés `test_`, déclarés dans le
  `mod.rs` du dossier ; helpers dans `runique/tests/helpers/` (server, request, assert, db).
- `#[test]` pour le synchrone, `#[tokio::test]` pour l'asynchrone ; `#[serial]` pour ce qui
  touche une variable d'environnement ou un état global.
- Commentaires de code en anglais, comme le reste du dépôt.
- Ne pas modifier le code de production pour tuer un mutant, sauf bug avéré (étape 5).
</conventions>

<sortie>
À la fin, un tableau : id, décision (test écrit / exclu / bug / disparu), fichier du test ou motif,
verdict de `rejouer`. Regrouper les tests par fichier testé plutôt qu'un fichier par mutant.
</sortie>

## Bilan par catégorie

| catégorie | nombre | sens |
|---|---|---|
| test manquant | 223 | comportement observable non vérifié : écrire le test indiqué |
| équivalent | 64 | aucun effet observable : `exclude_re` proposé (à relire, certains visent une colonne) |
| journal/message | 65 | seul un log ou un texte change : test facultatif |
| code de test | 38 | mutation dans du code de test : exclure (ex. `tests::`) ou ignorer |
| délai attendu | 2 | boucle infinie ou coût exponentiel : déjà attrapé de fait |
| bug | 0 | code muté aussi juste ou plus : à signaler |
| total | 392 | |

| module | test manquant | équivalent | journal/message | code de test | délai attendu | bug |
|---|---|---|---|---|---|---|
| admin | 77 | 6 | 10 | 8 | 0 | 0 |
| app | 11 | 7 | 22 | 0 | 0 | 0 |
| auth | 28 | 9 | 0 | 8 | 0 | 0 |
| autres | 1 | 0 | 0 | 0 | 0 | 0 |
| config | 0 | 0 | 2 | 0 | 0 | 0 |
| db | 1 | 9 | 3 | 0 | 0 | 0 |
| forms | 63 | 17 | 5 | 7 | 1 | 0 |
| http | 0 | 1 | 1 | 1 | 0 | 0 |
| log | 12 | 0 | 2 | 0 | 0 | 0 |
| middleware | 19 | 9 | 12 | 0 | 0 | 0 |
| pk-big | 1 | 1 | 0 | 7 | 0 | 0 |
| pk-uuid | 1 | 0 | 0 | 7 | 0 | 0 |
| runique_test | 4 | 0 | 0 | 0 | 0 | 0 |
| security | 4 | 1 | 0 | 0 | 1 | 0 |
| templates | 1 | 4 | 8 | 0 | 0 | 0 |

## À traiter en priorité

Aucun bug avéré dans le code de production. Les manques ci-dessous touchent la sécurité ou des
garanties documentées ; les traiter avant le reste.

Sécurité, droits et sessions :
1. **Rang de l'acteur** (M145, M146, M149) : aucun test ne met un acteur face à un compte de rang égal
   ou supérieur. Muté, un admin réécrit la grille d'un autre admin ou gère les groupes d'un admin,
   d'un dirigeant ou du superuser.
2. **`covered`** (M152-M170) : aucun test unitaire, alors que c'est la seule barrière contre un admin
   qui donne à son groupe des droits qu'il n'a pas (`sent_grid` accepte toute case connue). Une
   dizaine de ces mutants sont des escalades. Voir aussi `keeps_group_floor` (M148) et
   `still_granted` (M186, ligne qui change de propriétaire entre autorisation et écriture).
3. **`within_holder`** (M089-M101) : ce qu'un admin délégué peut donner n'est vérifié que par
   sous-chaîne (`update` passe grâce à `update_own`). Un test unitaire dans `permission/rights.rs`
   tue les 13.
4. **Session d'un autre utilisateur** (M345) : `load` accepte une session en mémoire dont la ligne en
   base appartient à un autre `user_id`. Test : `UPDATE eihwaz_sessions SET user_id = 7`, puis
   `load` doit rendre `None`.
5. **`client_ip` du rate limit** (M324) : jamais testé (ni `ConnectInfo` ni `ClientIp`) ; muté, tous
   les clients partagent un seul quota, donc déni de service sur le login.
6. **Plafond de coût Argon2** (M374, M376, M377) : le test existant ne prouve rien, le hash forgé
   (`m=4194304`) échoue parce qu'il ne correspond plus, pas à cause de la garde. Il faut un vrai hash
   valide aux paramètres excessifs (t=9 ou p=5, m petit). Le test scrypt a le même défaut.
7. **`Forms::is_save_allowed`** (M216-M218) : rien ne vérifie que `save`/`delete` refusent d'écrire si
   `is_valid()` n'a pas réussi, si une erreur a été ajoutée après, ou si le honeypot est rempli.
8. **Chemins d'upload** (M236, M238, M239, M241) : `checked_upload_relative` et
   `ensure_safe_upload_dir` sans test direct.

Fonctionnel :
- Rétrogradation vers `lambda` jamais testée avec succès (M072, M074-M079) ; cases non cochées de la
  grille de droits (M080-M087).
- `check_slots` (M140) : collisions de slots non testées ; le 11e middleware personnalisé tombe sur le
  slot d'OpenRedirect ; commentaire « 6+ … 25 » périmé.
- Sauvegarde des sessions en base dans `save` et éviction mémoire après déconnexion (M326, M328-M333).
- Compression (M348-M352) sans test ; pool SQLite (M190) testé dans `runique_cli` mais pas dans `runique`.
- Conversions de colonne (`to_value`, `column_value`, `accepts`) pour Choice, Radio, Date, Time,
  DateTime, Duration, File, Binary, Enum et entiers non signés.

À trancher par l'utilisateur (comportement ou doc) :
- **M379** : avec `allow_empty: true`, `PasswordService::hash` ne hache jamais un mot de passe vide
  (Argon2, bcrypt, scrypt), contrairement à sa doc.
- **M243** : la mutation de `discard_binary_value` effacerait une valeur binaire déjà stockée, à
  l'inverse de la doc de `discard_staged_uploads` : ajouter le test qui le garantit.
- `MiddlewareConfig::api()` et `production()` sont identiques à `default()` : voulu ?
- `all_ready` / `admin_is_ready` (M112-M117) : branche `NOT_READY` morte car `validate()` refuse avant ;
  supprimer plutôt qu'exclure. Idem `impl Drop for Request`.

Hygiène de la suite :
- **Test inopérant** : le test `_fkey` de `runique/tests/forms/test_form_guarantees.rs` passe un
  `DbErr::Custom` qui n'est plus classé ; il ne vérifie plus rien (M204).
- **Test instable** : `runique/tests/middleware/test_cleaning_store.rs`
  `test_spawn_cleanup_actually_purges_expired_sessions` (sleep fixe de 80 ms après un cleanup à 20 ms)
  échoue sous charge ; remplacer par une attente active jusqu'à une échéance (ex. 5 s). Il ne fausse
  aucun verdict de ce rapport.
- **Code de test muté** (38) : ajouter `'tests::'` à `exclude_re` ; passer `load_user_rights_tests` en
  `#[cfg(test)]` pour que cargo-mutants le reconnaisse.
- **Exclusions par colonne** (M014, M016, M018, M237, M242) : les regex proposées incluent une colonne
  ou une ligne calculée sur 8c67c0cc ; vérifier avant d'ajouter, sinon elles masqueraient des
  voisins testables. M018 est incertain : confirmer avec `rejouer`.
- **Ratés propres à Windows** : M273, M278-M283 portent sur du `#[cfg(unix)]` de
  `forms/prisme/multipart.rs`. Sous Linux, les tests existants tueraient M273, M280, M281, M283 ;
  M282 est réellement équivalent (2 ^ 4 = 2 | 4) ; M278-M279 demandent un test avec dossier de
  staging déjà verrouillé.
- **Code hors compilation de la passe** : M144/M353 (code `pk-uuid`) et M183 (variante sans moteur de
  base) ne sont pas compilés dans leur passe ; ne pas exclure globalement.
- `nextest` : -44 % de temps de test, mais 23 échecs (tests Postgres/MySQL `#[serial]` sur base
  partagée, un processus par test). Utilisable seulement avec des `test-groups` dans
  `.config/nextest.toml` (un groupe `max-threads = 1` par base partagée).

## Identifiants par catégorie

- **test manquant** (223) : M001, M002, M003, M004, M010, M011, M012, M015, M017, M019, M020, M021, M022, M023, M024, M025, M026, M027, M028, M029, M030, M031, M032, M033, M035, M036, M037, M039, M048, M049, M050, M051, M052, M053, M054, M055, M056, M057, M058, M059, M064, M065, M066, M067, M068, M069, M070, M071, M072, M073, M074, M075, M076, M077, M078, M079, M080, M081, M082, M083, M084, M085, M086, M087, M089, M090, M091, M092, M093, M094, M095, M096, M097, M098, M099, M100, M101, M104, M105, M106, M111, M118, M119, M130, M131, M137, M138, M140, M145, M146, M148, M149, M152, M153, M154, M155, M156, M157, M158, M159, M160, M161, M162, M163, M164, M165, M166, M167, M168, M169, M170, M172, M174, M184, M185, M186, M187, M190, M204, M211, M212, M213, M214, M215, M216, M217, M218, M219, M220, M221, M222, M223, M224, M225, M226, M227, M229, M230, M231, M232, M233, M234, M236, M238, M239, M241, M243, M244, M245, M246, M249, M250, M251, M252, M253, M254, M255, M256, M259, M260, M261, M262, M263, M264, M265, M266, M267, M268, M269, M270, M275, M276, M277, M278, M279, M284, M285, M286, M290, M291, M294, M299, M300, M302, M304, M305, M306, M307, M308, M309, M310, M311, M312, M316, M318, M319, M320, M323, M324, M326, M328, M329, M330, M331, M332, M333, M345, M348, M349, M350, M351, M352, M354, M362, M370, M371, M372, M373, M374, M376, M377, M379, M380
- **équivalent** (64) : M005, M013, M014, M016, M018, M088, M112, M113, M114, M115, M116, M117, M139, M142, M143, M144, M150, M151, M171, M173, M182, M183, M194, M195, M196, M197, M198, M199, M200, M201, M202, M228, M237, M242, M247, M258, M271, M273, M274, M280, M281, M282, M283, M287, M288, M289, M293, M295, M296, M313, M314, M315, M322, M334, M336, M344, M346, M347, M353, M375, M389, M390, M391, M392
- **journal/message** (65) : M006, M007, M008, M009, M034, M038, M060, M061, M062, M063, M102, M103, M107, M108, M109, M110, M120, M121, M122, M123, M124, M125, M126, M127, M128, M129, M132, M133, M134, M135, M136, M141, M188, M189, M191, M192, M193, M235, M240, M248, M257, M272, M297, M301, M303, M317, M321, M325, M327, M335, M337, M338, M339, M340, M341, M342, M343, M381, M382, M383, M384, M385, M386, M387, M388
- **code de test** (38) : M040, M041, M042, M043, M044, M045, M046, M047, M147, M175, M176, M177, M178, M179, M180, M181, M203, M205, M206, M207, M208, M209, M210, M298, M355, M356, M357, M358, M359, M360, M361, M363, M364, M365, M366, M367, M368, M369
- **délai attendu** (2) : M292, M378

## Index

| id | module | fichier | fonction | verdict | catégorie |
|---|---|---|---|---|---|
| M001 | admin | `runique/src/admin/builder/form.rs` | `FormConfig<E>::label_of` | raté | test manquant |
| M002 | admin | `runique/src/admin/builder/form.rs` | `FormConfig<E>::label_of` | raté | test manquant |
| M003 | admin | `runique/src/admin/builder/form.rs` | `FormConfig<E>::label_of` | raté | test manquant |
| M004 | admin | `runique/src/admin/builder/form.rs` | `FormConfig<E>::label_of` | raté | test manquant |
| M005 | admin | `runique/src/admin/builder/list.rs` | `ListConfig<E>::readable_only` | raté | équivalent |
| M006 | admin | `runique/src/admin/builder/list.rs` | `ListConfig<E>::options_without_effect` | raté | journal/message |
| M007 | admin | `runique/src/admin/builder/list.rs` | `ListConfig<E>::options_without_effect` | raté | journal/message |
| M008 | admin | `runique/src/admin/builder/list.rs` | `ListConfig<E>::options_without_effect` | raté | journal/message |
| M009 | admin | `runique/src/admin/builder/list.rs` | `ListConfig<E>::options_without_effect` | raté | journal/message |
| M010 | admin | `runique/src/admin/builder/model_admin.rs` | `ModelAdmin<E, F>::validate` | raté | test manquant |
| M011 | admin | `runique/src/admin/builder/model_admin.rs` | `ModelAdmin<E, F>::validate` | raté | test manquant |
| M012 | admin | `runique/src/admin/builder/model_admin.rs` | `ModelAdmin<E, F>::validate` | raté | test manquant |
| M013 | admin | `runique/src/admin/builder/model_admin.rs` | `ModelAdmin<E, F>::fetch_list` | raté | équivalent |
| M014 | admin | `runique/src/admin/builder/model_admin.rs` | `ModelAdmin<E, F>::fetch_list` | raté | équivalent |
| M015 | admin | `runique/src/admin/builder/model_admin.rs` | `ModelAdmin<E, F>::fetch_list` | raté | test manquant |
| M016 | admin | `runique/src/admin/builder/model_admin.rs` | `ModelAdmin<E, F>::fetch_list` | raté | équivalent |
| M017 | admin | `runique/src/admin/builder/model_admin.rs` | `ModelAdmin<E, F>::shape` | raté | test manquant |
| M018 | admin | `runique/src/admin/builder/model_admin.rs` | `ModelAdmin<E, F>::shape` | raté | équivalent |
| M019 | admin | `runique/src/admin/builder/model_admin.rs` | `ModelAdmin<E, F>::shape` | raté | test manquant |
| M020 | admin | `runique/src/admin/builder/registered.rs` | `<impl RegisteredModel for ModelAdmin<E, F>>::visible_to` | raté | test manquant |
| M021 | admin | `runique/src/admin/builder/registered.rs` | `<impl RegisteredModel for ModelAdmin<E, F>>::visible_to` | raté | test manquant |
| M022 | admin | `runique/src/admin/builder/registered.rs` | `<impl RegisteredModel for ModelAdmin<E, F>>::visible_to` | raté | test manquant |
| M023 | admin | `runique/src/admin/builder/registered.rs` | `<impl RegisteredModel for ModelAdmin<E, F>>::visible_to` | raté | test manquant |
| M024 | admin | `runique/src/admin/builder/registered.rs` | `<impl RegisteredModel for ModelAdmin<E, F>>::visible_to` | raté | test manquant |
| M025 | admin | `runique/src/admin/builder/registered.rs` | `<impl RegisteredModel for ModelAdmin<E, F>>::keeps_account_rules` | raté | test manquant |
| M026 | admin | `runique/src/admin/builder/registered.rs` | `<impl RegisteredModel for ModelAdmin<E, F>>::keeps_account_rules` | raté | test manquant |
| M027 | admin | `runique/src/admin/builder/registered.rs` | `<impl RegisteredModel for ModelAdmin<E, F>>::keeps_account_rules` | raté | test manquant |
| M028 | admin | `runique/src/admin/builder/registered.rs` | `<impl RegisteredModel for ModelAdmin<E, F>>::keeps_account_rules` | raté | test manquant |
| M029 | admin | `runique/src/admin/builder/registered.rs` | `<impl RegisteredModel for ModelAdmin<E, F>>::detail_order` | raté | test manquant |
| M030 | admin | `runique/src/admin/builder/registered.rs` | `<impl RegisteredModel for ModelAdmin<E, F>>::detail_order` | raté | test manquant |
| M031 | admin | `runique/src/admin/builder/registered.rs` | `<impl RegisteredModel for ModelAdmin<E, F>>::detail_order` | raté | test manquant |
| M032 | admin | `runique/src/admin/builder/registered.rs` | `<impl RegisteredModel for ModelAdmin<E, F>>::bulk` | raté | test manquant |
| M033 | admin | `runique/src/admin/builder/registered.rs` | `<impl RegisteredModel for ModelAdmin<E, F>>::bulk` | raté | test manquant |
| M034 | admin | `runique/src/admin/builder/registered.rs` | `log_crud` | raté | journal/message |
| M035 | admin | `runique/src/admin/builder/registered.rs` | `<impl RegisteredModel for ModelAdmin<E, F>>::edit` | raté | test manquant |
| M036 | admin | `runique/src/admin/builder/site.rs` | `default_accounts` | raté | test manquant |
| M037 | admin | `runique/src/admin/builder/site.rs` | `default_accounts` | raté | test manquant |
| M038 | admin | `runique/src/admin/builder/site.rs` | `AdminSite::project_models` | raté | journal/message |
| M039 | admin | `runique/src/admin/middleware/access.rs` | `account_not_read` | raté | test manquant |
| M040 | admin | `runique/src/admin/middleware/access.rs` | `admin_access_constraint_tests::who` | raté | code de test |
| M041 | admin | `runique/src/admin/middleware/access.rs` | `admin_access_constraint_tests::who` | raté | code de test |
| M042 | admin | `runique/src/admin/middleware/access.rs` | `admin_access_constraint_tests::named` | raté | code de test |
| M043 | admin | `runique/src/admin/middleware/access.rs` | `admin_access_constraint_tests::named` | raté | code de test |
| M044 | admin | `runique/src/admin/middleware/access.rs` | `declared_route_constraint_tests::engine` | raté | code de test |
| M045 | admin | `runique/src/admin/middleware/access.rs` | `declared_route_constraint_tests::who` | raté | code de test |
| M046 | admin | `runique/src/admin/middleware/access.rs` | `declared_route_constraint_tests::who` | raté | code de test |
| M047 | admin | `runique/src/admin/middleware/access.rs` | `declared_route_constraint_tests::who` | raté | code de test |
| M048 | admin | `runique/src/admin/router/history.rs` | `history_view` | raté | test manquant |
| M049 | admin | `runique/src/admin/router/path/mod.rs` | `AdminPaths::groups_of` | raté | test manquant |
| M050 | admin | `runique/src/admin/router/routes.rs` | `admin_dashboard_redirect` | raté | test manquant |
| M051 | admin | `runique/src/admin/router/routes.rs` | `admin_login_get` | raté | test manquant |
| M052 | admin | `runique/src/admin/router/routes.rs` | `admin_toggle_template` | raté | test manquant |
| M053 | admin | `runique/src/admin/template/assemble.rs` | `missing_pages` | raté | test manquant |
| M054 | admin | `runique/src/admin/template/assemble.rs` | `runique_page` | raté | test manquant |
| M055 | admin | `runique/src/admin/template/assemble.rs` | `closest::distance` | raté | test manquant |
| M056 | admin | `runique/src/admin/template/block.rs` | `GlobalBlock::runique_stylesheet` | raté | test manquant |
| M057 | admin | `runique/src/admin/template/block.rs` | `GlobalBlock::runique_stylesheet` | raté | test manquant |
| M058 | admin | `runique/src/admin/template/block.rs` | `GlobalBlock::runique_stylesheet` | raté | test manquant |
| M059 | admin | `runique/src/admin/template/block.rs` | `GlobalBlock::runique_stylesheet` | raté | test manquant |
| M060 | admin | `runique/src/admin/template/stylesheet.rs` | `PageSheets::build` | raté | journal/message |
| M061 | admin | `runique/src/admin/router/account/reset_password.rs` | `AccountLink::subject` | raté | journal/message |
| M062 | admin | `runique/src/admin/router/account/reset_password.rs` | `AccountLink::subject` | raté | journal/message |
| M063 | admin | `runique/src/admin/router/crud/list.rs` | `log_page` | raté | journal/message |
| M064 | admin | `runique/src/admin/router/crud/list.rs` | `ListNavigation::of` | raté | test manquant |
| M065 | admin | `runique/src/admin/router/crud/list.rs` | `ListNavigation::of` | raté | test manquant |
| M066 | admin | `runique/src/admin/router/crud/list.rs` | `ListNavigation::of` | raté | test manquant |
| M067 | admin | `runique/src/admin/router/crud/list.rs` | `ListNavigation::of` | raté | test manquant |
| M068 | admin | `runique/src/admin/router/crud/list.rs` | `ListNavigation::of` | raté | test manquant |
| M069 | admin | `runique/src/admin/router/crud/list.rs` | `ListNavigation::of` | raté | test manquant |
| M070 | admin | `runique/src/admin/router/crud/list.rs` | `ListNavigation::of` | raté | test manquant |
| M071 | admin | `runique/src/admin/router/crud/list.rs` | `list_entries` | raté | test manquant |
| M072 | admin | `runique/src/admin/router/permission/rank.rs` | `parse_rank` | raté | test manquant |
| M073 | admin | `runique/src/admin/router/crud/list.rs` | `list_context` | raté | test manquant |
| M074 | admin | `runique/src/admin/router/permission/rank.rs` | `rank_choices` | raté | test manquant |
| M075 | admin | `runique/src/admin/router/permission/rank.rs` | `rank_choices` | raté | test manquant |
| M076 | admin | `runique/src/admin/router/permission/rank.rs` | `rank_choices` | raté | test manquant |
| M077 | admin | `runique/src/admin/router/permission/rank.rs` | `rank_choices` | raté | test manquant |
| M078 | admin | `runique/src/admin/router/permission/rank.rs` | `rank_choices` | raté | test manquant |
| M079 | admin | `runique/src/admin/router/permission/rank.rs` | `rank_choices` | raté | test manquant |
| M080 | admin | `runique/src/admin/router/permission/rights.rs` | `table_flag` | raté | test manquant |
| M081 | admin | `runique/src/admin/router/permission/rights.rs` | `table_flag` | raté | test manquant |
| M082 | admin | `runique/src/admin/router/permission/rights.rs` | `table_flag` | raté | test manquant |
| M083 | admin | `runique/src/admin/router/permission/rights.rs` | `table_flag` | raté | test manquant |
| M084 | admin | `runique/src/admin/router/permission/rights.rs` | `table_flag` | raté | test manquant |
| M085 | admin | `runique/src/admin/router/permission/rights.rs` | `table_flag` | raté | test manquant |
| M086 | admin | `runique/src/admin/router/permission/rights.rs` | `grid` | raté | test manquant |
| M087 | admin | `runique/src/admin/router/permission/rights.rs` | `grid` | raté | test manquant |
| M088 | admin | `runique/src/admin/router/permission/rights.rs` | `sent_grid` | raté | équivalent |
| M089 | admin | `runique/src/admin/router/permission/rights.rs` | `within_holder` | raté | test manquant |
| M090 | admin | `runique/src/admin/router/permission/rights.rs` | `within_holder` | raté | test manquant |
| M091 | admin | `runique/src/admin/router/permission/rights.rs` | `within_holder` | raté | test manquant |
| M092 | admin | `runique/src/admin/router/permission/rights.rs` | `within_holder` | raté | test manquant |
| M093 | admin | `runique/src/admin/router/permission/rights.rs` | `within_holder` | raté | test manquant |
| M094 | admin | `runique/src/admin/router/permission/rights.rs` | `within_holder` | raté | test manquant |
| M095 | admin | `runique/src/admin/router/permission/rights.rs` | `within_holder` | raté | test manquant |
| M096 | admin | `runique/src/admin/router/permission/rights.rs` | `within_holder` | raté | test manquant |
| M097 | admin | `runique/src/admin/router/permission/rights.rs` | `within_holder` | raté | test manquant |
| M098 | admin | `runique/src/admin/router/permission/rights.rs` | `within_holder` | raté | test manquant |
| M099 | admin | `runique/src/admin/router/permission/rights.rs` | `within_holder` | raté | test manquant |
| M100 | admin | `runique/src/admin/router/permission/rights.rs` | `within_holder` | raté | test manquant |
| M101 | admin | `runique/src/admin/router/permission/rights.rs` | `within_holder` | raté | test manquant |
| M102 | app | `runique/src/app/runique_app.rs` | `connected_db_message` | raté | journal/message |
| M103 | app | `runique/src/app/runique_app.rs` | `connected_db_message` | raté | journal/message |
| M104 | app | `runique/src/app/runique_app.rs` | `shutdown_signal` | raté | test manquant |
| M105 | app | `runique/src/app/runique_app.rs` | `RuniqueApp::run` | raté | test manquant |
| M106 | app | `runique/src/app/runique_app.rs` | `RuniqueApp::run_http` | raté | test manquant |
| M107 | app | `runique/src/app/builder/build.rs` | `warn_hsts_preload` | raté | journal/message |
| M108 | app | `runique/src/app/builder/build.rs` | `warn_debug_in_prod` | raté | journal/message |
| M109 | app | `runique/src/app/builder/build.rs` | `warn_debug_in_prod` | raté | journal/message |
| M110 | app | `runique/src/app/builder/build.rs` | `warn_debug_in_prod` | raté | journal/message |
| M111 | app | `runique/src/app/builder/build.rs` | `middleware_features` | raté | test manquant |
| M112 | app | `runique/src/app/builder/checks.rs` | `RuniqueAppBuilder<P>::admin_is_ready` | raté | équivalent |
| M113 | app | `runique/src/app/builder/checks.rs` | `RuniqueAppBuilder<P>::admin_is_ready` | raté | équivalent |
| M114 | app | `runique/src/app/builder/checks.rs` | `RuniqueAppBuilder<P>::all_ready` | raté | équivalent |
| M115 | app | `runique/src/app/builder/checks.rs` | `RuniqueAppBuilder<P>::all_ready` | raté | équivalent |
| M116 | app | `runique/src/app/builder/checks.rs` | `RuniqueAppBuilder<P>::all_ready` | raté | équivalent |
| M117 | app | `runique/src/app/builder/checks.rs` | `RuniqueAppBuilder<P>::all_ready` | raté | équivalent |
| M118 | app | `runique/src/app/builder/routes.rs` | `welcome_page` | raté | test manquant |
| M119 | app | `runique/src/app/builder/routes.rs` | `admin_reset_page` | raté | test manquant |
| M120 | app | `runique/src/app/builder/routes.rs` | `drop_unregistered_rights` | raté | journal/message |
| M121 | app | `runique/src/app/builder/routes.rs` | `drop_unregistered_rights` | raté | journal/message |
| M122 | app | `runique/src/app/builder/routes.rs` | `drop_unregistered_rights` | raté | journal/message |
| M123 | app | `runique/src/app/builder/routes.rs` | `drop_unregistered_rights` | raté | journal/message |
| M124 | app | `runique/src/app/builder/routes.rs` | `drop_unregistered_rights` | raté | journal/message |
| M125 | app | `runique/src/app/builder/start.rs` | `start_logging` | raté | journal/message |
| M126 | app | `runique/src/app/builder/routes.rs` | `log_url_registry` | raté | journal/message |
| M127 | app | `runique/src/app/builder/start.rs` | `load_project_locales` | raté | journal/message |
| M128 | app | `runique/src/app/builder/start.rs` | `load_project_locales` | raté | journal/message |
| M129 | app | `runique/src/app/builder/start.rs` | `load_project_locales` | raté | journal/message |
| M130 | app | `runique/src/app/staging/admin.rs` | `AdminStaging::search_max_len` | raté | test manquant |
| M131 | app | `runique/src/app/staging/admin.rs` | `AdminStaging::filter_size` | raté | test manquant |
| M132 | app | `runique/src/app/staging/admin.rs` | `AdminStaging::log_boot` | raté | journal/message |
| M133 | app | `runique/src/app/staging/admin.rs` | `AdminStaging::log_boot` | raté | journal/message |
| M134 | app | `runique/src/app/staging/admin.rs` | `AdminStaging::log_boot` | raté | journal/message |
| M135 | app | `runique/src/app/staging/admin.rs` | `AdminStaging::log_boot` | raté | journal/message |
| M136 | app | `runique/src/app/staging/admin.rs` | `AdminStaging::log_boot` | raté | journal/message |
| M137 | app | `runique/src/app/staging/admin.rs` | `AdminStaging::is_ready` | raté | test manquant |
| M138 | app | `runique/src/app/staging/admin.rs` | `AdminStaging::is_ready` | raté | test manquant |
| M139 | app | `runique/src/app/staging/applicator.rs` | `MiddlewareStaging::apply_middleware` | raté | équivalent |
| M140 | app | `runique/src/app/staging/applicator.rs` | `check_slots` | raté | test manquant |
| M141 | app | `runique/src/app/staging/applicator.rs` | `log_stack` | raté | journal/message |
| M142 | auth | `runique/src/auth/guard.rs` | `LoginGuard::remaining_lockout_secs` | raté | équivalent |
| M143 | auth | `runique/src/auth/password.rs` | `handle_password_reset` | raté | équivalent |
| M144 | auth | `runique/src/auth/user.rs` | `<impl ActiveModelBehavior for ActiveModel>::before_save` | raté | équivalent |
| M145 | auth | `runique/src/auth/gate/membership.rs` | `may_set_memberships` | raté | test manquant |
| M146 | auth | `runique/src/auth/gate/membership.rs` | `may_set_memberships` | raté | test manquant |
| M147 | auth | `runique/src/auth/gate/rank.rs` | `tests::grid_row` | raté | code de test |
| M148 | auth | `runique/src/auth/gate/rights_grid.rs` | `keeps_group_floor` | raté | test manquant |
| M149 | auth | `runique/src/auth/gate/rights_grid.rs` | `may_set` | raté | test manquant |
| M150 | auth | `runique/src/auth/gate/rights_grid.rs` | `set_admin_rights` | raté | équivalent |
| M151 | auth | `runique/src/auth/gate/rights_grid.rs` | `set_admin_rights` | raté | équivalent |
| M152 | auth | `runique/src/auth/gate/rights_grid.rs` | `covered` | raté | test manquant |
| M153 | auth | `runique/src/auth/gate/rights_grid.rs` | `covered` | raté | test manquant |
| M154 | auth | `runique/src/auth/gate/rights_grid.rs` | `covered` | raté | test manquant |
| M155 | auth | `runique/src/auth/gate/rights_grid.rs` | `covered` | raté | test manquant |
| M156 | auth | `runique/src/auth/gate/rights_grid.rs` | `covered` | raté | test manquant |
| M157 | auth | `runique/src/auth/gate/rights_grid.rs` | `covered` | raté | test manquant |
| M158 | auth | `runique/src/auth/gate/rights_grid.rs` | `covered` | raté | test manquant |
| M159 | auth | `runique/src/auth/gate/rights_grid.rs` | `covered` | raté | test manquant |
| M160 | auth | `runique/src/auth/gate/rights_grid.rs` | `covered` | raté | test manquant |
| M161 | auth | `runique/src/auth/gate/rights_grid.rs` | `covered` | raté | test manquant |
| M162 | auth | `runique/src/auth/gate/rights_grid.rs` | `covered` | raté | test manquant |
| M163 | auth | `runique/src/auth/gate/rights_grid.rs` | `covered` | raté | test manquant |
| M164 | auth | `runique/src/auth/gate/rights_grid.rs` | `covered` | raté | test manquant |
| M165 | auth | `runique/src/auth/gate/rights_grid.rs` | `covered` | raté | test manquant |
| M166 | auth | `runique/src/auth/gate/rights_grid.rs` | `covered` | raté | test manquant |
| M167 | auth | `runique/src/auth/gate/rights_grid.rs` | `covered` | raté | test manquant |
| M168 | auth | `runique/src/auth/gate/rights_grid.rs` | `covered` | raté | test manquant |
| M169 | auth | `runique/src/auth/gate/rights_grid.rs` | `covered` | raté | test manquant |
| M170 | auth | `runique/src/auth/gate/rights_grid.rs` | `covered` | raté | test manquant |
| M171 | auth | `runique/src/auth/gate/rights_grid.rs` | `grant_rows` | raté | équivalent |
| M172 | auth | `runique/src/auth/gate/rights_grid.rs` | `grant_rows` | raté | test manquant |
| M173 | auth | `runique/src/auth/gate/rights_grid.rs` | `grant_rows` | raté | équivalent |
| M174 | auth | `runique/src/auth/gate/save.rs` | `joined` | raté | test manquant |
| M175 | auth | `runique/src/auth/gate/save.rs` | `tests::setup` | raté | code de test |
| M176 | auth | `runique/src/auth/gate/save.rs` | `tests::register` | raté | code de test |
| M177 | auth | `runique/src/auth/gate/save.rs` | `tests::assert_fields_refused` | raté | code de test |
| M178 | auth | `runique/src/auth/gate/save.rs` | `tests::assert_refused` | raté | code de test |
| M179 | auth | `runique/src/auth/gate/save.rs` | `tests::setup_vaults` | raté | code de test |
| M180 | auth | `runique/src/auth/gate/save.rs` | `tests::assert_trace` | raté | code de test |
| M181 | auth | `runique/src/auth/gate/save.rs` | `tests::account_exists` | raté | code de test |
| M182 | auth | `runique/src/auth/gate/transfer.rs` | `fresh` | raté | équivalent |
| M183 | auth | `runique/src/auth/gate/write.rs` | `driver_reports_foreign_key` | raté | équivalent |
| M184 | auth | `runique/src/auth/gate/write.rs` | `driver_reports_foreign_key` | raté | test manquant |
| M185 | auth | `runique/src/auth/gate/write.rs` | `driver_reports_foreign_key` | raté | test manquant |
| M186 | auth | `runique/src/auth/gate/write.rs` | `still_granted` | raté | test manquant |
| M187 | autres | `runique/src/mailer/mod.rs` | `Email::send_console` | raté | test manquant |
| M188 | config | `runique/src/config/app.rs` | `RuniqueConfig::from_env` | raté | journal/message |
| M189 | config | `runique/src/config/server.rs` | `ServerConfig::from_env` | raté | journal/message |
| M190 | db | `runique/src/db/config.rs` | `DatabaseConfig::connect_once` | raté | test manquant |
| M191 | db | `runique/src/db/config.rs` | `DatabaseConfig::displayed_name` | raté | journal/message |
| M192 | db | `runique/src/db/config.rs` | `DatabaseConfig::displayed_name` | raté | journal/message |
| M193 | db | `runique/src/db/config.rs` | `DatabaseConfig::displayed_name` | raté | journal/message |
| M194 | db | `runique/src/db/config.rs` | `redact_url` | raté | équivalent |
| M195 | db | `runique/src/db/engine.rs` | `verify_database_driver` | raté | équivalent |
| M196 | db | `runique/src/db/engine.rs` | `verify_database_driver` | raté | équivalent |
| M197 | db | `runique/src/db/engine.rs` | `verify_database_driver` | raté | équivalent |
| M198 | db | `runique/src/db/engine.rs` | `verify_database_driver` | raté | équivalent |
| M199 | db | `runique/src/db/engine.rs` | `driver_not_enabled` | raté | équivalent |
| M200 | db | `runique/src/db/engine.rs` | `driver_not_enabled` | raté | équivalent |
| M201 | db | `runique/src/db/engine.rs` | `compiled_engines` | raté | équivalent |
| M202 | db | `runique/src/db/engine.rs` | `compiled_engines` | raté | équivalent |
| M203 | forms | `runique/src/forms/database_error.rs` | `driver_error_tests::<impl DatabaseError for FakeDb>::constraint` | raté | code de test |
| M204 | forms | `runique/src/forms/database_error.rs` | `Forms::parse_constraint_name` | raté | test manquant |
| M205 | forms | `runique/src/forms/database_error.rs` | `driver_error_tests::<impl std::fmt::Display for FakeDb>::fmt` | raté | code de test |
| M206 | forms | `runique/src/forms/database_error.rs` | `driver_error_tests::<impl DatabaseError for FakeDb>::message` | raté | code de test |
| M207 | forms | `runique/src/forms/database_error.rs` | `driver_error_tests::<impl DatabaseError for FakeDb>::message` | raté | code de test |
| M208 | forms | `runique/src/forms/database_error.rs` | `driver_error_tests::<impl DatabaseError for FakeDb>::constraint` | raté | code de test |
| M209 | forms | `runique/src/forms/database_error.rs` | `driver_error_tests::<impl DatabaseError for FakeDb>::constraint` | raté | code de test |
| M210 | forms | `runique/src/forms/database_error.rs` | `driver_error_tests::hides` | raté | code de test |
| M211 | forms | `runique/src/forms/form.rs` | `Forms::validate` | raté | test manquant |
| M212 | forms | `runique/src/forms/form.rs` | `Forms::validate` | raté | test manquant |
| M213 | forms | `runique/src/forms/form.rs` | `Forms::validate` | raté | test manquant |
| M214 | forms | `runique/src/forms/form.rs` | `Forms::validate` | raté | test manquant |
| M215 | forms | `runique/src/forms/form.rs` | `Forms::validate` | raté | test manquant |
| M216 | forms | `runique/src/forms/form.rs` | `Forms::is_save_allowed` | raté | test manquant |
| M217 | forms | `runique/src/forms/form.rs` | `Forms::is_save_allowed` | raté | test manquant |
| M218 | forms | `runique/src/forms/form.rs` | `Forms::is_save_allowed` | raté | test manquant |
| M219 | forms | `runique/src/forms/generic.rs` | `accepts` | raté | test manquant |
| M220 | forms | `runique/src/forms/generic.rs` | `accepts` | raté | test manquant |
| M221 | forms | `runique/src/forms/generic.rs` | `accepts` | raté | test manquant |
| M222 | forms | `runique/src/forms/generic.rs` | `accepts` | raté | test manquant |
| M223 | forms | `runique/src/forms/renderer.rs` | `FormRenderer::render_errors` | raté | test manquant |
| M224 | forms | `runique/src/forms/data/column_value.rs` | `column_value` | raté | test manquant |
| M225 | forms | `runique/src/forms/data/column_value.rs` | `column_value` | raté | test manquant |
| M226 | forms | `runique/src/forms/data/column_value.rs` | `column_value` | raté | test manquant |
| M227 | forms | `runique/src/forms/fields/binary.rs` | `<impl FormField for BinaryField>::to_value` | raté | test manquant |
| M228 | forms | `runique/src/forms/fields/binary.rs` | `<impl FormField for BinaryField>::cap_max_size` | raté | équivalent |
| M229 | forms | `runique/src/forms/fields/choice.rs` | `<impl FormField for ChoiceField>::to_value` | raté | test manquant |
| M230 | forms | `runique/src/forms/fields/choice.rs` | `<impl FormField for RadioField>::to_value` | raté | test manquant |
| M231 | forms | `runique/src/forms/fields/datetime.rs` | `<impl FormField for DateField>::to_value` | raté | test manquant |
| M232 | forms | `runique/src/forms/fields/datetime.rs` | `<impl FormField for TimeField>::to_value` | raté | test manquant |
| M233 | forms | `runique/src/forms/fields/datetime.rs` | `<impl FormField for DateTimeField>::to_value` | raté | test manquant |
| M234 | forms | `runique/src/forms/fields/datetime.rs` | `<impl FormField for DurationField>::to_value` | raté | test manquant |
| M235 | forms | `runique/src/forms/fields/file.rs` | `cleanup_files` | raté | journal/message |
| M236 | forms | `runique/src/forms/fields/file.rs` | `checked_upload_relative` | raté | test manquant |
| M237 | forms | `runique/src/forms/fields/file.rs` | `checked_upload_relative` | raté | équivalent |
| M238 | forms | `runique/src/forms/fields/file.rs` | `ensure_safe_upload_dir` | raté | test manquant |
| M239 | forms | `runique/src/forms/fields/file.rs` | `checked_upload_relative` | raté | test manquant |
| M240 | forms | `runique/src/forms/fields/file.rs` | `ensure_safe_upload_dir` | raté | journal/message |
| M241 | forms | `runique/src/forms/fields/file.rs` | `ensure_safe_upload_dir` | raté | test manquant |
| M242 | forms | `runique/src/forms/fields/file.rs` | `ensure_safe_upload_dir` | raté | équivalent |
| M243 | forms | `runique/src/forms/fields/file.rs` | `discard_binary_value` | raté | test manquant |
| M244 | forms | `runique/src/forms/fields/file.rs` | `<impl FormField for FileField>::to_value` | raté | test manquant |
| M245 | forms | `runique/src/forms/fields/file.rs` | `<impl FormField for FileField>::keeps_when_empty` | raté | test manquant |
| M246 | forms | `runique/src/forms/fields/file.rs` | `<impl FormField for FileField>::render` | raté | test manquant |
| M247 | forms | `runique/src/forms/fields/media.rs` | `Upload::cap_max_size` | raté | équivalent |
| M248 | forms | `runique/src/forms/fields/media.rs` | `Upload::rollback` | raté | journal/message |
| M249 | forms | `runique/src/forms/fields/number.rs` | `<impl FormField for NumericField>::apply_column_type` | raté | test manquant |
| M250 | forms | `runique/src/forms/fields/number.rs` | `<impl FormField for NumericField>::apply_column_type` | raté | test manquant |
| M251 | forms | `runique/src/forms/fields/number.rs` | `<impl FormField for NumericField>::apply_column_type` | raté | test manquant |
| M252 | forms | `runique/src/forms/fields/number.rs` | `<impl FormField for NumericField>::apply_column_type` | raté | test manquant |
| M253 | forms | `runique/src/forms/fields/number.rs` | `<impl FormField for NumericField>::apply_column_type` | raté | test manquant |
| M254 | forms | `runique/src/forms/fields/number.rs` | `<impl FormField for NumericField>::apply_column_type` | raté | test manquant |
| M255 | forms | `runique/src/forms/fields/number.rs` | `<impl FormField for NumericField>::apply_column_type` | raté | test manquant |
| M256 | forms | `runique/src/forms/fields/number.rs` | `<impl FormField for NumericField>::validate` | raté | test manquant |
| M257 | forms | `runique/src/forms/fields/number.rs` | `<impl FormField for NumericField>::validate` | raté | journal/message |
| M258 | forms | `runique/src/forms/fields/number.rs` | `<impl FormField for NumericField>::validate` | raté | équivalent |
| M259 | forms | `runique/src/forms/fields/special.rs` | `<impl FormField for ColorField>::to_value` | raté | test manquant |
| M260 | forms | `runique/src/forms/fields/special.rs` | `<impl FormField for SlugField>::to_value` | raté | test manquant |
| M261 | forms | `runique/src/forms/fields/special.rs` | `<impl FormField for UUIDField>::to_value` | raté | test manquant |
| M262 | forms | `runique/src/forms/fields/special.rs` | `<impl FormField for IPAddressField>::to_value` | raté | test manquant |
| M263 | forms | `runique/src/forms/fields/text.rs` | `<impl FormField for TextField>::apply_column_type` | raté | test manquant |
| M264 | forms | `runique/src/forms/fields/text.rs` | `<impl FormField for TextField>::apply_column_type` | raté | test manquant |
| M265 | forms | `runique/src/forms/prisme/multipart.rs` | `` | raté | test manquant |
| M266 | forms | `runique/src/forms/prisme/multipart.rs` | `Lease::lock_dir` | raté | test manquant |
| M267 | forms | `runique/src/forms/prisme/multipart.rs` | `Lease::lock_dir` | raté | test manquant |
| M268 | forms | `runique/src/forms/prisme/multipart.rs` | `Lease::lock_dir` | raté | test manquant |
| M269 | forms | `runique/src/forms/prisme/multipart.rs` | `` | raté | test manquant |
| M270 | forms | `runique/src/forms/prisme/multipart.rs` | `Lease::discard` | raté | test manquant |
| M271 | forms | `runique/src/forms/prisme/multipart.rs` | `<impl Drop for StagingDir>::drop` | raté | équivalent |
| M272 | forms | `runique/src/forms/prisme/multipart.rs` | `remove_staging_dir` | raté | journal/message |
| M273 | forms | `runique/src/forms/prisme/multipart.rs` | `lock_exclusive` | raté | équivalent |
| M274 | forms | `runique/src/forms/prisme/multipart.rs` | `open_staging_lock` | raté | équivalent |
| M275 | forms | `runique/src/forms/prisme/multipart.rs` | `open_staging_lock` | raté | test manquant |
| M276 | forms | `runique/src/forms/prisme/multipart.rs` | `lock_exclusive` | raté | test manquant |
| M277 | forms | `runique/src/forms/prisme/multipart.rs` | `open_staging_lock` | raté | test manquant |
| M278 | forms | `runique/src/forms/prisme/multipart.rs` | `lock_exclusive` | raté | test manquant |
| M279 | forms | `runique/src/forms/prisme/multipart.rs` | `try_lock_exclusive` | raté | test manquant |
| M280 | forms | `runique/src/forms/prisme/multipart.rs` | `try_lock_exclusive` | raté | équivalent |
| M281 | forms | `runique/src/forms/prisme/multipart.rs` | `try_lock_exclusive` | raté | équivalent |
| M282 | forms | `runique/src/forms/prisme/multipart.rs` | `try_lock_exclusive` | raté | équivalent |
| M283 | forms | `runique/src/forms/prisme/multipart.rs` | `try_lock_exclusive` | raté | équivalent |
| M284 | forms | `runique/src/forms/prisme/multipart.rs` | `try_lock_exclusive` | raté | test manquant |
| M285 | forms | `runique/src/forms/prisme/multipart.rs` | `try_lock_exclusive` | raté | test manquant |
| M286 | forms | `runique/src/forms/prisme/multipart.rs` | `lock_file` | raté | test manquant |
| M287 | forms | `runique/src/forms/prisme/multipart.rs` | `try_lock_exclusive` | raté | équivalent |
| M288 | forms | `runique/src/forms/prisme/multipart.rs` | `sweep_stale_staging` | raté | équivalent |
| M289 | forms | `runique/src/forms/prisme/multipart.rs` | `has_recent_staged_file` | raté | équivalent |
| M290 | forms | `runique/src/forms/prisme/multipart.rs` | `multipart_error` | raté | test manquant |
| M291 | forms | `runique/src/forms/traits/form_field.rs` | `is_staged_path` | raté | test manquant |
| M292 | forms | `runique/src/forms/traits/form_entity.rs` | `__same_name` | délai | délai attendu |
| M293 | forms | `runique/src/forms/traits/form_field.rs` | `FormField::bounds` | raté | équivalent |
| M294 | forms | `runique/src/forms/traits/runique_form.rs` | `RuniqueForm::allow_get` | raté | test manquant |
| M295 | forms | `runique/src/forms/traits/runique_form.rs` | `RuniqueForm::allow_post` | raté | équivalent |
| M296 | http | `runique/src/http/request.rs` | `<impl Drop for Request>::drop` | raté | équivalent |
| M297 | http | `runique/src/http/request.rs` | `Request::form` | raté | journal/message |
| M298 | http | `runique/src/http/request.rs` | `load_user_rights_tests::request` | raté | code de test |
| M299 | log | `runique/src/log/mod.rs` | `RuniqueLog::subscriber_level` | raté | test manquant |
| M300 | log | `runique/src/log/mod.rs` | `RuniqueLog::external` | raté | test manquant |
| M301 | log | `runique/src/log/mod.rs` | `RuniqueLog::init_subscriber` | raté | journal/message |
| M302 | log | `runique/src/log/mod.rs` | `RuniqueLog::init_subscriber` | raté | test manquant |
| M303 | log | `runique/src/log/mod.rs` | `RuniqueLog::init_subscriber` | raté | journal/message |
| M304 | log | `runique/src/log/mod.rs` | `RuniqueLog::init_subscriber` | raté | test manquant |
| M305 | log | `runique/src/log/mod.rs` | `RuniqueLog::init_subscriber` | raté | test manquant |
| M306 | log | `runique/src/log/mod.rs` | `RuniqueLog::admin` | raté | test manquant |
| M307 | log | `runique/src/log/mod.rs` | `RuniqueLog::templates` | raté | test manquant |
| M308 | log | `runique/src/log/mod.rs` | `RuniqueLog::dev` | raté | test manquant |
| M309 | log | `runique/src/log/mod.rs` | `RuniqueLog::dev` | raté | test manquant |
| M310 | log | `runique/src/log/init.rs` | `init_logging` | raté | test manquant |
| M311 | log | `runique/src/log/output.rs` | `<impl Visit for RecordVisitor>::record_u64` | raté | test manquant |
| M312 | log | `runique/src/log/output.rs` | `<impl Visit for RecordVisitor>::record_f64` | raté | test manquant |
| M313 | middleware | `runique/src/middleware/config/mod.rs` | `MiddlewareConfig::custom` | raté | équivalent |
| M314 | middleware | `runique/src/middleware/config/mod.rs` | `MiddlewareConfig::production` | raté | équivalent |
| M315 | middleware | `runique/src/middleware/config/mod.rs` | `MiddlewareConfig::api` | raté | équivalent |
| M316 | middleware | `runique/src/middleware/errors/error.rs` | `status_icon` | raté | test manquant |
| M317 | middleware | `runique/src/middleware/errors/error.rs` | `log_runique_error` | raté | journal/message |
| M318 | middleware | `runique/src/middleware/errors/error.rs` | `status_icon` | raté | test manquant |
| M319 | middleware | `runique/src/middleware/errors/error.rs` | `status_icon` | raté | test manquant |
| M320 | middleware | `runique/src/middleware/errors/error.rs` | `status_icon` | raté | test manquant |
| M321 | middleware | `runique/src/middleware/security/csrf.rs` | `log_refusal` | raté | journal/message |
| M322 | middleware | `runique/src/middleware/security/rate_limit.rs` | `RateLimiter::spawn_cleanup` | raté | équivalent |
| M323 | middleware | `runique/src/middleware/security/rate_limit.rs` | `<impl std::fmt::Debug for RateLimiter>::fmt` | raté | test manquant |
| M324 | middleware | `runique/src/middleware/security/rate_limit.rs` | `client_ip` | raté | test manquant |
| M325 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `` | raté | journal/message |
| M326 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `db_snapshot` | raté | test manquant |
| M327 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `` | raté | journal/message |
| M328 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `CleaningMemoryStore::update_db_backup` | raté | test manquant |
| M329 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `CleaningMemoryStore::update_db_backup` | raté | test manquant |
| M330 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `CleaningMemoryStore::evict_if_unchanged` | raté | test manquant |
| M331 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `CleaningMemoryStore::evict_if_unchanged` | raté | test manquant |
| M332 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `CleaningMemoryStore::evict_if_unchanged` | raté | test manquant |
| M333 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `CleaningMemoryStore::evict_if_unchanged` | raté | test manquant |
| M334 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `CleaningMemoryStore::invalidate_user_sessions` | raté | équivalent |
| M335 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `CleaningMemoryStore::purge_anonymous_expired` | raté | journal/message |
| M336 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `<impl SessionStore for CleaningMemoryStore>::create` | raté | équivalent |
| M337 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `<impl SessionStore for CleaningMemoryStore>::create` | raté | journal/message |
| M338 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `<impl SessionStore for CleaningMemoryStore>::create` | raté | journal/message |
| M339 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `<impl SessionStore for CleaningMemoryStore>::create` | raté | journal/message |
| M340 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `<impl SessionStore for CleaningMemoryStore>::save` | raté | journal/message |
| M341 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `<impl SessionStore for CleaningMemoryStore>::save` | raté | journal/message |
| M342 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `<impl SessionStore for CleaningMemoryStore>::save` | raté | journal/message |
| M343 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `<impl SessionStore for CleaningMemoryStore>::save` | raté | journal/message |
| M344 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `<impl SessionStore for CleaningMemoryStore>::load` | raté | équivalent |
| M345 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `<impl SessionStore for CleaningMemoryStore>::load` | raté | test manquant |
| M346 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `<impl ExpiredDeletion for CleaningMemoryStore>::delete_expired` | raté | équivalent |
| M347 | middleware | `runique/src/middleware/session/session_db.rs` | `RuniqueSessionStore::create` | raté | équivalent |
| M348 | middleware | `runique/src/middleware/config/compression_config.rs` | `CompressionConfig::enabled` | raté | test manquant |
| M349 | middleware | `runique/src/middleware/config/compression_config.rs` | `CompressionConfig::min_size` | raté | test manquant |
| M350 | middleware | `runique/src/middleware/config/compression_config.rs` | `CompressionConfig::level` | raté | test manquant |
| M351 | middleware | `runique/src/middleware/config/compression_config.rs` | `CompressionConfig::layer` | raté | test manquant |
| M352 | middleware | `runique/src/middleware/config/compression_config.rs` | `CompressionConfig::layer` | raté | test manquant |
| M353 | pk-big | `runique/src/auth/user.rs` | `<impl ActiveModelBehavior for ActiveModel>::before_save` | raté | équivalent |
| M354 | pk-big | `runique/src/auth/gate/save.rs` | `joined` | raté | test manquant |
| M355 | pk-big | `runique/src/auth/gate/save.rs` | `tests::register` | raté | code de test |
| M356 | pk-big | `runique/src/auth/gate/save.rs` | `tests::setup` | raté | code de test |
| M357 | pk-big | `runique/src/auth/gate/save.rs` | `tests::assert_refused` | raté | code de test |
| M358 | pk-big | `runique/src/auth/gate/save.rs` | `tests::assert_fields_refused` | raté | code de test |
| M359 | pk-big | `runique/src/auth/gate/save.rs` | `tests::setup_vaults` | raté | code de test |
| M360 | pk-big | `runique/src/auth/gate/save.rs` | `tests::assert_trace` | raté | code de test |
| M361 | pk-big | `runique/src/auth/gate/save.rs` | `tests::account_exists` | raté | code de test |
| M362 | pk-uuid | `runique/src/auth/gate/save.rs` | `joined` | raté | test manquant |
| M363 | pk-uuid | `runique/src/auth/gate/save.rs` | `tests::setup` | raté | code de test |
| M364 | pk-uuid | `runique/src/auth/gate/save.rs` | `tests::register` | raté | code de test |
| M365 | pk-uuid | `runique/src/auth/gate/save.rs` | `tests::assert_refused` | raté | code de test |
| M366 | pk-uuid | `runique/src/auth/gate/save.rs` | `tests::assert_fields_refused` | raté | code de test |
| M367 | pk-uuid | `runique/src/auth/gate/save.rs` | `tests::setup_vaults` | raté | code de test |
| M368 | pk-uuid | `runique/src/auth/gate/save.rs` | `tests::assert_trace` | raté | code de test |
| M369 | pk-uuid | `runique/src/auth/gate/save.rs` | `tests::account_exists` | raté | code de test |
| M370 | runique_test | `runique/src/runique_test/outcome.rs` | `use_color` | raté | test manquant |
| M371 | runique_test | `runique/src/runique_test/outcome.rs` | `use_color` | raté | test manquant |
| M372 | runique_test | `runique/src/runique_test/outcome.rs` | `use_color` | raté | test manquant |
| M373 | runique_test | `runique/src/runique_test/outcome.rs` | `use_color` | raté | test manquant |
| M374 | security | `runique/src/security/password.rs` | `argon2_cost_allowed` | raté | test manquant |
| M375 | security | `runique/src/security/password.rs` | `PasswordConfig::auto` | raté | équivalent |
| M376 | security | `runique/src/security/password.rs` | `argon2_cost_allowed` | raté | test manquant |
| M377 | security | `runique/src/security/password.rs` | `argon2_cost_allowed` | raté | test manquant |
| M378 | security | `runique/src/security/password.rs` | `bcrypt_cost_allowed` | délai | délai attendu |
| M379 | security | `runique/src/security/password.rs` | `PasswordService::hash` | raté | test manquant |
| M380 | templates | `runique/src/templates/loader.rs` | `TemplateLoader::load` | raté | test manquant |
| M381 | templates | `runique/src/templates/loader.rs` | `TemplateLoader::load` | raté | journal/message |
| M382 | templates | `runique/src/templates/loader.rs` | `TemplateLoader::load` | raté | journal/message |
| M383 | templates | `runique/src/templates/loader.rs` | `TemplateLoader::load` | raté | journal/message |
| M384 | templates | `runique/src/templates/loader.rs` | `TemplateLoader::load` | raté | journal/message |
| M385 | templates | `runique/src/templates/loader.rs` | `TemplateLoader::load` | raté | journal/message |
| M386 | templates | `runique/src/templates/loader.rs` | `TemplateLoader::load` | raté | journal/message |
| M387 | templates | `runique/src/templates/loader.rs` | `TemplateLoader::load` | raté | journal/message |
| M388 | templates | `runique/src/templates/loader.rs` | `TemplateLoader::load` | raté | journal/message |
| M389 | templates | `runique/src/templates/static_tera.rs` | `<impl Filter<&str, TeraResult<Value>> for CsrfFieldFilter>::is_safe` | raté | équivalent |
| M390 | templates | `runique/src/templates/static_tera.rs` | `<impl Filter<&str, Value> for SanitizeFilter>::is_safe` | raté | équivalent |
| M391 | templates | `runique/src/templates/static_tera.rs` | `<impl Filter<&str, Value> for MarkdownFilter>::is_safe` | raté | équivalent |
| M392 | templates | `runique/src/templates/url.rs` | `link_function` | raté | équivalent |

## Mutants

<mutant id="M001" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `label_of` n'est lu que par `ModelAdmin::shape` ; aucun test (unitaire ni e2e `test_declared_admin_routes.rs`) ne déclare `.labels(...)` puis ne lit le libellé d'un champ. Les tests de `shape` (`shelf_edit_form`) n'utilisent pas `.form()`. Aucun test plus récent ne le couvre (src/admin et tests/app inchangés depuis 8c67c0cc).
à faire : dans le module `tests` de `runique/src/admin/builder/model_admin.rs` : `ModelAdmin::<article::Entity>::new().form(|f| f.fields([Title, Summary]).labels([(Title, "Intitulé")]))`, puis `register_fields` d'`ArticleForm` dans un `Forms::new("")` et `shape_for_create(&mut form, &ColumnRights::All)` ; vérifier que le libellé de `title` vaut "Intitulé" et que celui de `summary` reste celui par défaut (pas "" ni "Intitulé").
</analyse>
fichier : `runique/src/admin/builder/form.rs` (ligne 44 dans les sources figées)
fonction : `FormConfig<E>::label_of`
mutation : replace FormConfig<E>::label_of -> Option<&str> with Some("")
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/form.rs -F 'replace FormConfig<E>::label_of -> Option<&str> with Some\(""\)'`

```diff
@@ -36,20 +36,17 @@
 
     /// what an edit writes: the create ones, minus those frozen after creation.
     pub(super) fn writable_on_edit(&self, name: &str) -> bool {
         self.writable_on_create(name) && !self.create_only.iter().any(|c| c.as_str() == name)
     }
 
     /// The label declared for the column `name`, if any.
     pub(super) fn label_of(&self, name: &str) -> Option<&str> {
-        self.labels
-            .iter()
-            .find(|(c, _)| c.as_str() == name)
-            .map(|(_, label)| label.as_str())
+        Some("") /* ~ changed by cargo-mutants ~ */
     }
 
     /// The columns the form shows, in their declared order.
     pub(super) fn field_columns(&self) -> &[E::Column] {
         &self.fields
     }
 
     /// No fields declared: the pages use every field of the model's form,
```
</mutant>

<mutant id="M002" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M001 (`None` : aucun libellé déclaré n'est appliqué).
à faire : le test de M001 (libellé de `title` == "Intitulé").
</analyse>
fichier : `runique/src/admin/builder/form.rs` (ligne 44 dans les sources figées)
fonction : `FormConfig<E>::label_of`
mutation : replace FormConfig<E>::label_of -> Option<&str> with None
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/form.rs -F 'replace FormConfig<E>::label_of -> Option<&str> with None'`

```diff
@@ -36,20 +36,17 @@
 
     /// what an edit writes: the create ones, minus those frozen after creation.
     pub(super) fn writable_on_edit(&self, name: &str) -> bool {
         self.writable_on_create(name) && !self.create_only.iter().any(|c| c.as_str() == name)
     }
 
     /// The label declared for the column `name`, if any.
     pub(super) fn label_of(&self, name: &str) -> Option<&str> {
-        self.labels
-            .iter()
-            .find(|(c, _)| c.as_str() == name)
-            .map(|(_, label)| label.as_str())
+        None /* ~ changed by cargo-mutants ~ */
     }
 
     /// The columns the form shows, in their declared order.
     pub(super) fn field_columns(&self) -> &[E::Column] {
         &self.fields
     }
 
     /// No fields declared: the pages use every field of the model's form,
```
</mutant>

<mutant id="M003" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M001 (tous les champs reçoivent "xyzzy").
à faire : le test de M001 (libellé de `summary` inchangé).
</analyse>
fichier : `runique/src/admin/builder/form.rs` (ligne 44 dans les sources figées)
fonction : `FormConfig<E>::label_of`
mutation : replace FormConfig<E>::label_of -> Option<&str> with Some("xyzzy")
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/form.rs -F 'replace FormConfig<E>::label_of -> Option<&str> with Some\("xyzzy"\)'`

```diff
@@ -36,20 +36,17 @@
 
     /// what an edit writes: the create ones, minus those frozen after creation.
     pub(super) fn writable_on_edit(&self, name: &str) -> bool {
         self.writable_on_create(name) && !self.create_only.iter().any(|c| c.as_str() == name)
     }
 
     /// The label declared for the column `name`, if any.
     pub(super) fn label_of(&self, name: &str) -> Option<&str> {
-        self.labels
-            .iter()
-            .find(|(c, _)| c.as_str() == name)
-            .map(|(_, label)| label.as_str())
+        Some("xyzzy") /* ~ changed by cargo-mutants ~ */
     }
 
     /// The columns the form shows, in their declared order.
     pub(super) fn field_columns(&self) -> &[E::Column] {
         &self.fields
     }
 
     /// No fields declared: the pages use every field of the model's form,
```
</mutant>

<mutant id="M004" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M001 ; avec `!=`, `title` reçoit le libellé d'une autre colonne, ou aucun s'il n'y a qu'un seul libellé, et `summary` reçoit "Intitulé".
à faire : le test de M001 (avec deux champs et un seul libellé : `title` == "Intitulé", `summary` != "Intitulé").
</analyse>
fichier : `runique/src/admin/builder/form.rs` (ligne 46 dans les sources figées)
fonction : `FormConfig<E>::label_of`
mutation : replace == with != in FormConfig<E>::label_of
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/form.rs -F 'replace == with != in FormConfig<E>::label_of'`

```diff
@@ -38,17 +38,17 @@
     pub(super) fn writable_on_edit(&self, name: &str) -> bool {
         self.writable_on_create(name) && !self.create_only.iter().any(|c| c.as_str() == name)
     }
 
     /// The label declared for the column `name`, if any.
     pub(super) fn label_of(&self, name: &str) -> Option<&str> {
         self.labels
             .iter()
-            .find(|(c, _)| c.as_str() == name)
+            .find(|(c, _)| c.as_str() != /* ~ changed by cargo-mutants ~ */ name)
             .map(|(_, label)| label.as_str())
     }
 
     /// The columns the form shows, in their declared order.
     pub(super) fn field_columns(&self) -> &[E::Column] {
         &self.fields
     }
 
```
</mutant>

<mutant id="M005" module="admin" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `..self.clone()` remet les `links` d'origine, et le `ListConfig` rendu par `readable_only` (utilisé dans `fetch_list`) ne lit jamais `links` : seuls `options_without_effect`, `lists_using` et `validate` les lisent, sur la config d'origine. Ce mutant deviendra observable quand une page lira `links`.
à faire : `exclude_re` : `'delete field links from struct Self expression in ListConfig<E>::readable_only'` (commentaire : « `links` n'est pas encore lu par les pages ; à retirer quand il le sera »).
</analyse>
fichier : `runique/src/admin/builder/list.rs` (ligne 182 dans les sources figées)
fonction : `ListConfig<E>::readable_only`
mutation : delete field links from struct Self expression in ListConfig<E>::readable_only
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/list.rs -F 'delete field links from struct Self expression in ListConfig<E>::readable_only'`

```diff
@@ -174,17 +174,17 @@
     }
 }
 
 impl<E: EntityTrait> ListConfig<E> {
     /// This list as one user may run it: every column list cut to what the proof lets out.
     pub(crate) fn readable_only(&self, readable: &ReadableColumns) -> Self {
         Self {
             display: readable.preserve::<E>(&self.display),
-            links: readable.preserve::<E>(&self.links),
+             /* ~ changed by cargo-mutants ~ */
             sortable: readable.preserve::<E>(&self.sortable),
             ordering: self
                 .ordering
                 .iter()
                 .filter(|(c, _)| !readable.preserve::<E>(&[*c]).is_empty())
                 .cloned()
                 .collect(),
             search: self
```
</mutant>

<mutant id="M006" module="admin" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : `options_without_effect` ne remplit que `BootSummary::without_effect`, lu seulement par `AdminStaging` (staging/admin.rs:445) pour un avertissement de démarrage. Aucun test ne lit cette liste.
à faire : test simple et rapide dans le module `tests` de `runique/src/admin/builder/list.rs` : `ListConfig::<Entity>::default().options_without_effect()` est vide ; avec `.links([Column::Id]).search_help("x").empty_value("—")`, il vaut `["links", "search_help", "empty_value"]`.
</analyse>
fichier : `runique/src/admin/builder/list.rs` (ligne 207 dans les sources figées)
fonction : `ListConfig<E>::options_without_effect`
mutation : replace ListConfig<E>::options_without_effect -> Vec<&'static str> with vec![""]
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/list.rs -F 'replace ListConfig<E>::options_without_effect -> Vec<&'static str> with vec!\[""\]'`

```diff
@@ -199,27 +199,17 @@
     pub fn display(mut self, cols: impl IntoIterator<Item = E::Column>) -> Self {
         self.display = cols.into_iter().collect();
         self
     }
 
     /// Whether `display` was declared.
     /// The options set on this list that no page reads yet.
     pub(super) fn options_without_effect(&self) -> Vec<&'static str> {
-        let mut names = Vec::new();
-        if !self.links.is_empty() {
-            names.push("links");
-        }
-        if self.search_help.is_some() {
-            names.push("search_help");
-        }
-        if self.empty_value.is_some() {
-            names.push("empty_value");
-        }
-        names
+        vec![""] /* ~ changed by cargo-mutants ~ */
     }
 
     pub(super) fn has_display(&self) -> bool {
         !self.display.is_empty()
     }
 
     /// The columns shown, in their declared order.
     pub(super) fn display_columns(&self) -> &[E::Column] {
```
</mutant>

<mutant id="M007" module="admin" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M006.
à faire : voir M006.
</analyse>
fichier : `runique/src/admin/builder/list.rs` (ligne 207 dans les sources figées)
fonction : `ListConfig<E>::options_without_effect`
mutation : replace ListConfig<E>::options_without_effect -> Vec<&'static str> with vec!["xyzzy"]
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/list.rs -F 'replace ListConfig<E>::options_without_effect -> Vec<&'static str> with vec!\["xyzzy"\]'`

```diff
@@ -199,27 +199,17 @@
     pub fn display(mut self, cols: impl IntoIterator<Item = E::Column>) -> Self {
         self.display = cols.into_iter().collect();
         self
     }
 
     /// Whether `display` was declared.
     /// The options set on this list that no page reads yet.
     pub(super) fn options_without_effect(&self) -> Vec<&'static str> {
-        let mut names = Vec::new();
-        if !self.links.is_empty() {
-            names.push("links");
-        }
-        if self.search_help.is_some() {
-            names.push("search_help");
-        }
-        if self.empty_value.is_some() {
-            names.push("empty_value");
-        }
-        names
+        vec!["xyzzy"] /* ~ changed by cargo-mutants ~ */
     }
 
     pub(super) fn has_display(&self) -> bool {
         !self.display.is_empty()
     }
 
     /// The columns shown, in their declared order.
     pub(super) fn display_columns(&self) -> &[E::Column] {
```
</mutant>

<mutant id="M008" module="admin" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M006.
à faire : voir M006 (le cas avec les trois options le tue).
</analyse>
fichier : `runique/src/admin/builder/list.rs` (ligne 207 dans les sources figées)
fonction : `ListConfig<E>::options_without_effect`
mutation : replace ListConfig<E>::options_without_effect -> Vec<&'static str> with vec![]
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/list.rs -F 'replace ListConfig<E>::options_without_effect -> Vec<&'static str> with vec!\[\]'`

```diff
@@ -199,27 +199,17 @@
     pub fn display(mut self, cols: impl IntoIterator<Item = E::Column>) -> Self {
         self.display = cols.into_iter().collect();
         self
     }
 
     /// Whether `display` was declared.
     /// The options set on this list that no page reads yet.
     pub(super) fn options_without_effect(&self) -> Vec<&'static str> {
-        let mut names = Vec::new();
-        if !self.links.is_empty() {
-            names.push("links");
-        }
-        if self.search_help.is_some() {
-            names.push("search_help");
-        }
-        if self.empty_value.is_some() {
-            names.push("empty_value");
-        }
-        names
+        vec![] /* ~ changed by cargo-mutants ~ */
     }
 
     pub(super) fn has_display(&self) -> bool {
         !self.display.is_empty()
     }
 
     /// The columns shown, in their declared order.
     pub(super) fn display_columns(&self) -> &[E::Column] {
```
</mutant>

<mutant id="M009" module="admin" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M006.
à faire : voir M006 (les deux cas, vide et rempli, le tuent).
</analyse>
fichier : `runique/src/admin/builder/list.rs` (ligne 208 dans les sources figées)
fonction : `ListConfig<E>::options_without_effect`
mutation : delete ! in ListConfig<E>::options_without_effect
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/list.rs -F 'delete ! in ListConfig<E>::options_without_effect'`

```diff
@@ -200,17 +200,17 @@
         self.display = cols.into_iter().collect();
         self
     }
 
     /// Whether `display` was declared.
     /// The options set on this list that no page reads yet.
     pub(super) fn options_without_effect(&self) -> Vec<&'static str> {
         let mut names = Vec::new();
-        if !self.links.is_empty() {
+        if  /* ~ changed by cargo-mutants ~ */self.links.is_empty() {
             names.push("links");
         }
         if self.search_help.is_some() {
             names.push("search_help");
         }
         if self.empty_value.is_some() {
             names.push("empty_value");
         }
```
</mutant>

<mutant id="M010" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `!=`, une action sur `is_active` produit l'erreur « own rules » pour chaque drapeau de rang, mais plus pour `is_active`. `an_action_outside_fields_is_refused` ne vérifie que « not written by the form », et aucun test d'acceptation sur la table des comptes ne déclare d'action.
à faire : dans le module `tests` de `model_admin.rs`, sur `an_action_outside_fields_is_refused` (action sur `IsActive`), ajouter `assert!(error.contains("`is_active` has its own rules"))` et `assert!(!error.contains("`is_superuser` has its own rules"))`.
</analyse>
fichier : `runique/src/admin/builder/model_admin.rs` (ligne 215 dans les sources figées)
fonction : `ModelAdmin<E, F>::validate`
mutation : replace == with != in ModelAdmin<E, F>::validate
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/model_admin.rs -F 'replace == with != in ModelAdmin<E, F>::validate'`

```diff
@@ -207,17 +207,17 @@
         }
         if let Err(e) = self.form.validate() {
             errors.push(e);
         }
         if E::IS_ACCOUNT_TABLE {
             // A rank and the activation have their own rules (the rank rule,
             // `activated_at`): never a grouped action.
             for name in RANK_FLAGS.iter().chain(["is_active"].iter()) {
-                if self.list.actions.iter().any(|a| a.col.as_str() == *name) {
+                if self.list.actions.iter().any(|a| a.col.as_str() != /* ~ changed by cargo-mutants ~ */ *name) {
                     errors.push(crate::translation::tf(
                         runique_i18n::keys::framework::build::error::ADMIN_ACTION_OWN_RULES,
                         &[name],
                     ));
                 }
             }
             for flag in RANK_FLAGS {
                 if self.form.has_field(flag) {
```
</mutant>

<mutant id="M011" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : quand un champ déclaré manque à un formulaire donné à `with_form`, le mutant renvoie le message du formulaire du modèle (`ADMIN_FIELD_NOT_IN_MODEL_FORM`) au lieu de `ADMIN_FIELD_NOT_IN_CUSTOM_FORM` ; aucun test ne combine `with_form` et un `.form(fields)` hors du formulaire.
à faire : dans le module `tests` de `model_admin.rs` : `ModelAdmin::<article::Entity>::new().form(|f| f.fields([Title, Status])).with_form::<Maison>()` (formulaire `Maison` = title et summary) ; `validate()` renvoie une erreur qui contient "`status` is not a field of the form given to `with_form`" et ne contient pas "model's form".
</analyse>
fichier : `runique/src/admin/builder/model_admin.rs` (ligne 272 dans les sources figées)
fonction : `ModelAdmin<E, F>::validate`
mutation : replace match guard self.custom_form with false in ModelAdmin<E, F>::validate
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/model_admin.rs -F 'replace match guard self\.custom_form with false in ModelAdmin<E, F>::validate'`

```diff
@@ -264,17 +264,17 @@
         // Each declared column needs its field in the admin's form (the
         // model's, or the one given to `with_form`), one that can hold the
         // column's type: checked once here, not on every write.
         let mut model_form = crate::forms::Forms::new("");
         <F as crate::forms::FormAccess>::register_fields(&mut model_form);
         for col in self.form.field_columns() {
             let name = col.as_str();
             match model_form.fields.get(name) {
-                None if self.custom_form => errors.push(crate::translation::tf(
+                None if false /* ~ changed by cargo-mutants ~ */ => errors.push(crate::translation::tf(
                     runique_i18n::keys::framework::build::error::ADMIN_FIELD_NOT_IN_CUSTOM_FORM,
                     &[name],
                 )),
                 None => errors.push(crate::translation::tf(
                     runique_i18n::keys::framework::build::error::ADMIN_FIELD_NOT_IN_MODEL_FORM,
                     &[name],
                 )),
                 Some(field) if !field.accepts_column(col.def().get_column_type()) => {
```
</mutant>

<mutant id="M012" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `||`, tout champ non secret d'un formulaire donné à `with_form` sur la table des comptes est refusé comme « rank flag ». Le seul test (`a_rank_flag_in_a_given_form_is_refused_on_the_account_table`) vérifie la présence de `is_superuser`, pas l'absence de `username` et `email`.
à faire : dans ce test, ajouter `assert!(!error.contains("`username` is a rank flag"))` et la même chose pour `email`.
</analyse>
fichier : `runique/src/admin/builder/model_admin.rs` (ligne 312 dans les sources figées)
fonction : `ModelAdmin<E, F>::validate`
mutation : replace && with || in ModelAdmin<E, F>::validate
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/model_admin.rs -F 'replace && with \|\| in ModelAdmin<E, F>::validate'`

```diff
@@ -304,17 +304,17 @@
                     }
                     continue;
                 };
                 if E::SECRET.iter().any(|s| s.as_str() == name) {
                     errors.push(crate::translation::tf(
                         runique_i18n::keys::framework::build::error::ADMIN_WITH_FORM_SECRET,
                         &[name],
                     ));
-                } else if E::IS_ACCOUNT_TABLE && RANK_FLAGS.contains(&name) {
+                } else if E::IS_ACCOUNT_TABLE || /* ~ changed by cargo-mutants ~ */ RANK_FLAGS.contains(&name) {
                     errors.push(crate::translation::tf(
                         runique_i18n::keys::framework::build::error::ADMIN_WITH_FORM_RANK_FLAG,
                         &[name],
                     ));
                 } else if !field.accepts_column(col.def().get_column_type()) {
                     errors.push(crate::translation::tf(
                         runique_i18n::keys::framework::build::error::ADMIN_WITH_FORM_CANNOT_HOLD_TYPE,
                         &[name],
```
</mutant>

<mutant id="M013" module="admin" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `page = query.page.max(1)` et `page_size >= 1` ; sur la page 1, aucune ligne signifie un ensemble filtré vide, donc `count()` vaut 0 comme la branche `None => 0`. Seule une requête de plus est faite.
à faire : `exclude_re` : `'replace match guard page > 1 with true in ModelAdmin<E, F>::fetch_list'`
</analyse>
fichier : `runique/src/admin/builder/model_admin.rs` (ligne 412 dans les sources figées)
fonction : `ModelAdmin<E, F>::fetch_list`
mutation : replace match guard page > 1 with true in ModelAdmin<E, F>::fetch_list
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/model_admin.rs -F 'replace match guard page > 1 with true in ModelAdmin<E, F>::fetch_list'`

```diff
@@ -404,17 +404,17 @@
             .limit(page_size)
             .offset((page - 1).saturating_mul(page_size))
             .into_model::<ListRow>()
             .all(&**db)
             .await?;
 
         let total = match rows.first() {
             Some(row) => u64::try_from(row.total).unwrap_or(0),
-            None if page > 1 => {
+            None if true /* ~ changed by cargo-mutants ~ */ => {
                 list.filtered(backend, proof.conditions(), query)
                     .count(&**db)
                     .await?
             }
             None => 0,
         };
 
         let rows = rows
```
</mutant>

<mutant id="M014" module="admin" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `page >= 1` est toujours vrai (`page = query.page.max(1)`) : même cas que M013.
à faire : `exclude_re` : `'model_admin\.rs:\d+:26: replace > with >= in ModelAdmin<E, F>::fetch_list'` (colonne 26 de la ligne 412 dans 8c67c0cc ; ne pas exclure les autres `>` de `fetch_list`, voir M015).
</analyse>
fichier : `runique/src/admin/builder/model_admin.rs` (ligne 412 dans les sources figées)
fonction : `ModelAdmin<E, F>::fetch_list`
mutation : replace > with >= in ModelAdmin<E, F>::fetch_list
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/model_admin.rs -F 'replace > with >= in ModelAdmin<E, F>::fetch_list'`

```diff
@@ -404,17 +404,17 @@
             .limit(page_size)
             .offset((page - 1).saturating_mul(page_size))
             .into_model::<ListRow>()
             .all(&**db)
             .await?;
 
         let total = match rows.first() {
             Some(row) => u64::try_from(row.total).unwrap_or(0),
-            None if page > 1 => {
+            None if page >= /* ~ changed by cargo-mutants ~ */ 1 => {
                 list.filtered(backend, proof.conditions(), query)
                     .count(&**db)
                     .await?
             }
             None => 0,
         };
 
         let rows = rows
```
</mutant>

<mutant id="M015" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `filter_values` lit `size + 1` valeurs ; avec `>=`, un groupe qui a exactement `size` valeurs annonce une page suivante. `a_filter_pages_its_values` n'essaie que 3 valeurs avec une taille de 2 (3 > 2, puis 1 < 2), jamais une égalité.
à faire : dans `a_filter_pages_its_values` (`model_admin.rs`), ajouter un appel avec `filter_size: Some(3)` sur les 3 valeurs de la fixture : `(values.len(), page, has_next) == (3, 1, false)`.
</analyse>
fichier : `runique/src/admin/builder/model_admin.rs` (ligne 457 dans les sources figées)
fonction : `ModelAdmin<E, F>::fetch_list`
mutation : replace > with >= in ModelAdmin<E, F>::fetch_list
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/model_admin.rs -F 'replace > with >= in ModelAdmin<E, F>::fetch_list'`

```diff
@@ -449,17 +449,17 @@
             let mut filter_page = query.filter_page(col.as_str());
             let mut values = fetch(filter_page).await?;
             // A page past the last (an old link, values gone since): the
             // first page instead of an empty group with no way back.
             if values.is_empty() && filter_page > 1 {
                 filter_page = 1;
                 values = fetch(1).await?;
             }
-            let has_next = values.len() as u64 > size;
+            let has_next = values.len() as u64 >= /* ~ changed by cargo-mutants ~ */ size;
             values.truncate(usize::try_from(size).unwrap_or(usize::MAX));
             filters.push(ListFilter {
                 column: col.as_str(),
                 values,
                 page: filter_page,
                 size,
                 has_next,
             });
```
</mutant>

<mutant id="M016" module="admin" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `filter_page` vaut toujours au moins 1 (`filter_page` renvoie 1 par défaut, et `from_params` ne garde `fpage_` que si `n > 1`). Avec `>=`, une page 1 vide est relue et reste vide, avec `filter_page = 1` inchangé.
à faire : `exclude_re` : `'model_admin\.rs:\d+:49: replace > with >= in ModelAdmin<E, F>::fetch_list'` (colonne 49 de la ligne 453 dans 8c67c0cc).
</analyse>
fichier : `runique/src/admin/builder/model_admin.rs` (ligne 453 dans les sources figées)
fonction : `ModelAdmin<E, F>::fetch_list`
mutation : replace > with >= in ModelAdmin<E, F>::fetch_list
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/model_admin.rs -F 'replace > with >= in ModelAdmin<E, F>::fetch_list'`

```diff
@@ -445,17 +445,17 @@
                 ListConfig::<E>::filter_values(backend, proof.conditions(), *col, page, size)
                     .into_tuple::<String>()
                     .all(&**db)
             };
             let mut filter_page = query.filter_page(col.as_str());
             let mut values = fetch(filter_page).await?;
             // A page past the last (an old link, values gone since): the
             // first page instead of an empty group with no way back.
-            if values.is_empty() && filter_page > 1 {
+            if values.is_empty() && filter_page >= /* ~ changed by cargo-mutants ~ */ 1 {
                 filter_page = 1;
                 values = fetch(1).await?;
             }
             let has_next = values.len() as u64 > size;
             values.truncate(usize::try_from(size).unwrap_or(usize::MAX));
             filters.push(ListFilter {
                 column: col.as_str(),
                 values,
```
</mutant>

<mutant id="M017" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : sans le `!`, les champs déclarés ne sont plus triés dans l'ordre de `.form(fields)` et gardent l'ordre d'enregistrement du formulaire. Aucun test ne déclare un ordre différent de cet ordre (l'e2e déclare `[Title, Code, Flag]`, sans doute l'ordre du formulaire) ni ne vérifie l'ordre.
à faire : dans le module `tests` de `model_admin.rs` : `.form(|f| f.fields([Summary, Title]))` sur `article`, `register_fields` d'`ArticleForm`, puis `shape_for_create(.., &ColumnRights::All)` ; les clés hors csrf et form_name valent `["summary", "title"]`.
</analyse>
fichier : `runique/src/admin/builder/model_admin.rs` (ligne 580 dans les sources figées)
fonction : `ModelAdmin<E, F>::shape`
mutation : delete ! in ModelAdmin<E, F>::shape
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/model_admin.rs -F 'delete ! in ModelAdmin<E, F>::shape'`

```diff
@@ -572,17 +572,17 @@
         form: &mut Forms,
         shown: impl Fn(&str) -> bool,
         writable: impl Fn(&str) -> bool,
     ) {
         let kept = |name: &str| self.form.is_empty() || self.form.has_field(name);
         form.fields.retain(|name, _| {
             name == CSRF_TOKEN_KEY || name == FORM_NAME_KEY || (kept(name) && shown(name))
         });
-        if !self.form.is_empty() {
+        if  /* ~ changed by cargo-mutants ~ */self.form.is_empty() {
             let position = |name: &str| {
                 self.form
                     .field_columns()
                     .iter()
                     .position(|c| c.as_str() == name)
             };
             form.fields
                 .sort_by(|a, _, b, _| position(a).cmp(&position(b)));
```
</mutant>

<mutant id="M018" module="admin" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : avec `&&`, les champs csrf et form_name ne sont plus sautés : ils peuvent être verrouillés (`set_readonly`), et `label_of` ne trouve rien pour eux. Leurs gabarits (`base_hidden.html`, `base_form_name.html`) ignorent `readonly`, `FORM_NAME_KEY` n'est jamais rempli depuis la requête, et le CSRF est vérifié en amont par Prisme. Le verrou ne touche que `save`, `change` et l'historique, qui écartent déjà ces deux clés. Pas certain à 100 % : à confirmer par `rejouer` après l'exclusion.
à faire : `exclude_re` : `'model_admin\.rs:\d+:39: replace \|\| with && in ModelAdmin<E, F>::shape'` (colonne 39 de la ligne 591 ; le `||` du `retain`, en colonne 36, reste testé).
</analyse>
fichier : `runique/src/admin/builder/model_admin.rs` (ligne 591 dans les sources figées)
fonction : `ModelAdmin<E, F>::shape`
mutation : replace || with && in ModelAdmin<E, F>::shape
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/model_admin.rs -F 'replace \|\| with && in ModelAdmin<E, F>::shape'`

```diff
@@ -583,17 +583,17 @@
                     .field_columns()
                     .iter()
                     .position(|c| c.as_str() == name)
             };
             form.fields
                 .sort_by(|a, _, b, _| position(a).cmp(&position(b)));
         }
         for (name, field) in form.fields.iter_mut() {
-            if name == CSRF_TOKEN_KEY || name == FORM_NAME_KEY {
+            if name == CSRF_TOKEN_KEY && /* ~ changed by cargo-mutants ~ */ name == FORM_NAME_KEY {
                 continue;
             }
             if !writable(name) {
                 field.set_readonly(true, None);
             }
             if let Some(label) = self.form.label_of(name) {
                 field.set_label(label);
             }
```
</mutant>

<mutant id="M019" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `!=`, `position` renvoie l'indice de la première autre colonne, ce qui inverse ou mélange l'ordre déclaré (pour `[A, B]`, l'ordre devient B, A). Aucun test ne vérifie l'ordre des champs.
à faire : le test de M017 (`["summary", "title"]` attendu ; le mutant donne `["title", "summary"]`).
</analyse>
fichier : `runique/src/admin/builder/model_admin.rs` (ligne 585 dans les sources figées)
fonction : `ModelAdmin<E, F>::shape`
mutation : replace == with != in ModelAdmin<E, F>::shape
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/model_admin.rs -F 'replace == with != in ModelAdmin<E, F>::shape'`

```diff
@@ -577,17 +577,17 @@
         form.fields.retain(|name, _| {
             name == CSRF_TOKEN_KEY || name == FORM_NAME_KEY || (kept(name) && shown(name))
         });
         if !self.form.is_empty() {
             let position = |name: &str| {
                 self.form
                     .field_columns()
                     .iter()
-                    .position(|c| c.as_str() == name)
+                    .position(|c| c.as_str() != /* ~ changed by cargo-mutants ~ */ name)
             };
             form.fields
                 .sort_by(|a, _, b, _| position(a).cmp(&position(b)));
         }
         for (name, field) in form.fields.iter_mut() {
             if name == CSRF_TOKEN_KEY || name == FORM_NAME_KEY {
                 continue;
             }
```
</mutant>

<mutant id="M020" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `visible_to` n'est testé (`the_navigation_lists_only_the_models_a_right_opens`) qu'avec le seul droit `create`, plus le superuser et l'absence de droit. Chaque mutant `||`→`&&` ne change le résultat que si un seul des deux droits voisins est accordé (ici `update_own` seul ou `delete` seul).
à faire : dans le module `tests` de `runique/src/admin/builder/site.rs` : pour i dans 0..7, `staff(pk(10), "notes", droits avec seulement l'indice i à true)` ; `nav_keys(&site, &user, &[]) == ["notes"]`. Ce seul test tue M020 à M024.
</analyse>
fichier : `runique/src/admin/builder/registered.rs` (ligne 269 dans les sources figées)
fonction : `<impl RegisteredModel for ModelAdmin<E, F>>::visible_to`
mutation : replace || with && in <impl RegisteredModel for ModelAdmin<E, F>>::visible_to
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/registered.rs -F 'replace \|\| with && in <impl RegisteredModel for ModelAdmin<E, F>>::visible_to'`

```diff
@@ -261,17 +261,17 @@
 
     fn visible_to(&self, user: &CurrentUser) -> bool {
         let rights = self.rights(user);
         rights.can_create
             || rights.can_read
             || rights.can_read_own
             || rights.can_update
             || rights.can_update_own
-            || rights.can_delete
+            && /* ~ changed by cargo-mutants ~ */ rights.can_delete
             || rights.can_delete_own
     }
 
     fn keeps_account_rules(&self) -> bool {
         use sea_orm::EntityName;
         E::default().table_name() == crate::auth::user::Entity.table_name()
             && E::KEY == <crate::auth::user::Entity as ModelMeta>::KEY
             && E::IS_ACCOUNT_TABLE
```
</mutant>

<mutant id="M021" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M020 (`delete` seul ou `delete_own` seul).
à faire : voir M020.
</analyse>
fichier : `runique/src/admin/builder/registered.rs` (ligne 270 dans les sources figées)
fonction : `<impl RegisteredModel for ModelAdmin<E, F>>::visible_to`
mutation : replace || with && in <impl RegisteredModel for ModelAdmin<E, F>>::visible_to
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/registered.rs -F 'replace \|\| with && in <impl RegisteredModel for ModelAdmin<E, F>>::visible_to'`

```diff
@@ -262,17 +262,17 @@
     fn visible_to(&self, user: &CurrentUser) -> bool {
         let rights = self.rights(user);
         rights.can_create
             || rights.can_read
             || rights.can_read_own
             || rights.can_update
             || rights.can_update_own
             || rights.can_delete
-            || rights.can_delete_own
+            && /* ~ changed by cargo-mutants ~ */ rights.can_delete_own
     }
 
     fn keeps_account_rules(&self) -> bool {
         use sea_orm::EntityName;
         E::default().table_name() == crate::auth::user::Entity.table_name()
             && E::KEY == <crate::auth::user::Entity as ModelMeta>::KEY
             && E::IS_ACCOUNT_TABLE
             && E::IS_FRAMEWORK_TABLE
```
</mutant>

<mutant id="M022" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M020 (`update` seul ou `update_own` seul).
à faire : voir M020.
</analyse>
fichier : `runique/src/admin/builder/registered.rs` (ligne 268 dans les sources figées)
fonction : `<impl RegisteredModel for ModelAdmin<E, F>>::visible_to`
mutation : replace || with && in <impl RegisteredModel for ModelAdmin<E, F>>::visible_to
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/registered.rs -F 'replace \|\| with && in <impl RegisteredModel for ModelAdmin<E, F>>::visible_to'`

```diff
@@ -260,17 +260,17 @@
     }
 
     fn visible_to(&self, user: &CurrentUser) -> bool {
         let rights = self.rights(user);
         rights.can_create
             || rights.can_read
             || rights.can_read_own
             || rights.can_update
-            || rights.can_update_own
+            && /* ~ changed by cargo-mutants ~ */ rights.can_update_own
             || rights.can_delete
             || rights.can_delete_own
     }
 
     fn keeps_account_rules(&self) -> bool {
         use sea_orm::EntityName;
         E::default().table_name() == crate::auth::user::Entity.table_name()
             && E::KEY == <crate::auth::user::Entity as ModelMeta>::KEY
```
</mutant>

<mutant id="M023" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M020 (`read` seul ou `read_own` seul).
à faire : voir M020.
</analyse>
fichier : `runique/src/admin/builder/registered.rs` (ligne 266 dans les sources figées)
fonction : `<impl RegisteredModel for ModelAdmin<E, F>>::visible_to`
mutation : replace || with && in <impl RegisteredModel for ModelAdmin<E, F>>::visible_to
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/registered.rs -F 'replace \|\| with && in <impl RegisteredModel for ModelAdmin<E, F>>::visible_to'`

```diff
@@ -258,17 +258,17 @@
             .or(schema.verbose_name)
             .unwrap_or_else(|| readable(E::KEY))
     }
 
     fn visible_to(&self, user: &CurrentUser) -> bool {
         let rights = self.rights(user);
         rights.can_create
             || rights.can_read
-            || rights.can_read_own
+            && /* ~ changed by cargo-mutants ~ */ rights.can_read_own
             || rights.can_update
             || rights.can_update_own
             || rights.can_delete
             || rights.can_delete_own
     }
 
     fn keeps_account_rules(&self) -> bool {
         use sea_orm::EntityName;
```
</mutant>

<mutant id="M024" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M020 (`read_own` seul ou `update` seul).
à faire : voir M020.
</analyse>
fichier : `runique/src/admin/builder/registered.rs` (ligne 267 dans les sources figées)
fonction : `<impl RegisteredModel for ModelAdmin<E, F>>::visible_to`
mutation : replace || with && in <impl RegisteredModel for ModelAdmin<E, F>>::visible_to
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/registered.rs -F 'replace \|\| with && in <impl RegisteredModel for ModelAdmin<E, F>>::visible_to'`

```diff
@@ -259,17 +259,17 @@
             .unwrap_or_else(|| readable(E::KEY))
     }
 
     fn visible_to(&self, user: &CurrentUser) -> bool {
         let rights = self.rights(user);
         rights.can_create
             || rights.can_read
             || rights.can_read_own
-            || rights.can_update
+            && /* ~ changed by cargo-mutants ~ */ rights.can_update
             || rights.can_update_own
             || rights.can_delete
             || rights.can_delete_own
     }
 
     fn keeps_account_rules(&self) -> bool {
         use sea_orm::EntityName;
         E::default().table_name() == crate::auth::user::Entity.table_name()
```
</mutant>

<mutant id="M025" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `keeps_account_rules` n'est testé que par `the_accounts_cant_be_replaced_by_another_table` avec `note::Entity`, qui n'a aucun des cinq critères : chaque `&&`→`||` donne encore `false`. Il faut des entités qui ont une partie des critères seulement. Ici, une table avec un secret `password` suffit.
à faire : dans le module `tests` de `site.rs` : `AdminSite::default().accounts_users(ModelAdmin::<E>::new())` avec une entité de test (comme `article` de model_admin.rs : table `articles`, `SECRET = [Password]`) ; `check()` doit contenir "must be the `eihwaz_users` table".
</analyse>
fichier : `runique/src/admin/builder/registered.rs` (ligne 279 dans les sources figées)
fonction : `<impl RegisteredModel for ModelAdmin<E, F>>::keeps_account_rules`
mutation : replace && with || in <impl RegisteredModel for ModelAdmin<E, F>>::keeps_account_rules
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/registered.rs -F 'replace && with \|\| in <impl RegisteredModel for ModelAdmin<E, F>>::keeps_account_rules'`

```diff
@@ -271,17 +271,17 @@
     }
 
     fn keeps_account_rules(&self) -> bool {
         use sea_orm::EntityName;
         E::default().table_name() == crate::auth::user::Entity.table_name()
             && E::KEY == <crate::auth::user::Entity as ModelMeta>::KEY
             && E::IS_ACCOUNT_TABLE
             && E::IS_FRAMEWORK_TABLE
-            && E::SECRET.iter().any(|c| c.as_str() == "password")
+            || /* ~ changed by cargo-mutants ~ */ E::SECRET.iter().any(|c| c.as_str() == "password")
     }
 
     fn count_query(&self, db: &ADb, user: &CurrentUser) -> Option<SelectStatement> {
         use crate::auth::gate::Guarded;
         use sea_orm::{
             QueryFilter, QuerySelect, QueryTrait,
             sea_query::{Asterisk, Expr, Func, SimpleExpr},
         };
```
</mutant>

<mutant id="M026" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M025 ; il faut une entité `IS_FRAMEWORK_TABLE = true` avec un secret `password`, mais une autre table.
à faire : comme M025, avec une entité de test `IS_FRAMEWORK_TABLE = true, SECRET = [password]`, table et clé autres que `eihwaz_users` et `users` : l'erreur est attendue.
</analyse>
fichier : `runique/src/admin/builder/registered.rs` (ligne 278 dans les sources figées)
fonction : `<impl RegisteredModel for ModelAdmin<E, F>>::keeps_account_rules`
mutation : replace && with || in <impl RegisteredModel for ModelAdmin<E, F>>::keeps_account_rules
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/registered.rs -F 'replace && with \|\| in <impl RegisteredModel for ModelAdmin<E, F>>::keeps_account_rules'`

```diff
@@ -270,17 +270,17 @@
             || rights.can_delete_own
     }
 
     fn keeps_account_rules(&self) -> bool {
         use sea_orm::EntityName;
         E::default().table_name() == crate::auth::user::Entity.table_name()
             && E::KEY == <crate::auth::user::Entity as ModelMeta>::KEY
             && E::IS_ACCOUNT_TABLE
-            && E::IS_FRAMEWORK_TABLE
+            || /* ~ changed by cargo-mutants ~ */ E::IS_FRAMEWORK_TABLE
             && E::SECRET.iter().any(|c| c.as_str() == "password")
     }
 
     fn count_query(&self, db: &ADb, user: &CurrentUser) -> Option<SelectStatement> {
         use crate::auth::gate::Guarded;
         use sea_orm::{
             QueryFilter, QuerySelect, QueryTrait,
             sea_query::{Asterisk, Expr, Func, SimpleExpr},
```
</mutant>

<mutant id="M027" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M025 ; il faut `IS_ACCOUNT_TABLE && IS_FRAMEWORK_TABLE && password`, sur une autre table.
à faire : une entité de test `IS_ACCOUNT_TABLE = true, IS_FRAMEWORK_TABLE = true, SECRET = [password]` sur une autre table et une autre clé tue M025, M026 et M027 d'un coup : l'erreur est attendue.
</analyse>
fichier : `runique/src/admin/builder/registered.rs` (ligne 277 dans les sources figées)
fonction : `<impl RegisteredModel for ModelAdmin<E, F>>::keeps_account_rules`
mutation : replace && with || in <impl RegisteredModel for ModelAdmin<E, F>>::keeps_account_rules
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/registered.rs -F 'replace && with \|\| in <impl RegisteredModel for ModelAdmin<E, F>>::keeps_account_rules'`

```diff
@@ -269,17 +269,17 @@
             || rights.can_delete
             || rights.can_delete_own
     }
 
     fn keeps_account_rules(&self) -> bool {
         use sea_orm::EntityName;
         E::default().table_name() == crate::auth::user::Entity.table_name()
             && E::KEY == <crate::auth::user::Entity as ModelMeta>::KEY
-            && E::IS_ACCOUNT_TABLE
+            || /* ~ changed by cargo-mutants ~ */ E::IS_ACCOUNT_TABLE
             && E::IS_FRAMEWORK_TABLE
             && E::SECRET.iter().any(|c| c.as_str() == "password")
     }
 
     fn count_query(&self, db: &ADb, user: &CurrentUser) -> Option<SelectStatement> {
         use crate::auth::gate::Guarded;
         use sea_orm::{
             QueryFilter, QuerySelect, QueryTrait,
```
</mutant>

<mutant id="M028" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M025 ; avec `A || (...)`, une entité nommée `eihwaz_users` mais d'une autre clé, ou non marquée compte, passe.
à faire : une entité de test `table_name = "eihwaz_users"` avec `KEY = "autre"` (constantes par défaut) donnée à `accounts_users` : l'erreur est attendue.
</analyse>
fichier : `runique/src/admin/builder/registered.rs` (ligne 276 dans les sources figées)
fonction : `<impl RegisteredModel for ModelAdmin<E, F>>::keeps_account_rules`
mutation : replace && with || in <impl RegisteredModel for ModelAdmin<E, F>>::keeps_account_rules
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/registered.rs -F 'replace && with \|\| in <impl RegisteredModel for ModelAdmin<E, F>>::keeps_account_rules'`

```diff
@@ -268,17 +268,17 @@
             || rights.can_update_own
             || rights.can_delete
             || rights.can_delete_own
     }
 
     fn keeps_account_rules(&self) -> bool {
         use sea_orm::EntityName;
         E::default().table_name() == crate::auth::user::Entity.table_name()
-            && E::KEY == <crate::auth::user::Entity as ModelMeta>::KEY
+            || /* ~ changed by cargo-mutants ~ */ E::KEY == <crate::auth::user::Entity as ModelMeta>::KEY
             && E::IS_ACCOUNT_TABLE
             && E::IS_FRAMEWORK_TABLE
             && E::SECRET.iter().any(|c| c.as_str() == "password")
     }
 
     fn count_query(&self, db: &ADb, user: &CurrentUser) -> Option<SelectStatement> {
         use crate::auth::gate::Guarded;
         use sea_orm::{
```
</mutant>

<mutant id="M029" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `detail_order` alimente `detail_columns` du gabarit `blocks/detail/fields.html`. Les tests e2e de la page détail (`the_list_and_the_detail_link_to_each_other_by_name`, `the_detail_buttons_follow_the_rights_of_the_account`) ne vérifient que les liens, jamais les valeurs de la ligne.
à faire : dans `runique/tests/app/test_declared_admin_routes.rs`, dans `the_list_and_the_detail_link_to_each_other_by_name`, vérifier que le corps du détail contient la valeur `seed` de `title` (de préférence en cellule, par exemple `>seed<`, pour ne pas confondre avec le `<title>`).
</analyse>
fichier : `runique/src/admin/builder/registered.rs` (ligne 362 dans les sources figées)
fonction : `<impl RegisteredModel for ModelAdmin<E, F>>::detail_order`
mutation : replace <impl RegisteredModel for ModelAdmin<E, F>>::detail_order -> Vec<&'static str> with vec![]
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/registered.rs -F 'replace <impl RegisteredModel for ModelAdmin<E, F>>::detail_order -> Vec<&'static str> with vec!\[\]'`

```diff
@@ -354,17 +354,17 @@
     async fn detail(&self, db: &ADb, user: &CurrentUser, id: &str) -> Result<Value, AdminError> {
         let not_found = || AdminError::Refused(Refusal::new(RefusalReason::NotFound));
         let id = id.parse::<PkOf<E>>().map_err(|_| not_found())?;
         let proof = authorize_view::<E>(&GateCtx { db, user }, id)?;
         self.fetch_detail(db, &proof).await?.ok_or_else(not_found)
     }
 
     fn detail_order(&self) -> Vec<&'static str> {
-        self.detail_columns().iter().map(|c| c.as_str()).collect()
+        vec![] /* ~ changed by cargo-mutants ~ */
     }
 
     async fn create(&self, req: &Request, user: &CurrentUser) -> Result<FormOutcome, AdminError> {
         let db = &req.engine.db;
         authorize_create::<E>(&GateCtx { db, user })?;
 
         let mut form = req.form::<F>(form_names::CREATE);
         let forms = form.forms_mut();
```
</mutant>

<mutant id="M030" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M029 ; `""` est écarté par `readable_in_order`, la page ne montre donc aucune colonne.
à faire : voir M029.
</analyse>
fichier : `runique/src/admin/builder/registered.rs` (ligne 362 dans les sources figées)
fonction : `<impl RegisteredModel for ModelAdmin<E, F>>::detail_order`
mutation : replace <impl RegisteredModel for ModelAdmin<E, F>>::detail_order -> Vec<&'static str> with vec![""]
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/registered.rs -F 'replace <impl RegisteredModel for ModelAdmin<E, F>>::detail_order -> Vec<&'static str> with vec!\[""\]'`

```diff
@@ -354,17 +354,17 @@
     async fn detail(&self, db: &ADb, user: &CurrentUser, id: &str) -> Result<Value, AdminError> {
         let not_found = || AdminError::Refused(Refusal::new(RefusalReason::NotFound));
         let id = id.parse::<PkOf<E>>().map_err(|_| not_found())?;
         let proof = authorize_view::<E>(&GateCtx { db, user }, id)?;
         self.fetch_detail(db, &proof).await?.ok_or_else(not_found)
     }
 
     fn detail_order(&self) -> Vec<&'static str> {
-        self.detail_columns().iter().map(|c| c.as_str()).collect()
+        vec![""] /* ~ changed by cargo-mutants ~ */
     }
 
     async fn create(&self, req: &Request, user: &CurrentUser) -> Result<FormOutcome, AdminError> {
         let db = &req.engine.db;
         authorize_create::<E>(&GateCtx { db, user })?;
 
         let mut form = req.form::<F>(form_names::CREATE);
         let forms = form.forms_mut();
```
</mutant>

<mutant id="M031" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M029 (même effet avec "xyzzy").
à faire : voir M029.
</analyse>
fichier : `runique/src/admin/builder/registered.rs` (ligne 362 dans les sources figées)
fonction : `<impl RegisteredModel for ModelAdmin<E, F>>::detail_order`
mutation : replace <impl RegisteredModel for ModelAdmin<E, F>>::detail_order -> Vec<&'static str> with vec!["xyzzy"]
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/registered.rs -F 'replace <impl RegisteredModel for ModelAdmin<E, F>>::detail_order -> Vec<&'static str> with vec!\["xyzzy"\]'`

```diff
@@ -354,17 +354,17 @@
     async fn detail(&self, db: &ADb, user: &CurrentUser, id: &str) -> Result<Value, AdminError> {
         let not_found = || AdminError::Refused(Refusal::new(RefusalReason::NotFound));
         let id = id.parse::<PkOf<E>>().map_err(|_| not_found())?;
         let proof = authorize_view::<E>(&GateCtx { db, user }, id)?;
         self.fetch_detail(db, &proof).await?.ok_or_else(not_found)
     }
 
     fn detail_order(&self) -> Vec<&'static str> {
-        self.detail_columns().iter().map(|c| c.as_str()).collect()
+        vec!["xyzzy"] /* ~ changed by cargo-mutants ~ */
     }
 
     async fn create(&self, req: &Request, user: &CurrentUser) -> Result<FormOutcome, AdminError> {
         let db = &req.engine.db;
         authorize_create::<E>(&GateCtx { db, user })?;
 
         let mut form = req.form::<F>(form_names::CREATE);
         let forms = form.forms_mut();
```
</mutant>

<mutant id="M032" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `a_grouped_action_refuses_an_oversized_or_forged_request` envoie 500 fois le même id `1`. Le doublon fait échouer la suppression en tout-ou-rien, donc rien n'est supprimé même sans la limite : la limite de taille n'est pas vraiment testée.
à faire : dans `test_declared_admin_routes.rs`, créer 11 notes distinctes (taille de page par défaut 10) ; une suppression groupée des 11 ids ne supprime rien, une suppression de 10 ids existants les supprime. Le cas 10 tue `==` et `>=`, le cas 11 tue `==`.
</analyse>
fichier : `runique/src/admin/builder/registered.rs` (ligne 479 dans les sources figées)
fonction : `<impl RegisteredModel for ModelAdmin<E, F>>::bulk`
mutation : replace > with == in <impl RegisteredModel for ModelAdmin<E, F>>::bulk
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/registered.rs -F 'replace > with == in <impl RegisteredModel for ModelAdmin<E, F>>::bulk'`

```diff
@@ -471,17 +471,17 @@
         let Ok(ids) = ids else {
             return Ok(refused());
         };
         if ids.is_empty() {
             return Ok(BulkOutcome::Refused(
                 t(runique_i18n::keys::admin::bulk::error::NO_SELECTION).into_owned(),
             ));
         }
-        if ids.len() as u64 > self.list.default_page_size(site_page_size) {
+        if ids.len() as u64 == /* ~ changed by cargo-mutants ~ */ self.list.default_page_size(site_page_size) {
             return Ok(refused());
         }
         let action = value(BULK_ACTION);
         let change = if action == "delete" {
             BulkChange::Delete
         } else {
             let Some(declared) = action
                 .strip_prefix('a')
```
</mutant>

<mutant id="M033" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M032 ; `>=` refuse une sélection d'exactement une page, cas jamais essayé.
à faire : voir M032 (le cas 10 ids == `default_page_size` doit réussir).
</analyse>
fichier : `runique/src/admin/builder/registered.rs` (ligne 479 dans les sources figées)
fonction : `<impl RegisteredModel for ModelAdmin<E, F>>::bulk`
mutation : replace > with >= in <impl RegisteredModel for ModelAdmin<E, F>>::bulk
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/registered.rs -F 'replace > with >= in <impl RegisteredModel for ModelAdmin<E, F>>::bulk'`

```diff
@@ -471,17 +471,17 @@
         let Ok(ids) = ids else {
             return Ok(refused());
         };
         if ids.is_empty() {
             return Ok(BulkOutcome::Refused(
                 t(runique_i18n::keys::admin::bulk::error::NO_SELECTION).into_owned(),
             ));
         }
-        if ids.len() as u64 > self.list.default_page_size(site_page_size) {
+        if ids.len() as u64 >= /* ~ changed by cargo-mutants ~ */ self.list.default_page_size(site_page_size) {
             return Ok(refused());
         }
         let action = value(BULK_ACTION);
         let change = if action == "delete" {
             BulkChange::Delete
         } else {
             let Some(declared) = action
                 .strip_prefix('a')
```
</mutant>

<mutant id="M034" module="admin" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : `log_crud` n'émet qu'une ligne de log sur le canal `admin.crud`.
à faire : rien (un test demanderait de capturer `tracing` avec le canal activé, peu utile) ; sinon `exclude_re` : `'replace log_crud with \(\)'`.
</analyse>
fichier : `runique/src/admin/builder/registered.rs` (ligne 619 dans les sources figées)
fonction : `log_crud`
mutation : replace log_crud with ()
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/registered.rs -F 'replace log_crud with \(\)'`

```diff
@@ -611,25 +611,17 @@
     }
 }
 
 /// The form as the template reads it: its HTML, errors and fields.
 /// One line per write through the admin's forms, on the `admin.crud` channel.
 /// The detail of the change is in the history; a refusal's reason is logged by
 /// the gate.
 fn log_crud(resource: &'static str, outcome: &'static str) {
-    if let Some(level) = crate::log::log_level!(admin.crud) {
-        crate::runique_log!(
-            level,
-            resource,
-            outcome = %t(outcome),
-            "{}",
-            t(runique_i18n::keys::admin::log::WRITE)
-        );
-    }
+    () /* ~ changed by cargo-mutants ~ */
 }
 
 fn shown(form: &Forms) -> Value {
     serde_json::to_value(form).unwrap_or_default()
 }
 
 /// Validates the form sent, then saves it: under the admin's constraint,
 /// `save` writes through the gate. `Saved`, or the form back with its errors.
```
</mutant>

<mutant id="M035" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec le mutant, la page d'édition ne préremplit plus les champs liste (`E::LISTS`), et fait même une requête inutile quand il n'y en a pas. Aucun test e2e n'utilise de modèle à champ liste dans l'admin ; les tests unitaires ne couvrent que `shape_for_edit`.
à faire : dans `test_declared_admin_routes.rs` (ou un nouveau fichier `runique/tests/app/test_admin_list_fields.rs`), enregistrer un modèle à champ liste (comme `shelf` avec `genres: checkbox [enum(Genre)]`), insérer une ligne qui a `Roman`, puis GET `/{key}/1/edit` en superuser : la case `Roman` est cochée (`checked`) et `Policier` ne l'est pas.
</analyse>
fichier : `runique/src/admin/builder/registered.rs` (ligne 598 dans les sources figées)
fonction : `<impl RegisteredModel for ModelAdmin<E, F>>::edit`
mutation : delete ! in <impl RegisteredModel for ModelAdmin<E, F>>::edit
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/registered.rs -F 'delete ! in <impl RegisteredModel for ModelAdmin<E, F>>::edit'`

```diff
@@ -590,17 +590,17 @@
             row_param(form_names::UPDATE, self.pk_column()),
             id.to_string(),
         );
 
         if req.method.is_safe() {
             let mut row = self.fetch_detail(db, &view).await?.ok_or_else(not_found)?;
             // The row is read above under the proof's conditions; its lists
             // follow, only those the gate lets this account read.
-            if !lists.is_empty()
+            if  /* ~ changed by cargo-mutants ~ */lists.is_empty()
                 && let Some(read) = row.as_object_mut()
             {
                 for (name, values) in E::list_values(key, &**db).await? {
                     if lists.contains(&name) {
                         read.insert(name.to_string(), Value::String(values));
                     }
                 }
             }
```
</mutant>

<mutant id="M036" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : rien ne vérifie la config de l'admin des comptes servi par défaut (display, sortable, search, fields). Les tests de `site.rs` ne vérifient que sa présence et `check()`.
à faire : dans le module `tests` de `site.rs` : `let s = AdminSite::default().model("users").unwrap().boot_summary();` puis `assert_eq!((s.display, s.form_fields), (3, 3))` (username, email, is_active ; username, email et la clé). En e2e, à défaut : la liste `/secret-admin/users/list` contient un lien `sort_by=username`.
</analyse>
fichier : `runique/src/admin/builder/site.rs` (ligne 48 dans les sources figées)
fonction : `default_accounts`
mutation : replace default_accounts -> ModelAdmin<user::Entity> with ModelAdmin::new()
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/site.rs -F 'replace default_accounts -> ModelAdmin<user::Entity> with ModelAdmin::new\(\)'`

```diff
@@ -40,27 +40,17 @@
             groups: Box::new(default_groups()),
             overridden_views: HashMap::new(),
         }
     }
 }
 
 /// The framework's accounts admin, there without any declaration.
 fn default_accounts() -> ModelAdmin<user::Entity> {
-    ModelAdmin::new()
-        .list(|l| {
-            l.display([
-                user::Column::Username,
-                user::Column::Email,
-                user::Column::IsActive,
-            ])
-            .sortable([user::Column::Username])
-            .search([user::Column::Username, user::Column::Email])
-        })
-        .form(|f| f.fields([user::Column::Username, user::Column::Email]))
+    ModelAdmin::new() /* ~ changed by cargo-mutants ~ */
 }
 
 /// The framework's groups admin: a group's name and flags; its responsable
 /// is set by the gate, never typed.
 fn default_groups() -> ModelAdmin<crate::auth::permissions::group::Entity> {
     use crate::auth::permissions::group::Column;
     ModelAdmin::new()
         .list(|l| {
```
</mutant>

<mutant id="M037" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M036 (`ModelAdmin::from(Default::default())` donne la même config vide que `new()`).
à faire : voir M036.
</analyse>
fichier : `runique/src/admin/builder/site.rs` (ligne 48 dans les sources figées)
fonction : `default_accounts`
mutation : replace default_accounts -> ModelAdmin<user::Entity> with ModelAdmin::from(Default::default())
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/site.rs -F 'replace default_accounts -> ModelAdmin<user::Entity> with ModelAdmin::from\(Default::default\(\)\)'`

```diff
@@ -40,27 +40,17 @@
             groups: Box::new(default_groups()),
             overridden_views: HashMap::new(),
         }
     }
 }
 
 /// The framework's accounts admin, there without any declaration.
 fn default_accounts() -> ModelAdmin<user::Entity> {
-    ModelAdmin::new()
-        .list(|l| {
-            l.display([
-                user::Column::Username,
-                user::Column::Email,
-                user::Column::IsActive,
-            ])
-            .sortable([user::Column::Username])
-            .search([user::Column::Username, user::Column::Email])
-        })
-        .form(|f| f.fields([user::Column::Username, user::Column::Email]))
+    ModelAdmin::from(Default::default()) /* ~ changed by cargo-mutants ~ */
 }
 
 /// The framework's groups admin: a group's name and flags; its responsable
 /// is set by the gate, never typed.
 fn default_groups() -> ModelAdmin<crate::auth::permissions::group::Entity> {
     use crate::auth::permissions::group::Column;
     ModelAdmin::new()
         .list(|l| {
```
</mutant>

<mutant id="M038" module="admin" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : `project_models` n'est appelé que par `AdminStaging` pour l'avertissement de démarrage sur les options sans effet ; `has_project_models` est une fonction distincte.
à faire : test simple dans le module `tests` de `site.rs` : `AdminSite::default().register(ModelAdmin::<Entity>::new()).project_models().map(|m| m.key()).collect::<Vec<_>>() == ["notes"]`.
</analyse>
fichier : `runique/src/admin/builder/site.rs` (ligne 178 dans les sources figées)
fonction : `AdminSite::project_models`
mutation : replace AdminSite::project_models -> impl Iterator<Item =&dyn RegisteredModel> with ::std::iter::empty()
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/site.rs -F 'replace AdminSite::project_models -> impl Iterator<Item =&dyn RegisteredModel> with ::std::iter::empty\(\)'`

```diff
@@ -170,17 +170,17 @@
         error
     }
 
     /// Whether the project registered any model of its own, beyond the
     /// accounts the framework always serves.
     /// The models the project registered, without the framework's accounts
     /// and groups.
     pub(crate) fn project_models(&self) -> impl Iterator<Item = &dyn RegisteredModel> {
-        self.models.iter().map(|m| m.as_ref())
+        ::std::iter::empty() /* ~ changed by cargo-mutants ~ */
     }
 
     pub(crate) fn has_project_models(&self) -> bool {
         !self.models.is_empty()
     }
 
     /// How many rows of each model `user` may read, in one query: the
     /// gate's scope applies to every count, a model without the read right
```
</mutant>

<mutant id="M039" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : le mutant répond 200 avec un corps vide au lieu de 503 quand le compte ne peut être lu (erreur base). Aucun test ne provoque d'erreur dans `fresh_user`.
à faire : dans le module `declared_route_constraint_tests` de `runique/src/admin/middleware/access.rs` : `engine()`, puis `DROP TABLE eihwaz_users` sur `engine.db`, puis `call(engine, Some(pk(1)))` ; le statut attendu est `StatusCode::SERVICE_UNAVAILABLE`.
</analyse>
fichier : `runique/src/admin/middleware/access.rs` (ligne 187 dans les sources figées)
fonction : `account_not_read`
mutation : replace account_not_read -> Response with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/admin/middleware/access.rs -F 'replace account_not_read -> Response with Default::default\(\)'`

```diff
@@ -179,23 +179,17 @@
     };
     load_rights(&engine.db, &mut user).await;
     Ok(Some(user))
 }
 
 /// The answer to a request whose account could not be read: its session is
 /// left open, the page asks to come back.
 fn account_not_read(user_id: Pk, error: &DbErr) -> Response {
-    crate::runique_log!(
-        Level::WARN,
-        user_id = %user_id,
-        error = %error,
-        "{}", crate::translation::t(runique_i18n::keys::framework::auth::log::ADMIN_ACCOUNT_NOT_READ)
-    );
-    axum::http::StatusCode::SERVICE_UNAVAILABLE.into_response()
+    Default::default() /* ~ changed by cargo-mutants ~ */
 }
 
 /// Middleware of the routes declared `admin` in `urlpatterns!`: the account and
 /// rights read fresh, as on the admin's pages. These routes live at the site's
 /// own paths, so nothing here may show the admin's prefix to a stranger or end
 /// a site session.
 ///
 /// - Signed in with admin access → the handler.
```
</mutant>

<mutant id="M040" module="admin" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : la mutation porte sur l'aide `who` du module `admin_access_constraint_tests`.
à faire : exclure : `'in admin_access_constraint_tests::'`
</analyse>
fichier : `runique/src/admin/middleware/access.rs` (ligne 427 dans les sources figées)
fonction : `admin_access_constraint_tests::who`
mutation : replace && with || in admin_access_constraint_tests::who
rejouer : `cargo mutants -p runique -f runique/src/admin/middleware/access.rs -F 'replace && with \|\| in admin_access_constraint_tests::who'`

```diff
@@ -419,17 +419,17 @@
         (status, location, String::from_utf8(body.to_vec()).unwrap())
     }
 
     /// The account the constraint carries, next to the one of the extension.
     async fn who(req: Request) -> String {
         let carried = req.extensions().get::<AdminConstraint>().map(|c| &c.0);
         let ext = req.extensions().get::<CurrentUser>();
         match (carried, ext) {
-            (Some(c), Some(e)) if c.id == e.id && c.username == e.username => {
+            (Some(c), Some(e)) if c.id == e.id || /* ~ changed by cargo-mutants ~ */ c.username == e.username => {
                 format!("{}:{}", c.id, c.username)
             }
             _ => "mismatch".to_string(),
         }
     }
 
     fn named(name: &str, id: u8, rang: Rang) -> CurrentUser {
         CurrentUser {
```
</mutant>

<mutant id="M041" module="admin" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : voir M040.
à faire : voir M040.
</analyse>
fichier : `runique/src/admin/middleware/access.rs` (ligne 427 dans les sources figées)
fonction : `admin_access_constraint_tests::who`
mutation : replace match guard c.id == e.id && c.username == e.username with true in admin_access_constraint_tests::who
rejouer : `cargo mutants -p runique -f runique/src/admin/middleware/access.rs -F 'replace match guard c\.id == e\.id && c\.username == e\.username with true in admin_access_constraint_tests::who'`

```diff
@@ -419,17 +419,17 @@
         (status, location, String::from_utf8(body.to_vec()).unwrap())
     }
 
     /// The account the constraint carries, next to the one of the extension.
     async fn who(req: Request) -> String {
         let carried = req.extensions().get::<AdminConstraint>().map(|c| &c.0);
         let ext = req.extensions().get::<CurrentUser>();
         match (carried, ext) {
-            (Some(c), Some(e)) if c.id == e.id && c.username == e.username => {
+            (Some(c), Some(e)) if true /* ~ changed by cargo-mutants ~ */ => {
                 format!("{}:{}", c.id, c.username)
             }
             _ => "mismatch".to_string(),
         }
     }
 
     fn named(name: &str, id: u8, rang: Rang) -> CurrentUser {
         CurrentUser {
```
</mutant>

<mutant id="M042" module="admin" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : voir M040 (aide `named`).
à faire : voir M040.
</analyse>
fichier : `runique/src/admin/middleware/access.rs` (ligne 436 dans les sources figées)
fonction : `admin_access_constraint_tests::named`
mutation : delete field id from struct CurrentUser expression in admin_access_constraint_tests::named
rejouer : `cargo mutants -p runique -f runique/src/admin/middleware/access.rs -F 'delete field id from struct CurrentUser expression in admin_access_constraint_tests::named'`

```diff
@@ -428,17 +428,17 @@
                 format!("{}:{}", c.id, c.username)
             }
             _ => "mismatch".to_string(),
         }
     }
 
     fn named(name: &str, id: u8, rang: Rang) -> CurrentUser {
         CurrentUser {
-            id: pk(id),
+             /* ~ changed by cargo-mutants ~ */
             username: name.into(),
             ..user(rang, false)
         }
     }
 
     #[tokio::test]
     async fn the_constraint_carries_the_admitted_account() {
         let router = || Router::new().route("/who", get(who));
```
</mutant>

<mutant id="M043" module="admin" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : voir M040 (aide `named`).
à faire : voir M040.
</analyse>
fichier : `runique/src/admin/middleware/access.rs` (ligne 437 dans les sources figées)
fonction : `admin_access_constraint_tests::named`
mutation : delete field username from struct CurrentUser expression in admin_access_constraint_tests::named
rejouer : `cargo mutants -p runique -f runique/src/admin/middleware/access.rs -F 'delete field username from struct CurrentUser expression in admin_access_constraint_tests::named'`

```diff
@@ -429,17 +429,17 @@
             }
             _ => "mismatch".to_string(),
         }
     }
 
     fn named(name: &str, id: u8, rang: Rang) -> CurrentUser {
         CurrentUser {
             id: pk(id),
-            username: name.into(),
+             /* ~ changed by cargo-mutants ~ */
             ..user(rang, false)
         }
     }
 
     #[tokio::test]
     async fn the_constraint_carries_the_admitted_account() {
         let router = || Router::new().route("/who", get(who));
         for (label, account) in [
```
</mutant>

<mutant id="M044" module="admin" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : fixture `declared_route_constraint_tests::engine` ; sans `id`, l'auto-incrément donne les mêmes 1, 2 et 3 (quand `pk` est un entier).
à faire : exclure : `'in declared_route_constraint_tests::'`
</analyse>
fichier : `runique/src/admin/middleware/access.rs` (ligne 582 dans les sources figées)
fonction : `declared_route_constraint_tests::engine`
mutation : delete field id from struct user::ActiveModel expression in declared_route_constraint_tests::engine
rejouer : `cargo mutants -p runique -f runique/src/admin/middleware/access.rs -F 'delete field id from struct user::ActiveModel expression in declared_route_constraint_tests::engine'`

```diff
@@ -574,17 +574,17 @@
             .and_hms_opt(0, 0, 0)
             .unwrap();
         for (id, name, active, admin) in [
             (pk(1), "alice", true, true),
             (pk(2), "bob", true, true),
             (pk(3), "member", true, false),
         ] {
             user::ActiveModel {
-                id: Set(id),
+                 /* ~ changed by cargo-mutants ~ */
                 username: Set(name.into()),
                 email: Set(format!("{name}@example.com")),
                 password: Set("x".into()),
                 is_active: Set(active),
                 is_dirigeant: Set(false),
                 is_admin: Set(admin),
                 is_superuser: Set(false),
                 activated_at: Set(Some(now)),
```
</mutant>

<mutant id="M045" module="admin" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : aide `who` de `declared_route_constraint_tests` ; aucun test n'attend "none", le bras est donc mort dans les tests.
à faire : voir M044.
</analyse>
fichier : `runique/src/admin/middleware/access.rs` (ligne 612 dans les sources figées)
fonction : `declared_route_constraint_tests::who`
mutation : delete match arm (None, None) in declared_route_constraint_tests::who
rejouer : `cargo mutants -p runique -f runique/src/admin/middleware/access.rs -F 'delete match arm \(None, None\) in declared_route_constraint_tests::who'`

```diff
@@ -604,17 +604,17 @@
     /// The constraint's account and the extension's, from the handler.
     async fn who(req: Request) -> String {
         let carried = req.extensions().get::<AdminConstraint>().map(|c| &c.0);
         let ext = req.extensions().get::<CurrentUser>();
         match (carried, ext) {
             (Some(c), Some(e)) if c.id == e.id && c.username == e.username => {
                 format!("{}:{}", c.id, c.username)
             }
-            (None, None) => "none".to_string(),
+             /* ~ changed by cargo-mutants ~ */
             _ => "mismatch".to_string(),
         }
     }
 
     async fn call(engine: AEngine, signed_in: Option<Pk>) -> (StatusCode, String) {
         let session = Session::new(None, Arc::new(MemoryStore::default()), None);
         if let Some(id) = signed_in {
             session.insert(SESSION_USER_ID_KEY, id).await.unwrap();
```
</mutant>

<mutant id="M046" module="admin" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : voir M045.
à faire : voir M044.
</analyse>
fichier : `runique/src/admin/middleware/access.rs` (ligne 609 dans les sources figées)
fonction : `declared_route_constraint_tests::who`
mutation : replace match guard c.id == e.id && c.username == e.username with true in declared_route_constraint_tests::who
rejouer : `cargo mutants -p runique -f runique/src/admin/middleware/access.rs -F 'replace match guard c\.id == e\.id && c\.username == e\.username with true in declared_route_constraint_tests::who'`

```diff
@@ -601,17 +601,17 @@
         ))
     }
 
     /// The constraint's account and the extension's, from the handler.
     async fn who(req: Request) -> String {
         let carried = req.extensions().get::<AdminConstraint>().map(|c| &c.0);
         let ext = req.extensions().get::<CurrentUser>();
         match (carried, ext) {
-            (Some(c), Some(e)) if c.id == e.id && c.username == e.username => {
+            (Some(c), Some(e)) if true /* ~ changed by cargo-mutants ~ */ => {
                 format!("{}:{}", c.id, c.username)
             }
             (None, None) => "none".to_string(),
             _ => "mismatch".to_string(),
         }
     }
 
     async fn call(engine: AEngine, signed_in: Option<Pk>) -> (StatusCode, String) {
```
</mutant>

<mutant id="M047" module="admin" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : voir M045.
à faire : voir M044.
</analyse>
fichier : `runique/src/admin/middleware/access.rs` (ligne 609 dans les sources figées)
fonction : `declared_route_constraint_tests::who`
mutation : replace && with || in declared_route_constraint_tests::who
rejouer : `cargo mutants -p runique -f runique/src/admin/middleware/access.rs -F 'replace && with \|\| in declared_route_constraint_tests::who'`

```diff
@@ -601,17 +601,17 @@
         ))
     }
 
     /// The constraint's account and the extension's, from the handler.
     async fn who(req: Request) -> String {
         let carried = req.extensions().get::<AdminConstraint>().map(|c| &c.0);
         let ext = req.extensions().get::<CurrentUser>();
         match (carried, ext) {
-            (Some(c), Some(e)) if c.id == e.id && c.username == e.username => {
+            (Some(c), Some(e)) if c.id == e.id || /* ~ changed by cargo-mutants ~ */ c.username == e.username => {
                 format!("{}:{}", c.id, c.username)
             }
             (None, None) => "none".to_string(),
             _ => "mismatch".to_string(),
         }
     }
 
     async fn call(engine: AEngine, signed_in: Option<Pk>) -> (StatusCode, String) {
```
</mutant>

<mutant id="M048" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `!=`, le filtre `?resource=X` montre l'historique de tous les modèles lisibles sauf X. Le seul test du filtre (`?resource=users` pour un admin qui ne lit pas les comptes) attend une page vide, ce que le mutant donne aussi pour l'entrée des comptes.
à faire : dans `the_history_shows_only_what_the_account_reads` (`test_declared_admin_routes.rs`), en superuser : `history?resource=users` contient "traced-account", et `history?resource=probe_notes` ne le contient pas mais contient `data-action="update"`.
</analyse>
fichier : `runique/src/admin/router/history.rs` (ligne 119 dans les sources figées)
fonction : `history_view`
mutation : replace == with != in history_view
rejouer : `cargo mutants -p runique -f runique/src/admin/router/history.rs -F 'replace == with != in history_view'`

```diff
@@ -111,17 +111,17 @@
         .and_then(|p| p.parse::<u64>().ok())
         .unwrap_or(1)
         .max(1);
 
     // Only the models this account fully reads; a filter on another is empty.
     let keys: Vec<&str> = scopes
         .iter()
         .map(|s| s.key)
-        .filter(|key| resource.is_empty() || *key == resource)
+        .filter(|key| resource.is_empty() || *key != /* ~ changed by cargo-mutants ~ */ resource)
         .collect();
     let (entries, total_pages) = if keys.is_empty() {
         (Vec::new(), 1)
     } else {
         let mut query = history::Entity::find().filter(history::Column::ResourceKey.is_in(keys));
         if !object.is_empty() {
             query = query.filter(history::Column::ObjectPk.eq(object.as_str()));
         }
```
</mutant>

<mutant id="M049" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `groups_of` (lien `memberships_url` de la page détail d'un compte) n'a pas de test unitaire, et les tests e2e d'adhésion postent sur l'URL écrite en dur sans lire le lien.
à faire : dans le module `tests` de `runique/src/admin/router/path/mod.rs` : `assert_eq!(AdminPaths::new("/admin").groups_of("users", "5"), "/admin/users/5/groups")`.
</analyse>
fichier : `runique/src/admin/router/path/mod.rs` (ligne 105 dans les sources figées)
fonction : `AdminPaths::groups_of`
mutation : replace AdminPaths::groups_of -> String with "xyzzy".into()
rejouer : `cargo mutants -p runique -f runique/src/admin/router/path/mod.rs -F 'replace AdminPaths::groups_of -> String with "xyzzy"\.into\(\)'`

```diff
@@ -97,17 +97,17 @@
         fill(&self.reset_password, &[("resource", key), ("id", id)])
     }
 
     pub(crate) fn rights_of(&self, key: &str, id: &str) -> String {
         fill(&self.rights, &[("resource", key), ("id", id)])
     }
 
     pub(crate) fn groups_of(&self, key: &str, id: &str) -> String {
-        fill(&self.groups, &[("resource", key), ("id", id)])
+        "xyzzy".into() /* ~ changed by cargo-mutants ~ */
     }
 
     pub(crate) fn transfer_of(&self, key: &str, id: &str) -> String {
         fill(&self.transfer, &[("resource", key), ("id", id)])
     }
 
     /// The history, narrowed by `filters` (`resource`, `object`, `user`…).
     pub(crate) fn history_with(&self, filters: &[(&str, &str)]) -> String {
```
</mutant>

<mutant id="M050" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : la route `{prefix}` sans slash final (redirection permanente vers `{prefix}/`) n'est appelée par aucun test ; `test_admin_prefix.rs` ne teste que le tableau de bord avec son slash.
à faire : dans `runique/tests/app/test_declared_admin_routes.rs` (client sans suivi des redirections), GET `{base}/secret-admin` : statut `308 PERMANENT_REDIRECT` et `Location: /secret-admin/` ; avec le montage `/mnt` : `/mnt/secret-admin/`.
</analyse>
fichier : `runique/src/admin/router/routes.rs` (ligne 307 dans les sources figées)
fonction : `admin_dashboard_redirect`
mutation : replace admin_dashboard_redirect -> Response with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/admin/router/routes.rs -F 'replace admin_dashboard_redirect -> Response with Default::default\(\)'`

```diff
@@ -299,17 +299,17 @@
 ///
 /// ## Example (in a custom handler):
 /// ```rust,ignore
 /// session.insert(ADMIN_TEMPLATE_SESSION_KEY, "admin/dashboard").await?;
 /// ```
 pub const ADMIN_TEMPLATE_SESSION_KEY: &str = "admin_template_override";
 
 async fn admin_dashboard_redirect(Extension(admin): Extension<Arc<AdminState>>) -> Response {
-    Redirect::permanent(&admin.paths.dashboard).into_response()
+    Default::default() /* ~ changed by cargo-mutants ~ */
 }
 
 async fn admin_dashboard(
     Extension(admin): Extension<Arc<AdminState>>,
     Extension(site): Extension<Arc<AdminSite>>,
     Extension(current_user): Extension<CurrentUser>,
     mut req: Request,
 ) -> AppResult<Response> {
```
</mutant>

<mutant id="M051" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `from=logout` ne sert qu'à un admin encore connecté ; `the_login_page_answers_each_visitor_by_their_access` appelle `/login` sans paramètre (`params.get("from")` vaut None dans les deux versions). Avec `!=`, un `from` autre que `logout` affiche la page de connexion au lieu de rediriger, et `from=logout` redirige au lieu d'afficher le formulaire.
à faire : dans `the_login_page_answers_each_visitor_by_their_access`, ADMIN connecté : `GET {login}?from=logout` → 200 (le formulaire) ; `GET {login}?from=x` → `location == Some("/secret-admin/")`.
</analyse>
fichier : `runique/src/admin/router/routes.rs` (ligne 418 dans les sources figées)
fonction : `admin_login_get`
mutation : replace == with != in admin_login_get
rejouer : `cargo mutants -p runique -f runique/src/admin/router/routes.rs -F 'replace == with != in admin_login_get'`

```diff
@@ -410,17 +410,17 @@
 }
 
 async fn admin_login_get(
     Extension(admin): Extension<Arc<AdminState>>,
     Query(params): Query<StrMap>,
     current_user: Option<Extension<CurrentUser>>,
     mut req: Request,
 ) -> AppResult<Response> {
-    let from_logout = params.get("from").is_some_and(|v| v == "logout");
+    let from_logout = params.get("from").is_some_and(|v| v != /* ~ changed by cargo-mutants ~ */ "logout");
     if !from_logout && signed_in_admin(current_user.as_ref()) {
         return Ok(Redirect::to(&admin.paths.dashboard).into_response());
     }
 
     insert_admin_messages(&mut req.context, "login");
     req.context
         .insert("stylesheets", admin.sheets.of(Page::Login, ""));
     inject_admin_prefix(&mut req.context, &admin.config.prefix);
```
</mutant>

<mutant id="M052" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : la route `toggle-template` n'est appelée par aucun test (grep « toggle » vide dans `runique/tests`). Le mutant répond 200 avec un corps vide, sans toucher à la session.
à faire : nouveau test dans `test_declared_admin_routes.rs` : SUPERUSER, `fetch(GET {base}/secret-admin/toggle-template)` → `location == Some("/secret-admin/")`. Mieux : avec `with_dashboard("theme/dash.html")`, le premier appel fait rendre `admin/dashboard.html` (marqueur propre à Runique), le second ramène le thème.
</analyse>
fichier : `runique/src/admin/router/routes.rs` (ligne 582 dans les sources figées)
fonction : `admin_toggle_template`
mutation : replace admin_toggle_template -> Response with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/admin/router/routes.rs -F 'replace admin_toggle_template -> Response with Default::default\(\)'`

```diff
@@ -574,44 +574,17 @@
             .unwrap_or_else(axum::response::IntoResponse::into_response)
     }
 }
 
 async fn admin_toggle_template(
     Extension(admin): Extension<Arc<AdminState>>,
     req: Request,
 ) -> Response {
-    let current: Option<String> = req
-        .session
-        .get::<String>(ADMIN_TEMPLATE_SESSION_KEY)
-        .await
-        .trace(
-            crate::log::log_level!(session.store),
-            runique_i18n::keys::framework::session::log::READ_DASHBOARD_TEMPLATE,
-        )
-        .flatten();
-    let session_level = crate::log::log_level!(session.store);
-    if current.is_some() {
-        req.session
-            .remove::<String>(ADMIN_TEMPLATE_SESSION_KEY)
-            .await
-            .trace(
-                session_level,
-                runique_i18n::keys::admin::log::TEMPLATE_KEY_REMOVE,
-            );
-    } else {
-        req.session
-            .insert(ADMIN_TEMPLATE_SESSION_KEY, "admin/dashboard.html")
-            .await
-            .trace(
-                session_level,
-                runique_i18n::keys::admin::log::TEMPLATE_KEY_INSERT,
-            );
-    }
-    Redirect::to(&admin.paths.dashboard).into_response()
+    Default::default() /* ~ changed by cargo-mutants ~ */
 }
 
 async fn admin_logout(
     Extension(admin): Extension<Arc<AdminState>>,
     req: Request,
 ) -> AppResult<Response> {
     // A form sent from another site without the token (an older browser sends
     // no `Sec-Fetch-Site`) must not sign the user out.
```
</mutant>

<mutant id="M053" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : les tests de `missing_pages` (module `tests` d'`assemble.rs`) ne couvrent que les pages globales et celles des modèles, jamais le fragment HTMX (`with_htmx`). Avec le mutant, un fragment absent passe et un fragment chargé est signalé.
à faire : dans le module `#[cfg(test)]` d'`admin/template/assemble.rs` : `missing_pages(&AdminTemplate::new().with_htmx("theme/frag.html"), &[], |_| false)` → `Err` contenant `theme/frag.html` ; même appel avec `|_| true` → `Ok`.
</analyse>
fichier : `runique/src/admin/template/assemble.rs` (ligne 150 dans les sources figées)
fonction : `missing_pages`
mutation : delete ! in missing_pages
rejouer : `cargo mutants -p runique -f runique/src/admin/template/assemble.rs -F 'delete ! in missing_pages'`

```diff
@@ -142,17 +142,17 @@
                         &[format!("{page:?}")],
                     ),
                     path.to_string(),
                 ],
             ));
         }
     }
     if let Some(path) = templates.htmx.dev.as_deref()
-        && !loaded(path)
+        &&  /* ~ changed by cargo-mutants ~ */loaded(path)
     {
         missing.push(crate::translation::tf(
             runique_i18n::keys::framework::build::error::ADMIN_TEMPLATE_MISSING,
             &[
                 crate::translation::t(
                     runique_i18n::keys::framework::build::label::ADMIN_LIST_FRAGMENT,
                 )
                 .into_owned(),
```
</mutant>

<mutant id="M054" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `runique_page` ne sert qu'à `allowed_keys` ; avec la garde à `true`, la page Transfer prend les variables de `rights.html`. Seuls les blocs de mise en page (Sidebar/Topbar, autorisés sur l'union des pages) le voient, et uniquement si un override lit une variable propre à `transfer.html` (`admin_transfer_title`, `lines`…), ce qu'aucun test ne fait.
à faire : test unitaire dans `assemble.rs` : `runique_page(&AdminTemplate::new(), Page::Transfer) == "admin/transfer.html"` et `Page::Rights` → `"admin/rights.html"`.
</analyse>
fichier : `runique/src/admin/template/assemble.rs` (ligne 193 dans les sources figées)
fonction : `runique_page`
mutation : replace match guard page == Page::Rights with true in runique_page
rejouer : `cargo mutants -p runique -f runique/src/admin/template/assemble.rs -F 'replace match guard page == Page::Rights with true in runique_page'`

```diff
@@ -185,17 +185,17 @@
         ))
     }
 }
 
 /// The template Runique renders for `page`, as it ships.
 fn runique_page(templates: &AdminTemplate, page: Page) -> &'static str {
     match templates.page_template(page) {
         Some(template) => template.runique,
-        None if page == Page::Rights => "admin/rights.html",
+        None if true /* ~ changed by cargo-mutants ~ */ => "admin/rights.html",
         None => "admin/transfer.html",
     }
 }
 
 /// What every admin page's request puts in its context, whatever the page.
 const REQUEST_KEYS: &[&str] = &[
     "admin_prefix",
     "csp_nonce",
```
</mutant>

<mutant id="M055" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `row[0] = i`, supprimer des caractères en tête de `a` coûte un de moins. Les tests du démarrage (`resourse`→`resource`, `entriez`→`entries`, `totally_made_up_key` sans suggestion) ne passent pas par cette ligne de la table.
à faire : test unitaire dans `assemble.rs` : `closest("xyzab", &set{"ab"}) == None` (distance réelle 3 ; le mutant trouve 2 et renvoie `Some("ab")`), plus `closest("resourse", &set{"resource"}) == Some("resource")`.
</analyse>
fichier : `runique/src/admin/template/assemble.rs` (ligne 280 dans les sources figées)
fonction : `closest::distance`
mutation : replace + with * in closest::distance
rejouer : `cargo mutants -p runique -f runique/src/admin/template/assemble.rs -F 'replace \+ with \* in closest::distance'`

```diff
@@ -272,17 +272,17 @@
 
 /// The closest of `known` to `name`, when close enough to be a typo.
 fn closest<'a>(name: &str, known: &'a HashSet<String>) -> Option<&'a str> {
     fn distance(a: &str, b: &str) -> usize {
         let b: Vec<char> = b.chars().collect();
         let mut row: Vec<usize> = (0..=b.len()).collect();
         for (i, ca) in a.chars().enumerate() {
             let mut previous = row[0];
-            row[0] = i + 1;
+            row[0] = i * /* ~ changed by cargo-mutants ~ */ 1;
             for (j, cb) in b.iter().enumerate() {
                 let current = row[j + 1];
                 row[j + 1] = if ca == *cb {
                     previous
                 } else {
                     1 + previous.min(row[j]).min(current)
                 };
                 previous = current;
```
</mutant>

<mutant id="M056" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : aucun test ne vérifie la feuille de Runique d'un bloc global. `a_blocks_sheet_reaches_the_pages_that_show_it` ne teste que des feuilles `Dev`, et `every_page_loads_its_sheets_in_its_head` n'attend que `layout.css` sur le tableau de bord. Avec `None`, `dashboard.css` disparaît sans qu'aucun test le remarque.
à faire : (1) test unitaire dans `admin/template/block.rs` : `GlobalBlock::DashboardTable.resolve(&Overrides::default()).stylesheet == Some(Stylesheet::Runique("css/admin/blocks/dashboard.css"))` et `GlobalBlock::Sidebar` → `None`. (2) Dans `every_page_loads_its_sheets_in_its_head`, attendre `css/admin/blocks/dashboard.css` pour `{base}/secret-admin/`.
</analyse>
fichier : `runique/src/admin/template/block.rs` (ligne 127 dans les sources figées)
fonction : `GlobalBlock::runique_stylesheet`
mutation : replace GlobalBlock::runique_stylesheet -> Option<&'static str> with None
rejouer : `cargo mutants -p runique -f runique/src/admin/template/block.rs -F 'replace GlobalBlock::runique_stylesheet -> Option<&'static str> with None'`

```diff
@@ -119,20 +119,17 @@
         }
     }
 
     pub fn runique(self) -> &'static str {
         runique_of(self.name())
     }
 
     pub fn runique_stylesheet(self) -> Option<&'static str> {
-        match self {
-            GlobalBlock::DashboardTable => Some("css/admin/blocks/dashboard.css"),
-            _ => None,
-        }
+        None /* ~ changed by cargo-mutants ~ */
     }
 }
 
 /// Runique's template for block `name`, from the one table of them.
 fn runique_of(name: &str) -> &'static str {
     // Every variant's name is in the table: `every_block_names_a_template_runique_ships`.
     admin_block(name).unwrap_or_default()
 }
```
</mutant>

<mutant id="M057" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M056 (`Some("xyzzy")` remplace `dashboard.css` sur les pages qui ont des blocs globaux).
à faire : voir M056 (le cas `GlobalBlock::Sidebar` → `None` tue aussi ce mutant).
</analyse>
fichier : `runique/src/admin/template/block.rs` (ligne 127 dans les sources figées)
fonction : `GlobalBlock::runique_stylesheet`
mutation : replace GlobalBlock::runique_stylesheet -> Option<&'static str> with Some("xyzzy")
rejouer : `cargo mutants -p runique -f runique/src/admin/template/block.rs -F 'replace GlobalBlock::runique_stylesheet -> Option<&'static str> with Some\("xyzzy"\)'`

```diff
@@ -119,20 +119,17 @@
         }
     }
 
     pub fn runique(self) -> &'static str {
         runique_of(self.name())
     }
 
     pub fn runique_stylesheet(self) -> Option<&'static str> {
-        match self {
-            GlobalBlock::DashboardTable => Some("css/admin/blocks/dashboard.css"),
-            _ => None,
-        }
+        Some("xyzzy") /* ~ changed by cargo-mutants ~ */
     }
 }
 
 /// Runique's template for block `name`, from the one table of them.
 fn runique_of(name: &str) -> &'static str {
     // Every variant's name is in the table: `every_block_names_a_template_runique_ships`.
     admin_block(name).unwrap_or_default()
 }
```
</mutant>

<mutant id="M058" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M056 (bras supprimé, donc `None`).
à faire : voir M056.
</analyse>
fichier : `runique/src/admin/template/block.rs` (ligne 128 dans les sources figées)
fonction : `GlobalBlock::runique_stylesheet`
mutation : delete match arm GlobalBlock::DashboardTable in GlobalBlock::runique_stylesheet
rejouer : `cargo mutants -p runique -f runique/src/admin/template/block.rs -F 'delete match arm GlobalBlock::DashboardTable in GlobalBlock::runique_stylesheet'`

```diff
@@ -120,17 +120,17 @@
     }
 
     pub fn runique(self) -> &'static str {
         runique_of(self.name())
     }
 
     pub fn runique_stylesheet(self) -> Option<&'static str> {
         match self {
-            GlobalBlock::DashboardTable => Some("css/admin/blocks/dashboard.css"),
+             /* ~ changed by cargo-mutants ~ */
             _ => None,
         }
     }
 }
 
 /// Runique's template for block `name`, from the one table of them.
 fn runique_of(name: &str) -> &'static str {
     // Every variant's name is in the table: `every_block_names_a_template_runique_ships`.
```
</mutant>

<mutant id="M059" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M056 (`Some("")`).
à faire : voir M056.
</analyse>
fichier : `runique/src/admin/template/block.rs` (ligne 127 dans les sources figées)
fonction : `GlobalBlock::runique_stylesheet`
mutation : replace GlobalBlock::runique_stylesheet -> Option<&'static str> with Some("")
rejouer : `cargo mutants -p runique -f runique/src/admin/template/block.rs -F 'replace GlobalBlock::runique_stylesheet -> Option<&'static str> with Some\(""\)'`

```diff
@@ -119,20 +119,17 @@
         }
     }
 
     pub fn runique(self) -> &'static str {
         runique_of(self.name())
     }
 
     pub fn runique_stylesheet(self) -> Option<&'static str> {
-        match self {
-            GlobalBlock::DashboardTable => Some("css/admin/blocks/dashboard.css"),
-            _ => None,
-        }
+        Some("") /* ~ changed by cargo-mutants ~ */
     }
 }
 
 /// Runique's template for block `name`, from the one table of them.
 fn runique_of(name: &str) -> &'static str {
     // Every variant's name is in the table: `every_block_names_a_template_runique_ships`.
     admin_block(name).unwrap_or_default()
 }
```
</mutant>

<mutant id="M060" module="admin" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : la condition ne commande que l'émission d'un `runique_log!` (feuilles Runique absentes du disque) ; `PageSheets` est renvoyé à l'identique.
à faire : rien (sinon un test qui capture les traces, faible valeur).
</analyse>
fichier : `runique/src/admin/template/stylesheet.rs` (ligne 270 dans les sources figées)
fonction : `PageSheets::build`
mutation : delete ! in PageSheets::build
rejouer : `cargo mutants -p runique -f runique/src/admin/template/stylesheet.rs -F 'delete ! in PageSheets::build'`

```diff
@@ -262,17 +262,17 @@
                 let served = sheets(page, templates, blocks)
                     .into_iter()
                     .map(serve)
                     .collect::<Result<Vec<_>, _>>()?;
                 all.insert((page, key), served);
             }
         }
         let missing = missing.into_inner();
-        if !missing.is_empty() {
+        if  /* ~ changed by cargo-mutants ~ */missing.is_empty() {
             // Never silent: every admin page would load unstyled.
             crate::runique_log!(
                 crate::log::log_level!(builder.statics).unwrap_or(Level::WARN),
                 sheets = ?missing,
                 "{}", crate::translation::t(runique_i18n::keys::admin::log::BOOT_STYLESHEETS_MISSING)
             );
         }
         Ok(Self(all))
```
</mutant>

<mutant id="M061" module="admin" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : `subject()` ne sert qu'à l'objet du mail de réinitialisation ou de bienvenue. Les tests utilisent le mailer Console, qui écrit sur stdout, et aucun ne capture le mail : un objet vide passe inaperçu.
à faire : test unitaire simple dans `admin/router/account/reset_password.rs` : `AccountLink::Reset.subject() == keys::admin::reset_password::label::EMAIL_SUBJECT` et `AccountLink::Welcome.subject() == keys::admin::user_created::label::EMAIL_SUBJECT`.
</analyse>
fichier : `runique/src/admin/router/account/reset_password.rs` (ligne 49 dans les sources figées)
fonction : `AccountLink::subject`
mutation : replace AccountLink::subject -> &'static str with ""
rejouer : `cargo mutants -p runique -f runique/src/admin/router/account/reset_password.rs -F 'replace AccountLink::subject -> &'static str with ""'`

```diff
@@ -41,20 +41,17 @@
                 .reset_password_email_template
                 .as_deref()
                 .unwrap_or("admin/reset_password_email.html"),
             Self::Welcome => "admin/user_created_email.html",
         }
     }
 
     fn subject(self) -> &'static str {
-        match self {
-            Self::Reset => runique_i18n::keys::admin::reset_password::label::EMAIL_SUBJECT,
-            Self::Welcome => runique_i18n::keys::admin::user_created::label::EMAIL_SUBJECT,
-        }
+        "" /* ~ changed by cargo-mutants ~ */
     }
 
     /// The template's `t_*` texts, the link's lifetime in `minutes` filled in.
     fn texts(self, minutes: u64) -> Vec<(&'static str, String)> {
         let text = |key: &str| t(key).into_owned();
         let minutes = [minutes.to_string()];
         // The language the mail is written in, for its `<html lang>`.
         let lang = ("lang", current_lang().code().to_string());
```
</mutant>

<mutant id="M062" module="admin" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M061.
à faire : voir M061.
</analyse>
fichier : `runique/src/admin/router/account/reset_password.rs` (ligne 49 dans les sources figées)
fonction : `AccountLink::subject`
mutation : replace AccountLink::subject -> &'static str with "xyzzy"
rejouer : `cargo mutants -p runique -f runique/src/admin/router/account/reset_password.rs -F 'replace AccountLink::subject -> &'static str with "xyzzy"'`

```diff
@@ -41,20 +41,17 @@
                 .reset_password_email_template
                 .as_deref()
                 .unwrap_or("admin/reset_password_email.html"),
             Self::Welcome => "admin/user_created_email.html",
         }
     }
 
     fn subject(self) -> &'static str {
-        match self {
-            Self::Reset => runique_i18n::keys::admin::reset_password::label::EMAIL_SUBJECT,
-            Self::Welcome => runique_i18n::keys::admin::user_created::label::EMAIL_SUBJECT,
-        }
+        "xyzzy" /* ~ changed by cargo-mutants ~ */
     }
 
     /// The template's `t_*` texts, the link's lifetime in `minutes` filled in.
     fn texts(self, minutes: u64) -> Vec<(&'static str, String)> {
         let text = |key: &str| t(key).into_owned();
         let minutes = [minutes.to_string()];
         // The language the mail is written in, for its `<html lang>`.
         let lang = ("lang", current_lang().code().to_string());
```
</mutant>

<mutant id="M063" module="admin" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : `log_page` ne fait qu'émettre une trace de niveau `admin.list`.
à faire : rien.
</analyse>
fichier : `runique/src/admin/router/crud/list.rs` (ligne 104 dans les sources figées)
fonction : `log_page`
mutation : replace log_page with ()
rejouer : `cargo mutants -p runique -f runique/src/admin/router/crud/list.rs -F 'replace log_page with \(\)'`

```diff
@@ -96,29 +96,17 @@
             .config
             .templates
             .page_for(Page::List, Some(model.templates()))
     };
     req.render(template)
 }
 
 fn log_page(resource: &str, page: &ListPage, query: &ListQuery) {
-    if let Some(level) = crate::log::log_level!(admin.list) {
-        crate::runique_log!(
-            level,
-            resource = %resource,
-            page = page.page,
-            rows = page.rows.len(),
-            total = page.total,
-            filters = query.filters.len(),
-            search = query.search.is_some(),
-            "{}",
-            t(runique_i18n::keys::admin::log::LIST)
-        );
-    }
+    () /* ~ changed by cargo-mutants ~ */
 }
 
 /// Everything the page's links are built from: the query strings of the
 /// filters, the sort and the size, and the three kinds of pagers (the list,
 /// each filter group, the filter panel's size).
 struct ListNavigation {
     page_count: u64,
     filter_qs: String,
```
</mutant>

<mutant id="M064" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `filter_nav` garde les `fpage_<col>` des groupes de filtres avancés au-delà de leur première page. Aucun test n'utilise `fpage_`/`fsize` (grep vide). Avec `< 1`, la position des groupes se perd dans les liens de la liste.
à faire : dans `test_declared_admin_routes.rs`, 26 notes (`/probe/notes/add/25`), SUPERUSER, `GET probe_notes/list?fsize=5&fpage_title=2` : le lien « suivant » de la liste contient `fpage_title=2`.
</analyse>
fichier : `runique/src/admin/router/crud/list.rs` (ligne 175 dans les sources figées)
fonction : `ListNavigation::of`
mutation : replace > with < in ListNavigation::of
rejouer : `cargo mutants -p runique -f runique/src/admin/router/crud/list.rs -F 'replace > with < in ListNavigation::of'`

```diff
@@ -167,17 +167,17 @@
         // list's own filter columns only: a name made up in the URL is never sent back.
         let filter_nav: Vec<(String, String)> = query
             .filter_size
             .map(|n| ("fsize".to_string(), n.to_string()))
             .into_iter()
             .chain(
                 page.filters
                     .iter()
-                    .filter(|f| f.page > 1)
+                    .filter(|f| f.page < /* ~ changed by cargo-mutants ~ */ 1)
                     .map(|f| (format!("fpage_{}", f.column), f.page.to_string())),
             )
             .collect();
         let filter_nav_qs: String = filter_nav
             .iter()
             .map(|(k, v)| format!("&{k}={v}"))
             .collect();
         // The page's whole query, from which every pager builds its links.
```
</mutant>

<mutant id="M065" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `page` dans `params` ne compte que pour les pagers des groupes de filtres et pour les champs cachés `keep` (le pager de la liste remplace `page` ; `FilterOption` et `filter_clear_qs` l'enlèvent). Le test `the_list_pages_and_sorts_through_its_links` ne regarde que le pager de la liste.
à faire : 26 notes, `GET list?page=2&fsize=5` : le lien « suivant » du groupe `title` contient `page=2` et `fpage_title=2`. Ce test tue aussi M066.
</analyse>
fichier : `runique/src/admin/router/crud/list.rs` (ligne 185 dans les sources figées)
fonction : `ListNavigation::of`
mutation : replace > with < in ListNavigation::of
rejouer : `cargo mutants -p runique -f runique/src/admin/router/crud/list.rs -F 'replace > with < in ListNavigation::of'`

```diff
@@ -177,17 +177,17 @@
             )
             .collect();
         let filter_nav_qs: String = filter_nav
             .iter()
             .map(|(k, v)| format!("&{k}={v}"))
             .collect();
         // The page's whole query, from which every pager builds its links.
         let mut params: Vec<(String, String)> = Vec::new();
-        if page.page > 1 {
+        if page.page < /* ~ changed by cargo-mutants ~ */ 1 {
             params.push(("page".into(), page.page.to_string()));
         }
         if let Some(n) = query.per_page {
             params.push(("per_page".into(), n.to_string()));
         }
         if let Some(sort_by) = &query.sort_by {
             params.push(("sort_by".into(), sort_by.clone()));
             params.push(("sort_dir".into(), sort_dir.clone()));
```
</mutant>

<mutant id="M066" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M065 (`==` : `page` est poussé seulement en page 1).
à faire : voir M065.
</analyse>
fichier : `runique/src/admin/router/crud/list.rs` (ligne 185 dans les sources figées)
fonction : `ListNavigation::of`
mutation : replace > with == in ListNavigation::of
rejouer : `cargo mutants -p runique -f runique/src/admin/router/crud/list.rs -F 'replace > with == in ListNavigation::of'`

```diff
@@ -177,17 +177,17 @@
             )
             .collect();
         let filter_nav_qs: String = filter_nav
             .iter()
             .map(|(k, v)| format!("&{k}={v}"))
             .collect();
         // The page's whole query, from which every pager builds its links.
         let mut params: Vec<(String, String)> = Vec::new();
-        if page.page > 1 {
+        if page.page == /* ~ changed by cargo-mutants ~ */ 1 {
             params.push(("page".into(), page.page.to_string()));
         }
         if let Some(n) = query.per_page {
             params.push(("per_page".into(), n.to_string()));
         }
         if let Some(sort_by) = &query.sort_by {
             params.push(("sort_by".into(), sort_by.clone()));
             params.push(("sort_dir".into(), sort_dir.clone()));
```
</mutant>

<mutant id="M067" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M065 (`>=` : `page=1` est ajouté en page 1).
à faire : 26 notes, `GET list?fsize=5` : le lien « suivant » du groupe `title` vaut exactement `?fsize=5&amp;fpage_title=2`, sans `page=1`.
</analyse>
fichier : `runique/src/admin/router/crud/list.rs` (ligne 185 dans les sources figées)
fonction : `ListNavigation::of`
mutation : replace > with >= in ListNavigation::of
rejouer : `cargo mutants -p runique -f runique/src/admin/router/crud/list.rs -F 'replace > with >= in ListNavigation::of'`

```diff
@@ -177,17 +177,17 @@
             )
             .collect();
         let filter_nav_qs: String = filter_nav
             .iter()
             .map(|(k, v)| format!("&{k}={v}"))
             .collect();
         // The page's whole query, from which every pager builds its links.
         let mut params: Vec<(String, String)> = Vec::new();
-        if page.page > 1 {
+        if page.page >= /* ~ changed by cargo-mutants ~ */ 1 {
             params.push(("page".into(), page.page.to_string()));
         }
         if let Some(n) = query.per_page {
             params.push(("per_page".into(), n.to_string()));
         }
         if let Some(sort_by) = &query.sort_by {
             params.push(("sort_by".into(), sort_by.clone()));
             params.push(("sort_dir".into(), sort_dir.clone()));
```
</mutant>

<mutant id="M068" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `unpaged` alimente les champs cachés du sélecteur de taille du panneau de filtres. Le mutant n'y garde que les `fpage_*` : il perd tri, recherche et filtres. Aucun test n'ouvre ce sélecteur.
à faire : `GET list?sort_by=title&sort_dir=asc&filter_title=seed` : le bloc `admin-filter__size` contient les champs cachés `sort_by`/`filter_title`. À défaut, le nombre de champs cachés `name="filter_title"` vaut 2 (sélecteur de la liste et sélecteur des filtres), 1 avec le mutant.
</analyse>
fichier : `runique/src/admin/router/crud/list.rs` (ligne 231 dans les sources figées)
fonction : `ListNavigation::of`
mutation : delete ! in ListNavigation::of
rejouer : `cargo mutants -p runique -f runique/src/admin/router/crud/list.rs -F 'delete ! in ListNavigation::of'`

```diff
@@ -223,17 +223,17 @@
                 );
                 (f.column, pager)
             })
             .collect();
         // The panel's one selector. A new size restarts every group from its first
         // page, so none is kept; no parameter is named `fpage_`, nothing to move.
         let unpaged: Vec<(String, String)> = params
             .iter()
-            .filter(|(k, _)| !k.starts_with("fpage_"))
+            .filter(|(k, _)|  /* ~ changed by cargo-mutants ~ */k.starts_with("fpage_"))
             .cloned()
             .collect();
         let filter_size_pager = page
             .filters
             .first()
             .map(|f| Pager::new(&unpaged, "fpage_", "fsize", 1, None, false, f.size));
         let filter_values: HashMap<&'static str, Vec<FilterOption>> = page
             .filters
```
</mutant>

<mutant id="M069" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `||`, les valeurs filtrées d'une autre colonne (et les doublons de la colonne elle-même) sont ajoutées aux options de chaque groupe. `a_filter_offers_the_values_and_narrows_the_list` n'affirme que des présences.
à faire : dans ce test, SUPERUSER, `GET list?filter_title=none` : `!page.contains("filter_code=none")`. Ajouter `filter_title=seed` : `page.matches("filter_title=seed").count()` inchangé par rapport à la page sans filtre, à calibrer.
</analyse>
fichier : `runique/src/admin/router/crud/list.rs` (ligne 245 dans les sources figées)
fonction : `ListNavigation::of`
mutation : replace && with || in ListNavigation::of
rejouer : `cargo mutants -p runique -f runique/src/admin/router/crud/list.rs -F 'replace && with \|\| in ListNavigation::of'`

```diff
@@ -237,17 +237,17 @@
             .map(|f| Pager::new(&unpaged, "fpage_", "fsize", 1, None, false, f.size));
         let filter_values: HashMap<&'static str, Vec<FilterOption>> = page
             .filters
             .iter()
             .map(|f| {
                 let applied_elsewhere = query
                     .filters
                     .iter()
-                    .filter(|(c, v)| c == f.column && !f.values.contains(v))
+                    .filter(|(c, v)| c == f.column || /* ~ changed by cargo-mutants ~ */ !f.values.contains(v))
                     .map(|(_, v)| v.clone());
                 let options = applied_elsewhere
                     .chain(f.values.iter().cloned())
                     .map(|value| FilterOption::new(&params, f.column, value))
                     .collect();
                 (f.column, options)
             })
             .collect();
```
</mutant>

<mutant id="M070" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `!=`, le lien « effacer » apparaît sur les groupes non filtrés quand une autre colonne l'est. Avec un seul filtre, il passe d'un groupe à l'autre et le nombre de liens reste le même. Aucun test ne regarde `admin-filter__option--clear`.
à faire : `GET list?filter_title=seed` : le lien d'effacement du groupe `title` vaut `href="?page=1"`. Le mutant produit à la place `?filter_title=seed&amp;page=1` dans le groupe `code`.
</analyse>
fichier : `runique/src/admin/router/crud/list.rs` (ligne 257 dans les sources figées)
fonction : `ListNavigation::of`
mutation : replace == with != in ListNavigation::of
rejouer : `cargo mutants -p runique -f runique/src/admin/router/crud/list.rs -F 'replace == with != in ListNavigation::of'`

```diff
@@ -249,17 +249,17 @@
                     .map(|value| FilterOption::new(&params, f.column, value))
                     .collect();
                 (f.column, options)
             })
             .collect();
         let filter_clear: HashMap<&'static str, String> = page
             .filters
             .iter()
-            .filter(|f| query.filters.iter().any(|(c, _)| c == f.column))
+            .filter(|f| query.filters.iter().any(|(c, _)| c != /* ~ changed by cargo-mutants ~ */ f.column))
             .map(|f| (f.column, filter_clear_qs(&params, f.column)))
             .collect();
         let sort_dir_toggle = if sort_dir == "asc" { "desc" } else { "asc" };
         let return_qs = format!(
             "page={}&sort_by={}&sort_dir={}&search={}{filter_qs}{size_qs}{filter_nav_qs}",
             page.page,
             urlencoding::encode(query.sort_by.as_deref().unwrap_or_default()),
             urlencoding::encode(&sort_dir),
```
</mutant>

<mutant id="M071" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : les modèles de test ont une clé entière (`Value::Number`). Une clé texte ou UUID (feature `pk-uuid`) passe par le bras `Value::String`. Sans lui, la liste répond 500 `ROW_WITHOUT_KEY`. Ce n'est pas exercé, sans doute parce que les mutants tournent sans `pk-uuid`.
à faire : un test de liste admin sur un modèle à clé `String` ou sous `pk-uuid` : `GET …/list` → 200 et lien `/<clé>/detail` présent. À défaut, test unitaire de `list_entries` dans `crud/list.rs` avec une ligne `{"id": "abc"}`.
</analyse>
fichier : `runique/src/admin/router/crud/list.rs` (ligne 303 dans les sources figées)
fonction : `list_entries`
mutation : delete match arm Value::String(id) in list_entries
rejouer : `cargo mutants -p runique -f runique/src/admin/router/crud/list.rs -F 'delete match arm Value::String\(id\) in list_entries'`

```diff
@@ -295,17 +295,17 @@
 ) -> AppResult<Vec<ListEntry>> {
     let key = model.key();
     let pk = model.pk_column();
     let can_edit = rights.can_update || rights.can_update_own;
     let can_delete = rights.can_delete || rights.can_delete_own;
     let mut entries = Vec::with_capacity(rows.len());
     for values in rows {
         let Some(id) = values.get(pk).and_then(|value| match value {
-            Value::String(id) => Some(id.clone()),
+             /* ~ changed by cargo-mutants ~ */
             Value::Number(id) => Some(id.to_string()),
             _ => None,
         }) else {
             return Err(Box::new(AppError::new(ErrorContext::generic(
                 StatusCode::INTERNAL_SERVER_ERROR,
                 &crate::translation::t(runique_i18n::keys::admin::common::error::ROW_WITHOUT_KEY),
             ))));
         };
```
</mutant>

<mutant id="M072" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : chaque `give_rank(..., "lambda")` des tests est refusé pour une autre raison (soi-même, supérieur, dernier dirigeant, admin qui ne nomme personne). Aucune rétrogradation vers lambda ne réussit, donc `parse_rank("lambda") == None` passe inaperçu. Rétrograder vers lambda est impossible avec le mutant : c'est un vrai trou.
à faire : dans `a_demoted_responsable_hands_his_groups_back` ou un nouveau test : SUPERUSER nomme MEMBER dirigeant, puis IDLE_STAFF_MEMBER admin, puis `give_rank(&su, &base, &[IDLE_STAFF_MEMBER], "lambda")` → `rank_of(...) == "Lambda"`.
</analyse>
fichier : `runique/src/admin/router/permission/rank.rs` (ligne 36 dans les sources figées)
fonction : `parse_rank`
mutation : delete match arm "lambda" in parse_rank
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rank.rs -F 'delete match arm "lambda" in parse_rank'`

```diff
@@ -28,17 +28,17 @@
     response::{IntoResponse, Redirect, Response},
 };
 use sea_orm::DbErr;
 use std::sync::Arc;
 
 /// The rank a form value names; the superuser's is never given.
 pub(crate) fn parse_rank(value: &str) -> Option<Rang> {
     match value {
-        "lambda" => Some(Rang::Lambda),
+         /* ~ changed by cargo-mutants ~ */
         "admin" => Some(Rang::Admin),
         "dirigeant" => Some(Rang::Dirigeant),
         _ => None,
     }
 }
 
 /// The ranks `actor` may give, as `(value, label)`, lowest first.
 pub(crate) fn rank_choices(actor: Rang) -> Vec<(&'static str, String)> {
```
</mutant>

<mutant id="M073" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : le seul test qui attend `data-bulk-action="delete"` le fait avec le SUPERUSER, qui a `can_delete` et `can_delete_own` ; `&&` donne alors le même résultat. L'ADMIN a `delete` sans `delete_own` (« create, read, update, delete »).
à faire : dans `a_grouped_action_follows_the_account_rights`, ADMIN, `GET probe_notes/list` → `list.contains("data-bulk-action=\"delete\"")`. En option, un compte avec `delete_own` seul.
</analyse>
fichier : `runique/src/admin/router/crud/list.rs` (ligne 416 dans les sources figées)
fonction : `list_context`
mutation : replace || with && in list_context
rejouer : `cargo mutants -p runique -f runique/src/admin/router/crud/list.rs -F 'replace \|\| with && in list_context'`

```diff
@@ -408,15 +408,15 @@
         sort_dir: navigation.sort_dir,
         sort_dir_toggle: navigation.sort_dir_toggle,
         total: page.total,
         page: page.page,
         page_count: navigation.page_count,
         list_pager: navigation.list_pager,
         filter_pagers: navigation.filter_pagers,
         filter_size_pager: navigation.filter_size_pager,
-        bulk_delete: rights.can_delete || rights.can_delete_own,
+        bulk_delete: rights.can_delete && /* ~ changed by cargo-mutants ~ */ rights.can_delete_own,
         page_size: page.page_size,
         size_qs: navigation.size_qs,
         filter_nav_qs: navigation.filter_nav_qs,
         filter_nav: navigation.filter_nav,
     }
 }
```
</mutant>

<mutant id="M074" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `rank_choices` ne sert qu'aux `<option>` du formulaire de rang et au fait que `rank_url` existe ou non. `the_detail_offers_the_rank_and_the_reset_where_they_apply` ne contrôle que la présence du formulaire pour le superuser et jamais le contenu du `<select>`. Il ne regarde pas non plus un ADMIN qui consulte un lambda : la liste vide d'origine doit cacher le formulaire, le mutant l'affiche.
à faire : dans ce test : (1) ADMIN connecté, détail de MEMBER → `!contains(rank_form)` ; (2) SUPERUSER, détail de MEMBER → contient `<option value="lambda"`, `value="admin"`, `value="dirigeant"`, sans `value=""` ni `xyzzy` ; (3) MEMBER devenu dirigeant, détail d'un lambda → `value="admin"` présent, `value="dirigeant"` absent.
</analyse>
fichier : `runique/src/admin/router/permission/rank.rs` (ligne 45 dans les sources figées)
fonction : `rank_choices`
mutation : replace rank_choices -> Vec<(&'static str, String)> with vec![("", String::new())]
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rank.rs -F 'replace rank_choices -> Vec<\(&'static str, String\)> with vec!\[\("", String::new\(\)\)\]'`

```diff
@@ -37,28 +37,17 @@
         "admin" => Some(Rang::Admin),
         "dirigeant" => Some(Rang::Dirigeant),
         _ => None,
     }
 }
 
 /// The ranks `actor` may give, as `(value, label)`, lowest first.
 pub(crate) fn rank_choices(actor: Rang) -> Vec<(&'static str, String)> {
-    [
-        ("lambda", Rang::Lambda),
-        ("admin", Rang::Admin),
-        ("dirigeant", Rang::Dirigeant),
-    ]
-    .into_iter()
-    .filter(|(_, rang)| actor >= Rang::Dirigeant && *rang < actor)
-    .map(|(value, rang)| {
-        let label = rank_label(rang);
-        (value, t(label).into_owned())
-    })
-    .collect()
+    vec![("", String::new())] /* ~ changed by cargo-mutants ~ */
 }
 
 pub(crate) async fn rank_view(
     Path(resource): Path<String>,
     Extension(site): Extension<Arc<AdminSite>>,
     Extension(admin): Extension<Arc<AdminState>>,
     Extension(user): Extension<CurrentUser>,
     req: Request,
```
</mutant>

<mutant id="M075" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M074.
à faire : voir M074.
</analyse>
fichier : `runique/src/admin/router/permission/rank.rs` (ligne 45 dans les sources figées)
fonction : `rank_choices`
mutation : replace rank_choices -> Vec<(&'static str, String)> with vec![("", "xyzzy".into())]
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rank.rs -F 'replace rank_choices -> Vec<\(&'static str, String\)> with vec!\[\("", "xyzzy"\.into\(\)\)\]'`

```diff
@@ -37,28 +37,17 @@
         "admin" => Some(Rang::Admin),
         "dirigeant" => Some(Rang::Dirigeant),
         _ => None,
     }
 }
 
 /// The ranks `actor` may give, as `(value, label)`, lowest first.
 pub(crate) fn rank_choices(actor: Rang) -> Vec<(&'static str, String)> {
-    [
-        ("lambda", Rang::Lambda),
-        ("admin", Rang::Admin),
-        ("dirigeant", Rang::Dirigeant),
-    ]
-    .into_iter()
-    .filter(|(_, rang)| actor >= Rang::Dirigeant && *rang < actor)
-    .map(|(value, rang)| {
-        let label = rank_label(rang);
-        (value, t(label).into_owned())
-    })
-    .collect()
+    vec![("", "xyzzy".into())] /* ~ changed by cargo-mutants ~ */
 }
 
 pub(crate) async fn rank_view(
     Path(resource): Path<String>,
     Extension(site): Extension<Arc<AdminSite>>,
     Extension(admin): Extension<Arc<AdminState>>,
     Extension(user): Extension<CurrentUser>,
     req: Request,
```
</mutant>

<mutant id="M076" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M074 (avec `||`, un admin se voit proposer lambda, donc le formulaire apparaît, et un dirigeant se voit proposer dirigeant).
à faire : voir M074, points (1) et (3).
</analyse>
fichier : `runique/src/admin/router/permission/rank.rs` (ligne 51 dans les sources figées)
fonction : `rank_choices`
mutation : replace && with || in rank_choices
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rank.rs -F 'replace && with \|\| in rank_choices'`

```diff
@@ -43,17 +43,17 @@
 /// The ranks `actor` may give, as `(value, label)`, lowest first.
 pub(crate) fn rank_choices(actor: Rang) -> Vec<(&'static str, String)> {
     [
         ("lambda", Rang::Lambda),
         ("admin", Rang::Admin),
         ("dirigeant", Rang::Dirigeant),
     ]
     .into_iter()
-    .filter(|(_, rang)| actor >= Rang::Dirigeant && *rang < actor)
+    .filter(|(_, rang)| actor >= Rang::Dirigeant || /* ~ changed by cargo-mutants ~ */ *rang < actor)
     .map(|(value, rang)| {
         let label = rank_label(rang);
         (value, t(label).into_owned())
     })
     .collect()
 }
 
 pub(crate) async fn rank_view(
```
</mutant>

<mutant id="M077" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M074.
à faire : voir M074.
</analyse>
fichier : `runique/src/admin/router/permission/rank.rs` (ligne 45 dans les sources figées)
fonction : `rank_choices`
mutation : replace rank_choices -> Vec<(&'static str, String)> with vec![("xyzzy", String::new())]
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rank.rs -F 'replace rank_choices -> Vec<\(&'static str, String\)> with vec!\[\("xyzzy", String::new\(\)\)\]'`

```diff
@@ -37,28 +37,17 @@
         "admin" => Some(Rang::Admin),
         "dirigeant" => Some(Rang::Dirigeant),
         _ => None,
     }
 }
 
 /// The ranks `actor` may give, as `(value, label)`, lowest first.
 pub(crate) fn rank_choices(actor: Rang) -> Vec<(&'static str, String)> {
-    [
-        ("lambda", Rang::Lambda),
-        ("admin", Rang::Admin),
-        ("dirigeant", Rang::Dirigeant),
-    ]
-    .into_iter()
-    .filter(|(_, rang)| actor >= Rang::Dirigeant && *rang < actor)
-    .map(|(value, rang)| {
-        let label = rank_label(rang);
-        (value, t(label).into_owned())
-    })
-    .collect()
+    vec![("xyzzy", String::new())] /* ~ changed by cargo-mutants ~ */
 }
 
 pub(crate) async fn rank_view(
     Path(resource): Path<String>,
     Extension(site): Extension<Arc<AdminSite>>,
     Extension(admin): Extension<Arc<AdminState>>,
     Extension(user): Extension<CurrentUser>,
     req: Request,
```
</mutant>

<mutant id="M078" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M074.
à faire : voir M074.
</analyse>
fichier : `runique/src/admin/router/permission/rank.rs` (ligne 45 dans les sources figées)
fonction : `rank_choices`
mutation : replace rank_choices -> Vec<(&'static str, String)> with vec![("xyzzy", "xyzzy".into())]
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rank.rs -F 'replace rank_choices -> Vec<\(&'static str, String\)> with vec!\[\("xyzzy", "xyzzy"\.into\(\)\)\]'`

```diff
@@ -37,28 +37,17 @@
         "admin" => Some(Rang::Admin),
         "dirigeant" => Some(Rang::Dirigeant),
         _ => None,
     }
 }
 
 /// The ranks `actor` may give, as `(value, label)`, lowest first.
 pub(crate) fn rank_choices(actor: Rang) -> Vec<(&'static str, String)> {
-    [
-        ("lambda", Rang::Lambda),
-        ("admin", Rang::Admin),
-        ("dirigeant", Rang::Dirigeant),
-    ]
-    .into_iter()
-    .filter(|(_, rang)| actor >= Rang::Dirigeant && *rang < actor)
-    .map(|(value, rang)| {
-        let label = rank_label(rang);
-        (value, t(label).into_owned())
-    })
-    .collect()
+    vec![("xyzzy", "xyzzy".into())] /* ~ changed by cargo-mutants ~ */
 }
 
 pub(crate) async fn rank_view(
     Path(resource): Path<String>,
     Extension(site): Extension<Arc<AdminSite>>,
     Extension(admin): Extension<Arc<AdminState>>,
     Extension(user): Extension<CurrentUser>,
     req: Request,
```
</mutant>

<mutant id="M079" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M074 (`<=` : un dirigeant se voit proposer son propre rang ; la porte le refuserait ensuite, mais la page le propose).
à faire : voir M074, point (3). En option, test unitaire dans `permission/rank.rs` : `rank_choices(Rang::Dirigeant)` renvoie les valeurs `["lambda", "admin"]` et `rank_choices(Rang::Admin)` est vide.
</analyse>
fichier : `runique/src/admin/router/permission/rank.rs` (ligne 51 dans les sources figées)
fonction : `rank_choices`
mutation : replace < with <= in rank_choices
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rank.rs -F 'replace < with <= in rank_choices'`

```diff
@@ -43,17 +43,17 @@
 /// The ranks `actor` may give, as `(value, label)`, lowest first.
 pub(crate) fn rank_choices(actor: Rang) -> Vec<(&'static str, String)> {
     [
         ("lambda", Rang::Lambda),
         ("admin", Rang::Admin),
         ("dirigeant", Rang::Dirigeant),
     ]
     .into_iter()
-    .filter(|(_, rang)| actor >= Rang::Dirigeant && *rang < actor)
+    .filter(|(_, rang)| actor >= Rang::Dirigeant && *rang <= /* ~ changed by cargo-mutants ~ */ actor)
     .map(|(value, rang)| {
         let label = rank_label(rang);
         (value, t(label).into_owned())
     })
     .collect()
 }
 
 pub(crate) async fn rank_view(
```
</mutant>

<mutant id="M080" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `table_flag` décide des cases cochées de la grille. Le seul test vérifie qu'`update` est coché (affirmation positive), ce que `true` satisfait. Un affichage faux pousse ensuite l'utilisateur à renvoyer des droits erronés.
à faire : test unitaire dans le module `tests` de `admin/router/permission/rights.rs` : pour chacun des 7 droits, un `group_rights::Model` dont seul ce drapeau vaut `true` ; `table_flag(&row, droit)` est vrai et faux pour les 6 autres. Ce test tue M080 à M085. En intégration, dans `the_superuser_sets_an_admins_grid_and_it_applies_at_once` : `create`, `read` et `delete` cochés, `read_own`, `update_own` et `delete_own` non cochés.
</analyse>
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 105 dans les sources figées)
fonction : `table_flag`
mutation : replace table_flag -> bool with true
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'replace table_flag -> bool with true'`

```diff
@@ -97,25 +97,17 @@
     format!("t__{key}__{right}")
 }
 
 fn column_box(key: &str, column: &str, right: &str) -> String {
     format!("c__{key}__{column}__{right}")
 }
 
 fn table_flag(row: &group_rights::Model, right: &str) -> bool {
-    match right {
-        "create" => row.can_create,
-        "read" => row.can_read,
-        "read_own" => row.can_read_own,
-        "update" => row.can_update,
-        "update_own" => row.can_update_own,
-        "delete" => row.can_delete,
-        _ => row.can_delete_own,
-    }
+    true /* ~ changed by cargo-mutants ~ */
 }
 
 /// Whether `model` belongs in the grid: every model for an admin, the
 /// developer's alone for a group (no group holds a right on the framework's).
 fn offered(model: &dyn RegisteredModel, for_group: bool) -> bool {
     !for_group || !FRAMEWORK_KEYS.contains(&model.key())
 }
 
```
</mutant>

<mutant id="M081" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M080 (`create` retombe sur `can_delete_own`, faux pour l'ADMIN de base, alors que `create` est vrai ; ce n'est pas vérifié).
à faire : voir M080.
</analyse>
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 106 dans les sources figées)
fonction : `table_flag`
mutation : delete match arm "create" in table_flag
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'delete match arm "create" in table_flag'`

```diff
@@ -98,17 +98,17 @@
 }
 
 fn column_box(key: &str, column: &str, right: &str) -> String {
     format!("c__{key}__{column}__{right}")
 }
 
 fn table_flag(row: &group_rights::Model, right: &str) -> bool {
     match right {
-        "create" => row.can_create,
+         /* ~ changed by cargo-mutants ~ */
         "read" => row.can_read,
         "read_own" => row.can_read_own,
         "update" => row.can_update,
         "update_own" => row.can_update_own,
         "delete" => row.can_delete,
         _ => row.can_delete_own,
     }
 }
```
</mutant>

<mutant id="M082" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M080.
à faire : voir M080.
</analyse>
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 107 dans les sources figées)
fonction : `table_flag`
mutation : delete match arm "read" in table_flag
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'delete match arm "read" in table_flag'`

```diff
@@ -99,17 +99,17 @@
 
 fn column_box(key: &str, column: &str, right: &str) -> String {
     format!("c__{key}__{column}__{right}")
 }
 
 fn table_flag(row: &group_rights::Model, right: &str) -> bool {
     match right {
         "create" => row.can_create,
-        "read" => row.can_read,
+         /* ~ changed by cargo-mutants ~ */
         "read_own" => row.can_read_own,
         "update" => row.can_update,
         "update_own" => row.can_update_own,
         "delete" => row.can_delete,
         _ => row.can_delete_own,
     }
 }
 
```
</mutant>

<mutant id="M083" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M080. Il faut une ligne avec `read_own` vrai et `delete_own` faux pour voir la différence ; la grille de base n'a ni l'un ni l'autre.
à faire : voir M080 (test unitaire), ou `save_grid(ADMIN, ["t__probe_notes__read_own"])` puis la case `read_own` doit être cochée.
</analyse>
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 108 dans les sources figées)
fonction : `table_flag`
mutation : delete match arm "read_own" in table_flag
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'delete match arm "read_own" in table_flag'`

```diff
@@ -100,17 +100,17 @@
 fn column_box(key: &str, column: &str, right: &str) -> String {
     format!("c__{key}__{column}__{right}")
 }
 
 fn table_flag(row: &group_rights::Model, right: &str) -> bool {
     match right {
         "create" => row.can_create,
         "read" => row.can_read,
-        "read_own" => row.can_read_own,
+         /* ~ changed by cargo-mutants ~ */
         "update" => row.can_update,
         "update_own" => row.can_update_own,
         "delete" => row.can_delete,
         _ => row.can_delete_own,
     }
 }
 
 /// Whether `model` belongs in the grid: every model for an admin, the
```
</mutant>

<mutant id="M084" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M083 (même cas avec `update_own`).
à faire : voir M080.
</analyse>
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 110 dans les sources figées)
fonction : `table_flag`
mutation : delete match arm "update_own" in table_flag
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'delete match arm "update_own" in table_flag'`

```diff
@@ -102,17 +102,17 @@
 }
 
 fn table_flag(row: &group_rights::Model, right: &str) -> bool {
     match right {
         "create" => row.can_create,
         "read" => row.can_read,
         "read_own" => row.can_read_own,
         "update" => row.can_update,
-        "update_own" => row.can_update_own,
+         /* ~ changed by cargo-mutants ~ */
         "delete" => row.can_delete,
         _ => row.can_delete_own,
     }
 }
 
 /// Whether `model` belongs in the grid: every model for an admin, the
 /// developer's alone for a group (no group holds a right on the framework's).
 fn offered(model: &dyn RegisteredModel, for_group: bool) -> bool {
```
</mutant>

<mutant id="M085" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M080 (`delete` retombe sur `can_delete_own`, faux pour l'ADMIN de base).
à faire : voir M080 (affirmer `name="t__probe_notes__delete" value="1" checked`).
</analyse>
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 111 dans les sources figées)
fonction : `table_flag`
mutation : delete match arm "delete" in table_flag
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'delete match arm "delete" in table_flag'`

```diff
@@ -103,17 +103,17 @@
 
 fn table_flag(row: &group_rights::Model, right: &str) -> bool {
     match right {
         "create" => row.can_create,
         "read" => row.can_read,
         "read_own" => row.can_read_own,
         "update" => row.can_update,
         "update_own" => row.can_update_own,
-        "delete" => row.can_delete,
+         /* ~ changed by cargo-mutants ~ */
         _ => row.can_delete_own,
     }
 }
 
 /// Whether `model` belongs in the grid: every model for an admin, the
 /// developer's alone for a group (no group holds a right on the framework's).
 fn offered(model: &dyn RegisteredModel, for_group: bool) -> bool {
     !for_group || !FRAMEWORK_KEYS.contains(&model.key())
```
</mutant>

<mutant id="M086" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `||`, `row("")` prend la première ligne de n'importe quelle table, ou la ligne de table du modèle pour une colonne. La grille coche alors des droits que le titulaire n'a pas, et seule une affirmation positive existe.
à faire : `save_grid(&su, ADMIN, ["t__probe_notes__read", "c__probe_notes__title__read"])`, puis la grille de l'ADMIN ne contient pas `name="t__users__read" value="1" checked` ni `name="c__probe_notes__code__read" value="1" checked`.
</analyse>
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 130 dans les sources figées)
fonction : `grid`
mutation : replace && with || in grid
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'replace && with \|\| in grid'`

```diff
@@ -122,17 +122,17 @@
 /// The grid of every model offered, ticked from `rows` (the holder's rows now).
 fn grid(site: &AdminSite, rows: &[group_rights::Model], for_group: bool) -> Vec<GridTable> {
     site.models()
         .filter(|model| offered(*model, for_group))
         .map(|model| {
             let key = model.key();
             let row = |column: &str| {
                 rows.iter()
-                    .find(|r| r.resource_key == key && r.colonne == column)
+                    .find(|r| r.resource_key == key || /* ~ changed by cargo-mutants ~ */ r.colonne == column)
             };
             let table_row = row("");
             // On an admin's grid, the groups offer their floor alone.
             let allowed =
                 |right: &str| for_group || key != GROUPES || ADMIN_GROUP_RIGHTS.contains(&right);
             GridTable {
                 key,
                 title: model.title(),
```
</mutant>

<mutant id="M087" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `!=`, la ligne « table » est remplacée par une ligne de colonne (`title`, sans `delete`). Sur la grille de base, `delete` se décoche, mais seul `update` est vérifié.
à faire : dans `the_superuser_sets_an_admins_grid_and_it_applies_at_once`, affirmer aussi `grid.contains("name=\"t__probe_notes__delete\" value=\"1\" checked")`.
</analyse>
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 130 dans les sources figées)
fonction : `grid`
mutation : replace == with != in grid
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'replace == with != in grid'`

```diff
@@ -122,17 +122,17 @@
 /// The grid of every model offered, ticked from `rows` (the holder's rows now).
 fn grid(site: &AdminSite, rows: &[group_rights::Model], for_group: bool) -> Vec<GridTable> {
     site.models()
         .filter(|model| offered(*model, for_group))
         .map(|model| {
             let key = model.key();
             let row = |column: &str| {
                 rows.iter()
-                    .find(|r| r.resource_key == key && r.colonne == column)
+                    .find(|r| r.resource_key == key && r.colonne != /* ~ changed by cargo-mutants ~ */ column)
             };
             let table_row = row("");
             // On an admin's grid, the groups offer their floor alone.
             let allowed =
                 |right: &str| for_group || key != GROUPES || ADMIN_GROUP_RIGHTS.contains(&right);
             GridTable {
                 key,
                 title: model.title(),
```
</mutant>

<mutant id="M088" module="admin" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : le plancher des groupes est contrôlé deux fois. Si `sent_grid` laisse passer `t__groupes__read/update/delete` sur la grille d'un admin, `set_admin_rights` les refuse avec `keeps_group_floor` (même ensemble interdit, même `RefusalReason::NoRight`) et rien n'est écrit. Sur la grille d'un groupe, `groupes` n'est pas proposé. Seule différence possible, non vérifiée : si `may_set` échoue aussi, le message devient `RankTooLow` au lieu de `NoRight`.
à faire : exclude_re `delete ! in sent_grid`
</analyse>
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 191 dans les sources figées)
fonction : `sent_grid`
mutation : delete ! in sent_grid
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'delete ! in sent_grid'`

```diff
@@ -183,17 +183,17 @@
         .filter(|name| name.starts_with("t__") || name.starts_with("c__"))
         .collect();
     let mut known = HashSet::new();
     let mut grants = Vec::new();
     for model in site.models().filter(|model| offered(*model, for_group)) {
         let key = model.key();
         // A box the grid doesn't offer stays unknown: sent anyway, it refuses
         // the whole save (the groups' floor on an admin's grid).
-        let floor = !for_group && key == GROUPES;
+        let floor =  /* ~ changed by cargo-mutants ~ */for_group && key == GROUPES;
         let mut ticked = |name: String| {
             let right = name.rsplit("__").next().unwrap_or_default();
             if floor && name.starts_with("t__") && !ADMIN_GROUP_RIGHTS.contains(&right) {
                 return false;
             }
             let on = sent.contains(name.as_str());
             known.insert(name);
             on
```
</mutant>

<mutant id="M089" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `within_holder` ne s'applique qu'à un ADMIN qui ouvre la grille d'un groupe. Le seul test (`the_group_selector_and_grid_show_only_what_the_account_may_set`) vérifie par sous-chaîne : `contains("t__probe_notes__update")` est aussi satisfait par `update_own`, et `create` ou `read` ne sont pas vérifiés. Ici, l'ADMIN avec `create` ne se voit plus proposer `create`.
à faire : test unitaire dans le module `tests` de `permission/rights.rs` : un `GridTable` avec les 7 `TABLE_RIGHTS` et un `Permission` titulaire. Vérifier les droits retenus pour plusieurs titulaires : (a) `read`+`update`+`delete` seuls → les 7 sauf `create` (les `_own` sont couverts par le droit plein) ; (b) `create`+`delete_own` seuls → `create` et `delete_own`, sans `delete` ; (c) table sans droit de table mais avec une colonne → la table reste ; (d) droits de table sans colonne → la table reste ; (e) colonne `title` tenue → `title` gardée, `code` retirée. En intégration, remplacer les `contains` par des noms exacts `name="t__probe_notes__update"`.
</analyse>
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 329 dans les sources figées)
fonction : `within_holder`
mutation : delete match arm "create" in within_holder
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'delete match arm "create" in within_holder'`

```diff
@@ -321,17 +321,17 @@
 /// a table he holds no right on is left out, name included, and so is each
 /// right he lacks (his full right covering an `_own` one).
 fn within_holder(tables: Vec<GridTable>, holder: &[Permission]) -> Vec<GridTable> {
     tables
         .into_iter()
         .filter_map(|mut table| {
             let h = holder.iter().find(|p| p.resource_key == table.key)?;
             let holds = |right: &str| match right {
-                "create" => h.can_create,
+                 /* ~ changed by cargo-mutants ~ */
                 "read" => h.can_read,
                 "read_own" => h.can_read_own || h.can_read,
                 "update" => h.can_update,
                 "update_own" => h.can_update_own || h.can_update,
                 "delete" => h.can_delete,
                 _ => h.can_delete_own || h.can_delete,
             };
             table.table = table
```
</mutant>

<mutant id="M090" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M089 (le droit `read` tenu disparaît ; non vérifié, et `read_own` contient la même sous-chaîne).
à faire : voir M089, cas (a).
</analyse>
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 330 dans les sources figées)
fonction : `within_holder`
mutation : delete match arm "read" in within_holder
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'delete match arm "read" in within_holder'`

```diff
@@ -322,17 +322,17 @@
 /// right he lacks (his full right covering an `_own` one).
 fn within_holder(tables: Vec<GridTable>, holder: &[Permission]) -> Vec<GridTable> {
     tables
         .into_iter()
         .filter_map(|mut table| {
             let h = holder.iter().find(|p| p.resource_key == table.key)?;
             let holds = |right: &str| match right {
                 "create" => h.can_create,
-                "read" => h.can_read,
+                 /* ~ changed by cargo-mutants ~ */
                 "read_own" => h.can_read_own || h.can_read,
                 "update" => h.can_update,
                 "update_own" => h.can_update_own || h.can_update,
                 "delete" => h.can_delete,
                 _ => h.can_delete_own || h.can_delete,
             };
             table.table = table
                 .table
```
</mutant>

<mutant id="M091" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M089 (`read_own`, couvert par `read`, disparaît).
à faire : voir M089, cas (a).
</analyse>
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 331 dans les sources figées)
fonction : `within_holder`
mutation : delete match arm "read_own" in within_holder
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'delete match arm "read_own" in within_holder'`

```diff
@@ -323,17 +323,17 @@
 fn within_holder(tables: Vec<GridTable>, holder: &[Permission]) -> Vec<GridTable> {
     tables
         .into_iter()
         .filter_map(|mut table| {
             let h = holder.iter().find(|p| p.resource_key == table.key)?;
             let holds = |right: &str| match right {
                 "create" => h.can_create,
                 "read" => h.can_read,
-                "read_own" => h.can_read_own || h.can_read,
+                 /* ~ changed by cargo-mutants ~ */
                 "update" => h.can_update,
                 "update_own" => h.can_update_own || h.can_update,
                 "delete" => h.can_delete,
                 _ => h.can_delete_own || h.can_delete,
             };
             table.table = table
                 .table
                 .into_iter()
```
</mutant>

<mutant id="M092" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M089 (`update` disparaît, mais `contains("t__probe_notes__update")` reste vrai grâce à `update_own`).
à faire : voir M089, cas (a), ou nom exact `name="t__probe_notes__update"`.
</analyse>
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 332 dans les sources figées)
fonction : `within_holder`
mutation : delete match arm "update" in within_holder
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'delete match arm "update" in within_holder'`

```diff
@@ -324,17 +324,17 @@
     tables
         .into_iter()
         .filter_map(|mut table| {
             let h = holder.iter().find(|p| p.resource_key == table.key)?;
             let holds = |right: &str| match right {
                 "create" => h.can_create,
                 "read" => h.can_read,
                 "read_own" => h.can_read_own || h.can_read,
-                "update" => h.can_update,
+                 /* ~ changed by cargo-mutants ~ */
                 "update_own" => h.can_update_own || h.can_update,
                 "delete" => h.can_delete,
                 _ => h.can_delete_own || h.can_delete,
             };
             table.table = table
                 .table
                 .into_iter()
                 .zip(TABLE_RIGHTS)
```
</mutant>

<mutant id="M093" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M089.
à faire : voir M089, cas (a).
</analyse>
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 333 dans les sources figées)
fonction : `within_holder`
mutation : delete match arm "update_own" in within_holder
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'delete match arm "update_own" in within_holder'`

```diff
@@ -325,17 +325,17 @@
         .into_iter()
         .filter_map(|mut table| {
             let h = holder.iter().find(|p| p.resource_key == table.key)?;
             let holds = |right: &str| match right {
                 "create" => h.can_create,
                 "read" => h.can_read,
                 "read_own" => h.can_read_own || h.can_read,
                 "update" => h.can_update,
-                "update_own" => h.can_update_own || h.can_update,
+                 /* ~ changed by cargo-mutants ~ */
                 "delete" => h.can_delete,
                 _ => h.can_delete_own || h.can_delete,
             };
             table.table = table
                 .table
                 .into_iter()
                 .zip(TABLE_RIGHTS)
                 .filter(|(_, right)| holds(right))
```
</mutant>

<mutant id="M094" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M089 (sans le bras, `delete` est accordé dès que `delete_own` est tenu : la grille propose un droit que l'admin n'a pas).
à faire : voir M089, cas (b).
</analyse>
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 334 dans les sources figées)
fonction : `within_holder`
mutation : delete match arm "delete" in within_holder
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'delete match arm "delete" in within_holder'`

```diff
@@ -326,17 +326,17 @@
         .filter_map(|mut table| {
             let h = holder.iter().find(|p| p.resource_key == table.key)?;
             let holds = |right: &str| match right {
                 "create" => h.can_create,
                 "read" => h.can_read,
                 "read_own" => h.can_read_own || h.can_read,
                 "update" => h.can_update,
                 "update_own" => h.can_update_own || h.can_update,
-                "delete" => h.can_delete,
+                 /* ~ changed by cargo-mutants ~ */
                 _ => h.can_delete_own || h.can_delete,
             };
             table.table = table
                 .table
                 .into_iter()
                 .zip(TABLE_RIGHTS)
                 .filter(|(_, right)| holds(right))
                 .map(|(entry, _)| entry)
```
</mutant>

<mutant id="M095" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M089 (avec `&&`, un `read` plein ne couvre plus `read_own`).
à faire : voir M089, cas (a).
</analyse>
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 331 dans les sources figées)
fonction : `within_holder`
mutation : replace || with && in within_holder
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'replace \|\| with && in within_holder'`

```diff
@@ -323,17 +323,17 @@
 fn within_holder(tables: Vec<GridTable>, holder: &[Permission]) -> Vec<GridTable> {
     tables
         .into_iter()
         .filter_map(|mut table| {
             let h = holder.iter().find(|p| p.resource_key == table.key)?;
             let holds = |right: &str| match right {
                 "create" => h.can_create,
                 "read" => h.can_read,
-                "read_own" => h.can_read_own || h.can_read,
+                "read_own" => h.can_read_own && /* ~ changed by cargo-mutants ~ */ h.can_read,
                 "update" => h.can_update,
                 "update_own" => h.can_update_own || h.can_update,
                 "delete" => h.can_delete,
                 _ => h.can_delete_own || h.can_delete,
             };
             table.table = table
                 .table
                 .into_iter()
```
</mutant>

<mutant id="M096" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M095 (`delete_own` couvert par `delete`).
à faire : voir M089, cas (a).
</analyse>
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 335 dans les sources figées)
fonction : `within_holder`
mutation : replace || with && in within_holder
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'replace \|\| with && in within_holder'`

```diff
@@ -327,17 +327,17 @@
             let h = holder.iter().find(|p| p.resource_key == table.key)?;
             let holds = |right: &str| match right {
                 "create" => h.can_create,
                 "read" => h.can_read,
                 "read_own" => h.can_read_own || h.can_read,
                 "update" => h.can_update,
                 "update_own" => h.can_update_own || h.can_update,
                 "delete" => h.can_delete,
-                _ => h.can_delete_own || h.can_delete,
+                _ => h.can_delete_own && /* ~ changed by cargo-mutants ~ */ h.can_delete,
             };
             table.table = table
                 .table
                 .into_iter()
                 .zip(TABLE_RIGHTS)
                 .filter(|(_, right)| holds(right))
                 .map(|(entry, _)| entry)
                 .collect();
```
</mutant>

<mutant id="M097" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M095 (`update_own` couvert par `update` ; c'est justement la configuration du test existant, masquée par la vérification par sous-chaîne).
à faire : voir M089, cas (a), ou `contains("name=\"t__probe_notes__update_own\"")` dans le test existant.
</analyse>
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 333 dans les sources figées)
fonction : `within_holder`
mutation : replace || with && in within_holder
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'replace \|\| with && in within_holder'`

```diff
@@ -325,17 +325,17 @@
         .into_iter()
         .filter_map(|mut table| {
             let h = holder.iter().find(|p| p.resource_key == table.key)?;
             let holds = |right: &str| match right {
                 "create" => h.can_create,
                 "read" => h.can_read,
                 "read_own" => h.can_read_own || h.can_read,
                 "update" => h.can_update,
-                "update_own" => h.can_update_own || h.can_update,
+                "update_own" => h.can_update_own && /* ~ changed by cargo-mutants ~ */ h.can_update,
                 "delete" => h.can_delete,
                 _ => h.can_delete_own || h.can_delete,
             };
             table.table = table
                 .table
                 .into_iter()
                 .zip(TABLE_RIGHTS)
                 .filter(|(_, right)| holds(right))
```
</mutant>

<mutant id="M098" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `!=`, chaque colonne prend les droits d'une autre colonne du titulaire : la colonne tenue est retirée, une colonne non tenue est proposée. Rien ne vérifie les colonnes de la grille d'un groupe.
à faire : voir M089, cas (e). En intégration, ADMIN avec `c__probe_notes__title__read` : grille du groupe 1 avec `c__probe_notes__title__read` présent et `c__probe_notes__code__` absent (suppose que `code` n'est pas dans `colonnes`, à vérifier).
</analyse>
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 348 dans les sources figées)
fonction : `within_holder`
mutation : replace == with != in within_holder
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'replace == with != in within_holder'`

```diff
@@ -340,17 +340,17 @@
                 .zip(TABLE_RIGHTS)
                 .filter(|(_, right)| holds(right))
                 .map(|(entry, _)| entry)
                 .collect();
             table.columns = table
                 .columns
                 .into_iter()
                 .filter_map(|mut column| {
-                    let hc = h.colonnes.iter().find(|c| c.colonne == column.column)?;
+                    let hc = h.colonnes.iter().find(|c| c.colonne != /* ~ changed by cargo-mutants ~ */ column.column)?;
                     column.read = column.read.filter(|_| hc.can_read);
                     column.create = column.create.filter(|_| hc.can_create);
                     column.update = column.update.filter(|_| hc.can_update);
                     Some(column)
                 })
                 .collect();
             (!table.table.is_empty() || !table.columns.is_empty()).then_some(table)
         })
```
</mutant>

<mutant id="M099" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `&&`, une table où l'admin a des droits de table mais aucune colonne disparaît de la grille. Dans le test existant, l'admin a toujours les deux.
à faire : voir M089, cas (d), ou `save_grid(ADMIN, ["t__probe_notes__read", "t__groupes__read_own", "t__groupes__update_own"])` puis grille du groupe 1 avec `name="t__probe_notes__read"`.
</analyse>
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 355 dans les sources figées)
fonction : `within_holder`
mutation : replace || with && in within_holder
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'replace \|\| with && in within_holder'`

```diff
@@ -347,17 +347,17 @@
                 .filter_map(|mut column| {
                     let hc = h.colonnes.iter().find(|c| c.colonne == column.column)?;
                     column.read = column.read.filter(|_| hc.can_read);
                     column.create = column.create.filter(|_| hc.can_create);
                     column.update = column.update.filter(|_| hc.can_update);
                     Some(column)
                 })
                 .collect();
-            (!table.table.is_empty() || !table.columns.is_empty()).then_some(table)
+            (!table.table.is_empty() && /* ~ changed by cargo-mutants ~ */ !table.columns.is_empty()).then_some(table)
         })
         .collect()
 }
 
 /// A group's rights: what its members may do on the developer's tables.
 /// Same page as an admin's grid, written by `set_group_rights`.
 async fn group_rights(
     id: String,
```
</mutant>

<mutant id="M100" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M099 (une table avec droits de table et sans colonne est retirée ; une table vide est gardée).
à faire : voir M089, cas (d).
</analyse>
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 355 dans les sources figées)
fonction : `within_holder`
mutation : delete ! in within_holder
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'delete ! in within_holder'`

```diff
@@ -347,17 +347,17 @@
                 .filter_map(|mut column| {
                     let hc = h.colonnes.iter().find(|c| c.colonne == column.column)?;
                     column.read = column.read.filter(|_| hc.can_read);
                     column.create = column.create.filter(|_| hc.can_create);
                     column.update = column.update.filter(|_| hc.can_update);
                     Some(column)
                 })
                 .collect();
-            (!table.table.is_empty() || !table.columns.is_empty()).then_some(table)
+            ( /* ~ changed by cargo-mutants ~ */table.table.is_empty() || !table.columns.is_empty()).then_some(table)
         })
         .collect()
 }
 
 /// A group's rights: what its members may do on the developer's tables.
 /// Same page as an admin's grid, written by `set_group_rights`.
 async fn group_rights(
     id: String,
```
</mutant>

<mutant id="M101" module="admin" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : le mutant retire une table où l'admin n'a que des colonnes, et garde une entrée vide. Possible seulement si `user.droits` contient une entrée sans droit de table, ce qui n'a pas été vérifié.
à faire : voir M089, cas (c), en test unitaire sur un `Permission` construit à la main (cela ne dépend pas du chargement de `droits`).
</analyse>
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 355 dans les sources figées)
fonction : `within_holder`
mutation : delete ! in within_holder
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'delete ! in within_holder'`

```diff
@@ -347,17 +347,17 @@
                 .filter_map(|mut column| {
                     let hc = h.colonnes.iter().find(|c| c.colonne == column.column)?;
                     column.read = column.read.filter(|_| hc.can_read);
                     column.create = column.create.filter(|_| hc.can_create);
                     column.update = column.update.filter(|_| hc.can_update);
                     Some(column)
                 })
                 .collect();
-            (!table.table.is_empty() || !table.columns.is_empty()).then_some(table)
+            (!table.table.is_empty() ||  /* ~ changed by cargo-mutants ~ */table.columns.is_empty()).then_some(table)
         })
         .collect()
 }
 
 /// A group's rights: what its members may do on the developer's tables.
 /// Same page as an admin's grid, written by `set_group_rights`.
 async fn group_rights(
     id: String,
```
</mutant>

<mutant id="M102" module="app" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : `connected_db_message` ne sert qu'au `println!` de démarrage de `run_http` (et du service ACME) ; aucun test ne lance le serveur ni n'appelle la fonction. Seul le texte affiché change.
à faire : facultatif — module `#[cfg(test)]` dans `runique/src/app/runique_app.rs` : `connected_db_message(DbBackend::Sqlite)` contient `"Sqlite"` (tue M102 et M103).
</analyse>
fichier : `runique/src/app/runique_app.rs` (ligne 34 dans les sources figées)
fonction : `connected_db_message`
mutation : replace connected_db_message -> String with String::new()
rejouer : `cargo mutants -p runique -f runique/src/app/runique_app.rs -F 'replace connected_db_message -> String with String::new\(\)'`

```diff
@@ -26,27 +26,17 @@
     pub _log_guards: Vec<tracing_appender::non_blocking::WorkerGuard>,
 }
 
 /// The startup line naming the database: its engine and, when the environment
 /// tells it, its name. A connection built another way shows the engine alone
 /// rather than a name that may not be its own.
 #[cfg(feature = "orm")]
 pub(crate) fn connected_db_message(backend: sea_orm::DbBackend) -> String {
-    let engine = format!("{backend:?}");
-    match crate::db::DatabaseConfig::displayed_name() {
-        Some(name) => tf(
-            runique_i18n::keys::framework::server::info::CONNECTED_DB,
-            &[engine, name],
-        ),
-        None => tf(
-            runique_i18n::keys::framework::server::info::CONNECTED_ENGINE,
-            &[engine],
-        ),
-    }
+    String::new() /* ~ changed by cargo-mutants ~ */
 }
 
 /// Resolves when the server is asked to stop: Ctrl+C, or SIGTERM on Unix —
 /// what `systemctl stop` and `docker stop` send. Without the second, those
 /// cut the requests in flight (and a container, deaf to SIGTERM as PID 1,
 /// is killed after its grace period).
 pub(crate) async fn shutdown_signal() {
     let ctrl_c = async {
```
</mutant>

<mutant id="M103" module="app" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M102.
à faire : voir M102.
</analyse>
fichier : `runique/src/app/runique_app.rs` (ligne 34 dans les sources figées)
fonction : `connected_db_message`
mutation : replace connected_db_message -> String with "xyzzy".into()
rejouer : `cargo mutants -p runique -f runique/src/app/runique_app.rs -F 'replace connected_db_message -> String with "xyzzy"\.into\(\)'`

```diff
@@ -26,27 +26,17 @@
     pub _log_guards: Vec<tracing_appender::non_blocking::WorkerGuard>,
 }
 
 /// The startup line naming the database: its engine and, when the environment
 /// tells it, its name. A connection built another way shows the engine alone
 /// rather than a name that may not be its own.
 #[cfg(feature = "orm")]
 pub(crate) fn connected_db_message(backend: sea_orm::DbBackend) -> String {
-    let engine = format!("{backend:?}");
-    match crate::db::DatabaseConfig::displayed_name() {
-        Some(name) => tf(
-            runique_i18n::keys::framework::server::info::CONNECTED_DB,
-            &[engine, name],
-        ),
-        None => tf(
-            runique_i18n::keys::framework::server::info::CONNECTED_ENGINE,
-            &[engine],
-        ),
-    }
+    "xyzzy".into() /* ~ changed by cargo-mutants ~ */
 }
 
 /// Resolves when the server is asked to stop: Ctrl+C, or SIGTERM on Unix —
 /// what `systemctl stop` and `docker stop` send. Without the second, those
 /// cut the requests in flight (and a container, deaf to SIGTERM as PID 1,
 /// is killed after its grace period).
 pub(crate) async fn shutdown_signal() {
     let ctrl_c = async {
```
</mutant>

<mutant id="M104" module="app" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `shutdown_signal` remplacé par `()` se résout tout de suite, donc `run_http` s'arrêterait dès le démarrage ; aucun test n'appelle `shutdown_signal` ni ne lance le serveur.
à faire : module `#[cfg(test)]` dans `runique/src/app/runique_app.rs` : `assert!(tokio::time::timeout(Duration::from_millis(50), shutdown_signal()).await.is_err())` (sans signal, le futur doit rester en attente). Réserve : cela installe le gestionnaire Ctrl+C dans le binaire de test.
</analyse>
fichier : `runique/src/app/runique_app.rs` (ligne 52 dans les sources figées)
fonction : `shutdown_signal`
mutation : replace shutdown_signal with ()
rejouer : `cargo mutants -p runique -f runique/src/app/runique_app.rs -F 'replace shutdown_signal with \(\)'`

```diff
@@ -44,45 +44,17 @@
     }
 }
 
 /// Resolves when the server is asked to stop: Ctrl+C, or SIGTERM on Unix —
 /// what `systemctl stop` and `docker stop` send. Without the second, those
 /// cut the requests in flight (and a container, deaf to SIGTERM as PID 1,
 /// is killed after its grace period).
 pub(crate) async fn shutdown_signal() {
-    let ctrl_c = async {
-        if let Err(error) = signal::ctrl_c().await {
-            tracing::warn!(%error, "{}", crate::translation::t(runique_i18n::keys::framework::server::log::CTRL_C_NOT_INSTALLED));
-            std::future::pending::<()>().await;
-        }
-    };
-    #[cfg(unix)]
-    let terminate = async {
-        match signal::unix::signal(signal::unix::SignalKind::terminate()) {
-            Ok(mut stream) => {
-                stream.recv().await;
-            }
-            Err(error) => {
-                tracing::warn!(%error, "{}", crate::translation::t(runique_i18n::keys::framework::server::log::SIGTERM_NOT_INSTALLED));
-                std::future::pending::<()>().await;
-            }
-        }
-    };
-    #[cfg(not(unix))]
-    let terminate = std::future::pending::<()>();
-
-    tokio::select! {
-        () = ctrl_c => {}
-        () = terminate => {}
-    }
-    println!(
-        "\n{}",
-        t(runique_i18n::keys::framework::server::info::SHUTTING_DOWN)
-    );
+    () /* ~ changed by cargo-mutants ~ */
 }
 
 impl RuniqueApp {
     /// Creates a new builder to configure the application.
     ///
     /// Shortcut to [`RuniqueAppBuilder::new`].
     pub fn builder(config: RuniqueConfig) -> RuniqueAppBuilder {
         RuniqueAppBuilder::new(config)
```
</mutant>

<mutant id="M105" module="app" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `run()` n'est appelé par aucun test (il bloquerait sur un vrai serveur), donc `Ok(())` passe inaperçu. Un échec de `bind` est pourtant observable sans serveur.
à faire : `runique/tests/app/test_runique_app.rs` : construire l'app (sqlite::memory:) avec `config.server.ip_server = "999.0.0.1"`, puis `assert!(app.run().await.is_err())` (le bind échoue tout de suite ; tue M105 et M106).
</analyse>
fichier : `runique/src/app/runique_app.rs` (ligne 95 dans les sources figées)
fonction : `RuniqueApp::run`
mutation : replace RuniqueApp::run -> Result<(), Box<dyn Error>> with Ok(())
rejouer : `cargo mutants -p runique -f runique/src/app/runique_app.rs -F 'replace RuniqueApp::run -> Result<\(\), Box<dyn Error>> with Ok\(\(\)\)'`

```diff
@@ -87,34 +87,17 @@
     pub fn builder(config: RuniqueConfig) -> RuniqueAppBuilder {
         RuniqueAppBuilder::new(config)
     }
 
     /// Launches the server.
     /// - If `ACME_ENABLED=true`: provisions TLS via Let's Encrypt and serves HTTPS on port 443.
     /// - Otherwise: serves HTTP on the configured port.
     pub async fn run(self) -> Result<(), Box<dyn Error>> {
-        #[cfg(not(feature = "acme"))]
-        if crate::config::env::env_flag("ACME_ENABLED", false) {
-            eprintln!(
-                "⚠  {}",
-                t(runique_i18n::keys::framework::server::error::ACME_NOT_COMPILED)
-            );
-            eprintln!(
-                "   {}",
-                t(runique_i18n::keys::framework::server::info::ACME_ADD_FEATURE)
-            );
-        }
-
-        #[cfg(feature = "acme")]
-        if self.engine.config.security.acme_enabled {
-            return self.run_with_acme().await;
-        }
-
-        self.run_http().await
+        Ok(()) /* ~ changed by cargo-mutants ~ */
     }
 
     /// Standard HTTP server (no TLS).
     async fn run_http(self) -> Result<(), Box<dyn Error>> {
         let addr = format!(
             "{}:{}",
             self.engine.config.server.ip_server, self.engine.config.server.port
         );
```
</mutant>

<mutant id="M106" module="app" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M105 (`run_http` → `Ok(())` ne fait plus le bind).
à faire : voir M105.
</analyse>
fichier : `runique/src/app/runique_app.rs` (ligne 117 dans les sources figées)
fonction : `RuniqueApp::run_http`
mutation : replace RuniqueApp::run_http -> Result<(), Box<dyn Error>> with Ok(())
rejouer : `cargo mutants -p runique -f runique/src/app/runique_app.rs -F 'replace RuniqueApp::run_http -> Result<\(\), Box<dyn Error>> with Ok\(\(\)\)'`

```diff
@@ -109,55 +109,11 @@
             return self.run_with_acme().await;
         }
 
         self.run_http().await
     }
 
     /// Standard HTTP server (no TLS).
     async fn run_http(self) -> Result<(), Box<dyn Error>> {
-        let addr = format!(
-            "{}:{}",
-            self.engine.config.server.ip_server, self.engine.config.server.port
-        );
-
-        println!(
-            "   {}",
-            t(runique_i18n::keys::framework::server::info::OPERATIONAL)
-        );
-        println!(
-            "      └──>  {}",
-            tf(
-                runique_i18n::keys::framework::server::info::LAUNCHED,
-                &[format!("http://{addr}")]
-            )
-        );
-
-        #[cfg(feature = "orm")]
-        {
-            println!(
-                "          └──>  {}",
-                connected_db_message(self.engine.db.get_database_backend())
-            );
-            #[cfg(feature = "test-utils")]
-            eprintln!(
-                "          └──>  {}",
-                t(runique_i18n::keys::framework::server::info::TEST_UTILS_FEATURE_ENABLED)
-            );
-            println!(
-                "              └──> {}",
-                t(runique_i18n::keys::framework::server::hint::STOP)
-            );
-        }
-
-        let listener = TcpListener::bind(&addr).await?;
-
-        axum::serve(
-            listener,
-            self.router
-                .into_make_service_with_connect_info::<SocketAddr>(),
-        )
-        .with_graceful_shutdown(shutdown_signal())
-        .await?;
-
-        Ok(())
+        Ok(()) /* ~ changed by cargo-mutants ~ */
     }
 }
```
</mutant>

<mutant id="M107" module="app" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : `warn_hsts_preload` ne fait qu'un `tracing::warn!` ; la condition elle-même (`hsts_preload_misconfigured`) se teste à part.
à faire : rien (ou capture de traces, faible valeur).
</analyse>
fichier : `runique/src/app/builder/build.rs` (ligne 166 dans les sources figées)
fonction : `warn_hsts_preload`
mutation : replace warn_hsts_preload with ()
rejouer : `cargo mutants -p runique -f runique/src/app/builder/build.rs -F 'replace warn_hsts_preload with \(\)'`

```diff
@@ -158,26 +158,17 @@
         config.server.public_url = Some(format!("http://127.0.0.1:{}", config.server.port));
     }
 }
 
 /// HSTS `preload` requires `includeSubDomains` + `max-age ≥ 1 an` to be
 /// accepted on the browser preload list — warn once at boot if the combo
 /// is invalid (the header would otherwise be silently ignored for preload).
 fn warn_hsts_preload(config: &RuniqueConfig) {
-    if config.security.hsts_preload_misconfigured() {
-        tracing::warn!(
-            max_age = config.security.hsts_max_age,
-            include_subdomains = config.security.hsts_include_subdomains,
-            "{}",
-            crate::translation::t(
-                runique_i18n::keys::framework::build::log::HSTS_PRELOAD_SET_BUT_COMBO_INVALID
-            )
-        );
-    }
+    () /* ~ changed by cargo-mutants ~ */
 }
 
 fn warn_debug_in_prod(config: &RuniqueConfig) {
     if config.debug && !config.dev {
         tracing::warn!(
             "{}",
             t(runique_i18n::keys::framework::build::log::DEBUG_IN_PROD)
         );
```
</mutant>

<mutant id="M108" module="app" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : `warn_debug_in_prod` ne fait qu'un `tracing::warn!` (DEBUG en production).
à faire : rien.
</analyse>
fichier : `runique/src/app/builder/build.rs` (ligne 179 dans les sources figées)
fonction : `warn_debug_in_prod`
mutation : replace warn_debug_in_prod with ()
rejouer : `cargo mutants -p runique -f runique/src/app/builder/build.rs -F 'replace warn_debug_in_prod with \(\)'`

```diff
@@ -171,22 +171,17 @@
             crate::translation::t(
                 runique_i18n::keys::framework::build::log::HSTS_PRELOAD_SET_BUT_COMBO_INVALID
             )
         );
     }
 }
 
 fn warn_debug_in_prod(config: &RuniqueConfig) {
-    if config.debug && !config.dev {
-        tracing::warn!(
-            "{}",
-            t(runique_i18n::keys::framework::build::log::DEBUG_IN_PROD)
-        );
-    }
+    () /* ~ changed by cargo-mutants ~ */
 }
 
 /// The middleware toggles the engine keeps, with the exclusive login the
 /// admin reads at sign-in.
 fn middleware_features(middleware: &MiddlewareStaging) -> MiddlewareConfig {
     let mut features = middleware.features.clone();
     features.exclusive_login = middleware.exclusive_login;
     features
```
</mutant>

<mutant id="M109" module="app" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M108 ; seule la condition d'émission du warn change.
à faire : rien.
</analyse>
fichier : `runique/src/app/builder/build.rs` (ligne 179 dans les sources figées)
fonction : `warn_debug_in_prod`
mutation : replace && with || in warn_debug_in_prod
rejouer : `cargo mutants -p runique -f runique/src/app/builder/build.rs -F 'replace && with \|\| in warn_debug_in_prod'`

```diff
@@ -171,17 +171,17 @@
             crate::translation::t(
                 runique_i18n::keys::framework::build::log::HSTS_PRELOAD_SET_BUT_COMBO_INVALID
             )
         );
     }
 }
 
 fn warn_debug_in_prod(config: &RuniqueConfig) {
-    if config.debug && !config.dev {
+    if config.debug || /* ~ changed by cargo-mutants ~ */ !config.dev {
         tracing::warn!(
             "{}",
             t(runique_i18n::keys::framework::build::log::DEBUG_IN_PROD)
         );
     }
 }
 
 /// The middleware toggles the engine keeps, with the exclusive login the
```
</mutant>

<mutant id="M110" module="app" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M108.
à faire : rien.
</analyse>
fichier : `runique/src/app/builder/build.rs` (ligne 179 dans les sources figées)
fonction : `warn_debug_in_prod`
mutation : delete ! in warn_debug_in_prod
rejouer : `cargo mutants -p runique -f runique/src/app/builder/build.rs -F 'delete ! in warn_debug_in_prod'`

```diff
@@ -171,17 +171,17 @@
             crate::translation::t(
                 runique_i18n::keys::framework::build::log::HSTS_PRELOAD_SET_BUT_COMBO_INVALID
             )
         );
     }
 }
 
 fn warn_debug_in_prod(config: &RuniqueConfig) {
-    if config.debug && !config.dev {
+    if config.debug &&  /* ~ changed by cargo-mutants ~ */config.dev {
         tracing::warn!(
             "{}",
             t(runique_i18n::keys::framework::build::log::DEBUG_IN_PROD)
         );
     }
 }
 
 /// The middleware toggles the engine keeps, with the exclusive login the
```
</mutant>

<mutant id="M111" module="app" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `engine.features` n'est lu que pour `exclusive_login` (`admin/router/routes.rs`, connexion admin). Avec `Default::default()`, un `.middleware(|m| m.with_exclusive_login(true))` serait perdu en silence ; aucun test ne vérifie que le réglage arrive dans le moteur (les tests `exclusive_login` de `tests/auth/test_session_auth.rs` passent la valeur directement).
à faire : `runique/tests/app/test_runique_app.rs` : build avec `.middleware(|m| m.with_exclusive_login(true))`, puis `assert!(app.engine.features.exclusive_login)`.
</analyse>
fichier : `runique/src/app/builder/build.rs` (ligne 190 dans les sources figées)
fonction : `middleware_features`
mutation : replace middleware_features -> MiddlewareConfig with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/app/builder/build.rs -F 'replace middleware_features -> MiddlewareConfig with Default::default\(\)'`

```diff
@@ -182,19 +182,17 @@
             t(runique_i18n::keys::framework::build::log::DEBUG_IN_PROD)
         );
     }
 }
 
 /// The middleware toggles the engine keeps, with the exclusive login the
 /// admin reads at sign-in.
 fn middleware_features(middleware: &MiddlewareStaging) -> MiddlewareConfig {
-    let mut features = middleware.features.clone();
-    features.exclusive_login = middleware.exclusive_login;
-    features
+    Default::default() /* ~ changed by cargo-mutants ~ */
 }
 
 fn security_policies(
     middleware: &mut MiddlewareStaging,
     config: &RuniqueConfig,
     admin_enabled: bool,
 ) -> SecurityPolicies {
     let mut csp = middleware.security_policy.take().unwrap_or_default();
```
</mutant>

<mutant id="M112" module="app" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `build()` appelle `validate()` avant `all_ready()`, et `AdminStaging::validate` refuse déjà un admin activé au préfixe vide (`ADMIN_PREFIX_EMPTY`) : `admin_is_ready` (privée) ne peut jamais renvoyer `false` à cet endroit.
à faire : de préférence supprimer `all_ready`/`admin_is_ready` et l'erreur `NOT_READY` (code mort) ; sinon `exclude_re = 'replace RuniqueAppBuilder<P>::admin_is_ready -> bool with true'`.
</analyse>
fichier : `runique/src/app/builder/checks.rs` (ligne 114 dans les sources figées)
fonction : `RuniqueAppBuilder<P>::admin_is_ready`
mutation : replace RuniqueAppBuilder<P>::admin_is_ready -> bool with true
rejouer : `cargo mutants -p runique -f runique/src/app/builder/checks.rs -F 'replace RuniqueAppBuilder<P>::admin_is_ready -> bool with true'`

```diff
@@ -106,17 +106,17 @@
             return Err(BuildError::check(report));
         }
 
         Ok(())
     }
 
     #[cfg(feature = "admin")]
     fn admin_is_ready(&self) -> bool {
-        self.admin.is_ready()
+        true /* ~ changed by cargo-mutants ~ */
     }
 
     #[cfg(not(feature = "admin"))]
     fn admin_is_ready(&self) -> bool {
         true
     }
 
     pub(super) fn all_ready(&self) -> bool {
```
</mutant>

<mutant id="M113" module="app" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : la variante `#[cfg(not(feature = "admin"))]` n'est pas compilée avec les features de `.cargo/mutants.toml` (`runique/admin` activée) ; du code mort pour cette passe (et redondant de toute façon, voir M112).
à faire : `exclude_re = 'checks\.rs:\d+:\d+: replace RuniqueAppBuilder<P>::admin_is_ready -> bool with false'`. Attention : le même texte vise la variante admin (sans doute tuée) ; préciser la ligne si on veut la garder.
</analyse>
fichier : `runique/src/app/builder/checks.rs` (ligne 119 dans les sources figées)
fonction : `RuniqueAppBuilder<P>::admin_is_ready`
mutation : replace RuniqueAppBuilder<P>::admin_is_ready -> bool with false
rejouer : `cargo mutants -p runique -f runique/src/app/builder/checks.rs -F 'replace RuniqueAppBuilder<P>::admin_is_ready -> bool with false'`

```diff
@@ -111,17 +111,17 @@
 
     #[cfg(feature = "admin")]
     fn admin_is_ready(&self) -> bool {
         self.admin.is_ready()
     }
 
     #[cfg(not(feature = "admin"))]
     fn admin_is_ready(&self) -> bool {
-        true
+        false /* ~ changed by cargo-mutants ~ */
     }
 
     pub(super) fn all_ready(&self) -> bool {
         self.core.is_ready()
             && self.middleware.is_ready()
             && self.statics.is_ready()
             && self.admin_is_ready()
     }
```
</mutant>

<mutant id="M114" module="app" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : après `validate()`, chaque `is_ready` vaut `true` : `middleware` et `statics` renvoient `true` en dur ; `core` ne vaut `false` que sans base de données, ce que `CoreStaging::validate` refuse déjà (`DB_REQUIRED`) ; admin, voir M112. La branche `NOT_READY` est inatteignable.
à faire : supprimer `all_ready` (code mort) ; sinon `exclude_re = 'in RuniqueAppBuilder<P>::all_ready'`.
</analyse>
fichier : `runique/src/app/builder/checks.rs` (ligne 123 dans les sources figées)
fonction : `RuniqueAppBuilder<P>::all_ready`
mutation : replace RuniqueAppBuilder<P>::all_ready -> bool with true
rejouer : `cargo mutants -p runique -f runique/src/app/builder/checks.rs -F 'replace RuniqueAppBuilder<P>::all_ready -> bool with true'`

```diff
@@ -115,14 +115,11 @@
     }
 
     #[cfg(not(feature = "admin"))]
     fn admin_is_ready(&self) -> bool {
         true
     }
 
     pub(super) fn all_ready(&self) -> bool {
-        self.core.is_ready()
-            && self.middleware.is_ready()
-            && self.statics.is_ready()
-            && self.admin_is_ready()
+        true /* ~ changed by cargo-mutants ~ */
     }
 }
```
</mutant>

<mutant id="M115" module="app" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : voir M114.
à faire : voir M114.
</analyse>
fichier : `runique/src/app/builder/checks.rs` (ligne 126 dans les sources figées)
fonction : `RuniqueAppBuilder<P>::all_ready`
mutation : replace && with || in RuniqueAppBuilder<P>::all_ready
rejouer : `cargo mutants -p runique -f runique/src/app/builder/checks.rs -F 'replace && with \|\| in RuniqueAppBuilder<P>::all_ready'`

```diff
@@ -118,11 +118,11 @@
     fn admin_is_ready(&self) -> bool {
         true
     }
 
     pub(super) fn all_ready(&self) -> bool {
         self.core.is_ready()
             && self.middleware.is_ready()
             && self.statics.is_ready()
-            && self.admin_is_ready()
+            || /* ~ changed by cargo-mutants ~ */ self.admin_is_ready()
     }
 }
```
</mutant>

<mutant id="M116" module="app" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : voir M114.
à faire : voir M114.
</analyse>
fichier : `runique/src/app/builder/checks.rs` (ligne 124 dans les sources figées)
fonction : `RuniqueAppBuilder<P>::all_ready`
mutation : replace && with || in RuniqueAppBuilder<P>::all_ready
rejouer : `cargo mutants -p runique -f runique/src/app/builder/checks.rs -F 'replace && with \|\| in RuniqueAppBuilder<P>::all_ready'`

```diff
@@ -116,13 +116,13 @@
 
     #[cfg(not(feature = "admin"))]
     fn admin_is_ready(&self) -> bool {
         true
     }
 
     pub(super) fn all_ready(&self) -> bool {
         self.core.is_ready()
-            && self.middleware.is_ready()
+            || /* ~ changed by cargo-mutants ~ */ self.middleware.is_ready()
             && self.statics.is_ready()
             && self.admin_is_ready()
     }
 }
```
</mutant>

<mutant id="M117" module="app" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : voir M114.
à faire : voir M114.
</analyse>
fichier : `runique/src/app/builder/checks.rs` (ligne 125 dans les sources figées)
fonction : `RuniqueAppBuilder<P>::all_ready`
mutation : replace && with || in RuniqueAppBuilder<P>::all_ready
rejouer : `cargo mutants -p runique -f runique/src/app/builder/checks.rs -F 'replace && with \|\| in RuniqueAppBuilder<P>::all_ready'`

```diff
@@ -117,12 +117,12 @@
     #[cfg(not(feature = "admin"))]
     fn admin_is_ready(&self) -> bool {
         true
     }
 
     pub(super) fn all_ready(&self) -> bool {
         self.core.is_ready()
             && self.middleware.is_ready()
-            && self.statics.is_ready()
+            || /* ~ changed by cargo-mutants ~ */ self.statics.is_ready()
             && self.admin_is_ready()
     }
 }
```
</mutant>

<mutant id="M118" module="app" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `password_reset` configuré sur la route par défaut (`/forgot-password`), la mutation fait croire que la page « mot de passe oublié » occupe `/` et supprime la page d'accueil ; `tests/app/test_default_index.rs` ne construit jamais d'app avec `with_password_reset`.
à faire : `runique/tests/app/test_default_index.rs` : dev=true, `/` libre, `.with_password_reset(|c| c)` (avec les prérequis du builder typé, cf. `tests/auth/test_password_reset.rs`) → GET `/` = 200 avec « Runique is running ». Facultatif : `forgot_route("/")` → `/` sert le formulaire et non la page d'accueil.
</analyse>
fichier : `runique/src/app/builder/routes.rs` (ligne 45 dans les sources figées)
fonction : `welcome_page`
mutation : replace == with != in welcome_page
rejouer : `cargo mutants -p runique -f runique/src/app/builder/routes.rs -F 'replace == with != in welcome_page'`

```diff
@@ -37,17 +37,17 @@
 /// In production, an undeclared `/` stays a 404: a welcome page on a live
 /// site would look unfinished and name the framework.
 pub(super) fn welcome_page(
     router: Router,
     dev: bool,
     root_free: bool,
     password_reset: Option<&PasswordResetStaging>,
 ) -> Router {
-    let forgot_on_root = password_reset.is_some_and(|pr| pr.config.forgot_route == "/");
+    let forgot_on_root = password_reset.is_some_and(|pr| pr.config.forgot_route != /* ~ changed by cargo-mutants ~ */ "/");
     if dev && root_free && !forgot_on_root {
         router.route("/", axum::routing::get(default_index))
     } else {
         router
     }
 }
 
 /// The reset page an enabled admin needs for the accounts it creates, when
```
</mutant>

<mutant id="M119" module="app" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `||`, un admin désactivé et sans `with_password_reset` reçoit quand même la page de réinitialisation par défaut (`/reset-password/{token}`, montée et nommée `reset_password`) ; aucun test ne vérifie son absence sans admin.
à faire : `runique/tests/app/test_reset_link_base.rs` (ou `test_runique_app.rs`) : build sans admin ni réinitialisation → GET `/reset-password/abc` = 404 et `url_registry` sans `reset_password`.
</analyse>
fichier : `runique/src/app/builder/routes.rs` (ligne 67 dans les sources figées)
fonction : `admin_reset_page`
mutation : replace && with || in admin_reset_page
rejouer : `cargo mutants -p runique -f runique/src/app/builder/routes.rs -F 'replace && with \|\| in admin_reset_page'`

```diff
@@ -59,17 +59,17 @@
 /// Its "view site" link stays `/` unless set: on the host the browser is on,
 /// so the session cookie follows.
 #[cfg(feature = "admin")]
 pub(super) fn admin_reset_page(
     admin: &mut AdminStaging,
     password_reset: Option<&PasswordResetStaging>,
 ) -> Option<PasswordResetConfig> {
     let admin_reset =
-        (admin.enabled && password_reset.is_none()).then(PasswordResetConfig::default);
+        (admin.enabled || /* ~ changed by cargo-mutants ~ */ password_reset.is_none()).then(PasswordResetConfig::default);
     if let Some(pr) = password_reset {
         admin.config.reset_link = Some((&pr.config).into());
     } else if let Some(config) = &admin_reset {
         admin.config.reset_link = Some(config.into());
     }
     admin_reset
 }
 
```
</mutant>

<mutant id="M120" module="app" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : la garde `n > 0` choisit seulement si le nombre de droits supprimés est tracé ; `prune_orphan_droits` est appelée de toute façon et `Ok(_) => {}` ne fait rien (le nettoyage est couvert par `tests/app/test_prune_orphan_rights.rs`).
à faire : rien.
</analyse>
fichier : `runique/src/app/builder/routes.rs` (ligne 165 dans les sources figées)
fonction : `drop_unregistered_rights`
mutation : replace match guard n > 0 with false in drop_unregistered_rights
rejouer : `cargo mutants -p runique -f runique/src/app/builder/routes.rs -F 'replace match guard n > 0 with false in drop_unregistered_rights'`

```diff
@@ -157,17 +157,17 @@
 #[cfg(feature = "admin")]
 async fn drop_unregistered_rights(engine: &AEngine, admin: &AdminStaging) {
     let valid_keys = admin.site.keys();
     if !admin.site.has_project_models() {
         return;
     }
     let level = crate::log::log_level!(builder.registry);
     match prune_orphan_droits(&engine.db, &valid_keys).await {
-        Ok(n) if n > 0 => {
+        Ok(n) if false /* ~ changed by cargo-mutants ~ */ => {
             if let Some(level) = level {
                 crate::runique_log!(
                     level,
                     pruned = n,
                     "{}",
                     crate::translation::t(
                         runique_i18n::keys::framework::build::log::ORPHAN_GROUP_RIGHTS_PRUNED_BOOT
                     )
```
</mutant>

<mutant id="M121" module="app" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M120.
à faire : voir M120.
</analyse>
fichier : `runique/src/app/builder/routes.rs` (ligne 165 dans les sources figées)
fonction : `drop_unregistered_rights`
mutation : replace match guard n > 0 with true in drop_unregistered_rights
rejouer : `cargo mutants -p runique -f runique/src/app/builder/routes.rs -F 'replace match guard n > 0 with true in drop_unregistered_rights'`

```diff
@@ -157,17 +157,17 @@
 #[cfg(feature = "admin")]
 async fn drop_unregistered_rights(engine: &AEngine, admin: &AdminStaging) {
     let valid_keys = admin.site.keys();
     if !admin.site.has_project_models() {
         return;
     }
     let level = crate::log::log_level!(builder.registry);
     match prune_orphan_droits(&engine.db, &valid_keys).await {
-        Ok(n) if n > 0 => {
+        Ok(n) if true /* ~ changed by cargo-mutants ~ */ => {
             if let Some(level) = level {
                 crate::runique_log!(
                     level,
                     pruned = n,
                     "{}",
                     crate::translation::t(
                         runique_i18n::keys::framework::build::log::ORPHAN_GROUP_RIGHTS_PRUNED_BOOT
                     )
```
</mutant>

<mutant id="M122" module="app" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M120.
à faire : voir M120.
</analyse>
fichier : `runique/src/app/builder/routes.rs` (ligne 165 dans les sources figées)
fonction : `drop_unregistered_rights`
mutation : replace > with == in drop_unregistered_rights
rejouer : `cargo mutants -p runique -f runique/src/app/builder/routes.rs -F 'replace > with == in drop_unregistered_rights'`

```diff
@@ -157,17 +157,17 @@
 #[cfg(feature = "admin")]
 async fn drop_unregistered_rights(engine: &AEngine, admin: &AdminStaging) {
     let valid_keys = admin.site.keys();
     if !admin.site.has_project_models() {
         return;
     }
     let level = crate::log::log_level!(builder.registry);
     match prune_orphan_droits(&engine.db, &valid_keys).await {
-        Ok(n) if n > 0 => {
+        Ok(n) if n == /* ~ changed by cargo-mutants ~ */ 0 => {
             if let Some(level) = level {
                 crate::runique_log!(
                     level,
                     pruned = n,
                     "{}",
                     crate::translation::t(
                         runique_i18n::keys::framework::build::log::ORPHAN_GROUP_RIGHTS_PRUNED_BOOT
                     )
```
</mutant>

<mutant id="M123" module="app" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M120 (`n < 0` toujours faux sur un entier non signé : seul le log disparaît).
à faire : voir M120.
</analyse>
fichier : `runique/src/app/builder/routes.rs` (ligne 165 dans les sources figées)
fonction : `drop_unregistered_rights`
mutation : replace > with < in drop_unregistered_rights
rejouer : `cargo mutants -p runique -f runique/src/app/builder/routes.rs -F 'replace > with < in drop_unregistered_rights'`

```diff
@@ -157,17 +157,17 @@
 #[cfg(feature = "admin")]
 async fn drop_unregistered_rights(engine: &AEngine, admin: &AdminStaging) {
     let valid_keys = admin.site.keys();
     if !admin.site.has_project_models() {
         return;
     }
     let level = crate::log::log_level!(builder.registry);
     match prune_orphan_droits(&engine.db, &valid_keys).await {
-        Ok(n) if n > 0 => {
+        Ok(n) if n < /* ~ changed by cargo-mutants ~ */ 0 => {
             if let Some(level) = level {
                 crate::runique_log!(
                     level,
                     pruned = n,
                     "{}",
                     crate::translation::t(
                         runique_i18n::keys::framework::build::log::ORPHAN_GROUP_RIGHTS_PRUNED_BOOT
                     )
```
</mutant>

<mutant id="M124" module="app" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M120.
à faire : voir M120.
</analyse>
fichier : `runique/src/app/builder/routes.rs` (ligne 165 dans les sources figées)
fonction : `drop_unregistered_rights`
mutation : replace > with >= in drop_unregistered_rights
rejouer : `cargo mutants -p runique -f runique/src/app/builder/routes.rs -F 'replace > with >= in drop_unregistered_rights'`

```diff
@@ -157,17 +157,17 @@
 #[cfg(feature = "admin")]
 async fn drop_unregistered_rights(engine: &AEngine, admin: &AdminStaging) {
     let valid_keys = admin.site.keys();
     if !admin.site.has_project_models() {
         return;
     }
     let level = crate::log::log_level!(builder.registry);
     match prune_orphan_droits(&engine.db, &valid_keys).await {
-        Ok(n) if n > 0 => {
+        Ok(n) if n >= /* ~ changed by cargo-mutants ~ */ 0 => {
             if let Some(level) = level {
                 crate::runique_log!(
                     level,
                     pruned = n,
                     "{}",
                     crate::translation::t(
                         runique_i18n::keys::framework::build::log::ORPHAN_GROUP_RIGHTS_PRUNED_BOOT
                     )
```
</mutant>

<mutant id="M125" module="app" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : `start_logging` ne fait que configurer les traces (`with_env_levels`, `log_init`, abonné global) ; `vec![]` coupe les journaux et laisse `config.log` sans les niveaux du `.env`, sans effet sur le comportement HTTP. Les tests ne regardent ni les traces ni `_log_guards`.
à faire : facultatif et peu coûteux — `test_runique_app.rs` : build avec `config.dev = true` et un `RuniqueLog` par défaut, puis vérifier qu'un canal de `app.engine.config.log` a un niveau (comme dans le test `with_env_levels` de `log/mod.rs`).
</analyse>
fichier : `runique/src/app/builder/start.rs` (ligne 10 dans les sources figées)
fonction : `start_logging`
mutation : replace start_logging -> Vec<WorkerGuard> with vec![]
rejouer : `cargo mutants -p runique -f runique/src/app/builder/start.rs -F 'replace start_logging -> Vec<WorkerGuard> with vec!\[\]'`

```diff
@@ -2,19 +2,17 @@
 //! translations and its time zone.
 use crate::{config::RuniqueConfig, errors::build::BuildError, log::log_init};
 use tracing_appender::non_blocking::WorkerGuard;
 
 /// Turns the traces on, with the channels `.env` asks for (DEBUG, RUNIQUE_ENV)
 /// under those set by hand. First of all: `TemplateLoader::init()` and the
 /// middleware staging already trace.
 pub(super) fn start_logging(config: &mut RuniqueConfig) -> Vec<WorkerGuard> {
-    config.log = config.log.clone().with_env_levels(config.dev, config.debug);
-    log_init(config.log.clone());
-    config.log.init_subscriber()
+    vec![] /* ~ changed by cargo-mutants ~ */
 }
 
 /// A zone nobody knows would leave every date as stored, without a word.
 /// An empty one is no zone asked for: the site stays in UTC.
 pub(super) fn check_timezone(timezone: &str) -> Result<(), BuildError> {
     if !timezone.is_empty() && timezone.parse::<chrono_tz::Tz>().is_err() {
         return Err(BuildError::validation(crate::translation::tf(
             runique_i18n::keys::framework::build::error::TIMEZONE_UNKNOWN,
```
</mutant>

<mutant id="M126" module="app" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : `log_url_registry` ne fait que tracer le nombre de routes nommées.
à faire : rien.
</analyse>
fichier : `runique/src/app/builder/routes.rs` (ligne 271 dans les sources figées)
fonction : `log_url_registry`
mutation : replace log_url_registry with ()
rejouer : `cargo mutants -p runique -f runique/src/app/builder/routes.rs -F 'replace log_url_registry with \(\)'`

```diff
@@ -263,22 +263,10 @@
             crate::admin::router::routes::admin_no_store,
         )),
         None => router,
     }
 }
 
 /// Traces how many named URLs the registry holds once every route is in.
 pub(super) fn log_url_registry(engine: &AEngine) {
-    if let Some(level) = crate::log::log_level!(builder.routes) {
-        let count = engine
-            .url_registry
-            .read()
-            .map(|guard| guard.len())
-            .unwrap_or(0);
-        crate::runique_log!(
-            level,
-            routes = count,
-            "{}",
-            crate::translation::t(runique_i18n::keys::framework::build::log::URL_REGISTRY)
-        );
-    }
+    () /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M127" module="app" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : les trois `!` de `load_project_locales` ne commandent que des `tracing::warn!` (traductions manquantes, inconnues, placeholders) ; le chargement et les erreurs `LOCALES_INVALID`/`LANG_UNKNOWN` ne changent pas. La première analyse les rangeait en « test manquant » : à corriger.
à faire : rien.
</analyse>
fichier : `runique/src/app/builder/start.rs` (ligne 58 dans les sources figées)
fonction : `load_project_locales`
mutation : delete ! in load_project_locales
rejouer : `cargo mutants -p runique -f runique/src/app/builder/start.rs -F 'delete ! in load_project_locales'`

```diff
@@ -50,17 +50,17 @@
         }
         None => {
             if let Some(lang) = Lang::from_dotenv() {
                 set_default_lang(lang);
             }
         }
     }
     for language in &report.languages {
-        if !language.missing.is_empty() {
+        if  /* ~ changed by cargo-mutants ~ */language.missing.is_empty() {
             let total: usize = language.missing.iter().map(|(_, count)| count).sum();
             let subjects: Vec<String> = language
                 .missing
                 .iter()
                 .map(|(subject, count)| format!("{subject}: {count}"))
                 .collect();
             tracing::warn!(
                 "{}",
```
</mutant>

<mutant id="M128" module="app" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M127.
à faire : voir M127.
</analyse>
fichier : `runique/src/app/builder/start.rs` (ligne 77 dans les sources figées)
fonction : `load_project_locales`
mutation : delete ! in load_project_locales
rejouer : `cargo mutants -p runique -f runique/src/app/builder/start.rs -F 'delete ! in load_project_locales'`

```diff
@@ -69,17 +69,17 @@
                     &[
                         language.code.clone(),
                         total.to_string(),
                         subjects.join(", ")
                     ]
                 )
             );
         }
-        if !language.unknown.is_empty() {
+        if  /* ~ changed by cargo-mutants ~ */language.unknown.is_empty() {
             tracing::warn!(
                 "{}",
                 tf(
                     build::log::LOCALES_UNKNOWN,
                     &[language.code.clone(), language.unknown.join(", ")]
                 )
             );
         }
```
</mutant>

<mutant id="M129" module="app" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M127.
à faire : voir M127.
</analyse>
fichier : `runique/src/app/builder/start.rs` (ligne 86 dans les sources figées)
fonction : `load_project_locales`
mutation : delete ! in load_project_locales
rejouer : `cargo mutants -p runique -f runique/src/app/builder/start.rs -F 'delete ! in load_project_locales'`

```diff
@@ -78,17 +78,17 @@
             tracing::warn!(
                 "{}",
                 tf(
                     build::log::LOCALES_UNKNOWN,
                     &[language.code.clone(), language.unknown.join(", ")]
                 )
             );
         }
-        if !language.mismatched.is_empty() {
+        if  /* ~ changed by cargo-mutants ~ */language.mismatched.is_empty() {
             tracing::warn!(
                 "{}",
                 tf(
                     build::log::LOCALES_PLACEHOLDERS,
                     &[language.code.clone(), language.mismatched.join(", ")]
                 )
             );
         }
```
</mutant>

<mutant id="M130" module="app" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : le setter public `search_max_len` n'est utilisé dans aucun test ; renvoyer une staging par défaut perdrait ce réglage et les précédents.
à faire : `runique/tests/app/test_staging_builders.rs`, `admin_staging_builders_keep_every_setting` : ajouter `.filter_size(4).search_max_len(50)` au milieu de la chaîne et vérifier `a.config.filter_size == 4`, `a.config.search_max_len == 50` (tue M130 et M131).
</analyse>
fichier : `runique/src/app/staging/admin.rs` (ligne 199 dans les sources figées)
fonction : `AdminStaging::search_max_len`
mutation : replace AdminStaging::search_max_len -> Self with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/app/staging/admin.rs -F 'replace AdminStaging::search_max_len -> Self with Default::default\(\)'`

```diff
@@ -191,18 +191,17 @@
     /// (default: 10). A model's own `.list(|l| l.filter_size(n))` wins.
     pub fn filter_size(mut self, size: u64) -> Self {
         self.config = self.config.filter_size(size);
         self
     }
 
     /// Sets the longest caractere in search  sql.
     pub fn search_max_len(mut self, len: usize) -> Self {
-        self.config = self.config.search_max_len(len);
-        self
+        Default::default() /* ~ changed by cargo-mutants ~ */
     }
 
     /// Enables rate limiting on the admin login route.
     ///
     /// ```rust,ignore
     /// .with_admin(|a| a.with_rate_limiter(RateLimiter::new().max_requests(10).retry_after(60)))
     /// ```
     pub fn with_rate_limiter(mut self, limiter: RateLimiter) -> Self {
```
</mutant>

<mutant id="M131" module="app" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M130 (`filter_size`).
à faire : voir M130.
</analyse>
fichier : `runique/src/app/staging/admin.rs` (ligne 193 dans les sources figées)
fonction : `AdminStaging::filter_size`
mutation : replace AdminStaging::filter_size -> Self with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/app/staging/admin.rs -F 'replace AdminStaging::filter_size -> Self with Default::default\(\)'`

```diff
@@ -185,18 +185,17 @@
     pub fn page_size(mut self, size: u64) -> Self {
         self.config = self.config.page_size(size);
         self
     }
 
     /// Sets the values each filter group of a list shows before its arrows
     /// (default: 10). A model's own `.list(|l| l.filter_size(n))` wins.
     pub fn filter_size(mut self, size: u64) -> Self {
-        self.config = self.config.filter_size(size);
-        self
+        Default::default() /* ~ changed by cargo-mutants ~ */
     }
 
     /// Sets the longest caractere in search  sql.
     pub fn search_max_len(mut self, len: usize) -> Self {
         self.config = self.config.search_max_len(len);
         self
     }
 
```
</mutant>

<mutant id="M132" module="app" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : `log_boot` ne fait que tracer (configuration de l'admin, alerte « pas de LoginGuard ni de rate limiter », options sans effet) ; les mutations changent seulement quand ces alertes sont émises.
à faire : rien (ou capture de traces pour l'alerte `BOOT_NO_GUARD`, la seule utile en sécurité).
</analyse>
fichier : `runique/src/app/staging/admin.rs` (ligne 441 dans les sources figées)
fonction : `AdminStaging::log_boot`
mutation : delete ! in AdminStaging::log_boot
rejouer : `cargo mutants -p runique -f runique/src/app/staging/admin.rs -F 'delete ! in AdminStaging::log_boot'`

```diff
@@ -433,17 +433,17 @@
                     model = %route.model_key,
                     overrides = ?route.overrides,
                     "{}", t(runique_i18n::keys::admin::log::BOOT_ROUTE)
                 );
             }
         }
 
         let warn = level.unwrap_or(Level::WARN);
-        if !dev && self.config.login_guard.is_none() && self.config.rate_limiter.is_none() {
+        if  /* ~ changed by cargo-mutants ~ */dev && self.config.login_guard.is_none() && self.config.rate_limiter.is_none() {
             crate::runique_log!(warn, "{}", t(runique_i18n::keys::admin::log::BOOT_NO_GUARD));
         }
         for model in self.site.project_models() {
             let without_effect = model.boot_summary().without_effect;
             if !without_effect.is_empty() {
                 crate::runique_log!(
                     warn,
                     key = model.key(),
```
</mutant>

<mutant id="M133" module="app" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M132.
à faire : voir M132.
</analyse>
fichier : `runique/src/app/staging/admin.rs` (ligne 441 dans les sources figées)
fonction : `AdminStaging::log_boot`
mutation : replace && with || in AdminStaging::log_boot
rejouer : `cargo mutants -p runique -f runique/src/app/staging/admin.rs -F 'replace && with \|\| in AdminStaging::log_boot'`

```diff
@@ -433,17 +433,17 @@
                     model = %route.model_key,
                     overrides = ?route.overrides,
                     "{}", t(runique_i18n::keys::admin::log::BOOT_ROUTE)
                 );
             }
         }
 
         let warn = level.unwrap_or(Level::WARN);
-        if !dev && self.config.login_guard.is_none() && self.config.rate_limiter.is_none() {
+        if !dev && self.config.login_guard.is_none() || /* ~ changed by cargo-mutants ~ */ self.config.rate_limiter.is_none() {
             crate::runique_log!(warn, "{}", t(runique_i18n::keys::admin::log::BOOT_NO_GUARD));
         }
         for model in self.site.project_models() {
             let without_effect = model.boot_summary().without_effect;
             if !without_effect.is_empty() {
                 crate::runique_log!(
                     warn,
                     key = model.key(),
```
</mutant>

<mutant id="M134" module="app" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M132.
à faire : voir M132.
</analyse>
fichier : `runique/src/app/staging/admin.rs` (ligne 441 dans les sources figées)
fonction : `AdminStaging::log_boot`
mutation : replace && with || in AdminStaging::log_boot
rejouer : `cargo mutants -p runique -f runique/src/app/staging/admin.rs -F 'replace && with \|\| in AdminStaging::log_boot'`

```diff
@@ -433,17 +433,17 @@
                     model = %route.model_key,
                     overrides = ?route.overrides,
                     "{}", t(runique_i18n::keys::admin::log::BOOT_ROUTE)
                 );
             }
         }
 
         let warn = level.unwrap_or(Level::WARN);
-        if !dev && self.config.login_guard.is_none() && self.config.rate_limiter.is_none() {
+        if !dev || /* ~ changed by cargo-mutants ~ */ self.config.login_guard.is_none() && self.config.rate_limiter.is_none() {
             crate::runique_log!(warn, "{}", t(runique_i18n::keys::admin::log::BOOT_NO_GUARD));
         }
         for model in self.site.project_models() {
             let without_effect = model.boot_summary().without_effect;
             if !without_effect.is_empty() {
                 crate::runique_log!(
                     warn,
                     key = model.key(),
```
</mutant>

<mutant id="M135" module="app" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M132.
à faire : voir M132.
</analyse>
fichier : `runique/src/app/staging/admin.rs` (ligne 401 dans les sources figées)
fonction : `AdminStaging::log_boot`
mutation : replace AdminStaging::log_boot with ()
rejouer : `cargo mutants -p runique -f runique/src/app/staging/admin.rs -F 'replace AdminStaging::log_boot with \(\)'`

```diff
@@ -393,70 +393,17 @@
     }
 
     /// Returns `true` if the admin is disabled, or enabled with a non-empty
     /// route prefix configured.
     /// What the admin serves, written once at boot on the `builder.registry`
     /// channel. Two findings are never silent: a sign-in page without any
     /// limit on password attempts, and list options no page shows yet.
     pub(crate) fn log_boot(&self, dev: bool) {
-        let level = crate::log::log_level!(builder.registry);
-        if let Some(level) = level {
-            crate::runique_log!(
-                level,
-                prefix = %self.public_prefix(),
-                models = self.site.models().count(),
-                page_size = self.config.page_size,
-                filter_size = self.config.filter_size,
-                search_max_len = self.config.search_max_len,
-                robots_txt = self.robots_txt,
-                sitemap = ?self.sitemap_url,
-                "{}",
-                t(runique_i18n::keys::admin::log::BOOT_ADMIN)
-            );
-            for model in self.site.models() {
-                let summary = model.boot_summary();
-                crate::runique_log!(
-                    level,
-                    key = model.key(),
-                    title = %model.title(),
-                    display = summary.display,
-                    filters = summary.filters,
-                    actions = summary.actions,
-                    form_fields = summary.form_fields,
-                    "{}", t(runique_i18n::keys::admin::log::BOOT_MODEL)
-                );
-            }
-            for route in &self.declared_routes {
-                crate::runique_log!(
-                    level,
-                    path = %route.path,
-                    name = %route.name,
-                    model = %route.model_key,
-                    overrides = ?route.overrides,
-                    "{}", t(runique_i18n::keys::admin::log::BOOT_ROUTE)
-                );
-            }
-        }
-
-        let warn = level.unwrap_or(Level::WARN);
-        if !dev && self.config.login_guard.is_none() && self.config.rate_limiter.is_none() {
-            crate::runique_log!(warn, "{}", t(runique_i18n::keys::admin::log::BOOT_NO_GUARD));
-        }
-        for model in self.site.project_models() {
-            let without_effect = model.boot_summary().without_effect;
-            if !without_effect.is_empty() {
-                crate::runique_log!(
-                    warn,
-                    key = model.key(),
-                    options = %without_effect.join(", "),
-                    "{}", t(runique_i18n::keys::admin::log::BOOT_OPTIONS_WITHOUT_EFFECT)
-                );
-            }
-        }
+        () /* ~ changed by cargo-mutants ~ */
     }
 
     pub fn is_ready(&self) -> bool {
         if !self.enabled {
             return true;
         }
         !self.config.prefix.is_empty()
     }
```
</mutant>

<mutant id="M136" module="app" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M132.
à faire : voir M132.
</analyse>
fichier : `runique/src/app/staging/admin.rs` (ligne 446 dans les sources figées)
fonction : `AdminStaging::log_boot`
mutation : delete ! in AdminStaging::log_boot
rejouer : `cargo mutants -p runique -f runique/src/app/staging/admin.rs -F 'delete ! in AdminStaging::log_boot'`

```diff
@@ -438,17 +438,17 @@
         }
 
         let warn = level.unwrap_or(Level::WARN);
         if !dev && self.config.login_guard.is_none() && self.config.rate_limiter.is_none() {
             crate::runique_log!(warn, "{}", t(runique_i18n::keys::admin::log::BOOT_NO_GUARD));
         }
         for model in self.site.project_models() {
             let without_effect = model.boot_summary().without_effect;
-            if !without_effect.is_empty() {
+            if  /* ~ changed by cargo-mutants ~ */without_effect.is_empty() {
                 crate::runique_log!(
                     warn,
                     key = model.key(),
                     options = %without_effect.join(", "),
                     "{}", t(runique_i18n::keys::admin::log::BOOT_OPTIONS_WITHOUT_EFFECT)
                 );
             }
         }
```
</mutant>

<mutant id="M137" module="app" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `AdminStaging::is_ready` est publique ; `tests/config/test_builder.rs` ne teste que « désactivé → true » et « activé avec le préfixe par défaut → true », jamais le cas `false`. Dans `build()`, elle est redondante avec `validate()` (voir M112) : valeur faible.
à faire : `runique/tests/config/test_builder.rs` : `assert!(!AdminStaging::new().enable().path("").is_ready())` (tue M137 et M138). Ou supprimer `is_ready` en même temps que `all_ready`.
</analyse>
fichier : `runique/src/app/staging/admin.rs` (ligne 458 dans les sources figées)
fonction : `AdminStaging::is_ready`
mutation : replace AdminStaging::is_ready -> bool with true
rejouer : `cargo mutants -p runique -f runique/src/app/staging/admin.rs -F 'replace AdminStaging::is_ready -> bool with true'`

```diff
@@ -450,20 +450,17 @@
                     options = %without_effect.join(", "),
                     "{}", t(runique_i18n::keys::admin::log::BOOT_OPTIONS_WITHOUT_EFFECT)
                 );
             }
         }
     }
 
     pub fn is_ready(&self) -> bool {
-        if !self.enabled {
-            return true;
-        }
-        !self.config.prefix.is_empty()
+        true /* ~ changed by cargo-mutants ~ */
     }
 }
 
 impl Default for AdminStaging {
     fn default() -> Self {
         Self::new()
     }
 }
```
</mutant>

<mutant id="M138" module="app" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M137 (sans `!`, un admin activé renvoie toujours `true`).
à faire : voir M137.
</analyse>
fichier : `runique/src/app/staging/admin.rs` (ligne 458 dans les sources figées)
fonction : `AdminStaging::is_ready`
mutation : delete ! in AdminStaging::is_ready
rejouer : `cargo mutants -p runique -f runique/src/app/staging/admin.rs -F 'delete ! in AdminStaging::is_ready'`

```diff
@@ -450,17 +450,17 @@
                     options = %without_effect.join(", "),
                     "{}", t(runique_i18n::keys::admin::log::BOOT_OPTIONS_WITHOUT_EFFECT)
                 );
             }
         }
     }
 
     pub fn is_ready(&self) -> bool {
-        if !self.enabled {
+        if  /* ~ changed by cargo-mutants ~ */self.enabled {
             return true;
         }
         !self.config.prefix.is_empty()
     }
 }
 
 impl Default for AdminStaging {
     fn default() -> Self {
```
</mutant>

<mutant id="M139" module="app" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : sans la feature `acme` (absente de `.cargo/mutants.toml`), `acme_active` vaut toujours `false` : la mutation monte `HttpsRedirect` même sans `enforce_https`, mais `https_redirect_middleware` vérifie lui-même `enforce_https` et laisse passer la requête. Seule la liste tracée par `log_stack` change. Avec `acme`, la différence serait observable (redirection sur `X-Forwarded-Proto: http` alors que Runique sert déjà TLS).
à faire : `exclude_re = 'applicator\.rs:\d+:\d+: replace && with \|\| in MiddlewareStaging::apply_middleware'` (vise aussi le `&&` de `acme_active`, lui aussi équivalent sans `acme`) ; ou une passe avec `runique/acme` et un test qui l'active.
</analyse>
fichier : `runique/src/app/staging/applicator.rs` (ligne 179 dans les sources figées)
fonction : `MiddlewareStaging::apply_middleware`
mutation : replace && with || in MiddlewareStaging::apply_middleware
rejouer : `cargo mutants -p runique -f runique/src/app/staging/applicator.rs -F 'replace && with \|\| in MiddlewareStaging::apply_middleware'`

```diff
@@ -171,17 +171,17 @@
                 engine,
                 allowed_hosts_middleware
             ));
         }
         // HTTPS redirect behind a TLS-terminating proxy. Not with ACME:
         // Runique serves TLS itself there, no request carries `X-Forwarded-Proto`,
         // and its port-80 listener already redirects.
         let acme_active = cfg!(feature = "acme") && engine.config.security.acme_enabled;
-        if engine.config.security.enforce_https && !acme_active {
+        if engine.config.security.enforce_https || /* ~ changed by cargo-mutants ~ */ !acme_active {
             entries.push(with_engine!(
                 SLOT_HTTPS_REDIRECT,
                 "HttpsRedirect",
                 engine,
                 https_redirect_middleware
             ));
         }
         // The developer's middlewares, between ErrorHandler and CSP (slots 20+)
```
</mutant>

<mutant id="M140" module="app" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : aucun test n'enregistre assez de middlewares personnalisés pour qu'un slot entre en collision. Avec `SLOT_CUSTOM_BASE = 60` et `SLOT_OPEN_REDIRECT = 70`, le 11e `add_custom` prend le slot 70 ; la mutation l'accepterait avec un ordre non défini. Le commentaire (« 6+ … 25 ») est périmé.
à faire : `runique/tests/app/test_runique_app.rs` (ou `tests/middleware/`) : build avec 11 × `.middleware(|m| m.add_custom(|r| r))` → `build()` renvoie `Err` contenant le message `SLOT_COLLISION` ; avec 10, `Ok`. Corriger le commentaire de `check_slots`.
</analyse>
fichier : `runique/src/app/staging/applicator.rs` (ligne 331 dans les sources figées)
fonction : `check_slots`
mutation : replace check_slots -> Result<(), BuildError> with Ok(())
rejouer : `cargo mutants -p runique -f runique/src/app/staging/applicator.rs -F 'replace check_slots -> Result<\(\), BuildError> with Ok\(\(\)\)'`

```diff
@@ -323,30 +323,17 @@
 
 /// Refuses two middlewares on one slot instead of applying them in an
 /// undefined relative order (the exact class of silent bug this slot system
 /// exists to prevent — see the CSRF/Session story at the top of this file).
 /// Most likely trigger: enough custom middlewares registered that
 /// `SLOT_CUSTOM_BASE + i` walks into a fixed slot (e.g. 6+ custom
 /// middlewares reaches 25 = SLOT_OPEN_REDIRECT).
 fn check_slots(entries: &[MiddlewareEntry]) -> Result<(), BuildError> {
-    let mut seen: HashMap<u16, &'static str> = HashMap::new();
-    for entry in entries {
-        if let Some(existing) = seen.insert(entry.slot, entry.name) {
-            return Err(BuildError::validation(tf(
-                runique_i18n::keys::framework::middleware::error::SLOT_COLLISION,
-                &[
-                    existing.to_string(),
-                    entry.name.to_string(),
-                    entry.slot.to_string(),
-                ],
-            )));
-        }
-    }
-    Ok(())
+    Ok(()) /* ~ changed by cargo-mutants ~ */
 }
 
 fn log_stack(entries: &[MiddlewareEntry]) {
     if let Some(level) = crate::log::log_level!(builder.middleware) {
         crate::runique_log!(
             level,
             count = entries.len(),
             "{}",
```
</mutant>

<mutant id="M141" module="app" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : `log_stack` ne fait que tracer la pile de middlewares.
à faire : rien.
</analyse>
fichier : `runique/src/app/staging/applicator.rs` (ligne 348 dans les sources figées)
fonction : `log_stack`
mutation : replace log_stack with ()
rejouer : `cargo mutants -p runique -f runique/src/app/staging/applicator.rs -F 'replace log_stack with \(\)'`

```diff
@@ -340,20 +340,10 @@
                 ],
             )));
         }
     }
     Ok(())
 }
 
 fn log_stack(entries: &[MiddlewareEntry]) {
-    if let Some(level) = crate::log::log_level!(builder.middleware) {
-        crate::runique_log!(
-            level,
-            count = entries.len(),
-            "{}",
-            crate::translation::t(runique_i18n::keys::framework::middleware::log::MIDDLEWARE_STACK)
-        );
-        for entry in entries {
-            crate::runique_log!(level, slot = entry.slot, name = %entry.name, "{}", crate::translation::t(runique_i18n::keys::framework::middleware::log::MIDDLEWARE_SLOT));
-        }
-    }
+    () /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M142" module="auth" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : Juste avant, l'entrée est supprimée si `last.elapsed() >= lockout_secs` (Duration). `elapsed().as_secs()` arrondit vers le bas, donc il vaut toujours moins que `lockout_secs` à cet endroit ; `<=` ne diffère que si l'horloge franchit la seconde entre les deux lectures de `elapsed()` (course de quelques nanosecondes, impossible à tester de façon fiable).
à faire : exclude_re `'replace < with <= in LoginGuard::remaining_lockout_secs'`
</analyse>
fichier : `runique/src/auth/guard.rs` (ligne 199 dans les sources figées)
fonction : `LoginGuard::remaining_lockout_secs`
mutation : replace < with <= in LoginGuard::remaining_lockout_secs
rejouer : `cargo mutants -p runique -f runique/src/auth/guard.rs -F 'replace < with <= in LoginGuard::remaining_lockout_secs'`

```diff
@@ -191,17 +191,17 @@
         {
             store.remove(username);
             return None;
         }
         if let Some((attempts, last)) = store.get(username)
             && *attempts >= self.max_attempts
         {
             let elapsed = last.elapsed().as_secs();
-            if elapsed < self.lockout_secs {
+            if elapsed <= /* ~ changed by cargo-mutants ~ */ self.lockout_secs {
                 return Some(self.lockout_secs.saturating_sub(elapsed));
             }
         }
         None
     }
 
     /// Cleanup cadence, capped so expired entries aren't retained for a full
     /// long lockout period. Only the admin's login spawns that cleanup.
```
</mutant>

<mutant id="M143" module="auth" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `resolve` et `consume_in_transaction` cherchent tous deux la ligne par `TokenHash` ; la table n'a qu'une ligne par utilisateur (`on_conflict(UserId)`) et un hash désigne une seule ligne. `Ok(Some(id))` avec `id != user.id` n'arrive donc qu'en cas de collision de hash. C'est une garde de défense en profondeur, sans chemin pour l'atteindre.
à faire : exclude_re `'replace match guard user_id == user\.id with true in handle_password_reset'` (ou garder la garde non testée sciemment)
</analyse>
fichier : `runique/src/auth/password.rs` (ligne 646 dans les sources figées)
fonction : `handle_password_reset`
mutation : replace match guard user_id == user.id with true in handle_password_reset
rejouer : `cargo mutants -p runique -f runique/src/auth/password.rs -F 'replace match guard user_id == user\.id with true in handle_password_reset'`

```diff
@@ -638,17 +638,17 @@
                 "title"      => t(runique_i18n::keys::framework::reset::label::RESET_TITLE).as_ref(),
                 "reset_form" => &form,
                 "token"      => &token,
             });
             return request.render(template);
         }
     };
     let consumed_user_id = match consume_in_transaction(&txn, &token).await {
-        Ok(Some(user_id)) if user_id == user.id => user_id,
+        Ok(Some(user_id)) if true /* ~ changed by cargo-mutants ~ */ => user_id,
         Ok(_) => {
             if let Err(error) = txn.rollback().await {
                 tracing::error!(error = %error, "{}", crate::translation::t(runique_i18n::keys::framework::reset::log::PASSWORD_RESET_ROLLBACK_FAILED));
             }
             request
                 .notices
                 .error(
                     t(runique_i18n::keys::framework::reset::error::INVALID_OR_EXPIRED).to_string(),
```
</mutant>

<mutant id="M144" module="auth" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : La ligne est sous `#[cfg(feature = "pk-uuid")]` : elle n'est pas compilée dans la passe principale (all-databases/test-utils/admin), donc la mutation ne change rien au binaire. Dans la passe pk-uuid, ce même mutant n'apparaît pas parmi les ratés : il y est attrapé.
à faire : ne pas l'exclure dans mutants.toml : le même texte de mutation existe pour `insert && !self.created_at.is_set()`, qui est attrapé, et la passe pk-uuid l'attrape aussi. L'ignorer dans les passes sans pk-uuid, avec un `--exclude-re 'user\.rs:89:'` en ligne de commande.
</analyse>
fichier : `runique/src/auth/user.rs` (ligne 89 dans les sources figées)
fonction : `<impl ActiveModelBehavior for ActiveModel>::before_save`
mutation : replace && with || in <impl ActiveModelBehavior for ActiveModel>::before_save
rejouer : `cargo mutants -p runique -f runique/src/auth/user.rs -F 'replace && with \|\| in <impl ActiveModelBehavior for ActiveModel>::before_save'`

```diff
@@ -81,17 +81,17 @@
     /// account inserted without one gets it here, whoever inserts it (admin,
     /// CLI, a project's own registration form). Its dates too: a date the
     /// writer sets itself is kept.
     async fn before_save<C>(mut self, _db: &C, insert: bool) -> Result<Self, DbErr>
     where
         C: ConnectionTrait,
     {
         #[cfg(feature = "pk-uuid")]
-        if insert && self.id.is_not_set() {
+        if insert || /* ~ changed by cargo-mutants ~ */ self.id.is_not_set() {
             self.id = Set(uuid::Uuid::now_v7());
         }
         let now = Utc::now().naive_utc();
         if insert && !self.created_at.is_set() {
             self.created_at = Set(Some(now));
         }
         if !self.updated_at.is_set() {
             self.updated_at = Set(Some(now));
```
</mutant>

<mutant id="M145" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : Avec `||`, il suffit que la cible soit un autre compte : un admin peut alors gérer les groupes d'un dirigeant ou du superuser (escalade). Les tests vérifient seulement que le superuser ne voit pas sa propre page (qui reste refusée avec `||`, car son rang n'est pas inférieur au sien) et ne testent jamais un acteur face à un rang supérieur.
à faire : test unitaire dans `runique/src/auth/gate/membership.rs` (`#[cfg(test)]`, fixtures de `gate::test_support`) : acteur `Rang::Admin` id 1, cible `user::Model` `is_dirigeant = true` id 2 → `may_set_memberships == false` ; avec la cible `is_superuser`, `false` aussi. En complément, dans `test_declared_admin_routes.rs` : un ADMIN qui poste `/users/{SUPERUSER}/groups` ne change rien.
</analyse>
fichier : `runique/src/auth/gate/membership.rs` (ligne 52 dans les sources figées)
fonction : `may_set_memberships`
mutation : replace && with || in may_set_memberships
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/membership.rs -F 'replace && with \|\| in may_set_memberships'`

```diff
@@ -44,17 +44,17 @@
         .into_iter()
         .filter(|g| may_set_group(actor, g).is_ok())
         .collect())
 }
 
 /// Whether `actor` may set `target`'s groups: an account of a rank below
 /// his, never his own.
 pub(crate) fn may_set_memberships(actor: &CurrentUser, target: &user::Model) -> bool {
-    target.id != actor.id && Rang::from(target) < actor.rang
+    target.id != actor.id || /* ~ changed by cargo-mutants ~ */ Rang::from(target) < actor.rang
 }
 
 /// Sets which of the groups `actor` manages `target` belongs to: `wanted`,
 /// the others left as they were. Refused whole when `wanted` names a group
 /// he doesn't manage, or puts an account with a rank in a group an admin
 /// answers for (such a group holds site accounts only). One history row.
 pub(crate) async fn set_memberships(
     actor: &CurrentUser,
```
</mutant>

<mutant id="M146" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : Avec `<=`, un compte peut gérer les groupes d'un compte du même rang (un admin pour un autre admin, un dirigeant pour un autre dirigeant). Aucun test ne met deux comptes de même rang face à face.
à faire : dans le même test unitaire, acteur Admin id 1 et cible admin id 2 → `false` ; acteur Dirigeant et cible dirigeant → `false`. Contrôle positif : acteur Admin et cible Lambda → `true`.
</analyse>
fichier : `runique/src/auth/gate/membership.rs` (ligne 52 dans les sources figées)
fonction : `may_set_memberships`
mutation : replace < with <= in may_set_memberships
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/membership.rs -F 'replace < with <= in may_set_memberships'`

```diff
@@ -44,17 +44,17 @@
         .into_iter()
         .filter(|g| may_set_group(actor, g).is_ok())
         .collect())
 }
 
 /// Whether `actor` may set `target`'s groups: an account of a rank below
 /// his, never his own.
 pub(crate) fn may_set_memberships(actor: &CurrentUser, target: &user::Model) -> bool {
-    target.id != actor.id && Rang::from(target) < actor.rang
+    target.id != actor.id && Rang::from(target) <= /* ~ changed by cargo-mutants ~ */ actor.rang
 }
 
 /// Sets which of the groups `actor` manages `target` belongs to: `wanted`,
 /// the others left as they were. Refused whole when `wanted` names a group
 /// he doesn't manage, or puts an account with a rank in a group an admin
 /// answers for (such a group holds site accounts only). One history row.
 pub(crate) async fn set_memberships(
     actor: &CurrentUser,
```
</mutant>

<mutant id="M147" module="auth" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : Helper `tests::grid_row` de `rank.rs`. De plus, `Set(None)` et `NotSet` donnent le même NULL à l'insertion.
à faire : exclude_re `'tests::'` (couvre tous les helpers de test de cette tranche)
</analyse>
fichier : `runique/src/auth/gate/rank.rs` (ligne 185 dans les sources figées)
fonction : `tests::grid_row`
mutation : delete field groupe_id from struct group_rights::ActiveModel expression in tests::grid_row
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rank.rs -F 'delete field groupe_id from struct group_rights::ActiveModel expression in tests::grid_row'`

```diff
@@ -177,17 +177,17 @@
             .unwrap()
             .unwrap()
             .responsable_id
     }
 
     /// One row of the admin's (33) own grid.
     async fn grid_row(db: &ADb) {
         group_rights::ActiveModel {
-            groupe_id: Set(None),
+             /* ~ changed by cargo-mutants ~ */
             user_id: Set(Some(pk(33))),
             resource_key: Set("notes".into()),
             colonne: Set(String::new()),
             can_create: Set(false),
             can_read: Set(true),
             can_read_own: Set(false),
             can_update: Set(false),
             can_update_own: Set(false),
```
</mutant>

<mutant id="M148" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `!(read || update && delete)` laisse passer `update` seul ou `delete` seul sur la table des groupes. Le seul test (`an_admin_never_gets_a_full_right_on_the_groups`) ne coche que `read`. Par HTTP, `sent_grid` pose déjà le même plancher, mais `set_admin_rights` est la barrière de la gate : un `update` plein ouvrirait à l'admin les groupes des autres.
à faire : dans `rights_grid.rs::tests::an_admin_never_gets_a_full_right_on_the_groups`, ajouter `TableRights { update: true, .. }` puis `TableRights { delete: true, .. }` sur `GROUPES` → `set_admin_rights(...).is_err()` pour chacun.
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 156 dans les sources figées)
fonction : `keeps_group_floor`
mutation : replace || with && in keeps_group_floor
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'replace \|\| with && in keeps_group_floor'`

```diff
@@ -148,17 +148,17 @@
 /// The rights an admin may hold on the groups: create, and act on those he
 /// answers for. A full right would open the other admins' groups and the
 /// dirigeant's: never set, whoever ticks it.
 pub(crate) const ADMIN_GROUP_RIGHTS: [&str; 4] = ["create", "read_own", "update_own", "delete_own"];
 
 /// Whether `grant` keeps to `ADMIN_GROUP_RIGHTS` on the groups' table.
 fn keeps_group_floor(grant: &TableGrant) -> bool {
     grant.resource_key != resource_key::GROUPES
-        || !(grant.table.read || grant.table.update || grant.table.delete)
+        || !(grant.table.read || grant.table.update && /* ~ changed by cargo-mutants ~ */ grant.table.delete)
 }
 
 fn refused(reason: RefusalReason) -> DbErr {
     DbErr::Custom(Refusal::new(reason).message())
 }
 
 /// May `actor` set `target`'s grid: a dirigeant or the superuser, on an
 /// admin, never on themselves. The target's rank is read here, in the write's
```
</mutant>

<mutant id="M149" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : Avec `&&`, un acteur de rang Admin passe la première garde dès que la cible n'est pas lui ; si la cible est un admin, `may_set` renvoie `Ok`. Un admin pourrait alors réécrire la grille de droits d'un autre admin (escalade, via `rights_view` et `detail.rs`). Tous les tests utilisent un dirigeant comme acteur.
à faire : test dans `rights_grid.rs::tests` : `CurrentUser { rang: Rang::Admin, id: pk(34), .. }` appelle `set_admin_rights(.., pk(33) /* admin */, ..)` → `Err` contenant le message `RankTooLow`, et la grille de 33 est inchangée. Ajouter aussi le cas d'un dirigeant sur lui-même → `Err`.
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 167 dans les sources figées)
fonction : `may_set`
mutation : replace || with && in may_set
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'replace \|\| with && in may_set'`

```diff
@@ -159,17 +159,17 @@
 fn refused(reason: RefusalReason) -> DbErr {
     DbErr::Custom(Refusal::new(reason).message())
 }
 
 /// May `actor` set `target`'s grid: a dirigeant or the superuser, on an
 /// admin, never on themselves. The target's rank is read here, in the write's
 /// transaction for `set_admin_rights`.
 pub(crate) fn may_set(actor: &CurrentUser, target: &user::Model) -> Result<(), DbErr> {
-    if actor.rang < Rang::Dirigeant || target.id == actor.id {
+    if actor.rang < Rang::Dirigeant && /* ~ changed by cargo-mutants ~ */ target.id == actor.id {
         return Err(refused(RefusalReason::RankTooLow));
     }
     if Rang::from(target) != Rang::Admin {
         return Err(refused(RefusalReason::NotFound));
     }
     Ok(())
 }
 
```
</mutant>

<mutant id="M150" module="auth" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : Sans `groupe_id: Set(None)`, le champ reste `NotSet` : la colonne nullable sans défaut est omise de l'INSERT et vaut NULL, comme avant. La ligne relue est la même.
à faire : exclude_re `'delete field groupe_id from struct group_rights::ActiveModel expression in set_admin_rights'`
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 208 dans les sources figées)
fonction : `set_admin_rights`
mutation : delete field groupe_id from struct group_rights::ActiveModel expression in set_admin_rights
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'delete field groupe_id from struct group_rights::ActiveModel expression in set_admin_rights'`

```diff
@@ -200,17 +200,17 @@
         .await?;
     group_rights::Entity::delete_many()
         .filter(group_rights::Column::UserId.eq(target))
         .exec(&txn)
         .await?;
     for grant in grants.iter().filter(|g| g.table.any()) {
         let t = grant.table;
         group_rights::ActiveModel {
-            groupe_id: Set(None),
+             /* ~ changed by cargo-mutants ~ */
             user_id: Set(Some(target)),
             resource_key: Set(grant.resource_key.clone()),
             colonne: Set(String::new()),
             can_create: Set(t.create),
             can_read: Set(t.read),
             can_read_own: Set(t.read_own),
             can_update: Set(t.update),
             can_update_own: Set(t.update_own),
```
</mutant>

<mutant id="M151" module="auth" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : Voir M150 (ligne de colonne, même raisonnement).
à faire : couvert par l'exclude_re de M150
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 229 dans les sources figées)
fonction : `set_admin_rights`
mutation : delete field groupe_id from struct group_rights::ActiveModel expression in set_admin_rights
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'delete field groupe_id from struct group_rights::ActiveModel expression in set_admin_rights'`

```diff
@@ -221,17 +221,17 @@
         .insert(&txn)
         .await?;
         for col in grant
             .columns
             .iter()
             .filter(|c| c.read || c.create || c.update)
         {
             group_rights::ActiveModel {
-                groupe_id: Set(None),
+                 /* ~ changed by cargo-mutants ~ */
                 user_id: Set(Some(target)),
                 resource_key: Set(grant.resource_key.clone()),
                 colonne: Set(col.column.clone()),
                 can_create: Set(col.create),
                 can_read: Set(col.read),
                 can_read_own: Set(false),
                 can_update: Set(col.update),
                 can_update_own: Set(false),
```
</mutant>

<mutant id="M152" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `c.read || c.create && c.update` vaut faux pour une colonne cochée seulement en `create` ou seulement en `update`. Si la table n'a aucun droit de table, `covered` renvoie alors `true` d'emblée au lieu d'exiger que le détenteur ait la ressource : la sauvegarde est acceptée (et la grille du groupe remplacée) au lieu d'être refusée en bloc. Aucun test unitaire de `covered`.
à faire : écrire un module de tests table-driven pour `covered` dans `rights_grid.rs` (holder = `Vec<Permission>`). Cas : grant sur `notes`, table vide, colonne `a` `create` seul, holder sans `notes` → `false`.
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 326 dans les sources figées)
fonction : `covered`
mutation : replace || with && in covered
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'replace \|\| with && in covered'`

```diff
@@ -318,17 +318,17 @@
     } else {
         Err(refused(RefusalReason::NotFound))
     }
 }
 
 /// Whether `holder`'s grid holds every right `grant` ticks: an admin gives a
 /// group only what he has himself, his full right covering an `_own` one.
 fn covered(grant: &TableGrant, holder: &[Permission]) -> bool {
-    let columns_ticked = grant.columns.iter().any(|c| c.read || c.create || c.update);
+    let columns_ticked = grant.columns.iter().any(|c| c.read || c.create && /* ~ changed by cargo-mutants ~ */ c.update);
     if !grant.table.any() && !columns_ticked {
         return true;
     }
     let Some(h) = holder.iter().find(|p| p.resource_key == grant.resource_key) else {
         return false;
     };
     let t = &grant.table;
     let table = (!t.create || h.can_create)
```
</mutant>

<mutant id="M153" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : Voir M152 : `c.read && c.create || c.update` vaut faux pour une colonne en `read` seul (ou en `create` seul).
à faire : même module, cas : colonne `a` en `read` seul, table vide, holder sans `notes` → `false`.
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 326 dans les sources figées)
fonction : `covered`
mutation : replace || with && in covered
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'replace \|\| with && in covered'`

```diff
@@ -318,17 +318,17 @@
     } else {
         Err(refused(RefusalReason::NotFound))
     }
 }
 
 /// Whether `holder`'s grid holds every right `grant` ticks: an admin gives a
 /// group only what he has himself, his full right covering an `_own` one.
 fn covered(grant: &TableGrant, holder: &[Permission]) -> bool {
-    let columns_ticked = grant.columns.iter().any(|c| c.read || c.create || c.update);
+    let columns_ticked = grant.columns.iter().any(|c| c.read && /* ~ changed by cargo-mutants ~ */ c.create || c.update);
     if !grant.table.any() && !columns_ticked {
         return true;
     }
     let Some(h) = holder.iter().find(|p| p.resource_key == grant.resource_key) else {
         return false;
     };
     let t = &grant.table;
     let table = (!t.create || h.can_create)
```
</mutant>

<mutant id="M154" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `(t.read || h.can_read)` accepte `read` donné par un admin qui ne l'a pas (escalade). Dans le test d'intégration, l'admin détient toujours `read`.
à faire : cas unitaire : grant `read`, holder `notes` sans `can_read` → `false` ; cas inverse : grant `create` seul, holder `can_create` seul → `true`.
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 335 dans les sources figées)
fonction : `covered`
mutation : delete ! in covered
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'delete ! in covered'`

```diff
@@ -327,17 +327,17 @@
     if !grant.table.any() && !columns_ticked {
         return true;
     }
     let Some(h) = holder.iter().find(|p| p.resource_key == grant.resource_key) else {
         return false;
     };
     let t = &grant.table;
     let table = (!t.create || h.can_create)
-        && (!t.read || h.can_read)
+        && ( /* ~ changed by cargo-mutants ~ */t.read || h.can_read)
         && (!t.read_own || h.can_read_own || h.can_read)
         && (!t.update || h.can_update)
         && (!t.update_own || h.can_update_own || h.can_update)
         && (!t.delete || h.can_delete)
         && (!t.delete_own || h.can_delete_own || h.can_delete);
     table
         && grant.columns.iter().all(|c| {
             (!c.read && !c.create && !c.update)
```
</mutant>

<mutant id="M155" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : La négation retirée sur `read_own` laisse un admin sans `read_own` ni `read` donner `read_own` (escalade). Elle refuse aussi à tort un grant sans `read_own` quand le holder n'a ni l'un ni l'autre.
à faire : cas unitaire : grant `read_own`, holder sans `read`/`read_own` → `false` ; grant `create`, holder `create` seul → `true`.
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 336 dans les sources figées)
fonction : `covered`
mutation : delete ! in covered
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'delete ! in covered'`

```diff
@@ -328,17 +328,17 @@
         return true;
     }
     let Some(h) = holder.iter().find(|p| p.resource_key == grant.resource_key) else {
         return false;
     };
     let t = &grant.table;
     let table = (!t.create || h.can_create)
         && (!t.read || h.can_read)
-        && (!t.read_own || h.can_read_own || h.can_read)
+        && ( /* ~ changed by cargo-mutants ~ */t.read_own || h.can_read_own || h.can_read)
         && (!t.update || h.can_update)
         && (!t.update_own || h.can_update_own || h.can_update)
         && (!t.delete || h.can_delete)
         && (!t.delete_own || h.can_delete_own || h.can_delete);
     table
         && grant.columns.iter().all(|c| {
             (!c.read && !c.create && !c.update)
                 || h.colonnes
```
</mutant>

<mutant id="M156" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `h.can_read_own && h.can_read` exige les deux : un admin qui n'a que `read_own` (ou que `read`) ne peut plus donner `read_own`. Le mutant est plus strict, mais le comportement documenté (« his full right covering an `_own` one ») est cassé.
à faire : cas unitaires : grant `read_own`, holder `read_own` seul → `true` ; grant `read_own`, holder `read` seul → `true`.
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 336 dans les sources figées)
fonction : `covered`
mutation : replace || with && in covered
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'replace \|\| with && in covered'`

```diff
@@ -328,17 +328,17 @@
         return true;
     }
     let Some(h) = holder.iter().find(|p| p.resource_key == grant.resource_key) else {
         return false;
     };
     let t = &grant.table;
     let table = (!t.create || h.can_create)
         && (!t.read || h.can_read)
-        && (!t.read_own || h.can_read_own || h.can_read)
+        && (!t.read_own || h.can_read_own && /* ~ changed by cargo-mutants ~ */ h.can_read)
         && (!t.update || h.can_update)
         && (!t.update_own || h.can_update_own || h.can_update)
         && (!t.delete || h.can_delete)
         && (!t.delete_own || h.can_delete_own || h.can_delete);
     table
         && grant.columns.iter().all(|c| {
             (!c.read && !c.create && !c.update)
                 || h.colonnes
```
</mutant>

<mutant id="M157" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : Voir M156 (même règle `read_own`) : `(!t.read_own && h.can_read_own) || h.can_read` refuse un grant `read_own` d'un holder qui n'a que `read_own`, et tout grant sans `read_own` d'un holder sans `read`.
à faire : couvert par les cas de M156, plus : grant `create`, holder `create` seul → `true`.
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 336 dans les sources figées)
fonction : `covered`
mutation : replace || with && in covered
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'replace \|\| with && in covered'`

```diff
@@ -328,17 +328,17 @@
         return true;
     }
     let Some(h) = holder.iter().find(|p| p.resource_key == grant.resource_key) else {
         return false;
     };
     let t = &grant.table;
     let table = (!t.create || h.can_create)
         && (!t.read || h.can_read)
-        && (!t.read_own || h.can_read_own || h.can_read)
+        && (!t.read_own && /* ~ changed by cargo-mutants ~ */ h.can_read_own || h.can_read)
         && (!t.update || h.can_update)
         && (!t.update_own || h.can_update_own || h.can_update)
         && (!t.delete || h.can_delete)
         && (!t.delete_own || h.can_delete_own || h.can_delete);
     table
         && grant.columns.iter().all(|c| {
             (!c.read && !c.create && !c.update)
                 || h.colonnes
```
</mutant>

<mutant id="M158" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `!t.update && h.can_update` refuse tout grant `update` et tout grant d'un holder sans `update`. Aucun test ne fait donner `update` par un admin (le test d'intégration ne donne que `read`/`delete`).
à faire : cas unitaire : grant `update`, holder `update` → `true`. Ou, dans `an_admin_sets_his_groups_grid_within_his_own_rights`, l'admin donne `t__probe_notes__update` → `edits_notes(STAFF_MEMBER)` reste vrai.
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 337 dans les sources figées)
fonction : `covered`
mutation : replace || with && in covered
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'replace \|\| with && in covered'`

```diff
@@ -329,17 +329,17 @@
     }
     let Some(h) = holder.iter().find(|p| p.resource_key == grant.resource_key) else {
         return false;
     };
     let t = &grant.table;
     let table = (!t.create || h.can_create)
         && (!t.read || h.can_read)
         && (!t.read_own || h.can_read_own || h.can_read)
-        && (!t.update || h.can_update)
+        && (!t.update && /* ~ changed by cargo-mutants ~ */ h.can_update)
         && (!t.update_own || h.can_update_own || h.can_update)
         && (!t.delete || h.can_delete)
         && (!t.delete_own || h.can_delete_own || h.can_delete);
     table
         && grant.columns.iter().all(|c| {
             (!c.read && !c.create && !c.update)
                 || h.colonnes
                     .iter()
```
</mutant>

<mutant id="M159" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `(t.update || h.can_update)` laisse un admin sans `update` donner `update` (escalade). Il refuse aussi un grant sans `update` d'un holder sans `update`.
à faire : cas unitaire : grant `update`, holder sans `update` → `false` ; grant `create`, holder `create` seul → `true`.
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 337 dans les sources figées)
fonction : `covered`
mutation : delete ! in covered
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'delete ! in covered'`

```diff
@@ -329,17 +329,17 @@
     }
     let Some(h) = holder.iter().find(|p| p.resource_key == grant.resource_key) else {
         return false;
     };
     let t = &grant.table;
     let table = (!t.create || h.can_create)
         && (!t.read || h.can_read)
         && (!t.read_own || h.can_read_own || h.can_read)
-        && (!t.update || h.can_update)
+        && ( /* ~ changed by cargo-mutants ~ */t.update || h.can_update)
         && (!t.update_own || h.can_update_own || h.can_update)
         && (!t.delete || h.can_delete)
         && (!t.delete_own || h.can_delete_own || h.can_delete);
     table
         && grant.columns.iter().all(|c| {
             (!c.read && !c.create && !c.update)
                 || h.colonnes
                     .iter()
```
</mutant>

<mutant id="M160" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : Voir M156, pour `update_own` : `h.can_update_own && h.can_update` refuse un holder qui n'a qu'un des deux.
à faire : cas : grant `update_own`, holder `update_own` seul → `true` ; holder `update` seul → `true`.
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 338 dans les sources figées)
fonction : `covered`
mutation : replace || with && in covered
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'replace \|\| with && in covered'`

```diff
@@ -330,17 +330,17 @@
     let Some(h) = holder.iter().find(|p| p.resource_key == grant.resource_key) else {
         return false;
     };
     let t = &grant.table;
     let table = (!t.create || h.can_create)
         && (!t.read || h.can_read)
         && (!t.read_own || h.can_read_own || h.can_read)
         && (!t.update || h.can_update)
-        && (!t.update_own || h.can_update_own || h.can_update)
+        && (!t.update_own || h.can_update_own && /* ~ changed by cargo-mutants ~ */ h.can_update)
         && (!t.delete || h.can_delete)
         && (!t.delete_own || h.can_delete_own || h.can_delete);
     table
         && grant.columns.iter().all(|c| {
             (!c.read && !c.create && !c.update)
                 || h.colonnes
                     .iter()
                     .find(|hc| hc.colonne == c.column)
```
</mutant>

<mutant id="M161" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : Voir M157, pour `update_own`.
à faire : couvert par les cas de M160 et M157.
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 338 dans les sources figées)
fonction : `covered`
mutation : replace || with && in covered
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'replace \|\| with && in covered'`

```diff
@@ -330,17 +330,17 @@
     let Some(h) = holder.iter().find(|p| p.resource_key == grant.resource_key) else {
         return false;
     };
     let t = &grant.table;
     let table = (!t.create || h.can_create)
         && (!t.read || h.can_read)
         && (!t.read_own || h.can_read_own || h.can_read)
         && (!t.update || h.can_update)
-        && (!t.update_own || h.can_update_own || h.can_update)
+        && (!t.update_own && /* ~ changed by cargo-mutants ~ */ h.can_update_own || h.can_update)
         && (!t.delete || h.can_delete)
         && (!t.delete_own || h.can_delete_own || h.can_delete);
     table
         && grant.columns.iter().all(|c| {
             (!c.read && !c.create && !c.update)
                 || h.colonnes
                     .iter()
                     .find(|hc| hc.colonne == c.column)
```
</mutant>

<mutant id="M162" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : Voir M155, pour `update_own` : escalade quand le holder n'a ni `update_own` ni `update`.
à faire : cas : grant `update_own`, holder sans `update`/`update_own` → `false`.
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 338 dans les sources figées)
fonction : `covered`
mutation : delete ! in covered
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'delete ! in covered'`

```diff
@@ -330,17 +330,17 @@
     let Some(h) = holder.iter().find(|p| p.resource_key == grant.resource_key) else {
         return false;
     };
     let t = &grant.table;
     let table = (!t.create || h.can_create)
         && (!t.read || h.can_read)
         && (!t.read_own || h.can_read_own || h.can_read)
         && (!t.update || h.can_update)
-        && (!t.update_own || h.can_update_own || h.can_update)
+        && ( /* ~ changed by cargo-mutants ~ */t.update_own || h.can_update_own || h.can_update)
         && (!t.delete || h.can_delete)
         && (!t.delete_own || h.can_delete_own || h.can_delete);
     table
         && grant.columns.iter().all(|c| {
             (!c.read && !c.create && !c.update)
                 || h.colonnes
                     .iter()
                     .find(|hc| hc.colonne == c.column)
```
</mutant>

<mutant id="M163" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : Voir M156, pour `delete_own` : `h.can_delete_own && h.can_delete` refuse un holder qui n'a qu'un des deux.
à faire : cas : grant `delete_own`, holder `delete_own` seul → `true` ; holder `delete` seul → `true`.
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 340 dans les sources figées)
fonction : `covered`
mutation : replace || with && in covered
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'replace \|\| with && in covered'`

```diff
@@ -332,17 +332,17 @@
     };
     let t = &grant.table;
     let table = (!t.create || h.can_create)
         && (!t.read || h.can_read)
         && (!t.read_own || h.can_read_own || h.can_read)
         && (!t.update || h.can_update)
         && (!t.update_own || h.can_update_own || h.can_update)
         && (!t.delete || h.can_delete)
-        && (!t.delete_own || h.can_delete_own || h.can_delete);
+        && (!t.delete_own || h.can_delete_own && /* ~ changed by cargo-mutants ~ */ h.can_delete);
     table
         && grant.columns.iter().all(|c| {
             (!c.read && !c.create && !c.update)
                 || h.colonnes
                     .iter()
                     .find(|hc| hc.colonne == c.column)
                     .is_some_and(|hc| {
                         (!c.read || hc.can_read)
```
</mutant>

<mutant id="M164" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `!c.read || (!c.create && !c.update)` considère une colonne comme « non cochée » dès que `read` n'y est pas, ou quand seul `read` y est. Ses droits de colonne ne sont alors plus vérifiés : un admin peut donner `create`/`update` (ou `read`) sur une colonne qu'il n'a pas (escalade).
à faire : cas unitaires : table `read` détenue ; colonne `a` grant `update` seul, holder sans colonne `a` → `false` ; colonne `a` grant `read` seul, holder sans `a` → `false`.
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 343 dans les sources figées)
fonction : `covered`
mutation : replace && with || in covered
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'replace && with \|\| in covered'`

```diff
@@ -335,17 +335,17 @@
         && (!t.read || h.can_read)
         && (!t.read_own || h.can_read_own || h.can_read)
         && (!t.update || h.can_update)
         && (!t.update_own || h.can_update_own || h.can_update)
         && (!t.delete || h.can_delete)
         && (!t.delete_own || h.can_delete_own || h.can_delete);
     table
         && grant.columns.iter().all(|c| {
-            (!c.read && !c.create && !c.update)
+            (!c.read || /* ~ changed by cargo-mutants ~ */ !c.create && !c.update)
                 || h.colonnes
                     .iter()
                     .find(|hc| hc.colonne == c.column)
                     .is_some_and(|hc| {
                         (!c.read || hc.can_read)
                             && (!c.create || hc.can_create)
                             && (!c.update || hc.can_update)
                     })
```
</mutant>

<mutant id="M165" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : Voir M164 : `(!c.read && !c.create) || !c.update` saute la vérification dès que `update` n'est pas coché, donc `read`/`create` de colonne ne sont plus contrôlés.
à faire : couvert par le cas « colonne `read` seul, holder sans `a` → `false` » de M164.
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 343 dans les sources figées)
fonction : `covered`
mutation : replace && with || in covered
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'replace && with \|\| in covered'`

```diff
@@ -335,17 +335,17 @@
         && (!t.read || h.can_read)
         && (!t.read_own || h.can_read_own || h.can_read)
         && (!t.update || h.can_update)
         && (!t.update_own || h.can_update_own || h.can_update)
         && (!t.delete || h.can_delete)
         && (!t.delete_own || h.can_delete_own || h.can_delete);
     table
         && grant.columns.iter().all(|c| {
-            (!c.read && !c.create && !c.update)
+            (!c.read && !c.create || /* ~ changed by cargo-mutants ~ */ !c.update)
                 || h.colonnes
                     .iter()
                     .find(|hc| hc.colonne == c.column)
                     .is_some_and(|hc| {
                         (!c.read || hc.can_read)
                             && (!c.create || hc.can_create)
                             && (!c.update || hc.can_update)
                     })
```
</mutant>

<mutant id="M166" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `A && B || C` : si `c.update` est faux, `C` est vrai et la colonne passe, même si le holder n'a pas `read`/`create` sur elle (escalade).
à faire : cas : colonne `a` grant `read`, holder avec colonne `a` sans `can_read` → `false`.
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 350 dans les sources figées)
fonction : `covered`
mutation : replace && with || in covered
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'replace && with \|\| in covered'`

```diff
@@ -342,17 +342,17 @@
         && grant.columns.iter().all(|c| {
             (!c.read && !c.create && !c.update)
                 || h.colonnes
                     .iter()
                     .find(|hc| hc.colonne == c.column)
                     .is_some_and(|hc| {
                         (!c.read || hc.can_read)
                             && (!c.create || hc.can_create)
-                            && (!c.update || hc.can_update)
+                            || /* ~ changed by cargo-mutants ~ */ (!c.update || hc.can_update)
                     })
         })
 }
 
 /// Replaces group `group_id`'s whole grid with `grants`, as `actor`, with a
 /// history row of the grid before and after. Never a framework table (the
 /// base refuses it too); from an admin, only rights he holds himself,
 /// refused whole otherwise.
```
</mutant>

<mutant id="M167" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `A || B && C` : si `c.read` est faux, `A` est vrai et `create`/`update` de colonne ne sont plus vérifiés (escalade).
à faire : cas : colonne `a` grant `create`, holder avec colonne `a` sans `can_create` → `false`.
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 349 dans les sources figées)
fonction : `covered`
mutation : replace && with || in covered
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'replace && with \|\| in covered'`

```diff
@@ -341,17 +341,17 @@
     table
         && grant.columns.iter().all(|c| {
             (!c.read && !c.create && !c.update)
                 || h.colonnes
                     .iter()
                     .find(|hc| hc.colonne == c.column)
                     .is_some_and(|hc| {
                         (!c.read || hc.can_read)
-                            && (!c.create || hc.can_create)
+                            || /* ~ changed by cargo-mutants ~ */ (!c.create || hc.can_create)
                             && (!c.update || hc.can_update)
                     })
         })
 }
 
 /// Replaces group `group_id`'s whole grid with `grants`, as `actor`, with a
 /// history row of the grid before and after. Never a framework table (the
 /// base refuses it too); from an admin, only rights he holds himself,
```
</mutant>

<mutant id="M168" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `(c.read || hc.can_read)` est vrai dès que la colonne est cochée en `read` : un admin donne `read` sur une colonne où il ne l'a pas (escalade). Il refuse aussi `create` seul si le holder n'a pas `read` sur la colonne.
à faire : cas de M166 (`read` sans `hc.can_read` → `false`) ; et grant `create` seul, holder colonne `can_create` seul → `true`.
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 348 dans les sources figées)
fonction : `covered`
mutation : delete ! in covered
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'delete ! in covered'`

```diff
@@ -340,17 +340,17 @@
         && (!t.delete_own || h.can_delete_own || h.can_delete);
     table
         && grant.columns.iter().all(|c| {
             (!c.read && !c.create && !c.update)
                 || h.colonnes
                     .iter()
                     .find(|hc| hc.colonne == c.column)
                     .is_some_and(|hc| {
-                        (!c.read || hc.can_read)
+                        ( /* ~ changed by cargo-mutants ~ */c.read || hc.can_read)
                             && (!c.create || hc.can_create)
                             && (!c.update || hc.can_update)
                     })
         })
 }
 
 /// Replaces group `group_id`'s whole grid with `grants`, as `actor`, with a
 /// history row of the grid before and after. Never a framework table (the
```
</mutant>

<mutant id="M169" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `!c.update && hc.can_update` refuse tout `update` de colonne et toute colonne d'un holder sans `update`. Le mutant est seulement plus strict, mais aucun test ne fait donner un `update` de colonne par un admin.
à faire : cas : colonne `a` grant `update`, holder colonne `a` `can_update` → `true` ; colonne `a` grant `read`, holder colonne `a` `read` seul → `true`.
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 350 dans les sources figées)
fonction : `covered`
mutation : replace || with && in covered
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'replace \|\| with && in covered'`

```diff
@@ -342,17 +342,17 @@
         && grant.columns.iter().all(|c| {
             (!c.read && !c.create && !c.update)
                 || h.colonnes
                     .iter()
                     .find(|hc| hc.colonne == c.column)
                     .is_some_and(|hc| {
                         (!c.read || hc.can_read)
                             && (!c.create || hc.can_create)
-                            && (!c.update || hc.can_update)
+                            && (!c.update && /* ~ changed by cargo-mutants ~ */ hc.can_update)
                     })
         })
 }
 
 /// Replaces group `group_id`'s whole grid with `grants`, as `actor`, with a
 /// history row of the grid before and after. Never a framework table (the
 /// base refuses it too); from an admin, only rights he holds himself,
 /// refused whole otherwise.
```
</mutant>

<mutant id="M170" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `(c.update || hc.can_update)` laisse un admin sans `update` sur la colonne la donner (escalade).
à faire : cas : colonne `a` grant `update`, holder colonne `a` sans `can_update` → `false`.
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 350 dans les sources figées)
fonction : `covered`
mutation : delete ! in covered
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'delete ! in covered'`

```diff
@@ -342,17 +342,17 @@
         && grant.columns.iter().all(|c| {
             (!c.read && !c.create && !c.update)
                 || h.colonnes
                     .iter()
                     .find(|hc| hc.colonne == c.column)
                     .is_some_and(|hc| {
                         (!c.read || hc.can_read)
                             && (!c.create || hc.can_create)
-                            && (!c.update || hc.can_update)
+                            && ( /* ~ changed by cargo-mutants ~ */c.update || hc.can_update)
                     })
         })
 }
 
 /// Replaces group `group_id`'s whole grid with `grants`, as `actor`, with a
 /// history row of the grid before and after. Never a framework table (the
 /// base refuses it too); from an admin, only rights he holds himself,
 /// refused whole otherwise.
```
</mutant>

<mutant id="M171" module="auth" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `grant_rows` n'a qu'un appelant, `set_group_rights`, qui passe `user_id = None` : `Set(None)` et `NotSet` donnent le même NULL.
à faire : exclude_re `'delete field user_id from struct group_rights::ActiveModel expression in grant_rows'` (à revoir si `grant_rows` sert un jour aux grilles d'admin)
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 423 dans les sources figées)
fonction : `grant_rows`
mutation : delete field user_id from struct group_rights::ActiveModel expression in grant_rows
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'delete field user_id from struct group_rights::ActiveModel expression in grant_rows'`

```diff
@@ -415,17 +415,17 @@
     groupe_id: Option<i32>,
     user_id: Option<Pk>,
 ) -> Vec<group_rights::ActiveModel> {
     let mut rows = Vec::new();
     for grant in grants.iter().filter(|g| g.table.any()) {
         let t = grant.table;
         rows.push(group_rights::ActiveModel {
             groupe_id: Set(groupe_id),
-            user_id: Set(user_id),
+             /* ~ changed by cargo-mutants ~ */
             resource_key: Set(grant.resource_key.clone()),
             colonne: Set(String::new()),
             can_create: Set(t.create),
             can_read: Set(t.read),
             can_read_own: Set(t.read_own),
             can_update: Set(t.update),
             can_update_own: Set(t.update_own),
             can_delete: Set(t.delete),
```
</mutant>

<mutant id="M172" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : Avec `c.read || c.create && c.update`, une colonne cochée seulement en `create` ou seulement en `update` n'est pas écrite dans la grille du groupe. Les tests de groupe ne cochent que `read` sur les colonnes (`every_right_of_the_grid_is_written` teste ces cas, mais pour `set_admin_rights`).
à faire : test `set_group_rights` (superuser ou dirigeant) dans `rights_grid.rs::tests`, avec les colonnes `a: create`, `b: update`, `c: read` → `group_grid(db, id)` = `"notes (...; a: create; b: update; c: read)"`.
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 438 dans les sources figées)
fonction : `grant_rows`
mutation : replace || with && in grant_rows
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'replace \|\| with && in grant_rows'`

```diff
@@ -430,17 +430,17 @@
             can_update_own: Set(t.update_own),
             can_delete: Set(t.delete),
             can_delete_own: Set(t.delete_own),
             ..Default::default()
         });
         for col in grant
             .columns
             .iter()
-            .filter(|c| c.read || c.create || c.update)
+            .filter(|c| c.read || c.create && /* ~ changed by cargo-mutants ~ */ c.update)
         {
             rows.push(group_rights::ActiveModel {
                 groupe_id: Set(groupe_id),
                 user_id: Set(user_id),
                 resource_key: Set(grant.resource_key.clone()),
                 colonne: Set(col.column.clone()),
                 can_create: Set(col.create),
                 can_read: Set(col.read),
```
</mutant>

<mutant id="M173" module="auth" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : Voir M171.
à faire : couvert par l'exclude_re de M171
</analyse>
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 442 dans les sources figées)
fonction : `grant_rows`
mutation : delete field user_id from struct group_rights::ActiveModel expression in grant_rows
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'delete field user_id from struct group_rights::ActiveModel expression in grant_rows'`

```diff
@@ -434,17 +434,17 @@
         });
         for col in grant
             .columns
             .iter()
             .filter(|c| c.read || c.create || c.update)
         {
             rows.push(group_rights::ActiveModel {
                 groupe_id: Set(groupe_id),
-                user_id: Set(user_id),
+                 /* ~ changed by cargo-mutants ~ */
                 resource_key: Set(grant.resource_key.clone()),
                 colonne: Set(col.column.clone()),
                 can_create: Set(col.create),
                 can_read: Set(col.read),
                 can_read_own: Set(false),
                 can_update: Set(col.update),
                 can_update_own: Set(false),
                 can_delete: Set(false),
```
</mutant>

<mutant id="M174" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : Avec `||`, `joined` garde les doublons non vides et une première valeur vide : `"a,,a"` donne `"a,,a"` au lieu de `"a"`. La liste est alors vue comme changée (écriture et trace en trop). Aucun test unitaire de `joined`.
à faire : test unitaire dans `save.rs::tests` : `joined(" a, ,b,a ,") == "a,b"`, et `changed_lists(&[("tags","a,b")], {"tags": "a, a ,b"})` vide.
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 183 dans les sources figées)
fonction : `joined`
mutation : replace && with || in joined
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace && with \|\| in joined'`

```diff
@@ -175,17 +175,17 @@
     new: String,
 }
 
 /// A list's values as the form sends them, the way they are stored: trimmed,
 /// in their order, an empty one or a repeat dropped.
 fn joined(raw: &str) -> String {
     let mut values: Vec<&str> = Vec::new();
     for value in raw.split(',').map(str::trim) {
-        if !value.is_empty() && !values.contains(&value) {
+        if !value.is_empty() || /* ~ changed by cargo-mutants ~ */ !values.contains(&value) {
             values.push(value);
         }
     }
     values.join(",")
 }
 
 /// Among the lists the form writes (`written`), those whose values differ
 /// from `before`: the only ones written and traced, as a column is. Sorted
```
</mutant>

<mutant id="M175" module="auth" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : `tests::setup` : sans `id`, SQLite attribue de toute façon 1 puis 2.
à faire : exclude_re `'tests::'`
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 689 dans les sources figées)
fonction : `tests::setup`
mutation : delete field id from struct ticket::ActiveModel expression in tests::setup
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'delete field id from struct ticket::ActiveModel expression in tests::setup'`

```diff
@@ -681,17 +681,17 @@
     async fn setup() -> ADb {
         let db = db().await;
         let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
         db.execute(&schema.create_table_from_entity(ticket::Entity))
             .await
             .unwrap();
         for (id, owner, title) in [(1, pk(10), "one"), (2, pk(20), "two")] {
             ticket::ActiveModel {
-                id: Set(id),
+                 /* ~ changed by cargo-mutants ~ */
                 owner_id: Set(Some(owner)),
                 title: Set(title.into()),
                 ..Default::default()
             }
             .insert(&db)
             .await
             .unwrap();
         }
```
</mutant>

<mutant id="M176" module="auth" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : `tests::register` déclare le type de champ du formulaire de test ; les tests passent quel que soit le type (montre seulement qu'aucun ne dépend du type de `owner_id`).
à faire : exclude_re `'tests::'`
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 748 dans les sources figées)
fonction : `tests::register`
mutation : replace == with != in tests::register
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace == with != in tests::register'`

```diff
@@ -740,17 +740,17 @@
     const UPDATE: [bool; 7] = [false, false, false, true, false, false, false];
     const UPDATE_OWN: [bool; 7] = [false, false, false, false, false, true, false];
     const DELETE: [bool; 7] = [false, false, false, false, true, false, false];
     const DELETE_OWN: [bool; 7] = [false, false, false, false, false, false, true];
     const NOTHING: [bool; 7] = [false; 7];
     const EVERYTHING: [bool; 7] = [true, true, true, true, true, true, true];
 
     fn register(form: &mut Forms, name: &str) {
-        if name == "owner_id" {
+        if name != /* ~ changed by cargo-mutants ~ */ "owner_id" {
             #[cfg(feature = "pk-uuid")]
             form.field(&UUIDField::new(name));
             #[cfg(not(feature = "pk-uuid"))]
             form.field(&NumericField::integer(name));
         } else {
             form.field(&TextField::text(name));
         }
     }
```
</mutant>

<mutant id="M177" module="auth" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : Helper d'assertion vidé : les tests qui l'appellent passent encore. Ce n'est pas un comportement du code.
à faire : exclude_re `'tests::'`
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 822 dans les sources figées)
fonction : `tests::assert_fields_refused`
mutation : replace tests::assert_fields_refused with ()
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::assert_fields_refused with \(\)'`

```diff
@@ -814,20 +814,17 @@
     fn assert_refused(result: Result<(), DbErr>) {
         match result {
             Err(DbErr::Custom(message)) => assert_eq!(message, refusal_message()),
             other => panic!("expected the gate's refusal, got {other:?}"),
         }
     }
 
     fn assert_fields_refused(result: Result<(), DbErr>) {
-        match result {
-            Err(DbErr::Custom(message)) => assert!(message.contains("fields refused"), "{message}"),
-            other => panic!("expected the fields' refusal, got {other:?}"),
-        }
+        () /* ~ changed by cargo-mutants ~ */
     }
 
     // --- the form must be gated ---
 
     #[tokio::test]
     async fn an_open_form_is_refused_on_every_context_and_writes_nothing() {
         let db = setup().await;
         let before = tickets(&db).await;
```
</mutant>

<mutant id="M178" module="auth" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : Voir M177.
à faire : exclude_re `'tests::'`
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 815 dans les sources figées)
fonction : `tests::assert_refused`
mutation : replace tests::assert_refused with ()
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::assert_refused with \(\)'`

```diff
@@ -807,20 +807,17 @@
         ticket::Entity::find_by_id(id).one(&**db).await.unwrap()
     }
 
     fn refusal_message() -> String {
         Refusal::new(RefusalReason::NoRight).message()
     }
 
     fn assert_refused(result: Result<(), DbErr>) {
-        match result {
-            Err(DbErr::Custom(message)) => assert_eq!(message, refusal_message()),
-            other => panic!("expected the gate's refusal, got {other:?}"),
-        }
+        () /* ~ changed by cargo-mutants ~ */
     }
 
     fn assert_fields_refused(result: Result<(), DbErr>) {
         match result {
             Err(DbErr::Custom(message)) => assert!(message.contains("fields refused"), "{message}"),
             other => panic!("expected the fields' refusal, got {other:?}"),
         }
     }
```
</mutant>

<mutant id="M179" module="auth" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : Voir M175 (id auto-attribué à 2).
à faire : exclude_re `'tests::'`
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 1416 dans les sources figées)
fonction : `tests::setup_vaults`
mutation : delete field id from struct vault::ActiveModel expression in tests::setup_vaults
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'delete field id from struct vault::ActiveModel expression in tests::setup_vaults'`

```diff
@@ -1408,17 +1408,17 @@
             nick: Set(Some("Al".into())),
             api_token: Set(Some("tok-old".into())),
             hash: Set(Some("H1".into())),
         }
         .insert(&db)
         .await
         .unwrap();
         vault::ActiveModel {
-            id: Set(2),
+             /* ~ changed by cargo-mutants ~ */
             name: Set("beta".into()),
             ..Default::default()
         }
         .insert(&db)
         .await
         .unwrap();
         locked::ActiveModel {
             id: Set(1),
```
</mutant>

<mutant id="M180" module="auth" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : Voir M177.
à faire : exclude_re `'tests::'`
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 1475 dans les sources figées)
fonction : `tests::assert_trace`
mutation : replace tests::assert_trace with ()
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::assert_trace with \(\)'`

```diff
@@ -1467,23 +1467,17 @@
     fn assert_trace(
         row: &crate::auth::history::Model,
         action: &str,
         resource_key: &str,
         object_pk: &str,
         object_repr: &str,
         user: &CurrentUser,
     ) {
-        assert_eq!(row.action, action);
-        assert_eq!(row.resource_key, resource_key);
-        assert_eq!(row.object_pk, object_pk);
-        assert_eq!(row.object_repr, object_repr);
-        assert_eq!(row.user_id, user.id);
-        assert_eq!(row.username, user.username);
-        assert_eq!(row.batch_id, None);
+        () /* ~ changed by cargo-mutants ~ */
     }
 
     fn summary_of(row: &crate::auth::history::Model) -> serde_json::Value {
         serde_json::from_str(row.summary.as_deref().expect("a summary")).unwrap()
     }
 
     // --- the trace: create ---
 
```
</mutant>

<mutant id="M181" module="auth" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : Le seul usage est `assert!(!account_exists(..))` ; `false` le satisfait toujours. Un contrôle positif avant suppression (`assert!(account_exists(..))`) rendrait l'assertion probante.
à faire : exclude_re `'tests::'` (optionnel : ajouter l'assertion positive avant la suppression)
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 1965 dans les sources figées)
fonction : `tests::account_exists`
mutation : replace tests::account_exists -> bool with false
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::account_exists -> bool with false'`

```diff
@@ -1957,21 +1957,17 @@
         .unwrap();
         let mut su = ranked(member(pk(30), NOTHING), Rang::Superuser);
         su.groupes.clear();
         (db, su)
     }
 
     #[cfg(feature = "admin")]
     async fn account_exists(db: &ADb, n: u8) -> bool {
-        crate::auth::user::Entity::find_by_id(pk(n))
-            .one(db)
-            .await
-            .unwrap()
-            .is_some()
+        false /* ~ changed by cargo-mutants ~ */
     }
 
     #[cfg(feature = "admin")]
     async fn group_one(db: &ADb) -> crate::auth::permissions::group::Model {
         crate::auth::permissions::group::Entity::find_by_id(1)
             .one(db)
             .await
             .unwrap()
```
</mutant>

<mutant id="M182" module="auth" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `fresh` n'est appliqué qu'à `grid_after` = la grille du receveur admin (lignes `groupe_id = None`, `user_id = Some(to)`, cf. `widened`) : `NotSet` donne le même NULL.
à faire : exclude_re `'delete field groupe_id from struct group_rights::ActiveModel expression in fresh'`
</analyse>
fichier : `runique/src/auth/gate/transfer.rs` (ligne 157 dans les sources figées)
fonction : `fresh`
mutation : delete field groupe_id from struct group_rights::ActiveModel expression in fresh
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/transfer.rs -F 'delete field groupe_id from struct group_rights::ActiveModel expression in fresh'`

```diff
@@ -149,17 +149,17 @@
         })
         .collect()
 }
 
 /// `row` as a new row to insert.
 fn fresh(row: &group_rights::Model) -> group_rights::ActiveModel {
     use sea_orm::Set;
     group_rights::ActiveModel {
-        groupe_id: Set(row.groupe_id),
+         /* ~ changed by cargo-mutants ~ */
         user_id: Set(row.user_id),
         resource_key: Set(row.resource_key.clone()),
         colonne: Set(row.colonne.clone()),
         can_create: Set(row.can_create),
         can_read: Set(row.can_read),
         can_read_own: Set(row.can_read_own),
         can_update: Set(row.can_update),
         can_update_own: Set(row.can_update_own),
```
</mutant>

<mutant id="M183" module="auth" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : C'est la variante `#[cfg(not(any(sqlite, postgres, mysql)))]`, non compilée avec `all-databases` : la mutation n'existe pas dans le binaire testé. Le même texte `-> bool with true` sur la variante compilée (ligne 39) est attrapé.
à faire : exclude_re ancré sur la ligne, `'write\.rs:52:\d+: replace driver_reports_foreign_key -> bool with true'` (fragile si la ligne bouge), ou ignorer.
</analyse>
fichier : `runique/src/auth/gate/write.rs` (ligne 52 dans les sources figées)
fonction : `driver_reports_foreign_key`
mutation : replace driver_reports_foreign_key -> bool with true
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/write.rs -F 'replace driver_reports_foreign_key -> bool with true'`

```diff
@@ -44,17 +44,17 @@
         return false;
     };
     err.as_database_error()
         .is_some_and(|db| db.is_foreign_key_violation())
 }
 
 #[cfg(not(any(feature = "sqlite", feature = "postgres", feature = "mysql")))]
 fn driver_reports_foreign_key(_: &sea_orm::DbErr) -> bool {
-    false
+    true /* ~ changed by cargo-mutants ~ */
 }
 
 /// A delete the engine refused because another row still points here.
 /// Any other error is returned unchanged. The engine text is logged, never shown.
 pub(crate) fn linked_delete_error(err: sea_orm::DbErr) -> sea_orm::DbErr {
     if is_foreign_key_violation(&err) {
         tracing::warn!(error = %err, "{}", crate::translation::t(runique_i18n::keys::framework::auth::log::DELETE_BLOCKED_FOREIGN_KEY));
         sea_orm::DbErr::Custom(
```
</mutant>

<mutant id="M184" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `is_foreign_key_violation` retombe sur le texte « foreign key constraint », présent dans les messages anglais des trois moteurs : la détection par le type d'erreur sqlx ne se voit donc jamais. Elle compte pourtant avec un serveur aux messages localisés (Postgres `lc_messages = fr`), où seul le genre d'erreur la reconnaît.
à faire : test unitaire dans `write.rs::tests` : une fausse `sqlx::error::DatabaseError` (via `sea_orm::sqlx`) avec `kind() = ErrorKind::ForeignKeyViolation` et le message « violation de contrainte », enveloppée en `DbErr::Exec(RuntimeErr::SqlxError(sqlx::Error::Database(..)))` → `is_foreign_key_violation == true`. Priorité faible.
</analyse>
fichier : `runique/src/auth/gate/write.rs` (ligne 40 dans les sources figées)
fonction : `driver_reports_foreign_key`
mutation : delete match arm sea_orm::DbErr::Exec(err) | sea_orm::DbErr::Query(err) | sea_orm::DbErr::Conn(err) in driver_reports_foreign_key
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/write.rs -F 'delete match arm sea_orm::DbErr::Exec\(err\) \| sea_orm::DbErr::Query\(err\) \| sea_orm::DbErr::Conn\(err\) in driver_reports_foreign_key'`

```diff
@@ -32,17 +32,17 @@
     err.to_string()
         .to_ascii_lowercase()
         .contains("foreign key constraint")
 }
 
 #[cfg(any(feature = "sqlite", feature = "postgres", feature = "mysql"))]
 fn driver_reports_foreign_key(err: &sea_orm::DbErr) -> bool {
     let runtime = match err {
-        sea_orm::DbErr::Exec(err) | sea_orm::DbErr::Query(err) | sea_orm::DbErr::Conn(err) => err,
+         /* ~ changed by cargo-mutants ~ */
         _ => return false,
     };
     let sea_orm::RuntimeErr::SqlxError(err) = runtime else {
         return false;
     };
     err.as_database_error()
         .is_some_and(|db| db.is_foreign_key_violation())
 }
```
</mutant>

<mutant id="M185" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : Voir M184.
à faire : couvert par le test de M184
</analyse>
fichier : `runique/src/auth/gate/write.rs` (ligne 39 dans les sources figées)
fonction : `driver_reports_foreign_key`
mutation : replace driver_reports_foreign_key -> bool with false
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/write.rs -F 'replace driver_reports_foreign_key -> bool with false'`

```diff
@@ -31,25 +31,17 @@
     }
     err.to_string()
         .to_ascii_lowercase()
         .contains("foreign key constraint")
 }
 
 #[cfg(any(feature = "sqlite", feature = "postgres", feature = "mysql"))]
 fn driver_reports_foreign_key(err: &sea_orm::DbErr) -> bool {
-    let runtime = match err {
-        sea_orm::DbErr::Exec(err) | sea_orm::DbErr::Query(err) | sea_orm::DbErr::Conn(err) => err,
-        _ => return false,
-    };
-    let sea_orm::RuntimeErr::SqlxError(err) = runtime else {
-        return false;
-    };
-    err.as_database_error()
-        .is_some_and(|db| db.is_foreign_key_violation())
+    false /* ~ changed by cargo-mutants ~ */
 }
 
 #[cfg(not(any(feature = "sqlite", feature = "postgres", feature = "mysql")))]
 fn driver_reports_foreign_key(_: &sea_orm::DbErr) -> bool {
     false
 }
 
 /// A delete the engine refused because another row still points here.
```
</mutant>

<mutant id="M186" module="auth" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `still_granted` rejoue la preuve quand seule une liste change. Aucun test ne fait changer de propriétaire (ou supprimer) la ligne entre l'autorisation et l'écriture. Avec `Ok(())`, une liste est écrite sur une ligne devenue hors de portée (TOCTOU), alors que `update`/`delete` ont chacun leur test.
à faire : dans `write.rs::tests`, sur le modèle de `an_own_update_is_refused_if_the_row_changed_owner_in_between` : preuve `Update` par `update_own` sur la note 1, `reassign(db, 1, autre)`, puis `still_granted(proof, &db)` → `Err` (StaleRow). Contrôle : sans réassignation → `Ok`.
</analyse>
fichier : `runique/src/auth/gate/write.rs` (ligne 163 dans les sources figées)
fonction : `still_granted`
mutation : replace still_granted -> Result<(), Refusal> with Ok(())
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/write.rs -F 'replace still_granted -> Result<\(\), Refusal> with Ok\(\(\)\)'`

```diff
@@ -155,29 +155,17 @@
 /// Replays the proof for a write that sets no column of the row itself (its
 /// list fields live in tables of their own): the row must still be there
 /// under the proof's conditions, read in the write's transaction. Consumes
 /// the proof like [`update`]: nothing is written on a row out of reach since.
 pub(in crate::auth::gate) async fn still_granted<E: EntityTrait, C: ConnectionTrait>(
     proof: Authorized<Update, E>,
     db: &C,
 ) -> Result<(), Refusal> {
-    let (Some(id), conditions) = proof.into_parts() else {
-        return Err(Refusal::new(RefusalReason::StaleRow));
-    };
-    let found = E::find()
-        .filter(pk_condition::<E>(id))
-        .filter(conditions)
-        .one(db)
-        .await
-        .map_err(write_failed)?;
-    match found {
-        Some(_) => Ok(()),
-        None => Err(Refusal::new(RefusalReason::StaleRow)),
-    }
+    Ok(()) /* ~ changed by cargo-mutants ~ */
 }
 
 pub async fn delete<E: EntityTrait, C: ConnectionTrait>(
     proof: Authorized<Delete, E>,
     db: &C,
 ) -> Result<(), Refusal> {
     let (Some(id), conditions) = proof.into_parts() else {
         return Err(Refusal::new(RefusalReason::StaleRow));
```
</mutant>

<mutant id="M187" module="autres" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : send_console ne fait qu'un println! puis Ok(()) ; aucun test n'observe la sortie (analyse du portable, 02/12).
à faire : faire écrire send_console dans un `impl Write` (stdout en production, Vec<u8> en test) et vérifier destinataire, sujet, corps et le libellé NO_CONTENT sans html ni text. Touche la signature d'une fonction de production : décision utilisateur = corriger côté test après la passe.
</analyse>
fichier : `runique/src/mailer/mod.rs` (ligne 289 dans les sources figées)
fonction : `Email::send_console`
mutation : replace Email::send_console -> Result<(), String> with Ok(())
rejouer : `cargo mutants -p runique -f runique/src/mailer/mod.rs -F 'replace Email::send_console -> Result<\(\), String> with Ok\(\(\)\)'`

```diff
@@ -281,54 +281,17 @@
             && let Some(level) = crate::log::log_level!(mailer.send)
         {
             crate::runique_log!(level, error = %e, backend, "{}", crate::translation::t(runique_i18n::keys::framework::mailer::log::SEND_ERROR));
         }
         result
     }
 
     fn send_console(self, config: &MailerConfig) -> Result<(), String> {
-        let body = self
-            .html
-            .as_deref()
-            .or(self.text.as_deref())
-            .map(str::to_string)
-            .unwrap_or_else(|| {
-                t(runique_i18n::keys::framework::mailer::label::NO_CONTENT).into_owned()
-            });
-
-        println!(
-            "\n{}\n{}\n{}\n{}{}\n\n{}\n{}",
-            "─".repeat(60),
-            crate::translation::tf(
-                runique_i18n::keys::framework::mailer::label::PREVIEW_FROM,
-                &[&config.from]
-            ),
-            crate::translation::tf(
-                runique_i18n::keys::framework::mailer::label::PREVIEW_TO,
-                &[&self.to]
-            ),
-            crate::translation::tf(
-                runique_i18n::keys::framework::mailer::label::PREVIEW_SUBJECT,
-                &[&self.subject]
-            ),
-            self.reply_to
-                .as_deref()
-                .map(|r| format!(
-                    "\n{}",
-                    crate::translation::tf(
-                        runique_i18n::keys::framework::mailer::label::PREVIEW_REPLY_TO,
-                        &[r]
-                    )
-                ))
-                .unwrap_or_default(),
-            body,
-            "─".repeat(60),
-        );
-        Ok(())
+        Ok(()) /* ~ changed by cargo-mutants ~ */
     }
 
     async fn send_smtp(self, config: &MailerConfig) -> Result<(), String> {
         let from = config
             .from
             .parse::<lettre::message::Mailbox>()
             .map_err(|e| {
                 tf(
```
</mutant>

<mutant id="M188" module="config" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : la condition ne commande qu'un `eprintln!` (RUNIQUE_ENV inconnu) ; `dev` vient de `dev_from` quel que soit le message. `runique_env_is_known` se teste à part.
à faire : rien.
</analyse>
fichier : `runique/src/config/app.rs` (ligne 51 dans les sources figées)
fonction : `RuniqueConfig::from_env`
mutation : delete ! in RuniqueConfig::from_env
rejouer : `cargo mutants -p runique -f runique/src/config/app.rs -F 'delete ! in RuniqueConfig::from_env'`

```diff
@@ -43,17 +43,17 @@
     /// Loads configuration from environment variables (reads `.env` via `dotenvy`).
     pub fn from_env() -> Self {
         use crate::config::env::{debug_from, dev_from, runique_env_is_known};
 
         dotenvy::dotenv().ok();
 
         let runique_env = std::env::var("RUNIQUE_ENV").ok();
         if let Some(value) = &runique_env
-            && !runique_env_is_known(value)
+            &&  /* ~ changed by cargo-mutants ~ */runique_env_is_known(value)
         {
             eprintln!(
                 "{}",
                 crate::translation::tf(
                     runique_i18n::keys::framework::app::log::RUNIQUE_WARNING_RUNIQUE_ENV_NEITHER_DEV,
                     &[format!("{:?}", value)]
                 )
             );
```
</mutant>

<mutant id="M189" module="config" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : seul l'`eprintln!` « SECRET_KEY par défaut » est inversé ; la clé renvoyée ne change pas, et le refus en production passe par `secret_key_is_weak` dans `cross_validate`.
à faire : rien.
</analyse>
fichier : `runique/src/config/server.rs` (ligne 53 dans les sources figées)
fonction : `ServerConfig::from_env`
mutation : replace == with != in ServerConfig::from_env
rejouer : `cargo mutants -p runique -f runique/src/config/server.rs -F 'replace == with != in ServerConfig::from_env'`

```diff
@@ -45,17 +45,17 @@
             .unwrap_or(3000);
 
         ServerConfig {
             ip_server: ip.clone(),
             domain_server: format!("{}:{}", ip, port),
             port,
             secret_key: {
                 let key = env::var("SECRET_KEY").unwrap_or_else(|_| DEFAULT_SECRET_KEY.to_string());
-                if key == DEFAULT_SECRET_KEY {
+                if key != /* ~ changed by cargo-mutants ~ */ DEFAULT_SECRET_KEY {
                     eprintln!(
                         "{}",
                         crate::translation::t(
                             runique_i18n::keys::framework::server::error::SECRET_KEY_DEFAULT
                         )
                     );
                 }
                 key
```
</mutant>

<mutant id="M190" module="db" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : sans le bras `SQLite`, un pool SQLite prend `max_connections`/`min_connections` de la config au lieu de (1, 1). Le test qui le vérifie (`a_sqlite_pool_holds_one_connection`, avec l'utilitaire `pool_of`) existe seulement dans la copie `runique/runique_cli/src/db/config.rs`, pas dans `runique/src/db/config.rs`.
à faire : reprendre `pool_of` + `a_sqlite_pool_holds_one_connection` dans le `mod tests` de `runique/src/db/config.rs` : config `sqlite::memory:` avec `max_connections = 7`, `min_connections = 3`, `connect_once()`, puis `get_sqlite_connection_pool().options()` doit donner (1, 1).
</analyse>
fichier : `runique/src/db/config.rs` (ligne 580 dans les sources figées)
fonction : `DatabaseConfig::connect_once`
mutation : delete match arm DatabaseEngine::SQLite in DatabaseConfig::connect_once
rejouer : `cargo mutants -p runique -f runique/src/db/config.rs -F 'delete match arm DatabaseEngine::SQLite in DatabaseConfig::connect_once'`

```diff
@@ -572,19 +572,17 @@
             );
         }
 
         verify_database_driver(&self.engine).map_err(DbErr::Custom)?;
 
         let mut opt = ConnectOptions::new(&self.url);
 
         match self.engine {
-            DatabaseEngine::SQLite => {
-                opt.max_connections(1).min_connections(1);
-            }
+             /* ~ changed by cargo-mutants ~ */
             _ => {
                 opt.max_connections(self.max_connections)
                     .min_connections(self.min_connections);
             }
         }
 
         opt.connect_timeout(self.connect_timeout)
             .acquire_timeout(self.acquire_timeout)
```
</mutant>

<mutant id="M191" module="db" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : `displayed_name` ne sert qu'à `connected_db_message`, la ligne de démarrage « connecté à … ». Elle lit l'environnement du processus (`from_env`), donc un test devrait modifier des variables d'environnement globales.
à faire : rien. Sinon, extraire une variante qui prend un lookup (comme `rule(&vars)` dans les tests de config) et vérifier `Some("shop")` pour `postgres://u:p@h/shop`.
</analyse>
fichier : `runique/src/db/config.rs` (ligne 651 dans les sources figées)
fonction : `DatabaseConfig::displayed_name`
mutation : replace DatabaseConfig::displayed_name -> Option<String> with None
rejouer : `cargo mutants -p runique -f runique/src/db/config.rs -F 'replace DatabaseConfig::displayed_name -> Option<String> with None'`

```diff
@@ -643,17 +643,17 @@
         database_name(&self.url, &self.engine)
     }
 
     /// The name the startup message shows: the one of the configuration the
     /// environment gives, read the way [`from_env`](Self::from_env) connects
     /// (`DATABASE_URL` first, then the `DB_*` keys, then SQLite's default
     /// file). `None` when the environment gives no usable configuration.
     pub(crate) fn displayed_name() -> Option<String> {
-        Self::from_env().ok()?.build().database_name()
+        None /* ~ changed by cargo-mutants ~ */
     }
 }
 
 /// The database a connection URL names, for display only.
 ///
 /// The user and the password sit before the last `@` and the query may hold
 /// a `password=`: neither must come out. A raw `?` or `@` inside a secret
 /// makes the URL readable two ways, so the name is read both ways (`@` first,
```
</mutant>

<mutant id="M192" module="db" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M191.
à faire : voir M191.
</analyse>
fichier : `runique/src/db/config.rs` (ligne 651 dans les sources figées)
fonction : `DatabaseConfig::displayed_name`
mutation : replace DatabaseConfig::displayed_name -> Option<String> with Some(String::new())
rejouer : `cargo mutants -p runique -f runique/src/db/config.rs -F 'replace DatabaseConfig::displayed_name -> Option<String> with Some\(String::new\(\)\)'`

```diff
@@ -643,17 +643,17 @@
         database_name(&self.url, &self.engine)
     }
 
     /// The name the startup message shows: the one of the configuration the
     /// environment gives, read the way [`from_env`](Self::from_env) connects
     /// (`DATABASE_URL` first, then the `DB_*` keys, then SQLite's default
     /// file). `None` when the environment gives no usable configuration.
     pub(crate) fn displayed_name() -> Option<String> {
-        Self::from_env().ok()?.build().database_name()
+        Some(String::new()) /* ~ changed by cargo-mutants ~ */
     }
 }
 
 /// The database a connection URL names, for display only.
 ///
 /// The user and the password sit before the last `@` and the query may hold
 /// a `password=`: neither must come out. A raw `?` or `@` inside a secret
 /// makes the URL readable two ways, so the name is read both ways (`@` first,
```
</mutant>

<mutant id="M193" module="db" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M191.
à faire : voir M191.
</analyse>
fichier : `runique/src/db/config.rs` (ligne 651 dans les sources figées)
fonction : `DatabaseConfig::displayed_name`
mutation : replace DatabaseConfig::displayed_name -> Option<String> with Some("xyzzy".into())
rejouer : `cargo mutants -p runique -f runique/src/db/config.rs -F 'replace DatabaseConfig::displayed_name -> Option<String> with Some\("xyzzy"\.into\(\)\)'`

```diff
@@ -643,17 +643,17 @@
         database_name(&self.url, &self.engine)
     }
 
     /// The name the startup message shows: the one of the configuration the
     /// environment gives, read the way [`from_env`](Self::from_env) connects
     /// (`DATABASE_URL` first, then the `DB_*` keys, then SQLite's default
     /// file). `None` when the environment gives no usable configuration.
     pub(crate) fn displayed_name() -> Option<String> {
-        Self::from_env().ok()?.build().database_name()
+        Some("xyzzy".into()) /* ~ changed by cargo-mutants ~ */
     }
 }
 
 /// The database a connection URL names, for display only.
 ///
 /// The user and the password sit before the last `@` and the query may hold
 /// a `password=`: neither must come out. A raw `?` or `@` inside a secret
 /// makes the URL readable two ways, so the name is read both ways (`@` first,
```
</mutant>

<mutant id="M194" module="db" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : si `msg` ne contient pas `url`, `msg.replace(url, …)` rend `msg` inchangé, ré-emballé dans le même `DbErr::Conn(RuntimeErr::Internal)`. Si `url` est vide, `contains("")` vaut déjà true.
à faire : exclude_re `'replace match guard msg\.contains\(url\) with true in redact_url'`
</analyse>
fichier : `runique/src/db/config.rs` (ligne 748 dans les sources figées)
fonction : `redact_url`
mutation : replace match guard msg.contains(url) with true in redact_url
rejouer : `cargo mutants -p runique -f runique/src/db/config.rs -F 'replace match guard msg\.contains\(url\) with true in redact_url'`

```diff
@@ -740,17 +740,17 @@
     let user = &creds[..colon];
     format!("{}{}:****{}", before, user, after)
 }
 
 /// SeaORM quotes the full connection string in some errors (e.g. "has no
 /// supporting driver"), which then reach the terminal through `?`.
 pub(crate) fn redact_url(err: DbErr, url: &str) -> DbErr {
     match err {
-        DbErr::Conn(RuntimeErr::Internal(msg)) if msg.contains(url) => {
+        DbErr::Conn(RuntimeErr::Internal(msg)) if true /* ~ changed by cargo-mutants ~ */ => {
             DbErr::Conn(RuntimeErr::Internal(msg.replace(url, &mask_password(url))))
         }
         other => other,
     }
 }
 
 /// libpq, MySQL and sqlx all accept the password as a query parameter too.
 fn mask_query_secrets(url: &str) -> String {
```
</mutant>

<mutant id="M195" module="db" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : avec `all-databases`, les trois bras `#[cfg(not(feature = …))]` disparaissent : il ne reste que `_ => Ok(())`, identique à la mutation. Ce n'est vrai que pour cette configuration de campagne : le test `a_missing_driver_names_the_real_version_and_both_fixes` (compilé sans `postgres`) tuerait le mutant dans un build mono-moteur.
à faire : exclude_re `'replace verify_database_driver -> Result<\(\), String> with Ok\(\(\)\)'` (ou une passe `--no-config --features sqlite` sur `db/engine.rs` pour réellement tester ce code)
</analyse>
fichier : `runique/src/db/engine.rs` (ligne 145 dans les sources figées)
fonction : `verify_database_driver`
mutation : replace verify_database_driver -> Result<(), String> with Ok(())
rejouer : `cargo mutants -p runique -f runique/src/db/engine.rs -F 'replace verify_database_driver -> Result<\(\), String> with Ok\(\(\)\)'`

```diff
@@ -137,26 +137,17 @@
 }
 
 /// Verifies that the database driver is available.
 ///
 /// # Errors
 ///
 /// Returns a helpful error message if the corresponding Cargo feature is not enabled.
 pub(super) fn verify_database_driver(engine: &DatabaseEngine) -> Result<(), String> {
-    match engine {
-        #[cfg(not(feature = "postgres"))]
-        DatabaseEngine::PostgreSQL => Err(driver_not_enabled(engine, "postgres")),
-        #[cfg(not(feature = "mysql"))]
-        DatabaseEngine::MySQL => Err(driver_not_enabled(engine, "mysql")),
-        #[cfg(not(feature = "sqlite"))]
-        DatabaseEngine::SQLite => Err(driver_not_enabled(engine, "sqlite")),
-        #[allow(unreachable_patterns)]
-        _ => Ok(()),
-    }
+    Ok(()) /* ~ changed by cargo-mutants ~ */
 }
 
 /// Says what runique was compiled with, then both ways out: point `.env` at
 /// that engine (the usual mistake: the features changed, `.env` didn't), or
 /// compile for the engine `.env` asks for (dependency line, `cargo install`).
 #[cfg(not(all(feature = "postgres", feature = "mysql", feature = "sqlite")))]
 fn driver_not_enabled(engine: &DatabaseEngine, feature: &str) -> String {
     let compiled = compiled_engines();
```
</mutant>

<mutant id="M196" module="db" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : voir M195. Le bras supprimé n'est pas compilé avec `all-databases`.
à faire : exclude_re `'delete match arm DatabaseEngine::\w+ in verify_database_driver'`
</analyse>
fichier : `runique/src/db/engine.rs` (ligne 146 dans les sources figées)
fonction : `verify_database_driver`
mutation : delete match arm DatabaseEngine::PostgreSQL in verify_database_driver
rejouer : `cargo mutants -p runique -f runique/src/db/engine.rs -F 'delete match arm DatabaseEngine::PostgreSQL in verify_database_driver'`

```diff
@@ -138,18 +138,17 @@
 
 /// Verifies that the database driver is available.
 ///
 /// # Errors
 ///
 /// Returns a helpful error message if the corresponding Cargo feature is not enabled.
 pub(super) fn verify_database_driver(engine: &DatabaseEngine) -> Result<(), String> {
     match engine {
-        #[cfg(not(feature = "postgres"))]
-        DatabaseEngine::PostgreSQL => Err(driver_not_enabled(engine, "postgres")),
+         /* ~ changed by cargo-mutants ~ */
         #[cfg(not(feature = "mysql"))]
         DatabaseEngine::MySQL => Err(driver_not_enabled(engine, "mysql")),
         #[cfg(not(feature = "sqlite"))]
         DatabaseEngine::SQLite => Err(driver_not_enabled(engine, "sqlite")),
         #[allow(unreachable_patterns)]
         _ => Ok(()),
     }
 }
```
</mutant>

<mutant id="M197" module="db" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : voir M196. Même dans une passe sans `mysql`, aucun test ne vise le bras MySQL : seul le bras PostgreSQL a un test.
à faire : voir M196.
</analyse>
fichier : `runique/src/db/engine.rs` (ligne 148 dans les sources figées)
fonction : `verify_database_driver`
mutation : delete match arm DatabaseEngine::MySQL in verify_database_driver
rejouer : `cargo mutants -p runique -f runique/src/db/engine.rs -F 'delete match arm DatabaseEngine::MySQL in verify_database_driver'`

```diff
@@ -140,18 +140,17 @@
 ///
 /// # Errors
 ///
 /// Returns a helpful error message if the corresponding Cargo feature is not enabled.
 pub(super) fn verify_database_driver(engine: &DatabaseEngine) -> Result<(), String> {
     match engine {
         #[cfg(not(feature = "postgres"))]
         DatabaseEngine::PostgreSQL => Err(driver_not_enabled(engine, "postgres")),
-        #[cfg(not(feature = "mysql"))]
-        DatabaseEngine::MySQL => Err(driver_not_enabled(engine, "mysql")),
+         /* ~ changed by cargo-mutants ~ */
         #[cfg(not(feature = "sqlite"))]
         DatabaseEngine::SQLite => Err(driver_not_enabled(engine, "sqlite")),
         #[allow(unreachable_patterns)]
         _ => Ok(()),
     }
 }
 
 /// Says what runique was compiled with, then both ways out: point `.env` at
```
</mutant>

<mutant id="M198" module="db" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : voir M196.
à faire : voir M196.
</analyse>
fichier : `runique/src/db/engine.rs` (ligne 150 dans les sources figées)
fonction : `verify_database_driver`
mutation : delete match arm DatabaseEngine::SQLite in verify_database_driver
rejouer : `cargo mutants -p runique -f runique/src/db/engine.rs -F 'delete match arm DatabaseEngine::SQLite in verify_database_driver'`

```diff
@@ -142,18 +142,17 @@
 ///
 /// Returns a helpful error message if the corresponding Cargo feature is not enabled.
 pub(super) fn verify_database_driver(engine: &DatabaseEngine) -> Result<(), String> {
     match engine {
         #[cfg(not(feature = "postgres"))]
         DatabaseEngine::PostgreSQL => Err(driver_not_enabled(engine, "postgres")),
         #[cfg(not(feature = "mysql"))]
         DatabaseEngine::MySQL => Err(driver_not_enabled(engine, "mysql")),
-        #[cfg(not(feature = "sqlite"))]
-        DatabaseEngine::SQLite => Err(driver_not_enabled(engine, "sqlite")),
+         /* ~ changed by cargo-mutants ~ */
         #[allow(unreachable_patterns)]
         _ => Ok(()),
     }
 }
 
 /// Says what runique was compiled with, then both ways out: point `.env` at
 /// that engine (the usual mistake: the features changed, `.env` didn't), or
 /// compile for the engine `.env` asks for (dependency line, `cargo install`).
```
</mutant>

<mutant id="M199" module="db" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `driver_not_enabled` porte `#[cfg(not(all(postgres, mysql, sqlite)))]` : elle n'est pas compilée dans la campagne. Le mutant compile donc et ne change rien.
à faire : exclude_re `'replace driver_not_enabled -> String with'`
</analyse>
fichier : `runique/src/db/engine.rs` (ligne 162 dans les sources figées)
fonction : `driver_not_enabled`
mutation : replace driver_not_enabled -> String with String::new()
rejouer : `cargo mutants -p runique -f runique/src/db/engine.rs -F 'replace driver_not_enabled -> String with String::new\(\)'`

```diff
@@ -154,30 +154,17 @@
     }
 }
 
 /// Says what runique was compiled with, then both ways out: point `.env` at
 /// that engine (the usual mistake: the features changed, `.env` didn't), or
 /// compile for the engine `.env` asks for (dependency line, `cargo install`).
 #[cfg(not(all(feature = "postgres", feature = "mysql", feature = "sqlite")))]
 fn driver_not_enabled(engine: &DatabaseEngine, feature: &str) -> String {
-    let compiled = compiled_engines();
-    crate::translation::tf(
-        runique_i18n::keys::framework::build::error::DRIVER_NOT_ENABLED,
-        &[
-            engine.name(),
-            compiled.as_str(),
-            feature,
-            compiled.as_str(),
-            engine.name(),
-            env!("CARGO_PKG_VERSION"),
-            feature,
-            feature,
-        ],
-    )
+    String::new() /* ~ changed by cargo-mutants ~ */
 }
 
 /// The engine features this build has, as their names.
 #[cfg(not(all(feature = "postgres", feature = "mysql", feature = "sqlite")))]
 fn compiled_engines() -> String {
     let engines: Vec<&str> = [
         (cfg!(feature = "postgres"), "postgres"),
         (cfg!(feature = "mysql"), "mysql"),
```
</mutant>

<mutant id="M200" module="db" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : voir M199.
à faire : voir M199.
</analyse>
fichier : `runique/src/db/engine.rs` (ligne 162 dans les sources figées)
fonction : `driver_not_enabled`
mutation : replace driver_not_enabled -> String with "xyzzy".into()
rejouer : `cargo mutants -p runique -f runique/src/db/engine.rs -F 'replace driver_not_enabled -> String with "xyzzy"\.into\(\)'`

```diff
@@ -154,30 +154,17 @@
     }
 }
 
 /// Says what runique was compiled with, then both ways out: point `.env` at
 /// that engine (the usual mistake: the features changed, `.env` didn't), or
 /// compile for the engine `.env` asks for (dependency line, `cargo install`).
 #[cfg(not(all(feature = "postgres", feature = "mysql", feature = "sqlite")))]
 fn driver_not_enabled(engine: &DatabaseEngine, feature: &str) -> String {
-    let compiled = compiled_engines();
-    crate::translation::tf(
-        runique_i18n::keys::framework::build::error::DRIVER_NOT_ENABLED,
-        &[
-            engine.name(),
-            compiled.as_str(),
-            feature,
-            compiled.as_str(),
-            engine.name(),
-            env!("CARGO_PKG_VERSION"),
-            feature,
-            feature,
-        ],
-    )
+    "xyzzy".into() /* ~ changed by cargo-mutants ~ */
 }
 
 /// The engine features this build has, as their names.
 #[cfg(not(all(feature = "postgres", feature = "mysql", feature = "sqlite")))]
 fn compiled_engines() -> String {
     let engines: Vec<&str> = [
         (cfg!(feature = "postgres"), "postgres"),
         (cfg!(feature = "mysql"), "mysql"),
```
</mutant>

<mutant id="M201" module="db" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : voir M199 (même `cfg`).
à faire : exclude_re `'replace compiled_engines -> String with'`
</analyse>
fichier : `runique/src/db/engine.rs` (ligne 181 dans les sources figées)
fonction : `compiled_engines`
mutation : replace compiled_engines -> String with String::new()
rejouer : `cargo mutants -p runique -f runique/src/db/engine.rs -F 'replace compiled_engines -> String with String::new\(\)'`

```diff
@@ -173,29 +173,17 @@
             feature,
         ],
     )
 }
 
 /// The engine features this build has, as their names.
 #[cfg(not(all(feature = "postgres", feature = "mysql", feature = "sqlite")))]
 fn compiled_engines() -> String {
-    let engines: Vec<&str> = [
-        (cfg!(feature = "postgres"), "postgres"),
-        (cfg!(feature = "mysql"), "mysql"),
-        (cfg!(feature = "sqlite"), "sqlite"),
-    ]
-    .into_iter()
-    .filter_map(|(on, name)| on.then_some(name))
-    .collect();
-    if engines.is_empty() {
-        "none".to_string()
-    } else {
-        engines.join(", ")
-    }
+    String::new() /* ~ changed by cargo-mutants ~ */
 }
 
 #[cfg(test)]
 mod tests {
     // Each test is compiled only for some features: the import lives in them.
 
     #[cfg(not(feature = "postgres"))]
     #[test]
```
</mutant>

<mutant id="M202" module="db" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : voir M201.
à faire : voir M201.
</analyse>
fichier : `runique/src/db/engine.rs` (ligne 181 dans les sources figées)
fonction : `compiled_engines`
mutation : replace compiled_engines -> String with "xyzzy".into()
rejouer : `cargo mutants -p runique -f runique/src/db/engine.rs -F 'replace compiled_engines -> String with "xyzzy"\.into\(\)'`

```diff
@@ -173,29 +173,17 @@
             feature,
         ],
     )
 }
 
 /// The engine features this build has, as their names.
 #[cfg(not(all(feature = "postgres", feature = "mysql", feature = "sqlite")))]
 fn compiled_engines() -> String {
-    let engines: Vec<&str> = [
-        (cfg!(feature = "postgres"), "postgres"),
-        (cfg!(feature = "mysql"), "mysql"),
-        (cfg!(feature = "sqlite"), "sqlite"),
-    ]
-    .into_iter()
-    .filter_map(|(on, name)| on.then_some(name))
-    .collect();
-    if engines.is_empty() {
-        "none".to_string()
-    } else {
-        engines.join(", ")
-    }
+    "xyzzy".into() /* ~ changed by cargo-mutants ~ */
 }
 
 #[cfg(test)]
 mod tests {
     // Each test is compiled only for some features: the import lives in them.
 
     #[cfg(not(feature = "postgres"))]
     #[test]
```
</mutant>

<mutant id="M203" module="forms" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : `FakeDb::constraint` appartient au module `#[cfg(test)] driver_error_tests` de `database_error.rs`. Sa survie montre aussi qu'aucun test ne passe un `constraint` non nul au chemin `unique_field` (tous les cas donnent `None`, sauf `the_field_is_the_segment_before_key`, où le message suffit de toute façon).
à faire : exclude_re `driver_error_tests::` (couvre M203, M205 à M210)
</analyse>
fichier : `runique/src/forms/database_error.rs` (ligne 235 dans les sources figées)
fonction : `driver_error_tests::<impl DatabaseError for FakeDb>::constraint`
mutation : replace driver_error_tests::<impl DatabaseError for FakeDb>::constraint -> Option<&str> with Some("xyzzy")
rejouer : `cargo mutants -p runique -f runique/src/forms/database_error.rs -F 'replace driver_error_tests::<impl DatabaseError for FakeDb>::constraint -> Option<&str> with Some\("xyzzy"\)'`

```diff
@@ -227,17 +227,17 @@
     impl std::error::Error for FakeDb {}
 
     impl DatabaseError for FakeDb {
         fn message(&self) -> &str {
             self.message
         }
 
         fn constraint(&self) -> Option<&str> {
-            self.constraint
+            Some("xyzzy") /* ~ changed by cargo-mutants ~ */
         }
 
         fn as_error(&self) -> &(dyn std::error::Error + Send + Sync + 'static) {
             self
         }
 
         fn as_error_mut(&mut self) -> &mut (dyn std::error::Error + Send + Sync + 'static) {
             self
```
</mutant>

<mutant id="M204" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `&&`, une contrainte en `_pkey` ou `_fkey` d'au moins 3 segments n'est plus écartée : `parse_constraint_name("user_roles_pkey")` donne `Some("roles")`. Le seul test sur `_fkey` (`a_foreign_key_constraint_is_not_a_field_error`, dans `tests/forms/test_form_guarantees.rs`) passe un `DbErr::Custom`, qui n'est plus classé depuis la refonte : il ne teste plus rien.
à faire : dans `driver_error_tests` (database_error.rs), `driver(UniqueViolation, r#"duplicate key value violates unique constraint "user_roles_pkey""#, Some("user_roles_pkey"))` sur un formulaire qui a un champ `roles` : vérifier que `roles` n'a pas d'erreur et que `form.errors == [UNIQUE_CONSTRAINT_VIOLATED]`. Faire de même avec `orders_user_id_fkey` et un champ `id`, puis supprimer ou réécrire le test `Custom` devenu sans objet.
</analyse>
fichier : `runique/src/forms/database_error.rs` (ligne 151 dans les sources figées)
fonction : `Forms::parse_constraint_name`
mutation : replace || with && in Forms::parse_constraint_name
rejouer : `cargo mutants -p runique -f runique/src/forms/database_error.rs -F 'replace \|\| with && in Forms::parse_constraint_name'`

```diff
@@ -143,17 +143,17 @@
         }
 
         None
     }
 
     #[cfg(any(feature = "sqlite", feature = "postgres", feature = "mysql"))]
     fn parse_constraint_name(constraint: &str) -> Option<String> {
         // PK and FK constraints are not field-level unique violations.
-        if constraint.ends_with("_pkey") || constraint.ends_with("_fkey") {
+        if constraint.ends_with("_pkey") && /* ~ changed by cargo-mutants ~ */ constraint.ends_with("_fkey") {
             return None;
         }
         // PostgreSQL convention: tablename_fieldname_key
         // The field is the second-to-last segment (parts[-2] before "_key").
         // Taking parts[1..len-1] incorrectly includes the table name when it contains underscores.
         // Taking just parts[len-2] gives the last field segment — correct for single-word fields,
         // and a best-effort fallback for multi-word ones (handled upstream by KEY_REGEX / FAILED_REGEX).
         let parts: Vec<&str> = constraint.split('_').collect();
```
</mutant>

<mutant id="M205" module="forms" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : `Display` de `FakeDb`, dans un module de test. Seul `err.to_string()` le lit, et uniquement en dernier recours dans `unique_field`.
à faire : exclude_re `driver_error_tests::` (voir M203)
</analyse>
fichier : `runique/src/forms/database_error.rs` (ligne 223 dans les sources figées)
fonction : `driver_error_tests::<impl std::fmt::Display for FakeDb>::fmt`
mutation : replace driver_error_tests::<impl std::fmt::Display for FakeDb>::fmt -> std::fmt::Result with Ok(Default::default())
rejouer : `cargo mutants -p runique -f runique/src/forms/database_error.rs -F 'replace driver_error_tests::<impl std::fmt::Display for FakeDb>::fmt -> std::fmt::Result with Ok\(Default::default\(\)\)'`

```diff
@@ -215,17 +215,17 @@
     struct FakeDb {
         kind: ErrorKind,
         message: &'static str,
         constraint: Option<&'static str>,
     }
 
     impl std::fmt::Display for FakeDb {
         fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
-            f.write_str(self.message)
+            Ok(Default::default()) /* ~ changed by cargo-mutants ~ */
         }
     }
 
     impl std::error::Error for FakeDb {}
 
     impl DatabaseError for FakeDb {
         fn message(&self) -> &str {
             self.message
```
</mutant>

<mutant id="M206" module="forms" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : voir M203. Ce `message()` sert de doublure de test ; le texte reste ensuite lisible via `Display` (`err.to_string()`), ce qui masque la mutation.
à faire : voir M203
</analyse>
fichier : `runique/src/forms/database_error.rs` (ligne 231 dans les sources figées)
fonction : `driver_error_tests::<impl DatabaseError for FakeDb>::message`
mutation : replace driver_error_tests::<impl DatabaseError for FakeDb>::message -> &str with ""
rejouer : `cargo mutants -p runique -f runique/src/forms/database_error.rs -F 'replace driver_error_tests::<impl DatabaseError for FakeDb>::message -> &str with ""'`

```diff
@@ -223,17 +223,17 @@
             f.write_str(self.message)
         }
     }
 
     impl std::error::Error for FakeDb {}
 
     impl DatabaseError for FakeDb {
         fn message(&self) -> &str {
-            self.message
+            "" /* ~ changed by cargo-mutants ~ */
         }
 
         fn constraint(&self) -> Option<&str> {
             self.constraint
         }
 
         fn as_error(&self) -> &(dyn std::error::Error + Send + Sync + 'static) {
             self
```
</mutant>

<mutant id="M207" module="forms" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : voir M206.
à faire : voir M203
</analyse>
fichier : `runique/src/forms/database_error.rs` (ligne 231 dans les sources figées)
fonction : `driver_error_tests::<impl DatabaseError for FakeDb>::message`
mutation : replace driver_error_tests::<impl DatabaseError for FakeDb>::message -> &str with "xyzzy"
rejouer : `cargo mutants -p runique -f runique/src/forms/database_error.rs -F 'replace driver_error_tests::<impl DatabaseError for FakeDb>::message -> &str with "xyzzy"'`

```diff
@@ -223,17 +223,17 @@
             f.write_str(self.message)
         }
     }
 
     impl std::error::Error for FakeDb {}
 
     impl DatabaseError for FakeDb {
         fn message(&self) -> &str {
-            self.message
+            "xyzzy" /* ~ changed by cargo-mutants ~ */
         }
 
         fn constraint(&self) -> Option<&str> {
             self.constraint
         }
 
         fn as_error(&self) -> &(dyn std::error::Error + Send + Sync + 'static) {
             self
```
</mutant>

<mutant id="M208" module="forms" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : voir M203.
à faire : voir M203
</analyse>
fichier : `runique/src/forms/database_error.rs` (ligne 235 dans les sources figées)
fonction : `driver_error_tests::<impl DatabaseError for FakeDb>::constraint`
mutation : replace driver_error_tests::<impl DatabaseError for FakeDb>::constraint -> Option<&str> with Some("")
rejouer : `cargo mutants -p runique -f runique/src/forms/database_error.rs -F 'replace driver_error_tests::<impl DatabaseError for FakeDb>::constraint -> Option<&str> with Some\(""\)'`

```diff
@@ -227,17 +227,17 @@
     impl std::error::Error for FakeDb {}
 
     impl DatabaseError for FakeDb {
         fn message(&self) -> &str {
             self.message
         }
 
         fn constraint(&self) -> Option<&str> {
-            self.constraint
+            Some("") /* ~ changed by cargo-mutants ~ */
         }
 
         fn as_error(&self) -> &(dyn std::error::Error + Send + Sync + 'static) {
             self
         }
 
         fn as_error_mut(&mut self) -> &mut (dyn std::error::Error + Send + Sync + 'static) {
             self
```
</mutant>

<mutant id="M209" module="forms" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : voir M203.
à faire : voir M203
</analyse>
fichier : `runique/src/forms/database_error.rs` (ligne 235 dans les sources figées)
fonction : `driver_error_tests::<impl DatabaseError for FakeDb>::constraint`
mutation : replace driver_error_tests::<impl DatabaseError for FakeDb>::constraint -> Option<&str> with None
rejouer : `cargo mutants -p runique -f runique/src/forms/database_error.rs -F 'replace driver_error_tests::<impl DatabaseError for FakeDb>::constraint -> Option<&str> with None'`

```diff
@@ -227,17 +227,17 @@
     impl std::error::Error for FakeDb {}
 
     impl DatabaseError for FakeDb {
         fn message(&self) -> &str {
             self.message
         }
 
         fn constraint(&self) -> Option<&str> {
-            self.constraint
+            None /* ~ changed by cargo-mutants ~ */
         }
 
         fn as_error(&self) -> &(dyn std::error::Error + Send + Sync + 'static) {
             self
         }
 
         fn as_error_mut(&mut self) -> &mut (dyn std::error::Error + Send + Sync + 'static) {
             self
```
</mutant>

<mutant id="M210" module="forms" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : `hides` est une aide d'assertion du module de test. La vider ne fait qu'affaiblir les tests, ce qui ne se voit pas tant que le code testé est correct.
à faire : voir M203
</analyse>
fichier : `runique/src/forms/database_error.rs` (ligne 279 dans les sources figées)
fonction : `driver_error_tests::hides`
mutation : replace driver_error_tests::hides with ()
rejouer : `cargo mutants -p runique -f runique/src/forms/database_error.rs -F 'replace driver_error_tests::hides with \(\)'`

```diff
@@ -271,18 +271,17 @@
 
     fn form_with(name: &str) -> Forms {
         let mut form = Forms::new("csrf");
         form.field(&TextField::text(name));
         form
     }
 
     fn hides(shown: &str, engine: &str) {
-        assert!(!shown.contains(engine), "{shown}");
-        assert!(!shown.contains("Execution Error"), "{shown}");
+        () /* ~ changed by cargo-mutants ~ */
     }
 
     #[test]
     fn a_unique_violation_lands_on_the_named_field_for_each_engine() {
         let cases = [
             (
                 r#"duplicate key value violates unique constraint "users_email_key""#,
                 None,
```
</mutant>

<mutant id="M211" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : aucun test ne fait rentrer `Forms::validate` en elle-même (un `FormField` dont `validate()` appelle `is_valid()` sur un `Forms` imbriqué). La garde de profondeur n'est donc jamais exercée. Avec `==`, l'erreur part à `current == 10` au lieu de 11 : la borne se décale d'un cran.
à faire : dans un module `#[cfg(test)]` de form.rs, écrire un champ de test `Nested { inner: Option<Box<Forms>>, saw_overflow: Arc<AtomicBool> }` dont `validate()` appelle `inner.is_valid().await` et note un `Err(StackOverflow)`. Construire une chaîne de 11 niveaux : pas de dépassement. Avec 12 niveaux : `StackOverflow` doit être vu. Ce test tue M211 à M215.
</analyse>
fichier : `runique/src/forms/form.rs` (ligne 265 dans les sources figées)
fonction : `Forms::validate`
mutation : replace > with == in Forms::validate
rejouer : `cargo mutants -p runique -f runique/src/forms/form.rs -F 'replace > with == in Forms::validate'`

```diff
@@ -257,17 +257,17 @@
 tokio::task_local! {
     static VALIDATION_DEPTH: Cell<usize>;
 }
 impl Forms {
     async fn validate(fields: &mut FieldsMap, errors: &[String]) -> Result<bool, ValidationError> {
         if VALIDATION_DEPTH.try_with(|_| ()).is_ok() {
             // Re-entrant call within the same task's already-established scope.
             let current = VALIDATION_DEPTH.with(Cell::get);
-            if current > MAX_VALIDATION_DEPTH {
+            if current == /* ~ changed by cargo-mutants ~ */ MAX_VALIDATION_DEPTH {
                 return Err(ValidationError::StackOverflow);
             }
             VALIDATION_DEPTH.with(|d| d.set(current + 1));
             let result = FormValidator::validate_fields(fields, errors).await;
             VALIDATION_DEPTH.with(|d| d.set(current));
             result
         } else {
             // First entry on this task: open the scope at depth 1.
```
</mutant>

<mutant id="M212" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M211. Avec `<`, toute imbrication à 2 niveaux est refusée, ce que rien ne vérifie.
à faire : voir M211 (le cas à 2 niveaux doit être valide)
</analyse>
fichier : `runique/src/forms/form.rs` (ligne 265 dans les sources figées)
fonction : `Forms::validate`
mutation : replace > with < in Forms::validate
rejouer : `cargo mutants -p runique -f runique/src/forms/form.rs -F 'replace > with < in Forms::validate'`

```diff
@@ -257,17 +257,17 @@
 tokio::task_local! {
     static VALIDATION_DEPTH: Cell<usize>;
 }
 impl Forms {
     async fn validate(fields: &mut FieldsMap, errors: &[String]) -> Result<bool, ValidationError> {
         if VALIDATION_DEPTH.try_with(|_| ()).is_ok() {
             // Re-entrant call within the same task's already-established scope.
             let current = VALIDATION_DEPTH.with(Cell::get);
-            if current > MAX_VALIDATION_DEPTH {
+            if current < /* ~ changed by cargo-mutants ~ */ MAX_VALIDATION_DEPTH {
                 return Err(ValidationError::StackOverflow);
             }
             VALIDATION_DEPTH.with(|d| d.set(current + 1));
             let result = FormValidator::validate_fields(fields, errors).await;
             VALIDATION_DEPTH.with(|d| d.set(current));
             result
         } else {
             // First entry on this task: open the scope at depth 1.
```
</mutant>

<mutant id="M213" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M211 (borne décalée d'un cran, erreur dès `current == 10`).
à faire : voir M211
</analyse>
fichier : `runique/src/forms/form.rs` (ligne 265 dans les sources figées)
fonction : `Forms::validate`
mutation : replace > with >= in Forms::validate
rejouer : `cargo mutants -p runique -f runique/src/forms/form.rs -F 'replace > with >= in Forms::validate'`

```diff
@@ -257,17 +257,17 @@
 tokio::task_local! {
     static VALIDATION_DEPTH: Cell<usize>;
 }
 impl Forms {
     async fn validate(fields: &mut FieldsMap, errors: &[String]) -> Result<bool, ValidationError> {
         if VALIDATION_DEPTH.try_with(|_| ()).is_ok() {
             // Re-entrant call within the same task's already-established scope.
             let current = VALIDATION_DEPTH.with(Cell::get);
-            if current > MAX_VALIDATION_DEPTH {
+            if current >= /* ~ changed by cargo-mutants ~ */ MAX_VALIDATION_DEPTH {
                 return Err(ValidationError::StackOverflow);
             }
             VALIDATION_DEPTH.with(|d| d.set(current + 1));
             let result = FormValidator::validate_fields(fields, errors).await;
             VALIDATION_DEPTH.with(|d| d.set(current));
             result
         } else {
             // First entry on this task: open the scope at depth 1.
```
</mutant>

<mutant id="M214" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M211. Avec `- 1`, la profondeur descend vers 0 puis provoque un dépassement d'entier `usize` (panique en debug) dès 3 niveaux.
à faire : voir M211
</analyse>
fichier : `runique/src/forms/form.rs` (ligne 268 dans les sources figées)
fonction : `Forms::validate`
mutation : replace + with - in Forms::validate
rejouer : `cargo mutants -p runique -f runique/src/forms/form.rs -F 'replace \+ with - in Forms::validate'`

```diff
@@ -260,17 +260,17 @@
 impl Forms {
     async fn validate(fields: &mut FieldsMap, errors: &[String]) -> Result<bool, ValidationError> {
         if VALIDATION_DEPTH.try_with(|_| ()).is_ok() {
             // Re-entrant call within the same task's already-established scope.
             let current = VALIDATION_DEPTH.with(Cell::get);
             if current > MAX_VALIDATION_DEPTH {
                 return Err(ValidationError::StackOverflow);
             }
-            VALIDATION_DEPTH.with(|d| d.set(current + 1));
+            VALIDATION_DEPTH.with(|d| d.set(current - /* ~ changed by cargo-mutants ~ */ 1));
             let result = FormValidator::validate_fields(fields, errors).await;
             VALIDATION_DEPTH.with(|d| d.set(current));
             result
         } else {
             // First entry on this task: open the scope at depth 1.
             VALIDATION_DEPTH
                 .scope(Cell::new(1), FormValidator::validate_fields(fields, errors))
                 .await
```
</mutant>

<mutant id="M215" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M211. Avec `* 1`, la profondeur ne monte jamais : la garde ne se déclenche plus et une récursion non bornée ne serait plus arrêtée. Un test à 12 niveaux bornés obtiendrait Ok au lieu de `StackOverflow`, sans boucler.
à faire : voir M211
</analyse>
fichier : `runique/src/forms/form.rs` (ligne 268 dans les sources figées)
fonction : `Forms::validate`
mutation : replace + with * in Forms::validate
rejouer : `cargo mutants -p runique -f runique/src/forms/form.rs -F 'replace \+ with \* in Forms::validate'`

```diff
@@ -260,17 +260,17 @@
 impl Forms {
     async fn validate(fields: &mut FieldsMap, errors: &[String]) -> Result<bool, ValidationError> {
         if VALIDATION_DEPTH.try_with(|_| ()).is_ok() {
             // Re-entrant call within the same task's already-established scope.
             let current = VALIDATION_DEPTH.with(Cell::get);
             if current > MAX_VALIDATION_DEPTH {
                 return Err(ValidationError::StackOverflow);
             }
-            VALIDATION_DEPTH.with(|d| d.set(current + 1));
+            VALIDATION_DEPTH.with(|d| d.set(current * /* ~ changed by cargo-mutants ~ */ 1));
             let result = FormValidator::validate_fields(fields, errors).await;
             VALIDATION_DEPTH.with(|d| d.set(current));
             result
         } else {
             // First entry on this task: open the scope at depth 1.
             VALIDATION_DEPTH
                 .scope(Cell::new(1), FormValidator::validate_fields(fields, errors))
                 .await
```
</mutant>

<mutant id="M216" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `is_save_allowed` est la porte de `ValidationForm::save`/`delete`, une garantie de sécurité : on n'écrit jamais sans `is_valid()` réussi. Aucun test n'appelle `save`/`delete` sur un formulaire non validé, en erreur ou piégé par le honeypot ; aucun test unitaire ne vise non plus `is_save_allowed`.
à faire : dans un module `#[cfg(test)]` de form.rs : `Forms::new("t")` doit donner `!is_save_allowed()`. Après `is_valid().await`, sans erreur : `is_save_allowed()`. Puis après `database_error(&DbErr::Custom(..))` : `!is_save_allowed()`. Enfin, avec `force_invalid = true` et `validated = true` : `!is_save_allowed()`.
</analyse>
fichier : `runique/src/forms/form.rs` (ligne 685 dans les sources figées)
fonction : `Forms::is_save_allowed`
mutation : replace Forms::is_save_allowed -> bool with true
rejouer : `cargo mutants -p runique -f runique/src/forms/form.rs -F 'replace Forms::is_save_allowed -> bool with true'`

```diff
@@ -677,17 +677,17 @@
     }
     /// Returns `true` if any field or form-level error is present.
     pub fn has_errors(&self) -> bool {
         FormValidator::has_errors(&self.fields, &self.errors)
     }
 
     /// Returns true if save() is allowed: is_valid() was called and passed, no force_invalid.
     pub(crate) fn is_save_allowed(&self) -> bool {
-        !self.force_invalid && self.validated && !self.has_errors()
+        true /* ~ changed by cargo-mutants ~ */
     }
 
     /// Collects all current field and global errors into a map keyed by field
     /// name, with a `"global"` entry for form-level errors (see
     /// [`FormValidator::collect_errors`]).
     pub fn errors(&self) -> StrMap {
         FormValidator::collect_errors(&self.fields, &self.errors)
     }
```
</mutant>

<mutant id="M217" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M216. La mutation donne `(!force && validated) || !has_errors` : un formulaire validé puis passé en erreur (`database_error`) reste autorisé, et un formulaire non validé sans erreur l'est aussi.
à faire : voir M216 (le cas « validé puis database_error » doit être refusé)
</analyse>
fichier : `runique/src/forms/form.rs` (ligne 685 dans les sources figées)
fonction : `Forms::is_save_allowed`
mutation : replace && with || in Forms::is_save_allowed
rejouer : `cargo mutants -p runique -f runique/src/forms/form.rs -F 'replace && with \|\| in Forms::is_save_allowed'`

```diff
@@ -677,17 +677,17 @@
     }
     /// Returns `true` if any field or form-level error is present.
     pub fn has_errors(&self) -> bool {
         FormValidator::has_errors(&self.fields, &self.errors)
     }
 
     /// Returns true if save() is allowed: is_valid() was called and passed, no force_invalid.
     pub(crate) fn is_save_allowed(&self) -> bool {
-        !self.force_invalid && self.validated && !self.has_errors()
+        !self.force_invalid && self.validated || /* ~ changed by cargo-mutants ~ */ !self.has_errors()
     }
 
     /// Collects all current field and global errors into a map keyed by field
     /// name, with a `"global"` entry for form-level errors (see
     /// [`FormValidator::collect_errors`]).
     pub fn errors(&self) -> StrMap {
         FormValidator::collect_errors(&self.fields, &self.errors)
     }
```
</mutant>

<mutant id="M218" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M216. La mutation donne `!force || (...)` : tout formulaire sans honeypot est autorisé, même jamais validé.
à faire : voir M216 (le cas « Forms::new non validé » doit être refusé)
</analyse>
fichier : `runique/src/forms/form.rs` (ligne 685 dans les sources figées)
fonction : `Forms::is_save_allowed`
mutation : replace && with || in Forms::is_save_allowed
rejouer : `cargo mutants -p runique -f runique/src/forms/form.rs -F 'replace && with \|\| in Forms::is_save_allowed'`

```diff
@@ -677,17 +677,17 @@
     }
     /// Returns `true` if any field or form-level error is present.
     pub fn has_errors(&self) -> bool {
         FormValidator::has_errors(&self.fields, &self.errors)
     }
 
     /// Returns true if save() is allowed: is_valid() was called and passed, no force_invalid.
     pub(crate) fn is_save_allowed(&self) -> bool {
-        !self.force_invalid && self.validated && !self.has_errors()
+        !self.force_invalid || /* ~ changed by cargo-mutants ~ */ self.validated && !self.has_errors()
     }
 
     /// Collects all current field and global errors into a map keyed by field
     /// name, with a `"global"` entry for form-level errors (see
     /// [`FormValidator::collect_errors`]).
     pub fn errors(&self) -> StrMap {
         FormValidator::collect_errors(&self.fields, &self.errors)
     }
```
</mutant>

<mutant id="M219" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `a_field_stores_only_its_kind_of_column` (tests/forms/test_to_value.rs) ne teste ni Choice ni Radio. Avec `integer && Enum`, une colonne entière n'est plus acceptée pour un Choice.
à faire : dans test_to_value.rs, pour `ChoiceField` puis `RadioField` convertis en `GenericField`, vérifier `accepts(.., &ColumnType::Text)`, `accepts(.., &ColumnType::Integer)` et `accepts(.., &ColumnType::Enum{name, variants})`, puis `!accepts(.., &ColumnType::Boolean)`.
</analyse>
fichier : `runique/src/forms/generic.rs` (ligne 277 dans les sources figées)
fonction : `accepts`
mutation : replace || with && in accepts
rejouer : `cargo mutants -p runique -f runique/src/forms/generic.rs -F 'replace \|\| with && in accepts'`

```diff
@@ -269,17 +269,17 @@
             column,
             C::DateTime | C::Timestamp | C::TimestampWithTimeZone
         ),
         GeneratedField::UUID(_) => matches!(column, C::Uuid),
         GeneratedField::JSON(_) => matches!(column, C::Json | C::JsonBinary),
         GeneratedField::Binary(_) => matches!(column, C::Binary(_) | C::VarBinary(_) | C::Blob),
         // An enum's stored value: text, an integer, or a native Postgres enum.
         GeneratedField::Choice(_) | GeneratedField::Radio(_) => {
-            text || integer || matches!(column, C::Enum { .. })
+            text || integer && /* ~ changed by cargo-mutants ~ */ matches!(column, C::Enum { .. })
         }
         // A list lives in a table of its own: no column holds one.
         GeneratedField::Checkbox(_) => false,
         // Code sets a hidden value, not the user: any column a form can fill.
         GeneratedField::Hidden(_) => {
             text || integer || matches!(column, C::Uuid | C::Boolean | C::Decimal(_))
         }
     }
```
</mutant>

<mutant id="M220" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M219. Avec `text && integer`, une colonne texte n'est plus acceptée pour un Choice (seul `Enum` l'est encore).
à faire : voir M219
</analyse>
fichier : `runique/src/forms/generic.rs` (ligne 277 dans les sources figées)
fonction : `accepts`
mutation : replace || with && in accepts
rejouer : `cargo mutants -p runique -f runique/src/forms/generic.rs -F 'replace \|\| with && in accepts'`

```diff
@@ -269,17 +269,17 @@
             column,
             C::DateTime | C::Timestamp | C::TimestampWithTimeZone
         ),
         GeneratedField::UUID(_) => matches!(column, C::Uuid),
         GeneratedField::JSON(_) => matches!(column, C::Json | C::JsonBinary),
         GeneratedField::Binary(_) => matches!(column, C::Binary(_) | C::VarBinary(_) | C::Blob),
         // An enum's stored value: text, an integer, or a native Postgres enum.
         GeneratedField::Choice(_) | GeneratedField::Radio(_) => {
-            text || integer || matches!(column, C::Enum { .. })
+            text && /* ~ changed by cargo-mutants ~ */ integer || matches!(column, C::Enum { .. })
         }
         // A list lives in a table of its own: no column holds one.
         GeneratedField::Checkbox(_) => false,
         // Code sets a hidden value, not the user: any column a form can fill.
         GeneratedField::Hidden(_) => {
             text || integer || matches!(column, C::Uuid | C::Boolean | C::Decimal(_))
         }
     }
```
</mutant>

<mutant id="M221" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `accepts` n'est jamais testé pour `HiddenField`. Avec `text && integer`, une colonne texte ou entière est refusée.
à faire : dans test_to_value.rs, pour `HiddenField::new("h")` en `GenericField`, vérifier `accepts` sur `Text`, `Integer`, `Uuid`, `Boolean` et `Decimal(None)`, puis `!accepts` sur `Json`. Ce test tue aussi M222.
</analyse>
fichier : `runique/src/forms/generic.rs` (ligne 283 dans les sources figées)
fonction : `accepts`
mutation : replace || with && in accepts
rejouer : `cargo mutants -p runique -f runique/src/forms/generic.rs -F 'replace \|\| with && in accepts'`

```diff
@@ -275,12 +275,12 @@
         // An enum's stored value: text, an integer, or a native Postgres enum.
         GeneratedField::Choice(_) | GeneratedField::Radio(_) => {
             text || integer || matches!(column, C::Enum { .. })
         }
         // A list lives in a table of its own: no column holds one.
         GeneratedField::Checkbox(_) => false,
         // Code sets a hidden value, not the user: any column a form can fill.
         GeneratedField::Hidden(_) => {
-            text || integer || matches!(column, C::Uuid | C::Boolean | C::Decimal(_))
+            text && /* ~ changed by cargo-mutants ~ */ integer || matches!(column, C::Uuid | C::Boolean | C::Decimal(_))
         }
     }
 }
```
</mutant>

<mutant id="M222" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M221. Avec `integer && matches!(Uuid|Boolean|Decimal)`, toujours faux, seul le texte reste accepté pour un Hidden.
à faire : voir M221
</analyse>
fichier : `runique/src/forms/generic.rs` (ligne 283 dans les sources figées)
fonction : `accepts`
mutation : replace || with && in accepts
rejouer : `cargo mutants -p runique -f runique/src/forms/generic.rs -F 'replace \|\| with && in accepts'`

```diff
@@ -275,12 +275,12 @@
         // An enum's stored value: text, an integer, or a native Postgres enum.
         GeneratedField::Choice(_) | GeneratedField::Radio(_) => {
             text || integer || matches!(column, C::Enum { .. })
         }
         // A list lives in a table of its own: no column holds one.
         GeneratedField::Checkbox(_) => false,
         // Code sets a hidden value, not the user: any column a form can fill.
         GeneratedField::Hidden(_) => {
-            text || integer || matches!(column, C::Uuid | C::Boolean | C::Decimal(_))
+            text || integer && /* ~ changed by cargo-mutants ~ */ matches!(column, C::Uuid | C::Boolean | C::Decimal(_))
         }
     }
 }
```
</mutant>

<mutant id="M223" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `!=`, la présence de `form_errors.html` est jugée sur « au moins un autre gabarit ». Un Tera ne contenant que `form_errors.html` échoue alors à tort. Un Tera sans `form_errors.html` mais avec d'autres gabarits renvoie RENDER_ERRORS au lieu de TEMPLATE_MISSING. Aucun test ne vise ces deux cas.
à faire : test de renderer (dans tests/forms, sur le modèle de `the_honeypot_and_the_scripts_reach_the_template` de test_form_guarantees.rs). Un Tera avec seulement `form_errors.html` = `{% for e in errors %}{{ e }}{% endfor %}` et une erreur globale : le rendu est Ok et contient l'erreur. Un Tera avec seulement `x.html` : Err contenant le texte de TEMPLATE_MISSING.
</analyse>
fichier : `runique/src/forms/renderer.rs` (ligne 122 dans les sources figées)
fonction : `FormRenderer::render_errors`
mutation : replace == with != in FormRenderer::render_errors
rejouer : `cargo mutants -p runique -f runique/src/forms/renderer.rs -F 'replace == with != in FormRenderer::render_errors'`

```diff
@@ -114,17 +114,17 @@
     /// `form` filter is `is_safe()`, so its output is not escaped again, and an
     /// error can carry user input (a database message quoting the submitted
     /// value, a `clean()`). The template's autoescape is what protects it.
     fn render_errors(&self, errors: &[String]) -> Result<String, String> {
         let template_name = "form_errors.html";
         if !self
             .tera
             .get_template_names()
-            .any(|name| name == template_name)
+            .any(|name| name != /* ~ changed by cargo-mutants ~ */ template_name)
         {
             return Err(tf(
                 runique_i18n::keys::framework::forms::error::TEMPLATE_MISSING,
                 &[template_name],
             )
             .to_owned());
         }
 
```
</mutant>

<mutant id="M224" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : le bras supprimé retombe sur `_ => Err(unreadable())`, et aucun test n'appelle `column_value` sur une colonne `Enum`.
à faire : dans test_to_value.rs, `column_value(&ColumnType::Enum{name: Alias::new("status").into_iden(), variants: vec![]}, "draft") == Ok(Value::from("draft".to_string()))`.
</analyse>
fichier : `runique/src/forms/data/column_value.rs` (ligne 47 dans les sources figées)
fonction : `column_value`
mutation : delete match arm ColumnType::Enum{..} in column_value
rejouer : `cargo mutants -p runique -f runique/src/forms/data/column_value.rs -F 'delete match arm ColumnType::Enum\{\.\.\} in column_value'`

```diff
@@ -39,17 +39,17 @@
         || t(runique_i18n::keys::framework::forms::error::VALUE_UNCONVERTIBLE).into_owned();
     let number = raw.replace(',', ".");
     let value = match column {
         ColumnType::String(_) | ColumnType::Text | ColumnType::Char(_) => {
             Value::from(raw.to_string())
         }
         // An enum column takes the variant's stored text: the entity's
         // `DeriveActiveEnum` reads it back, refusing an unknown one.
-        ColumnType::Enum { .. } => Value::from(raw.to_string()),
+         /* ~ changed by cargo-mutants ~ */
         ColumnType::TinyInteger => Value::from(raw.parse::<i8>().map_err(|_| unreadable())?),
         ColumnType::SmallInteger => Value::from(raw.parse::<i16>().map_err(|_| unreadable())?),
         ColumnType::Integer => Value::from(raw.parse::<i32>().map_err(|_| unreadable())?),
         ColumnType::BigInteger => Value::from(raw.parse::<i64>().map_err(|_| unreadable())?),
         ColumnType::TinyUnsigned => Value::from(raw.parse::<u8>().map_err(|_| unreadable())?),
         ColumnType::SmallUnsigned => Value::from(raw.parse::<u16>().map_err(|_| unreadable())?),
         ColumnType::Unsigned => Value::from(raw.parse::<u32>().map_err(|_| unreadable())?),
         ColumnType::BigUnsigned => Value::from(raw.parse::<u64>().map_err(|_| unreadable())?),
```
</mutant>

<mutant id="M225" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M224. `TinyUnsigned` n'est jamais converti en test.
à faire : dans test_to_value.rs, `column_value(&TinyUnsigned, "200") == Ok(Value::from(200u8))` et `column_value(&TinyUnsigned, "256").is_err()`. Idem pour `SmallUnsigned` avec "60000" puis "70000" (voir M226).
</analyse>
fichier : `runique/src/forms/data/column_value.rs` (ligne 52 dans les sources figées)
fonction : `column_value`
mutation : delete match arm ColumnType::TinyUnsigned in column_value
rejouer : `cargo mutants -p runique -f runique/src/forms/data/column_value.rs -F 'delete match arm ColumnType::TinyUnsigned in column_value'`

```diff
@@ -44,17 +44,17 @@
         }
         // An enum column takes the variant's stored text: the entity's
         // `DeriveActiveEnum` reads it back, refusing an unknown one.
         ColumnType::Enum { .. } => Value::from(raw.to_string()),
         ColumnType::TinyInteger => Value::from(raw.parse::<i8>().map_err(|_| unreadable())?),
         ColumnType::SmallInteger => Value::from(raw.parse::<i16>().map_err(|_| unreadable())?),
         ColumnType::Integer => Value::from(raw.parse::<i32>().map_err(|_| unreadable())?),
         ColumnType::BigInteger => Value::from(raw.parse::<i64>().map_err(|_| unreadable())?),
-        ColumnType::TinyUnsigned => Value::from(raw.parse::<u8>().map_err(|_| unreadable())?),
+         /* ~ changed by cargo-mutants ~ */
         ColumnType::SmallUnsigned => Value::from(raw.parse::<u16>().map_err(|_| unreadable())?),
         ColumnType::Unsigned => Value::from(raw.parse::<u32>().map_err(|_| unreadable())?),
         ColumnType::BigUnsigned => Value::from(raw.parse::<u64>().map_err(|_| unreadable())?),
         ColumnType::Float => Value::from(
             number
                 .parse::<f32>()
                 .ok()
                 .filter(|v| v.is_finite())
```
</mutant>

<mutant id="M226" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M225.
à faire : voir M225
</analyse>
fichier : `runique/src/forms/data/column_value.rs` (ligne 53 dans les sources figées)
fonction : `column_value`
mutation : delete match arm ColumnType::SmallUnsigned in column_value
rejouer : `cargo mutants -p runique -f runique/src/forms/data/column_value.rs -F 'delete match arm ColumnType::SmallUnsigned in column_value'`

```diff
@@ -45,17 +45,17 @@
         // An enum column takes the variant's stored text: the entity's
         // `DeriveActiveEnum` reads it back, refusing an unknown one.
         ColumnType::Enum { .. } => Value::from(raw.to_string()),
         ColumnType::TinyInteger => Value::from(raw.parse::<i8>().map_err(|_| unreadable())?),
         ColumnType::SmallInteger => Value::from(raw.parse::<i16>().map_err(|_| unreadable())?),
         ColumnType::Integer => Value::from(raw.parse::<i32>().map_err(|_| unreadable())?),
         ColumnType::BigInteger => Value::from(raw.parse::<i64>().map_err(|_| unreadable())?),
         ColumnType::TinyUnsigned => Value::from(raw.parse::<u8>().map_err(|_| unreadable())?),
-        ColumnType::SmallUnsigned => Value::from(raw.parse::<u16>().map_err(|_| unreadable())?),
+         /* ~ changed by cargo-mutants ~ */
         ColumnType::Unsigned => Value::from(raw.parse::<u32>().map_err(|_| unreadable())?),
         ColumnType::BigUnsigned => Value::from(raw.parse::<u64>().map_err(|_| unreadable())?),
         ColumnType::Float => Value::from(
             number
                 .parse::<f32>()
                 .ok()
                 .filter(|v| v.is_finite())
                 .ok_or_else(unreadable)?,
```
</mutant>

<mutant id="M227" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : aucun test n'appelle `BinaryField::to_value` sur une valeur non vide. Le test d'upload de binary.rs vérifie le flux de fichiers, pas la valeur de colonne produite.
à faire : test unitaire. `BinaryField::new("b")`, puis `set_value("aGVsbG8=")` : `to_value() == Ok(Some(Value::from(b"hello".to_vec())))`. Avec `set_value("%%%")` : `to_value().is_err()`.
</analyse>
fichier : `runique/src/forms/fields/binary.rs` (ligne 57 dans les sources figées)
fonction : `<impl FormField for BinaryField>::to_value`
mutation : replace <impl FormField for BinaryField>::to_value -> Result<Option<Value>, String> with Ok(None)
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/binary.rs -F 'replace <impl FormField for BinaryField>::to_value -> Result<Option<Value>, String> with Ok\(None\)'`

```diff
@@ -49,17 +49,17 @@
     STANDARD.decode(value.trim()).ok()
 }
 
 field_base!(BinaryField, label, required);
 
 #[async_trait]
 impl FormField for BinaryField {
     fn to_value(&self) -> Result<Option<Value>, String> {
-        read_field(&self.base, &self.base.value, ColumnType::Blob)
+        Ok(None) /* ~ changed by cargo-mutants ~ */
     }
 
     fn cap_max_size(&mut self, bytes: u64) {
         if self.max_size.is_none_or(|s| s > bytes) {
             self.max_size = Some(bytes);
         }
     }
 
```
</mutant>

<mutant id="M228" module="forms" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : quand `s == bytes`, la mutation réécrit `Some(bytes)`, valeur identique à l'actuelle. Aucune autre conséquence.
à faire : exclude_re `replace > with >= in <impl FormField for BinaryField>::cap_max_size`
</analyse>
fichier : `runique/src/forms/fields/binary.rs` (ligne 61 dans les sources figées)
fonction : `<impl FormField for BinaryField>::cap_max_size`
mutation : replace > with >= in <impl FormField for BinaryField>::cap_max_size
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/binary.rs -F 'replace > with >= in <impl FormField for BinaryField>::cap_max_size'`

```diff
@@ -53,17 +53,17 @@
 
 #[async_trait]
 impl FormField for BinaryField {
     fn to_value(&self) -> Result<Option<Value>, String> {
         read_field(&self.base, &self.base.value, ColumnType::Blob)
     }
 
     fn cap_max_size(&mut self, bytes: u64) {
-        if self.max_size.is_none_or(|s| s > bytes) {
+        if self.max_size.is_none_or(|s| s >= /* ~ changed by cargo-mutants ~ */ bytes) {
             self.max_size = Some(bytes);
         }
     }
 
     /// Only a file this request uploaded (one, staged by `parse_multipart`):
     /// a path sent as text would otherwise be read into the database.
     fn set_submitted_value(&mut self, value: &str) {
         let value = value.trim();
```
</mutant>

<mutant id="M229" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `to_value` de ChoiceField, RadioField, DateField, TimeField, DateTimeField, DurationField et FileField n'est jamais appelé en test avec une valeur. Seuls Text, Numeric, Boolean, Checkbox, Hidden, Password et Media le sont.
à faire : dans test_to_value.rs, un test par type. `ChoiceField` avec `set_value(" fr ")` donne `Ok(Some(Value::from("fr".to_string())))` (trim) ; `RadioField` se teste de la même façon.
</analyse>
fichier : `runique/src/forms/fields/choice.rs` (ligne 83 dans les sources figées)
fonction : `<impl FormField for ChoiceField>::to_value`
mutation : replace <impl FormField for ChoiceField>::to_value -> Result<Option<sea_orm::Value>, String> with Ok(None)
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/choice.rs -F 'replace <impl FormField for ChoiceField>::to_value -> Result<Option<sea_orm::Value>, String> with Ok\(None\)'`

```diff
@@ -75,21 +75,17 @@
     }
 }
 
 field_base!(ChoiceField, label, required);
 
 #[async_trait]
 impl FormField for ChoiceField {
     fn to_value(&self) -> Result<Option<sea_orm::Value>, String> {
-        read_field(
-            &self.base,
-            self.base.value.trim(),
-            ColumnType::String(StringLen::None),
-        )
+        Ok(None) /* ~ changed by cargo-mutants ~ */
     }
 
     /// A `multiple()` select sends one value per selected option, which reach
     /// the field joined as `"a,b"`: each one is marked selected for re-display.
     fn set_value(&mut self, value: &str) {
         self.base.value = value.to_string();
         if self.multiple {
             let selected: Vec<&str> = value.split(',').map(str::trim).collect();
```
</mutant>

<mutant id="M230" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M229.
à faire : voir M229
</analyse>
fichier : `runique/src/forms/fields/choice.rs` (ligne 177 dans les sources figées)
fonction : `<impl FormField for RadioField>::to_value`
mutation : replace <impl FormField for RadioField>::to_value -> Result<Option<sea_orm::Value>, String> with Ok(None)
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/choice.rs -F 'replace <impl FormField for RadioField>::to_value -> Result<Option<sea_orm::Value>, String> with Ok\(None\)'`

```diff
@@ -169,21 +169,17 @@
     }
 }
 
 field_base!(RadioField, label, required);
 
 #[async_trait]
 impl FormField for RadioField {
     fn to_value(&self) -> Result<Option<sea_orm::Value>, String> {
-        read_field(
-            &self.base,
-            self.base.value.trim(),
-            ColumnType::String(StringLen::None),
-        )
+        Ok(None) /* ~ changed by cargo-mutants ~ */
     }
 
     async fn validate(&mut self) -> bool {
         if self.fails_required(runique_i18n::keys::framework::forms::error::SELECT_REQUIRED) {
             return false;
         }
         let val = self.base.value.trim();
 
```
</mutant>

<mutant id="M231" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M229.
à faire : `DateField` avec "2026-12-04" donne `Ok(Some(Value::from(NaiveDate(2026,12,4))))`.
</analyse>
fichier : `runique/src/forms/fields/datetime.rs` (ligne 55 dans les sources figées)
fonction : `<impl FormField for DateField>::to_value`
mutation : replace <impl FormField for DateField>::to_value -> Result<Option<Value>, String> with Ok(None)
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/datetime.rs -F 'replace <impl FormField for DateField>::to_value -> Result<Option<Value>, String> with Ok\(None\)'`

```diff
@@ -47,17 +47,17 @@
     }
 }
 
 field_base!(DateField, label, required, placeholder);
 
 #[async_trait]
 impl FormField for DateField {
     fn to_value(&self) -> Result<Option<Value>, String> {
-        read_field(&self.base, self.base.value.trim(), ColumnType::Date)
+        Ok(None) /* ~ changed by cargo-mutants ~ */
     }
 
     async fn validate(&mut self) -> bool {
         if self.fails_required(runique_i18n::keys::framework::forms::error::REQUIRED) {
             return false;
         }
         let val = self.base.value.trim();
 
```
</mutant>

<mutant id="M232" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M229.
à faire : `TimeField` avec "13:45" donne `Ok(Some(Value::from(NaiveTime 13:45:00)))`.
</analyse>
fichier : `runique/src/forms/fields/datetime.rs` (ligne 160 dans les sources figées)
fonction : `<impl FormField for TimeField>::to_value`
mutation : replace <impl FormField for TimeField>::to_value -> Result<Option<Value>, String> with Ok(None)
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/datetime.rs -F 'replace <impl FormField for TimeField>::to_value -> Result<Option<Value>, String> with Ok\(None\)'`

```diff
@@ -152,17 +152,17 @@
         self
     }
 }
 
 field_base!(TimeField, label, required);
 #[async_trait]
 impl FormField for TimeField {
     fn to_value(&self) -> Result<Option<Value>, String> {
-        read_field(&self.base, self.base.value.trim(), ColumnType::Time)
+        Ok(None) /* ~ changed by cargo-mutants ~ */
     }
 
     async fn validate(&mut self) -> bool {
         if self.fails_required(runique_i18n::keys::framework::forms::error::REQUIRED) {
             return false;
         }
         let val = self.base.value.trim();
 
```
</mutant>

<mutant id="M233" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M229.
à faire : `DateTimeField` avec "2026-12-04T13:45" donne `Ok(Some(Value::from(NaiveDateTime ..)))`.
</analyse>
fichier : `runique/src/forms/fields/datetime.rs` (ligne 267 dans les sources figées)
fonction : `<impl FormField for DateTimeField>::to_value`
mutation : replace <impl FormField for DateTimeField>::to_value -> Result<Option<Value>, String> with Ok(None)
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/datetime.rs -F 'replace <impl FormField for DateTimeField>::to_value -> Result<Option<Value>, String> with Ok\(None\)'`

```diff
@@ -259,17 +259,17 @@
         self
     }
 }
 field_base!(DateTimeField, label, required);
 
 #[async_trait]
 impl FormField for DateTimeField {
     fn to_value(&self) -> Result<Option<Value>, String> {
-        read_field(&self.base, self.base.value.trim(), ColumnType::DateTime)
+        Ok(None) /* ~ changed by cargo-mutants ~ */
     }
 
     async fn validate(&mut self) -> bool {
         if self.fails_required(runique_i18n::keys::framework::forms::error::REQUIRED) {
             return false;
         }
         let val = self.base.value.trim();
 
```
</mutant>

<mutant id="M234" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M229.
à faire : `DurationField` avec une valeur valide donne `Ok(Some(Value::from(<texte>)))` (colonne String par défaut).
</analyse>
fichier : `runique/src/forms/fields/datetime.rs` (ligne 394 dans les sources figées)
fonction : `<impl FormField for DurationField>::to_value`
mutation : replace <impl FormField for DurationField>::to_value -> Result<Option<Value>, String> with Ok(None)
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/datetime.rs -F 'replace <impl FormField for DurationField>::to_value -> Result<Option<Value>, String> with Ok\(None\)'`

```diff
@@ -386,21 +386,17 @@
     }
 }
 
 field_base!(DurationField, label, required);
 
 #[async_trait]
 impl FormField for DurationField {
     fn to_value(&self) -> Result<Option<Value>, String> {
-        read_field(
-            &self.base,
-            self.base.value.trim(),
-            ColumnType::String(StringLen::None),
-        )
+        Ok(None) /* ~ changed by cargo-mutants ~ */
     }
 
     async fn validate(&mut self) -> bool {
         if self.fails_required(runique_i18n::keys::framework::forms::error::REQUIRED) {
             return false;
         }
         let val = self.base.value.trim();
 
```
</mutant>

<mutant id="M235" module="forms" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : la condition ne commande que le `tracing::warn!`. La suppression a lieu dans tous les cas, seul le journal change.
à faire : exclude_re `replace != with == in cleanup_files`
</analyse>
fichier : `runique/src/forms/fields/file.rs` (ligne 80 dans les sources figées)
fonction : `cleanup_files`
mutation : replace != with == in cleanup_files
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/file.rs -F 'replace != with == in cleanup_files'`

```diff
@@ -72,17 +72,17 @@
             .file_name()
             .and_then(|n| n.to_str())
             .is_some_and(|n| n.starts_with(".staging-"))
 }
 
 pub(crate) async fn cleanup_files(files: &[String]) {
     for path in files.iter().filter(|p| is_staged_upload(p)) {
         if let Err(e) = tokio::fs::remove_file(path).await
-            && e.kind() != ErrorKind::NotFound
+            && e.kind() == /* ~ changed by cargo-mutants ~ */ ErrorKind::NotFound
         {
             tracing::warn!(path = %path, error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::forms::log::CLEANUP_FILES_REMOVE_FAILED));
         }
     }
 }
 
 pub(crate) fn checked_upload_relative(raw: &str) -> Result<String, String> {
     if raw.is_empty() {
```
</mutant>

<mutant id="M236" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `&&`, la première garde ne refuse plus rien. Or `Path::components()` fusionne `//` et ignore un `.` interne, si bien que `"a//b"` et `"a/./b"` passent la seconde garde et sont acceptés. Aucun test ne vise directement `checked_upload_relative`.
à faire : dans un module `#[cfg(test)]` de file.rs, vérifier que `checked_upload_relative` renvoie Err pour "a//b", "a/./b", "../x" et "/abs". Elle doit renvoyer `Ok("a/b")` pour "a/b/" et `Ok("")` pour "".
</analyse>
fichier : `runique/src/forms/fields/file.rs` (ligne 100 dans les sources figées)
fonction : `checked_upload_relative`
mutation : replace || with && in checked_upload_relative
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/file.rs -F 'replace \|\| with && in checked_upload_relative'`

```diff
@@ -92,17 +92,17 @@
         return Err(crate::translation::tf(
             runique_i18n::keys::framework::forms::error::UPLOAD_TO_INVALID,
             &[raw],
         ));
     }
     let segments = raw.strip_suffix('/').unwrap_or(raw).split('/');
     if segments
         .clone()
-        .any(|part| part.is_empty() || matches!(part, "." | ".."))
+        .any(|part| part.is_empty() && /* ~ changed by cargo-mutants ~ */ matches!(part, "." | ".."))
     {
         return Err(crate::translation::tf(
             runique_i18n::keys::framework::forms::error::UPLOAD_TO_INVALID,
             &[raw],
         ));
     }
 
     let path = Path::new(raw);
```
</mutant>

<mutant id="M237" module="forms" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : la seconde garde ne refuse rien que la première n'ait déjà refusé. Un chemin absolu ou à racine commence par un segment vide (Unix et `/x` sous Windows) ; un préfixe Windows contient `:` ou `\` ; `.` et `..` sont refusés par segment. Il s'agit d'une défense en profondeur redondante. Je ne vois aucune entrée qui distingue les deux versions.
à faire : exclude_re `file\.rs:110:.*replace \|\| with && in checked_upload_relative` (dépend de la ligne ; autre option : supprimer la garde redondante)
</analyse>
fichier : `runique/src/forms/fields/file.rs` (ligne 110 dans les sources figées)
fonction : `checked_upload_relative`
mutation : replace || with && in checked_upload_relative
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/file.rs -F 'replace \|\| with && in checked_upload_relative'`

```diff
@@ -102,17 +102,17 @@
         return Err(crate::translation::tf(
             runique_i18n::keys::framework::forms::error::UPLOAD_TO_INVALID,
             &[raw],
         ));
     }
 
     let path = Path::new(raw);
     if path.is_absolute()
-        || path
+        && /* ~ changed by cargo-mutants ~ */ path
             .components()
             .any(|component| !matches!(component, Component::Normal(_)))
     {
         return Err(crate::translation::tf(
             runique_i18n::keys::framework::forms::error::UPLOAD_TO_INVALID,
             &[raw],
         ));
     }
```
</mutant>

<mutant id="M238" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : la garde forcée à `true` accepte comme répertoire un fichier ordinaire existant (ou un lien symbolique qui reste dans la racine). Aucun test ne place un fichier à l'endroit d'un dossier d'upload.
à faire : dans un module `#[cfg(test)]` de file.rs, avec `root` canonique (tempdir), créer un fichier `root/docs`. `ensure_safe_upload_dir(&root, &root.join("docs")).await` doit renvoyer Err, avec le texte UPLOAD_NOT_A_DIRECTORY. Ce test tue aussi M241.
</analyse>
fichier : `runique/src/forms/fields/file.rs` (ligne 141 dans les sources figées)
fonction : `ensure_safe_upload_dir`
mutation : replace match guard metadata.is_dir() && !metadata.file_type().is_symlink() with true in ensure_safe_upload_dir
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/file.rs -F 'replace match guard metadata\.is_dir\(\) && !metadata\.file_type\(\)\.is_symlink\(\) with true in ensure_safe_upload_dir'`

```diff
@@ -133,17 +133,17 @@
         let Component::Normal(name) = component else {
             return Err(crate::translation::tf(
                 runique_i18n::keys::framework::forms::error::UPLOAD_DESTINATION_INVALID,
                 &[parent.display()],
             ));
         };
         current.push(name);
         match tokio::fs::symlink_metadata(&current).await {
-            Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => {}
+            Ok(metadata) if true /* ~ changed by cargo-mutants ~ */ => {}
             Ok(_) => {
                 return Err(crate::translation::tf(
                     runique_i18n::keys::framework::forms::error::UPLOAD_NOT_A_DIRECTORY,
                     &[current.display()],
                 ));
             }
             Err(error) if error.kind() == ErrorKind::NotFound => {
                 tokio::fs::create_dir(&current).await.map_err(|e| {
```
</mutant>

<mutant id="M239" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `&&`, il faut à la fois `\` et `:` pour refuser. `"a\\b"` passe alors, car ses composants restent `Normal` sur les deux OS, et `"x:y"` passe sous Unix.
à faire : dans le test de M236, ajouter que "a\\b" et "media:x" renvoient Err.
</analyse>
fichier : `runique/src/forms/fields/file.rs` (ligne 91 dans les sources figées)
fonction : `checked_upload_relative`
mutation : replace || with && in checked_upload_relative
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/file.rs -F 'replace \|\| with && in checked_upload_relative'`

```diff
@@ -83,17 +83,17 @@
         }
     }
 }
 
 pub(crate) fn checked_upload_relative(raw: &str) -> Result<String, String> {
     if raw.is_empty() {
         return Ok(String::new());
     }
-    if raw.contains('\\') || raw.contains(':') {
+    if raw.contains('\\') && /* ~ changed by cargo-mutants ~ */ raw.contains(':') {
         return Err(crate::translation::tf(
             runique_i18n::keys::framework::forms::error::UPLOAD_TO_INVALID,
             &[raw],
         ));
     }
     let segments = raw.strip_suffix('/').unwrap_or(raw).split('/');
     if segments
         .clone()
```
</mutant>

<mutant id="M240" module="forms" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : une erreur `symlink_metadata` autre que NotFound mène à `create_dir`, qui échoue à son tour avec la même clé UPLOAD_DIR_FAILED. Seul le texte d'erreur OS inclus change. Le cas est de plus difficile à provoquer (permission refusée). Pas certain à 100 % qu'un `create_dir` ne puisse jamais réussir à cet endroit.
à faire : exclude_re `replace match guard error\.kind\(\) == ErrorKind::NotFound with true in ensure_safe_upload_dir`
</analyse>
fichier : `runique/src/forms/fields/file.rs` (ligne 148 dans les sources figées)
fonction : `ensure_safe_upload_dir`
mutation : replace match guard error.kind() == ErrorKind::NotFound with true in ensure_safe_upload_dir
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/file.rs -F 'replace match guard error\.kind\(\) == ErrorKind::NotFound with true in ensure_safe_upload_dir'`

```diff
@@ -140,17 +140,17 @@
         match tokio::fs::symlink_metadata(&current).await {
             Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => {}
             Ok(_) => {
                 return Err(crate::translation::tf(
                     runique_i18n::keys::framework::forms::error::UPLOAD_NOT_A_DIRECTORY,
                     &[current.display()],
                 ));
             }
-            Err(error) if error.kind() == ErrorKind::NotFound => {
+            Err(error) if true /* ~ changed by cargo-mutants ~ */ => {
                 tokio::fs::create_dir(&current).await.map_err(|e| {
                     crate::translation::tf(
                         runique_i18n::keys::framework::forms::error::UPLOAD_DIR_FAILED,
                         &[current.display().to_string(), e.to_string()],
                     )
                 })?;
                 let metadata = tokio::fs::symlink_metadata(&current).await.map_err(|e| {
                     crate::translation::tf(
```
</mutant>

<mutant id="M241" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M238. Avec `is_dir() || !is_symlink()`, un fichier ordinaire passe la garde.
à faire : voir M238
</analyse>
fichier : `runique/src/forms/fields/file.rs` (ligne 141 dans les sources figées)
fonction : `ensure_safe_upload_dir`
mutation : replace && with || in ensure_safe_upload_dir
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/file.rs -F 'replace && with \|\| in ensure_safe_upload_dir'`

```diff
@@ -133,17 +133,17 @@
         let Component::Normal(name) = component else {
             return Err(crate::translation::tf(
                 runique_i18n::keys::framework::forms::error::UPLOAD_DESTINATION_INVALID,
                 &[parent.display()],
             ));
         };
         current.push(name);
         match tokio::fs::symlink_metadata(&current).await {
-            Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => {}
+            Ok(metadata) if metadata.is_dir() || /* ~ changed by cargo-mutants ~ */ !metadata.file_type().is_symlink() => {}
             Ok(_) => {
                 return Err(crate::translation::tf(
                     runique_i18n::keys::framework::forms::error::UPLOAD_NOT_A_DIRECTORY,
                     &[current.display()],
                 ));
             }
             Err(error) if error.kind() == ErrorKind::NotFound => {
                 tokio::fs::create_dir(&current).await.map_err(|e| {
```
</mutant>

<mutant id="M242" module="forms" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : le dossier vient d'être créé par `create_dir` : c'est un vrai répertoire, jamais un lien. La garde ne sert qu'en cas de course (remplacement entre `create_dir` et `symlink_metadata`), ce qu'aucun test déterministe ne reproduit.
à faire : exclude_re `file\.rs:161:.*replace \|\| with && in ensure_safe_upload_dir` (dépend de la ligne)
</analyse>
fichier : `runique/src/forms/fields/file.rs` (ligne 161 dans les sources figées)
fonction : `ensure_safe_upload_dir`
mutation : replace || with && in ensure_safe_upload_dir
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/file.rs -F 'replace \|\| with && in ensure_safe_upload_dir'`

```diff
@@ -153,17 +153,17 @@
                     )
                 })?;
                 let metadata = tokio::fs::symlink_metadata(&current).await.map_err(|e| {
                     crate::translation::tf(
                         runique_i18n::keys::framework::forms::error::UPLOAD_DIR_FAILED,
                         &[current.display().to_string(), e.to_string()],
                     )
                 })?;
-                if !metadata.is_dir() || metadata.file_type().is_symlink() {
+                if !metadata.is_dir() && /* ~ changed by cargo-mutants ~ */ metadata.file_type().is_symlink() {
                     return Err(crate::translation::tf(
                         runique_i18n::keys::framework::forms::error::UPLOAD_NOT_REAL_DIRECTORY,
                         &[current.display()],
                     ));
                 }
             }
             Err(error) => {
                 return Err(crate::translation::tf(
```
</mutant>

<mutant id="M243" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `&&`, une valeur non vide qui n'est pas un fichier en staging n'est plus épargnée. `cleanup_files` ne supprime rien (filtre `is_staged_upload`), mais `set_value("")` efface la valeur du champ binaire, contrairement à ce que promet la doc de `discard_staged_uploads`.
à faire : dans un module `#[cfg(test)]` de file.rs, créer un `FieldsMap` avec un `BinaryField` de valeur "aGVsbG8=" (ou un chemin hors staging). Après `discard_staged_uploads(&mut fields).await`, la valeur doit rester "aGVsbG8=".
</analyse>
fichier : `runique/src/forms/fields/file.rs` (ligne 231 dans les sources figées)
fonction : `discard_binary_value`
mutation : replace || with && in discard_binary_value
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/file.rs -F 'replace \|\| with && in discard_binary_value'`

```diff
@@ -223,17 +223,17 @@
         .into_iter()
         .filter(|part| !staged.iter().any(|staged| staged == *part))
         .collect();
     field.set_value(&kept.join(","));
 }
 
 async fn discard_binary_value(field: &mut dyn FormField) {
     let value = field.value().trim().to_string();
-    if value.is_empty() || !is_staged_upload(&value) {
+    if value.is_empty() && /* ~ changed by cargo-mutants ~ */ !is_staged_upload(&value) {
         return;
     }
     cleanup_files(std::slice::from_ref(&value)).await;
     field.set_value("");
 }
 
 /// Checks if the file is a valid image using magic bytes.
 /// Covers JPEG, PNG, GIF, WebP, and ISO BMFF containers (AVIF, HEIC, HEIF).
```
</mutant>

<mutant id="M244" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M229. `FileField::to_value` n'est jamais appelé avec une valeur ; seul `MediaField` l'est (media.rs:1063).
à faire : `FileField::any("doc")` avec `set_value("docs/a.pdf")` : `to_value() == Ok(Some(Value::from("docs/a.pdf")))`.
</analyse>
fichier : `runique/src/forms/fields/file.rs` (ligne 563 dans les sources figées)
fonction : `<impl FormField for FileField>::to_value`
mutation : replace <impl FormField for FileField>::to_value -> Result<Option<Value>, String> with Ok(None)
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/file.rs -F 'replace <impl FormField for FileField>::to_value -> Result<Option<Value>, String> with Ok\(None\)'`

```diff
@@ -555,21 +555,17 @@
         self.upload.allowed_extensions = AllowedExtensions::new(exts);
         self
     }
 }
 
 #[async_trait]
 impl FormField for FileField {
     fn to_value(&self) -> Result<Option<Value>, String> {
-        read_field(
-            &self.base,
-            &self.base.value,
-            ColumnType::String(StringLen::None),
-        )
+        Ok(None) /* ~ changed by cargo-mutants ~ */
     }
 
     fn keeps_when_empty(&self) -> bool {
         true
     }
 
     fn cap_max_size(&mut self, bytes: u64) {
         self.upload.cap_max_size(bytes);
```
</mutant>

<mutant id="M245" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : les tests de form_field.rs ne vérifient `keeps_when_empty` que sur `MediaField`, jamais sur `FileField`. Effet réel : dans `auth/gate/change.rs`, un `FileField` vide sur une mise à jour effacerait la colonne au lieu de garder le fichier.
à faire : dans form_field.rs (module de test existant), `assert!(FileField::any("doc").keeps_when_empty())`, et la même chose sur le `GenericField` qui l'enveloppe.
</analyse>
fichier : `runique/src/forms/fields/file.rs` (ligne 571 dans les sources figées)
fonction : `<impl FormField for FileField>::keeps_when_empty`
mutation : replace <impl FormField for FileField>::keeps_when_empty -> bool with false
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/file.rs -F 'replace <impl FormField for FileField>::keeps_when_empty -> bool with false'`

```diff
@@ -563,17 +563,17 @@
         read_field(
             &self.base,
             &self.base.value,
             ColumnType::String(StringLen::None),
         )
     }
 
     fn keeps_when_empty(&self) -> bool {
-        true
+        false /* ~ changed by cargo-mutants ~ */
     }
 
     fn cap_max_size(&mut self, bytes: u64) {
         self.upload.cap_max_size(bytes);
     }
 
     fn model_max_size(&self) -> Option<u64> {
         self.upload.model_max_size
```
</mutant>

<mutant id="M246" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `>=`, `multiple` vaut toujours vrai, donc un champ fichier simple s'affiche en `multiple`. Aucun test de rendu de `FileField` ne lit `multiple`.
à faire : rendre `FileField::any("doc")` avec un Tera dont `base_file.html` = `{{ multiple }}` : la sortie doit être "false". Avec `.max_files(3)` : "true".
</analyse>
fichier : `runique/src/forms/fields/file.rs` (ligne 659 dans les sources figées)
fonction : `<impl FormField for FileField>::render`
mutation : replace > with >= in <impl FormField for FileField>::render
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/file.rs -F 'replace > with >= in <impl FormField for FileField>::render'`

```diff
@@ -651,17 +651,17 @@
     async fn complete_uploads(&mut self) {
         self.upload.complete().await;
     }
 
     fn render(&self, tera: &ATera) -> Result<String, String> {
         let mut context = self.base_context();
 
         context.insert("allowed_extensions", &self.upload.allowed_extensions);
-        context.insert("multiple", &(self.upload.max_files.unwrap_or(1) > 1));
+        context.insert("multiple", &(self.upload.max_files.unwrap_or(1) >= /* ~ changed by cargo-mutants ~ */ 1));
         context.insert("is_file", &true);
         context.insert("is_image", &false);
 
         if let Some(size) = self.upload.upload_config.max_size {
             context.insert("max_size", &size);
             context.insert("max_size_mb", &(size as f64 / (1024.0 * 1024.0)));
         }
         if let Some(count) = self.upload.max_files {
```
</mutant>

<mutant id="M247" module="forms" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : voir M228. Si `s == bytes`, on réécrit la même valeur.
à faire : exclude_re `replace > with >= in Upload::cap_max_size`
</analyse>
fichier : `runique/src/forms/fields/media.rs` (ligne 113 dans les sources figées)
fonction : `Upload::cap_max_size`
mutation : replace > with >= in Upload::cap_max_size
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/media.rs -F 'replace > with >= in Upload::cap_max_size'`

```diff
@@ -105,17 +105,17 @@
                 &[format!("{req_mb:.1}"), format!("{lim_mb:.1}")],
             ));
         }
         self.upload_config.max_size = Some(bytes);
         Ok(())
     }
 
     pub(crate) fn cap_max_size(&mut self, bytes: u64) {
-        if self.upload_config.max_size.is_none_or(|s| s > bytes) {
+        if self.upload_config.max_size.is_none_or(|s| s >= /* ~ changed by cargo-mutants ~ */ bytes) {
             self.upload_config.max_size = Some(bytes);
         }
     }
 
     /// Sets `value` on `base`, remembering the stored value it replaces.
     pub(crate) fn track_value(&mut self, base: &mut FieldConfig, value: &str) {
         let current = base.value.trim().to_string();
         // A staged path is not a file already stored. Remembering it would make
```
</mutant>

<mutant id="M248" module="forms" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M235. La condition ne commande que le `tracing::error!` ; la suppression et la restauration de la valeur ne changent pas.
à faire : exclude_re `replace != with == in Upload::rollback`
</analyse>
fichier : `runique/src/forms/fields/media.rs` (ligne 402 dans les sources figées)
fonction : `Upload::rollback`
mutation : replace != with == in Upload::rollback
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/media.rs -F 'replace != with == in Upload::rollback'`

```diff
@@ -394,17 +394,17 @@
         }
 
         Ok(())
     }
 
     pub(crate) async fn rollback(&mut self, base: &mut FieldConfig) {
         for path in self.published_uploads.drain(..) {
             if let Err(error) = tokio::fs::remove_file(&path).await
-                && error.kind() != ErrorKind::NotFound
+                && error.kind() == /* ~ changed by cargo-mutants ~ */ ErrorKind::NotFound
             {
                 tracing::error!(path = %path.display(), error = %error, "{}", crate::translation::t(runique_i18n::keys::framework::forms::log::PUBLISHED_UPLOAD_ROLLBACK_FAILED));
             }
         }
         if !self.pending_uploads.is_empty() {
             base.value = self.prev_value.clone().unwrap_or_default();
             self.pending_uploads.clear();
         }
```
</mutant>

<mutant id="M249" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : seul `SmallInteger` est testé (`an_integer_column_bounds_the_field_to_its_width`). Si le bras `TinyInteger` disparaît, le champ n'est plus borné, et la valeur 200 passe la validation puis échoue à l'écriture.
à faire : dans test_to_value.rs, sur le même modèle : `NumericField::integer("n")`, `apply_column_type(&TinyInteger)`. "127" doit valider, "128" doit échouer. Paramétrer ce test sur toutes les largeurs (dont `Integer` et les `*Unsigned`).
</analyse>
fichier : `runique/src/forms/fields/number.rs` (ligne 222 dans les sources figées)
fonction : `<impl FormField for NumericField>::apply_column_type`
mutation : delete match arm C::TinyInteger in <impl FormField for NumericField>::apply_column_type
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/number.rs -F 'delete match arm C::TinyInteger in <impl FormField for NumericField>::apply_column_type'`

```diff
@@ -214,17 +214,17 @@
 // --- Trait Implementation ---
 #[async_trait]
 impl FormField for NumericField {
     /// An integer column bounds the field to its width, a decimal one to its
     /// precision and scale; never above what the field already allowed.
     fn apply_column_type(&mut self, column: &sea_orm::sea_query::ColumnType) {
         use sea_orm::sea_query::ColumnType as C;
         let width: Option<(i128, i128)> = match column {
-            C::TinyInteger => Some((i8::MIN.into(), i8::MAX.into())),
+             /* ~ changed by cargo-mutants ~ */
             C::SmallInteger => Some((i16::MIN.into(), i16::MAX.into())),
             C::Integer => Some((i32::MIN.into(), i32::MAX.into())),
             C::BigInteger => Some((i64::MIN.into(), i64::MAX.into())),
             C::TinyUnsigned => Some((0, u8::MAX.into())),
             C::SmallUnsigned => Some((0, u16::MAX.into())),
             C::Unsigned => Some((0, u32::MAX.into())),
             C::BigUnsigned => Some((0, u64::MAX.into())),
             _ => None,
```
</mutant>

<mutant id="M250" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : sans le bras `C::Integer`, `width` vaut `None`, `set_type_bounds` n'est pas appelé et `validate` garde la plage i64 par défaut : 2147483648 passe la validation du champ (seul `to_value` le refuserait plus tard). Le seul test de largeur (`an_integer_column_bounds_the_field_to_its_width`, test_to_value.rs) ne couvre que `SmallInteger`.
à faire : dans `runique/tests/forms/test_to_value.rs`, test paramétré `every_integer_column_bounds_the_field` : pour chaque `ColumnType` entier, `NumericField::integer("n")` + `apply_column_type`, puis vérifier que le max est valide et max+1 refusé (et min-1 refusé). Ici : `Integer` → "2147483647" valide, "2147483648" et "-2147483649" refusés.
</analyse>
fichier : `runique/src/forms/fields/number.rs` (ligne 224 dans les sources figées)
fonction : `<impl FormField for NumericField>::apply_column_type`
mutation : delete match arm C::Integer in <impl FormField for NumericField>::apply_column_type
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/number.rs -F 'delete match arm C::Integer in <impl FormField for NumericField>::apply_column_type'`

```diff
@@ -216,17 +216,17 @@
 impl FormField for NumericField {
     /// An integer column bounds the field to its width, a decimal one to its
     /// precision and scale; never above what the field already allowed.
     fn apply_column_type(&mut self, column: &sea_orm::sea_query::ColumnType) {
         use sea_orm::sea_query::ColumnType as C;
         let width: Option<(i128, i128)> = match column {
             C::TinyInteger => Some((i8::MIN.into(), i8::MAX.into())),
             C::SmallInteger => Some((i16::MIN.into(), i16::MAX.into())),
-            C::Integer => Some((i32::MIN.into(), i32::MAX.into())),
+             /* ~ changed by cargo-mutants ~ */
             C::BigInteger => Some((i64::MIN.into(), i64::MAX.into())),
             C::TinyUnsigned => Some((0, u8::MAX.into())),
             C::SmallUnsigned => Some((0, u16::MAX.into())),
             C::Unsigned => Some((0, u32::MAX.into())),
             C::BigUnsigned => Some((0, u64::MAX.into())),
             _ => None,
         };
         if let Some((min, max)) = width {
```
</mutant>

<mutant id="M251" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : sans le bras `C::BigInteger`, la plage reste i64 par défaut, ce qui est identique pour `NumericField::integer`. La différence n'apparaît qu'avec un `int_range` plus large qu'i64 (`integer_in(0, u64::MAX)`) : l'original le ramène à i64::MAX, le mutant non. Cas peu réaliste, valeur du test faible.
à faire : même test paramétré que M250 : `NumericField::integer_in("n", 0, u64::MAX.into())` + `BigInteger` → "9223372036854775808" refusé. Sinon, exclure : `delete match arm C::BigInteger in <impl FormField for NumericField>::apply_column_type`.
</analyse>
fichier : `runique/src/forms/fields/number.rs` (ligne 225 dans les sources figées)
fonction : `<impl FormField for NumericField>::apply_column_type`
mutation : delete match arm C::BigInteger in <impl FormField for NumericField>::apply_column_type
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/number.rs -F 'delete match arm C::BigInteger in <impl FormField for NumericField>::apply_column_type'`

```diff
@@ -217,17 +217,17 @@
     /// An integer column bounds the field to its width, a decimal one to its
     /// precision and scale; never above what the field already allowed.
     fn apply_column_type(&mut self, column: &sea_orm::sea_query::ColumnType) {
         use sea_orm::sea_query::ColumnType as C;
         let width: Option<(i128, i128)> = match column {
             C::TinyInteger => Some((i8::MIN.into(), i8::MAX.into())),
             C::SmallInteger => Some((i16::MIN.into(), i16::MAX.into())),
             C::Integer => Some((i32::MIN.into(), i32::MAX.into())),
-            C::BigInteger => Some((i64::MIN.into(), i64::MAX.into())),
+             /* ~ changed by cargo-mutants ~ */
             C::TinyUnsigned => Some((0, u8::MAX.into())),
             C::SmallUnsigned => Some((0, u16::MAX.into())),
             C::Unsigned => Some((0, u32::MAX.into())),
             C::BigUnsigned => Some((0, u64::MAX.into())),
             _ => None,
         };
         if let Some((min, max)) = width {
             let (min, max) = self
```
</mutant>

<mutant id="M252" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M250 (`TinyUnsigned` → plage i64 au lieu de 0..=255).
à faire : test paramétré de M250 : "255" valide, "256" et "-1" refusés.
</analyse>
fichier : `runique/src/forms/fields/number.rs` (ligne 226 dans les sources figées)
fonction : `<impl FormField for NumericField>::apply_column_type`
mutation : delete match arm C::TinyUnsigned in <impl FormField for NumericField>::apply_column_type
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/number.rs -F 'delete match arm C::TinyUnsigned in <impl FormField for NumericField>::apply_column_type'`

```diff
@@ -218,17 +218,17 @@
     /// precision and scale; never above what the field already allowed.
     fn apply_column_type(&mut self, column: &sea_orm::sea_query::ColumnType) {
         use sea_orm::sea_query::ColumnType as C;
         let width: Option<(i128, i128)> = match column {
             C::TinyInteger => Some((i8::MIN.into(), i8::MAX.into())),
             C::SmallInteger => Some((i16::MIN.into(), i16::MAX.into())),
             C::Integer => Some((i32::MIN.into(), i32::MAX.into())),
             C::BigInteger => Some((i64::MIN.into(), i64::MAX.into())),
-            C::TinyUnsigned => Some((0, u8::MAX.into())),
+             /* ~ changed by cargo-mutants ~ */
             C::SmallUnsigned => Some((0, u16::MAX.into())),
             C::Unsigned => Some((0, u32::MAX.into())),
             C::BigUnsigned => Some((0, u64::MAX.into())),
             _ => None,
         };
         if let Some((min, max)) = width {
             let (min, max) = self
                 .int_range
```
</mutant>

<mutant id="M253" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M250 (`SmallUnsigned`).
à faire : test paramétré de M250 : "65535" valide, "65536" et "-1" refusés.
</analyse>
fichier : `runique/src/forms/fields/number.rs` (ligne 227 dans les sources figées)
fonction : `<impl FormField for NumericField>::apply_column_type`
mutation : delete match arm C::SmallUnsigned in <impl FormField for NumericField>::apply_column_type
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/number.rs -F 'delete match arm C::SmallUnsigned in <impl FormField for NumericField>::apply_column_type'`

```diff
@@ -219,17 +219,17 @@
     fn apply_column_type(&mut self, column: &sea_orm::sea_query::ColumnType) {
         use sea_orm::sea_query::ColumnType as C;
         let width: Option<(i128, i128)> = match column {
             C::TinyInteger => Some((i8::MIN.into(), i8::MAX.into())),
             C::SmallInteger => Some((i16::MIN.into(), i16::MAX.into())),
             C::Integer => Some((i32::MIN.into(), i32::MAX.into())),
             C::BigInteger => Some((i64::MIN.into(), i64::MAX.into())),
             C::TinyUnsigned => Some((0, u8::MAX.into())),
-            C::SmallUnsigned => Some((0, u16::MAX.into())),
+             /* ~ changed by cargo-mutants ~ */
             C::Unsigned => Some((0, u32::MAX.into())),
             C::BigUnsigned => Some((0, u64::MAX.into())),
             _ => None,
         };
         if let Some((min, max)) = width {
             let (min, max) = self
                 .int_range
                 .map_or((min, max), |(lo, hi)| (lo.max(min), hi.min(max)));
```
</mutant>

<mutant id="M254" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M250 (`Unsigned`).
à faire : test paramétré de M250 : "4294967295" valide, "4294967296" et "-1" refusés.
</analyse>
fichier : `runique/src/forms/fields/number.rs` (ligne 228 dans les sources figées)
fonction : `<impl FormField for NumericField>::apply_column_type`
mutation : delete match arm C::Unsigned in <impl FormField for NumericField>::apply_column_type
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/number.rs -F 'delete match arm C::Unsigned in <impl FormField for NumericField>::apply_column_type'`

```diff
@@ -220,17 +220,17 @@
         use sea_orm::sea_query::ColumnType as C;
         let width: Option<(i128, i128)> = match column {
             C::TinyInteger => Some((i8::MIN.into(), i8::MAX.into())),
             C::SmallInteger => Some((i16::MIN.into(), i16::MAX.into())),
             C::Integer => Some((i32::MIN.into(), i32::MAX.into())),
             C::BigInteger => Some((i64::MIN.into(), i64::MAX.into())),
             C::TinyUnsigned => Some((0, u8::MAX.into())),
             C::SmallUnsigned => Some((0, u16::MAX.into())),
-            C::Unsigned => Some((0, u32::MAX.into())),
+             /* ~ changed by cargo-mutants ~ */
             C::BigUnsigned => Some((0, u64::MAX.into())),
             _ => None,
         };
         if let Some((min, max)) = width {
             let (min, max) = self
                 .int_range
                 .map_or((min, max), |(lo, hi)| (lo.max(min), hi.min(max)));
             self.set_type_bounds(min, max);
```
</mutant>

<mutant id="M255" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M250 (`BigUnsigned`). Sans le bras, "-1" est accepté et "18446744073709551615" refusé.
à faire : test paramétré de M250 : "18446744073709551615" valide, "-1" refusé.
</analyse>
fichier : `runique/src/forms/fields/number.rs` (ligne 229 dans les sources figées)
fonction : `<impl FormField for NumericField>::apply_column_type`
mutation : delete match arm C::BigUnsigned in <impl FormField for NumericField>::apply_column_type
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/number.rs -F 'delete match arm C::BigUnsigned in <impl FormField for NumericField>::apply_column_type'`

```diff
@@ -221,17 +221,17 @@
         let width: Option<(i128, i128)> = match column {
             C::TinyInteger => Some((i8::MIN.into(), i8::MAX.into())),
             C::SmallInteger => Some((i16::MIN.into(), i16::MAX.into())),
             C::Integer => Some((i32::MIN.into(), i32::MAX.into())),
             C::BigInteger => Some((i64::MIN.into(), i64::MAX.into())),
             C::TinyUnsigned => Some((0, u8::MAX.into())),
             C::SmallUnsigned => Some((0, u16::MAX.into())),
             C::Unsigned => Some((0, u32::MAX.into())),
-            C::BigUnsigned => Some((0, u64::MAX.into())),
+             /* ~ changed by cargo-mutants ~ */
             _ => None,
         };
         if let Some((min, max)) = width {
             let (min, max) = self
                 .int_range
                 .map_or((min, max), |(lo, hi)| (lo.max(min), hi.min(max)));
             self.set_type_bounds(min, max);
         }
```
</mutant>

<mutant id="M256" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `v < f.min` → `<=` refuse la borne min d'un float. `test_min_max_bounds_are_inclusive` (test_number_fields.rs) couvre integer, decimal et percent, mais pas `float`.
à faire : ajouter dans `test_min_max_bounds_are_inclusive` : `NumericField::float("f").min(0.5, "").max(2.5, "")` → `error_for(.., "0.5")` == None et `error_for(.., "2.5")` == None.
</analyse>
fichier : `runique/src/forms/fields/number.rs` (ligne 448 dans les sources figées)
fonction : `<impl FormField for NumericField>::validate`
mutation : replace < with <= in <impl FormField for NumericField>::validate
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/number.rs -F 'replace < with <= in <impl FormField for NumericField>::validate'`

```diff
@@ -440,17 +440,17 @@
                                     runique_i18n::keys::framework::forms::error::MAX_VALUE,
                                     &[&f.max],
                                 )
                             });
                             self.set_error(msg);
                             return false;
                         }
                     } else if let Some(v) = float_value {
-                        if v < f.min {
+                        if v <= /* ~ changed by cargo-mutants ~ */ f.min {
                             let msg = Self::bound_message(&self.min_message, || {
                                 tf(
                                     runique_i18n::keys::framework::forms::error::MIN_VALUE,
                                     &[&f.min],
                                 )
                             });
                             self.set_error(msg);
                             return false;
```
</mutant>

<mutant id="M257" module="forms" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : pour `inf` ou `NaN` (percent/range), le résultat reste un refus ; seul le message change : l'original donne NUMBER_INVALID, le mutant `max_message` (NUMBER_INVALID par défaut). La différence ne se voit qu'avec un `max_message` personnalisé.
à faire : optionnel : `NumericField::percent("p").max(90.0, "Au plus 90")`, valeur "inf" → l'erreur n'est pas "Au plus 90". Sinon rien.
</analyse>
fichier : `runique/src/forms/fields/number.rs` (ligne 476 dans les sources figées)
fonction : `<impl FormField for NumericField>::validate`
mutation : replace match guard v.is_finite() with true in <impl FormField for NumericField>::validate
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/number.rs -F 'replace match guard v\.is_finite\(\) with true in <impl FormField for NumericField>::validate'`

```diff
@@ -468,17 +468,17 @@
                     }
                 }
                 normalized
             }
             NumericConfig::Percent { value } | NumericConfig::Range { value, .. } => {
                 let (min, max) = (value.min, value.max);
                 match normalized.parse::<f64>() {
                     Ok(v) if v >= min && v <= max => normalized,
-                    Ok(v) if v.is_finite() => {
+                    Ok(v) if true /* ~ changed by cargo-mutants ~ */ => {
                         let custom = if v < min {
                             &self.min_message
                         } else {
                             &self.max_message
                         };
                         let msg = Self::bound_message(custom, || {
                             t(runique_i18n::keys::framework::forms::error::NUMBER_INVALID)
                                 .to_string()
```
</mutant>

<mutant id="M258" module="forms" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : on n'atteint ce bras que si `v` est hors de [min, max] et fini ; `v == min` est dans la plage, donc `v < min` et `v <= min` donnent toujours le même résultat (NaN est écarté par `is_finite`).
à faire : exclude_re (ciblée sur la ligne, car le texte est identique à M256) : `number\.rs:477:.*replace < with <= in <impl FormField for NumericField>::validate`
</analyse>
fichier : `runique/src/forms/fields/number.rs` (ligne 477 dans les sources figées)
fonction : `<impl FormField for NumericField>::validate`
mutation : replace < with <= in <impl FormField for NumericField>::validate
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/number.rs -F 'replace < with <= in <impl FormField for NumericField>::validate'`

```diff
@@ -469,17 +469,17 @@
                 }
                 normalized
             }
             NumericConfig::Percent { value } | NumericConfig::Range { value, .. } => {
                 let (min, max) = (value.min, value.max);
                 match normalized.parse::<f64>() {
                     Ok(v) if v >= min && v <= max => normalized,
                     Ok(v) if v.is_finite() => {
-                        let custom = if v < min {
+                        let custom = if v <= /* ~ changed by cargo-mutants ~ */ min {
                             &self.min_message
                         } else {
                             &self.max_message
                         };
                         let msg = Self::bound_message(custom, || {
                             t(runique_i18n::keys::framework::forms::error::NUMBER_INVALID)
                                 .to_string()
                         });
```
</mutant>

<mutant id="M259" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : aucun test n'appelle `to_value()` sur `ColorField`. `Ok(None)` ferait écrire NULL en base pour une couleur saisie, et `is_valid` ne le verrait pas (seul `Err` est vérifié).
à faire : dans `runique/tests/forms/test_special_fields.rs` : `ColorField::new("c")`, `set_value(" #ff0000 ")` → `to_value() == Ok(Some(Value::from("#ff0000".to_string())))`.
</analyse>
fichier : `runique/src/forms/fields/special.rs` (ligne 47 dans les sources figées)
fonction : `<impl FormField for ColorField>::to_value`
mutation : replace <impl FormField for ColorField>::to_value -> Result<Option<sea_orm::Value>, String> with Ok(None)
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/special.rs -F 'replace <impl FormField for ColorField>::to_value -> Result<Option<sea_orm::Value>, String> with Ok\(None\)'`

```diff
@@ -39,21 +39,17 @@
     }
 }
 
 field_base!(ColorField, label, required);
 
 #[async_trait]
 impl FormField for ColorField {
     fn to_value(&self) -> Result<Option<sea_orm::Value>, String> {
-        read_field(
-            &self.base,
-            self.base.value.trim(),
-            ColumnType::String(StringLen::None),
-        )
+        Ok(None) /* ~ changed by cargo-mutants ~ */
     }
 
     async fn validate(&mut self) -> bool {
         if self.fails_required(runique_i18n::keys::framework::forms::error::REQUIRED) {
             return false;
         }
         let val = self.base.value.trim();
 
```
</mutant>

<mutant id="M260" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M259 (`SlugField`).
à faire : `SlugField::new("s")`, `set_value("mon-slug")` → `Ok(Some(Value::from("mon-slug".to_string())))`.
</analyse>
fichier : `runique/src/forms/fields/special.rs` (ligne 127 dans les sources figées)
fonction : `<impl FormField for SlugField>::to_value`
mutation : replace <impl FormField for SlugField>::to_value -> Result<Option<sea_orm::Value>, String> with Ok(None)
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/special.rs -F 'replace <impl FormField for SlugField>::to_value -> Result<Option<sea_orm::Value>, String> with Ok\(None\)'`

```diff
@@ -119,21 +119,17 @@
         self.allow_unicode = true;
         self
     }
 }
 
 #[async_trait]
 impl FormField for SlugField {
     fn to_value(&self) -> Result<Option<sea_orm::Value>, String> {
-        read_field(
-            &self.base,
-            self.base.value.trim(),
-            ColumnType::String(StringLen::None),
-        )
+        Ok(None) /* ~ changed by cargo-mutants ~ */
     }
 
     async fn validate(&mut self) -> bool {
         if self.fails_required(runique_i18n::keys::framework::forms::error::REQUIRED) {
             return false;
         }
         let val = self.base.value.trim();
 
```
</mutant>

<mutant id="M261" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M259 (`UUIDField`, colonne `Uuid`).
à faire : `UUIDField::new("u")`, `set_value("67e55044-10b1-426f-9247-bb680e5fe0c8")` → `matches!(to_value(), Ok(Some(Value::Uuid(Some(_)))))`.
</analyse>
fichier : `runique/src/forms/fields/special.rs` (ligne 211 dans les sources figées)
fonction : `<impl FormField for UUIDField>::to_value`
mutation : replace <impl FormField for UUIDField>::to_value -> Result<Option<sea_orm::Value>, String> with Ok(None)
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/special.rs -F 'replace <impl FormField for UUIDField>::to_value -> Result<Option<sea_orm::Value>, String> with Ok\(None\)'`

```diff
@@ -203,17 +203,17 @@
     }
 }
 
 field_base!(UUIDField, label, required, placeholder);
 
 #[async_trait]
 impl FormField for UUIDField {
     fn to_value(&self) -> Result<Option<sea_orm::Value>, String> {
-        read_field(&self.base, self.base.value.trim(), ColumnType::Uuid)
+        Ok(None) /* ~ changed by cargo-mutants ~ */
     }
 
     async fn validate(&mut self) -> bool {
         if self.fails_required(runique_i18n::keys::framework::forms::error::REQUIRED) {
             return false;
         }
         let val = self.base.value.trim();
 
```
</mutant>

<mutant id="M262" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M259 (`IPAddressField`).
à faire : `IPAddressField::new("ip")`, `set_value("127.0.0.1")` → `Ok(Some(Value::from("127.0.0.1".to_string())))`.
</analyse>
fichier : `runique/src/forms/fields/special.rs` (ligne 358 dans les sources figées)
fonction : `<impl FormField for IPAddressField>::to_value`
mutation : replace <impl FormField for IPAddressField>::to_value -> Result<Option<sea_orm::Value>, String> with Ok(None)
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/special.rs -F 'replace <impl FormField for IPAddressField>::to_value -> Result<Option<sea_orm::Value>, String> with Ok\(None\)'`

```diff
@@ -350,21 +350,17 @@
     }
 }
 
 field_base!(IPAddressField, label, required, placeholder);
 
 #[async_trait]
 impl FormField for IPAddressField {
     fn to_value(&self) -> Result<Option<sea_orm::Value>, String> {
-        read_field(
-            &self.base,
-            self.base.value.trim(),
-            ColumnType::String(StringLen::None),
-        )
+        Ok(None) /* ~ changed by cargo-mutants ~ */
     }
 
     async fn validate(&mut self) -> bool {
         if self.fails_required(runique_i18n::keys::framework::forms::error::REQUIRED) {
             return false;
         }
         let val = self.base.value.trim();
 
```
</mutant>

<mutant id="M263" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `>=`, un champ dont `max_length` est déjà égal au VARCHAR(n) voit sa limite remplacée par `Limit::new(n, "")` : le message personnalisé est perdu. La longueur ne change pas ; seul le message change, mais c'est une perte de configuration du développeur.
à faire : dans `test_to_value.rs` : `TextField::text("code").max_length(5, "Trop long")` + `VARCHAR(5)`, valeur "123456" → `error() == Some("Trop long")`.
</analyse>
fichier : `runique/src/forms/fields/text.rs` (ligne 150 dans les sources figées)
fonction : `<impl FormField for TextField>::apply_column_type`
mutation : replace > with >= in <impl FormField for TextField>::apply_column_type
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/text.rs -F 'replace > with >= in <impl FormField for TextField>::apply_column_type'`

```diff
@@ -142,17 +142,17 @@
 }
 
 #[async_trait]
 impl FormField for TextField {
     /// A `VARCHAR(n)` column bounds the field to `n`, never above what it
     /// already allowed.
     fn apply_column_type(&mut self, column: &ColumnType) {
         if let ColumnType::String(StringLen::N(n)) = column
-            && self.config.max_length.as_ref().is_none_or(|m| m.value > *n)
+            && self.config.max_length.as_ref().is_none_or(|m| m.value >= /* ~ changed by cargo-mutants ~ */ *n)
         {
             self.config.max_length = Some(Limit::new(*n, ""));
         }
         self.base.column_type = Some(column.clone());
     }
 
     /// A password leaves only as the hash `finalize` made of it: read before
     /// validation, or from a `no_hash` field (a login check), it's `None`,
```
</mutant>

<mutant id="M264" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `==`, une limite du champ plus large que la colonne (`max_length(10)` sur VARCHAR(5)) n'est plus réduite. Le test existant ne couvre que les cas « sans limite » et « limite plus stricte ».
à faire : dans `a_varchar_bounds_a_text_field_but_keeps_a_tighter_one` : `TextField::text("code").max_length(10, "")` + `VARCHAR(5)`, "123456" → `!validate()`.
</analyse>
fichier : `runique/src/forms/fields/text.rs` (ligne 150 dans les sources figées)
fonction : `<impl FormField for TextField>::apply_column_type`
mutation : replace > with == in <impl FormField for TextField>::apply_column_type
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/text.rs -F 'replace > with == in <impl FormField for TextField>::apply_column_type'`

```diff
@@ -142,17 +142,17 @@
 }
 
 #[async_trait]
 impl FormField for TextField {
     /// A `VARCHAR(n)` column bounds the field to `n`, never above what it
     /// already allowed.
     fn apply_column_type(&mut self, column: &ColumnType) {
         if let ColumnType::String(StringLen::N(n)) = column
-            && self.config.max_length.as_ref().is_none_or(|m| m.value > *n)
+            && self.config.max_length.as_ref().is_none_or(|m| m.value == /* ~ changed by cargo-mutants ~ */ *n)
         {
             self.config.max_length = Some(Limit::new(*n, ""));
         }
         self.base.column_type = Some(column.clone());
     }
 
     /// A password leaves only as the hash `finalize` made of it: read before
     /// validation, or from a `no_hash` field (a login check), it's `None`,
```
</mutant>

<mutant id="M265" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec 60+60, le délai de grâce passe de 1 h à 120 s. Les tests n'utilisent que des fichiers neufs (âge ≈ 0) ou datés d'UNIX_EPOCH, qui sont classés pareil avec les deux délais.
à faire : dans `staging_dir_tests` (multipart.rs) : un `.staging-x` non tenu, contenant un fichier daté de 30 min (`set_times`) → après `sweep_stale_staging`, le dossier existe encore. Le même test tue M269.
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 35 dans les sources figées)
fonction : ``
mutation : replace * with +
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace \* with \+'`

```diff
@@ -27,17 +27,17 @@
 
 /// Directories this process is still uploading into. A sweep skips them, however
 /// old they are: a slow body must not lose its folder to the next request.
 /// The set dies with the process, so a directory left by a dead process is not
 /// in it and the next multipart removes that directory.
 static LIVE_STAGING: LazyLock<Mutex<HashSet<PathBuf>>> =
     LazyLock::new(|| Mutex::new(HashSet::new()));
 
-const DIRECT_UPLOAD_GRACE_PERIOD: Duration = Duration::from_secs(60 * 60);
+const DIRECT_UPLOAD_GRACE_PERIOD: Duration = Duration::from_secs(60 + /* ~ changed by cargo-mutants ~ */ 60);
 
 fn with_live<T>(f: impl FnOnce(&mut HashSet<PathBuf>) -> T) -> T {
     let mut guard = LIVE_STAGING
         .lock()
         .unwrap_or_else(|poison| poison.into_inner());
     f(&mut guard)
 }
 
```
</mutant>

<mutant id="M266" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `&&`, un symlink donne le même résultat (`is_dir()` est faux pour un lien sous Windows comme sous Unix) ; la différence n'apparaît que pour un fichier ordinaire. L'original renvoie `Ok` sans verrou ; le mutant tente de verrouiller (erreur sous Windows, `_lock` posé sous Unix). Cas atteignable seulement par une course ; priorité faible.
à faire : dans `staging_dir_tests` : un fichier ordinaire nommé `.staging-x`, `Lease::claim(p).lock_dir()` → `is_ok()` et `lease._lock.is_none()`.
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 84 dans les sources figées)
fonction : `Lease::lock_dir`
mutation : replace || with && in Lease::lock_dir
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace \|\| with && in Lease::lock_dir'`

```diff
@@ -76,17 +76,17 @@
     /// Locks the real directory. A symlink is not opened: locking it would lock
     /// the folder it points at. On Windows the lock is the `.lock` file inside
     /// the directory, and that name is not followed either.
     pub(crate) fn lock_dir(&mut self) -> std::io::Result<()> {
         if self._lock.is_some() {
             return Ok(());
         }
         let meta = std::fs::symlink_metadata(&self.path)?;
-        if !meta.is_dir() || meta.file_type().is_symlink() {
+        if !meta.is_dir() && /* ~ changed by cargo-mutants ~ */ meta.file_type().is_symlink() {
             return Ok(());
         }
         let file = open_staging_lock(&self.path)?;
         lock_exclusive(&file)?;
         self._lock = Some(file);
         Ok(())
     }
 
```
</mutant>

<mutant id="M267" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : sans le `!`, un vrai dossier sort tout de suite, sans verrou. Dans un même processus, `LIVE_STAGING` protège déjà le dossier du balayage : aucun test ne vérifie le verrou lui-même, qui protège contre le balayage d'un autre processus.
à faire : dans `staging_dir_tests` : créer un dossier, `Lease::claim` + `lock_dir()`, puis `let f = open_staging_lock(&p).unwrap(); assert!(!try_lock_exclusive(&f))`. `flock` et `LockFileEx` sont par descripteur ou handle, donc le refus se voit dans le même processus.
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 84 dans les sources figées)
fonction : `Lease::lock_dir`
mutation : delete ! in Lease::lock_dir
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'delete ! in Lease::lock_dir'`

```diff
@@ -76,17 +76,17 @@
     /// Locks the real directory. A symlink is not opened: locking it would lock
     /// the folder it points at. On Windows the lock is the `.lock` file inside
     /// the directory, and that name is not followed either.
     pub(crate) fn lock_dir(&mut self) -> std::io::Result<()> {
         if self._lock.is_some() {
             return Ok(());
         }
         let meta = std::fs::symlink_metadata(&self.path)?;
-        if !meta.is_dir() || meta.file_type().is_symlink() {
+        if  /* ~ changed by cargo-mutants ~ */meta.is_dir() || meta.file_type().is_symlink() {
             return Ok(());
         }
         let file = open_staging_lock(&self.path)?;
         lock_exclusive(&file)?;
         self._lock = Some(file);
         Ok(())
     }
 
```
</mutant>

<mutant id="M268" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M267 (`lock_dir` ne verrouille plus rien).
à faire : test de contention de M267.
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 80 dans les sources figées)
fonction : `Lease::lock_dir`
mutation : replace Lease::lock_dir -> std::io::Result<()> with Ok(())
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace Lease::lock_dir -> std::io::Result<\(\)> with Ok\(\(\)\)'`

```diff
@@ -72,27 +72,17 @@
     fn path(&self) -> &Path {
         &self.path
     }
 
     /// Locks the real directory. A symlink is not opened: locking it would lock
     /// the folder it points at. On Windows the lock is the `.lock` file inside
     /// the directory, and that name is not followed either.
     pub(crate) fn lock_dir(&mut self) -> std::io::Result<()> {
-        if self._lock.is_some() {
-            return Ok(());
-        }
-        let meta = std::fs::symlink_metadata(&self.path)?;
-        if !meta.is_dir() || meta.file_type().is_symlink() {
-            return Ok(());
-        }
-        let file = open_staging_lock(&self.path)?;
-        lock_exclusive(&file)?;
-        self._lock = Some(file);
-        Ok(())
+        Ok(()) /* ~ changed by cargo-mutants ~ */
     }
 
     /// The request is over, whatever its result: the directory goes with the lease.
     fn discard(mut self) {
         self.delete_on_drop = true;
     }
 }
 
```
</mutant>

<mutant id="M269" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M265 (délai de grâce de 1 s).
à faire : test de M265 (fichier daté de 30 min conservé).
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 35 dans les sources figées)
fonction : ``
mutation : replace * with /
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace \* with /'`

```diff
@@ -27,17 +27,17 @@
 
 /// Directories this process is still uploading into. A sweep skips them, however
 /// old they are: a slow body must not lose its folder to the next request.
 /// The set dies with the process, so a directory left by a dead process is not
 /// in it and the next multipart removes that directory.
 static LIVE_STAGING: LazyLock<Mutex<HashSet<PathBuf>>> =
     LazyLock::new(|| Mutex::new(HashSet::new()));
 
-const DIRECT_UPLOAD_GRACE_PERIOD: Duration = Duration::from_secs(60 * 60);
+const DIRECT_UPLOAD_GRACE_PERIOD: Duration = Duration::from_secs(60 / /* ~ changed by cargo-mutants ~ */ 60);
 
 fn with_live<T>(f: impl FnOnce(&mut HashSet<PathBuf>) -> T) -> T {
     let mut guard = LIVE_STAGING
         .lock()
         .unwrap_or_else(|poison| poison.into_inner());
     f(&mut guard)
 }
 
```
</mutant>

<mutant id="M270" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : sans `delete_on_drop = true`, les chemins d'erreur (fichier trop gros, texte trop long, flux coupé) laissent le dossier de staging. Le balayage suivant le garde aussi, puisque le fichier partiel est récent (délai de grâce). `upload_limits_take_the_limit_itself` ne vérifie que le statut.
à faire : dans `direct_parse_tests` : `parse_into(dir, file(1024*1024+1))` → 413, puis aucune entrée `.staging-*` dans `dir`.
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 95 dans les sources figées)
fonction : `Lease::discard`
mutation : replace Lease::discard with ()
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace Lease::discard with \(\)'`

```diff
@@ -87,17 +87,17 @@
         let file = open_staging_lock(&self.path)?;
         lock_exclusive(&file)?;
         self._lock = Some(file);
         Ok(())
     }
 
     /// The request is over, whatever its result: the directory goes with the lease.
     fn discard(mut self) {
-        self.delete_on_drop = true;
+        () /* ~ changed by cargo-mutants ~ */
     }
 }
 
 impl Drop for Lease {
     fn drop(&mut self) {
         with_live(|live| {
             live.remove(&self.path);
         });
```
</mutant>

<mutant id="M271" module="forms" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `StagingDir::from_lease` met déjà `delete_on_drop = true`, et rien ne le remet à `false` ensuite. L'affectation dans `Drop` est redondante.
à faire : exclude_re : `replace <impl Drop for StagingDir>::drop with \(\)`
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 132 dans les sources figées)
fonction : `<impl Drop for StagingDir>::drop`
mutation : replace <impl Drop for StagingDir>::drop with ()
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace <impl Drop for StagingDir>::drop with \(\)'`

```diff
@@ -124,17 +124,17 @@
         lease.delete_on_drop = true;
         Self { lease }
     }
 }
 
 impl Drop for StagingDir {
     fn drop(&mut self) {
         // The request is finished. `Lease` removes the directory as it drops.
-        self.lease.delete_on_drop = true;
+        () /* ~ changed by cargo-mutants ~ */
     }
 }
 
 /// Removes a real `.staging-*` directory. A symlink under that name is left
 /// in place so the removal cannot be aimed at the folder it points at.
 fn remove_staging_dir(path: &Path) {
     let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
         return;
```
</mutant>

<mutant id="M272" module="forms" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : un symlink sort dans les deux cas. Pour un fichier ordinaire, le mutant appelle `remove_dir_all`, qui échoue (ENOTDIR, ou le refus équivalent sous Windows) : seul le `warn!` s'ajoute, rien n'est supprimé. Je ne suis pas certain du comportement exact de `remove_dir_all` sur un fichier sous Windows.
à faire : rien (ou exclude_re : `replace \|\| with && in remove_staging_dir`).
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 149 dans les sources figées)
fonction : `remove_staging_dir`
mutation : replace || with && in remove_staging_dir
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace \|\| with && in remove_staging_dir'`

```diff
@@ -141,17 +141,17 @@
     };
     if !name.starts_with(".staging-") {
         return;
     }
     // `symlink_metadata` does not follow a link.
     let Ok(meta) = std::fs::symlink_metadata(path) else {
         return;
     };
-    if !meta.is_dir() || meta.file_type().is_symlink() {
+    if !meta.is_dir() && /* ~ changed by cargo-mutants ~ */ meta.file_type().is_symlink() {
         return;
     }
     if let Err(e) = std::fs::remove_dir_all(path) {
         warn!(
             dir = %path.display(),
             error = %e,
             "{}", crate::translation::t(runique_i18n::keys::framework::forms::log::STAGED_UPLOAD_DIRECTORY_NOT_REMOVED));
     }
```
</mutant>

<mutant id="M273" module="forms" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `lock_exclusive` est `#[cfg(unix)]` et n'est pas compilé dans la campagne Windows : aucun test ne peut le voir. Sous Linux, les tests d'upload existants le tueraient (`lock_dir` en erreur → 500).
à faire : rejouer sous Linux, ou exclure en campagne Windows : `multipart\.rs:220:.*replace == with != in lock_exclusive`
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 220 dans les sources figées)
fonction : `lock_exclusive`
mutation : replace == with != in lock_exclusive
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace == with != in lock_exclusive'`

```diff
@@ -212,17 +212,17 @@
 }
 
 #[cfg(unix)]
 fn lock_exclusive(file: &File) -> std::io::Result<()> {
     use std::os::unix::io::AsRawFd;
     // Safety: `file` is an open descriptor. `LOCK_EX` blocks until this process
     // is the only holder; the kernel releases it when the descriptor closes.
     let rc = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) };
-    if rc == 0 {
+    if rc != /* ~ changed by cargo-mutants ~ */ 0 {
         Ok(())
     } else {
         Err(Error::last_os_error())
     }
 }
 
 #[cfg(windows)]
 fn lock_exclusive(file: &File) -> std::io::Result<()> {
```
</mutant>

<mutant id="M274" module="forms" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : passer par `open_existing_lock` pour une erreur autre que `AlreadyExists` (dossier absent, accès refusé) refait le même `open` sur le même chemin, qui échoue à nouveau. Seul le genre de l'erreur peut changer, et les appelants l'ignorent (500 ou `continue`). Assez sûr, sans certitude pour les erreurs Windows exotiques.
à faire : exclude_re : `replace match guard error\.kind\(\) == std::io::ErrorKind::AlreadyExists with true in open_staging_lock`
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 178 dans les sources figées)
fonction : `open_staging_lock`
mutation : replace match guard error.kind() == std::io::ErrorKind::AlreadyExists with true in open_staging_lock
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace match guard error\.kind\(\) == std::io::ErrorKind::AlreadyExists with true in open_staging_lock'`

```diff
@@ -170,17 +170,17 @@
         let path = dir.join(".lock");
         match std::fs::OpenOptions::new()
             .read(true)
             .write(true)
             .create_new(true)
             .open(&path)
         {
             Ok(file) => Ok(file),
-            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
+            Err(error) if true /* ~ changed by cargo-mutants ~ */ => {
                 open_existing_lock(&path)
             }
             Err(error) => Err(error),
         }
     }
     #[cfg(not(any(unix, windows)))]
     {
         let _ = dir;
```
</mutant>

<mutant id="M275" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `!=`, un `.lock` déjà présent renvoie une erreur. Or tout dossier abandonné par un processus mort en contient un (posé par `lock_dir`) : sous Windows, il ne serait jamais balayé. `a_stale_directory_no_process_holds_is_removed` crée le dossier à la main, sans `.lock`.
à faire : dans `staging_dir_tests` : dossier `.staging-x` contenant un fichier `.lock` et un fichier daté d'UNIX_EPOCH → après `sweep_stale_staging`, le dossier n'existe plus. Utile aussi sous Unix (où `.lock` est ignoré).
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 178 dans les sources figées)
fonction : `open_staging_lock`
mutation : replace == with != in open_staging_lock
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace == with != in open_staging_lock'`

```diff
@@ -170,17 +170,17 @@
         let path = dir.join(".lock");
         match std::fs::OpenOptions::new()
             .read(true)
             .write(true)
             .create_new(true)
             .open(&path)
         {
             Ok(file) => Ok(file),
-            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
+            Err(error) if error.kind() != /* ~ changed by cargo-mutants ~ */ std::io::ErrorKind::AlreadyExists => {
                 open_existing_lock(&path)
             }
             Err(error) => Err(error),
         }
     }
     #[cfg(not(any(unix, windows)))]
     {
         let _ = dir;
```
</mutant>

<mutant id="M276" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M267 (`lock_exclusive` Windows sans effet).
à faire : test de contention de M267.
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 229 dans les sources figées)
fonction : `lock_exclusive`
mutation : replace lock_exclusive -> std::io::Result<()> with Ok(())
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace lock_exclusive -> std::io::Result<\(\)> with Ok\(\(\)\)'`

```diff
@@ -221,17 +221,17 @@
         Ok(())
     } else {
         Err(Error::last_os_error())
     }
 }
 
 #[cfg(windows)]
 fn lock_exclusive(file: &File) -> std::io::Result<()> {
-    lock_file(file, LOCKFILE_EXCLUSIVE_LOCK)
+    Ok(()) /* ~ changed by cargo-mutants ~ */
 }
 
 /// `false` when another live process already holds the directory.
 #[cfg(unix)]
 fn try_lock_exclusive(file: &File) -> bool {
     use std::os::unix::io::AsRawFd;
     // Safety: same descriptor rules as `lock_exclusive`. `LOCK_NB` returns at once.
     unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) == 0 }
```
</mutant>

<mutant id="M277" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M275 (garde `false` : un `.lock` existant renvoie une erreur).
à faire : test de M275.
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 178 dans les sources figées)
fonction : `open_staging_lock`
mutation : replace match guard error.kind() == std::io::ErrorKind::AlreadyExists with false in open_staging_lock
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace match guard error\.kind\(\) == std::io::ErrorKind::AlreadyExists with false in open_staging_lock'`

```diff
@@ -170,17 +170,17 @@
         let path = dir.join(".lock");
         match std::fs::OpenOptions::new()
             .read(true)
             .write(true)
             .create_new(true)
             .open(&path)
         {
             Ok(file) => Ok(file),
-            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
+            Err(error) if false /* ~ changed by cargo-mutants ~ */ => {
                 open_existing_lock(&path)
             }
             Err(error) => Err(error),
         }
     }
     #[cfg(not(any(unix, windows)))]
     {
         let _ = dir;
```
</mutant>

<mutant id="M278" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : version `cfg(unix)` de M276, non compilée sous Windows. Sous Linux, aucun test existant ne la tuerait non plus, faute de test de contention.
à faire : test de contention de M267, et rejouer sous Linux.
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 216 dans les sources figées)
fonction : `lock_exclusive`
mutation : replace lock_exclusive -> std::io::Result<()> with Ok(())
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace lock_exclusive -> std::io::Result<\(\)> with Ok\(\(\)\)'`

```diff
@@ -208,25 +208,17 @@
             .into_owned(),
         ));
     }
     Ok(file)
 }
 
 #[cfg(unix)]
 fn lock_exclusive(file: &File) -> std::io::Result<()> {
-    use std::os::unix::io::AsRawFd;
-    // Safety: `file` is an open descriptor. `LOCK_EX` blocks until this process
-    // is the only holder; the kernel releases it when the descriptor closes.
-    let rc = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) };
-    if rc == 0 {
-        Ok(())
-    } else {
-        Err(Error::last_os_error())
-    }
+    Ok(()) /* ~ changed by cargo-mutants ~ */
 }
 
 #[cfg(windows)]
 fn lock_exclusive(file: &File) -> std::io::Result<()> {
     lock_file(file, LOCKFILE_EXCLUSIVE_LOCK)
 }
 
 /// `false` when another live process already holds the directory.
```
</mutant>

<mutant id="M279" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `try_lock_exclusive` Unix → `true` : non compilé sous Windows. Sous Linux, seul un test où le dossier est verrouillé par ailleurs le verrait.
à faire : test de contention de M267 (`!try_lock_exclusive` sur un dossier tenu), sous Linux.
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 235 dans les sources figées)
fonction : `try_lock_exclusive`
mutation : replace try_lock_exclusive -> bool with true
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace try_lock_exclusive -> bool with true'`

```diff
@@ -227,19 +227,17 @@
 #[cfg(windows)]
 fn lock_exclusive(file: &File) -> std::io::Result<()> {
     lock_file(file, LOCKFILE_EXCLUSIVE_LOCK)
 }
 
 /// `false` when another live process already holds the directory.
 #[cfg(unix)]
 fn try_lock_exclusive(file: &File) -> bool {
-    use std::os::unix::io::AsRawFd;
-    // Safety: same descriptor rules as `lock_exclusive`. `LOCK_NB` returns at once.
-    unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) == 0 }
+    true /* ~ changed by cargo-mutants ~ */
 }
 
 #[cfg(windows)]
 fn try_lock_exclusive(file: &File) -> bool {
     lock_file(file, LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY).is_ok()
 }
 
 #[cfg(windows)]
```
</mutant>

<mutant id="M280" module="forms" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `cfg(unix)` non compilé dans la campagne Windows. Sous Linux, `a_stale_directory_no_process_holds_is_removed` le tue (le dossier n'est plus jamais balayé).
à faire : rejouer sous Linux ; rien à écrire.
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 235 dans les sources figées)
fonction : `try_lock_exclusive`
mutation : replace try_lock_exclusive -> bool with false
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace try_lock_exclusive -> bool with false'`

```diff
@@ -227,19 +227,17 @@
 #[cfg(windows)]
 fn lock_exclusive(file: &File) -> std::io::Result<()> {
     lock_file(file, LOCKFILE_EXCLUSIVE_LOCK)
 }
 
 /// `false` when another live process already holds the directory.
 #[cfg(unix)]
 fn try_lock_exclusive(file: &File) -> bool {
-    use std::os::unix::io::AsRawFd;
-    // Safety: same descriptor rules as `lock_exclusive`. `LOCK_NB` returns at once.
-    unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) == 0 }
+    false /* ~ changed by cargo-mutants ~ */
 }
 
 #[cfg(windows)]
 fn try_lock_exclusive(file: &File) -> bool {
     lock_file(file, LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY).is_ok()
 }
 
 #[cfg(windows)]
```
</mutant>

<mutant id="M281" module="forms" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : voir M280 (`== 0` inversé, `cfg(unix)` ; tué sous Linux par le test de balayage existant).
à faire : rejouer sous Linux.
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 237 dans les sources figées)
fonction : `try_lock_exclusive`
mutation : replace == with != in try_lock_exclusive
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace == with != in try_lock_exclusive'`

```diff
@@ -229,17 +229,17 @@
     lock_file(file, LOCKFILE_EXCLUSIVE_LOCK)
 }
 
 /// `false` when another live process already holds the directory.
 #[cfg(unix)]
 fn try_lock_exclusive(file: &File) -> bool {
     use std::os::unix::io::AsRawFd;
     // Safety: same descriptor rules as `lock_exclusive`. `LOCK_NB` returns at once.
-    unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) == 0 }
+    unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) != /* ~ changed by cargo-mutants ~ */ 0 }
 }
 
 #[cfg(windows)]
 fn try_lock_exclusive(file: &File) -> bool {
     lock_file(file, LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY).is_ok()
 }
 
 #[cfg(windows)]
```
</mutant>

<mutant id="M282" module="forms" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `LOCK_EX ^ LOCK_NB` = 2 ^ 4 = 6 = `LOCK_EX | LOCK_NB` (bits disjoints). De plus, le code n'est pas compilé sous Windows.
à faire : exclude_re : `replace \| with \^ in try_lock_exclusive` (couvre aussi M287)
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 237 dans les sources figées)
fonction : `try_lock_exclusive`
mutation : replace | with ^ in try_lock_exclusive
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace \| with \^ in try_lock_exclusive'`

```diff
@@ -229,17 +229,17 @@
     lock_file(file, LOCKFILE_EXCLUSIVE_LOCK)
 }
 
 /// `false` when another live process already holds the directory.
 #[cfg(unix)]
 fn try_lock_exclusive(file: &File) -> bool {
     use std::os::unix::io::AsRawFd;
     // Safety: same descriptor rules as `lock_exclusive`. `LOCK_NB` returns at once.
-    unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) == 0 }
+    unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX ^ /* ~ changed by cargo-mutants ~ */ libc::LOCK_NB) == 0 }
 }
 
 #[cfg(windows)]
 fn try_lock_exclusive(file: &File) -> bool {
     lock_file(file, LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY).is_ok()
 }
 
 #[cfg(windows)]
```
</mutant>

<mutant id="M283" module="forms" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `cfg(unix)` non compilé sous Windows. Sous Linux, `2 & 4 = 0` ferait échouer `flock(fd, 0)` (EINVAL) et le test de balayage existant le tuerait.
à faire : rejouer sous Linux.
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 237 dans les sources figées)
fonction : `try_lock_exclusive`
mutation : replace | with & in try_lock_exclusive
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace \| with & in try_lock_exclusive'`

```diff
@@ -229,17 +229,17 @@
     lock_file(file, LOCKFILE_EXCLUSIVE_LOCK)
 }
 
 /// `false` when another live process already holds the directory.
 #[cfg(unix)]
 fn try_lock_exclusive(file: &File) -> bool {
     use std::os::unix::io::AsRawFd;
     // Safety: same descriptor rules as `lock_exclusive`. `LOCK_NB` returns at once.
-    unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) == 0 }
+    unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX & /* ~ changed by cargo-mutants ~ */ libc::LOCK_NB) == 0 }
 }
 
 #[cfg(windows)]
 fn try_lock_exclusive(file: &File) -> bool {
     lock_file(file, LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY).is_ok()
 }
 
 #[cfg(windows)]
```
</mutant>

<mutant id="M284" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M267 (`try_lock_exclusive` Windows → `true`). Le balayage supprimerait alors le dossier d'un autre processus ; dans le même processus, seul `LIVE_STAGING` l'en empêche.
à faire : test de contention de M267.
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 242 dans les sources figées)
fonction : `try_lock_exclusive`
mutation : replace try_lock_exclusive -> bool with true
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace try_lock_exclusive -> bool with true'`

```diff
@@ -234,17 +234,17 @@
 fn try_lock_exclusive(file: &File) -> bool {
     use std::os::unix::io::AsRawFd;
     // Safety: same descriptor rules as `lock_exclusive`. `LOCK_NB` returns at once.
     unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) == 0 }
 }
 
 #[cfg(windows)]
 fn try_lock_exclusive(file: &File) -> bool {
-    lock_file(file, LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY).is_ok()
+    true /* ~ changed by cargo-mutants ~ */
 }
 
 #[cfg(windows)]
 const LOCKFILE_FAIL_IMMEDIATELY: u32 = 0x0000_0001;
 #[cfg(windows)]
 const LOCKFILE_EXCLUSIVE_LOCK: u32 = 0x0000_0002;
 
 #[cfg(windows)]
```
</mutant>

<mutant id="M285" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `2 & 1 = 0` demande un verrou partagé bloquant : sans contention, il réussit comme l'original ; sur un dossier tenu, il bloque au lieu de renvoyer `false`.
à faire : test de contention de M267 (le mutant y finira en délai, ce qui le compte comme détecté).
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 242 dans les sources figées)
fonction : `try_lock_exclusive`
mutation : replace | with & in try_lock_exclusive
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace \| with & in try_lock_exclusive'`

```diff
@@ -234,17 +234,17 @@
 fn try_lock_exclusive(file: &File) -> bool {
     use std::os::unix::io::AsRawFd;
     // Safety: same descriptor rules as `lock_exclusive`. `LOCK_NB` returns at once.
     unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) == 0 }
 }
 
 #[cfg(windows)]
 fn try_lock_exclusive(file: &File) -> bool {
-    lock_file(file, LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY).is_ok()
+    lock_file(file, LOCKFILE_EXCLUSIVE_LOCK & /* ~ changed by cargo-mutants ~ */ LOCKFILE_FAIL_IMMEDIATELY).is_ok()
 }
 
 #[cfg(windows)]
 const LOCKFILE_FAIL_IMMEDIATELY: u32 = 0x0000_0001;
 #[cfg(windows)]
 const LOCKFILE_EXCLUSIVE_LOCK: u32 = 0x0000_0002;
 
 #[cfg(windows)]
```
</mutant>

<mutant id="M286" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M267 (`lock_file` → `Ok(())` : `lock_exclusive` et `try_lock_exclusive` réussissent toujours).
à faire : test de contention de M267.
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 265 dans les sources figées)
fonction : `lock_file`
mutation : replace lock_file -> std::io::Result<()> with Ok(())
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace lock_file -> std::io::Result<\(\)> with Ok\(\(\)\)'`

```diff
@@ -257,39 +257,17 @@
         bytes_low: u32,
         bytes_high: u32,
         overlapped: *mut std::ffi::c_void,
     ) -> i32;
 }
 
 #[cfg(windows)]
 fn lock_file(file: &File, flags: u32) -> std::io::Result<()> {
-    use std::os::windows::io::AsRawHandle;
-    // Synchronous handle: a zeroed `OVERLAPPED` locks from offset 0. One byte is
-    // enough, provided every caller locks that same byte. The buffer is larger
-    // than `OVERLAPPED` on both 32-bit and 64-bit so the stack slot stays valid
-    // for the call.
-    let mut overlapped = [0u64; 4];
-    // Safety: `file` is an open handle. `overlapped` is live and aligned for the
-    // duration of the call. The kernel releases the lock when the handle closes.
-    let rc = unsafe {
-        LockFileEx(
-            file.as_raw_handle(),
-            flags,
-            0,
-            1,
-            0,
-            overlapped.as_mut_ptr().cast(),
-        )
-    };
-    if rc != 0 {
-        Ok(())
-    } else {
-        Err(Error::last_os_error())
-    }
+    Ok(()) /* ~ changed by cargo-mutants ~ */
 }
 
 /// Reads a multipart body: text fields as they are, files written to a
 /// `.staging-*` folder under `upload_dir` (their path as the value), each held
 /// to `max_upload_mb`. No CSRF check and no lease: only the tests use it, the
 /// request pipeline uses `parse_multipart_guarded`.
 #[cfg(test)]
 pub(crate) async fn parse_multipart(
```
</mutant>

<mutant id="M287" module="forms" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `LOCKFILE_EXCLUSIVE_LOCK ^ LOCKFILE_FAIL_IMMEDIATELY` = 2 ^ 1 = 3 = 2 | 1.
à faire : exclude_re de M282 (`replace \| with \^ in try_lock_exclusive`).
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 242 dans les sources figées)
fonction : `try_lock_exclusive`
mutation : replace | with ^ in try_lock_exclusive
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace \| with \^ in try_lock_exclusive'`

```diff
@@ -234,17 +234,17 @@
 fn try_lock_exclusive(file: &File) -> bool {
     use std::os::unix::io::AsRawFd;
     // Safety: same descriptor rules as `lock_exclusive`. `LOCK_NB` returns at once.
     unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) == 0 }
 }
 
 #[cfg(windows)]
 fn try_lock_exclusive(file: &File) -> bool {
-    lock_file(file, LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY).is_ok()
+    lock_file(file, LOCKFILE_EXCLUSIVE_LOCK ^ /* ~ changed by cargo-mutants ~ */ LOCKFILE_FAIL_IMMEDIATELY).is_ok()
 }
 
 #[cfg(windows)]
 const LOCKFILE_FAIL_IMMEDIATELY: u32 = 0x0000_0001;
 #[cfg(windows)]
 const LOCKFILE_EXCLUSIVE_LOCK: u32 = 0x0000_0002;
 
 #[cfg(windows)]
```
</mutant>

<mutant id="M288" module="forms" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : la différence ne porte que sur un fichier ordinaire nommé `.staging-*`, et il n'est pas supprimé non plus. Sous Windows, `open_staging_lock` échoue (pas de `.lock` dans un fichier) → `continue`. Sous Unix, `has_recent_staged_file` voit `read_dir` échouer et renvoie `true` → `continue`.
à faire : exclude_re : `replace \|\| with && in sweep_stale_staging`
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 553 dans les sources figées)
fonction : `sweep_stale_staging`
mutation : replace || with && in sweep_stale_staging
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace \|\| with && in sweep_stale_staging'`

```diff
@@ -545,17 +545,17 @@
         }
         let path = entry.path();
         if with_live(|live| live.contains(&path)) {
             continue;
         }
         let Ok(meta) = std::fs::symlink_metadata(&path) else {
             continue;
         };
-        if !meta.is_dir() || meta.file_type().is_symlink() {
+        if !meta.is_dir() && /* ~ changed by cargo-mutants ~ */ meta.file_type().is_symlink() {
             continue;
         }
         let Ok(file) = open_staging_lock(&path) else {
             continue;
         };
         if !try_lock_exclusive(&file) {
             continue;
         }
```
</mutant>

<mutant id="M289" module="forms" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : l'égalité exacte entre l'âge d'un fichier (en ns) et 3600 s n'est pas atteignable de façon déterministe.
à faire : exclude_re : `replace < with <= in has_recent_staged_file`
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 605 dans les sources figées)
fonction : `has_recent_staged_file`
mutation : replace < with <= in has_recent_staged_file
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace < with <= in has_recent_staged_file'`

```diff
@@ -597,17 +597,17 @@
         }
         let Ok(metadata) = entry.metadata().await else {
             return true;
         };
         match metadata.modified() {
             Ok(modified)
                 if modified
                     .elapsed()
-                    .is_ok_and(|age| age < DIRECT_UPLOAD_GRACE_PERIOD) =>
+                    .is_ok_and(|age| age <= /* ~ changed by cargo-mutants ~ */ DIRECT_UPLOAD_GRACE_PERIOD) =>
             {
                 return true;
             }
             Ok(_) => {}
             Err(_) => return true,
         }
     }
 }
```
</mutant>

<mutant id="M290" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `!=`, toute erreur multipart autre que 413 (corps mal formé, connexion coupée, normalement 400) devient `TooLarge` (413), et un vrai 413 devient `Status(413, …)`. Aucun test n'envoie de multipart mal formé, et les tests de taille passent par la limite du framework, pas par `multipart_error`.
à faire : dans `direct_parse_tests` : corps multipart tronqué (sans boundary final) → `parse_into` renvoie 400 et non 413.
</analyse>
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 642 dans les sources figées)
fonction : `multipart_error`
mutation : replace == with != in multipart_error
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace == with != in multipart_error'`

```diff
@@ -634,17 +634,17 @@
         format!("{uuid}.{ext}")
     }
 }
 
 /// A multipart error as a refusal: the body over its limit (413, from axum),
 /// or anything else (a cut connection, a malformed body).
 fn multipart_error(e: MultipartError) -> BodyRefusal {
     let status = e.status();
-    if status == StatusCode::PAYLOAD_TOO_LARGE {
+    if status != /* ~ changed by cargo-mutants ~ */ StatusCode::PAYLOAD_TOO_LARGE {
         return BodyRefusal::TooLarge(
             t(runique_i18n::keys::framework::forms::error::BODY_TOO_LARGE).into_owned(),
         );
     }
     BodyRefusal::Status(
         status,
         t(runique_i18n::keys::framework::forms::error::MULTIPART_STREAM).into_owned(),
     )
```
</mutant>

<mutant id="M291" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `||`, tout texte contenant « .staging- » est pris pour un chemin de staging et ignoré par `set_submitted_value` (le texte saisi est perdu). Le test existant (`a_text_field_never_shows_a_staged_path`) ne couvre que le cas positif.
à faire : dans `runique/tests/forms/` (ou le module de test de form_field.rs) : `TextField::text("t").set_submitted_value("voir .staging-notes")` → la valeur est conservée.
</analyse>
fichier : `runique/src/forms/traits/form_field.rs` (ligne 45 dans les sources figées)
fonction : `is_staged_path`
mutation : replace && with || in is_staged_path
rejouer : `cargo mutants -p runique -f runique/src/forms/traits/form_field.rs -F 'replace && with \|\| in is_staged_path'`

```diff
@@ -37,17 +37,17 @@
     fn get_field_config_mut(&mut self) -> &mut FieldConfig {
         self
     }
 }
 
 /// A file part sent under a text field's name: its value is the path the upload
 /// was staged at, which a re-rendered form would show back.
 pub(crate) fn is_staged_path(value: &str) -> bool {
-    value.contains(".staging-") && value.split(',').any(|part| is_staged_upload(part.trim()))
+    value.contains(".staging-") || /* ~ changed by cargo-mutants ~ */ value.split(',').any(|part| is_staged_upload(part.trim()))
 }
 
 /// Behavior every form field widget implements: validation, HTML rendering,
 /// and JSON serialization for client-side use. Most getters/setters have
 /// default implementations built on [`FieldAccess`]; only
 /// [`FormField::validate`] and [`FormField::render`] are field-type specific
 /// and have no default.
 #[async_trait]
```
</mutant>

<mutant id="M292" module="forms" verdict="délai">
<analyse>
catégorie : délai attendu
pourquoi : `i *= 1` laisse `i` à 0 : boucle infinie dans `__same_name` (fonction const).
à faire : rien.
</analyse>
fichier : `runique/src/forms/traits/form_entity.rs` (ligne 167 dans les sources figées)
fonction : `__same_name`
mutation : replace += with *= in __same_name
rejouer : `cargo mutants -p runique -f runique/src/forms/traits/form_entity.rs -F 'replace \+= with \*= in __same_name'`

```diff
@@ -159,12 +159,12 @@
     if a.len() != b.len() {
         return false;
     }
     let mut i = 0;
     while i < a.len() {
         if a[i] != b[i] {
             return false;
         }
-        i += 1;
+        i *= /* ~ changed by cargo-mutants ~ */ 1;
     }
     true
 }
```
</mutant>

<mutant id="M293" module="forms" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `Default::default()` et `FieldBounds::default()` sont le même appel.
à faire : exclude_re : `replace FormField::bounds -> FieldBounds with Default::default\(\)`
</analyse>
fichier : `runique/src/forms/traits/form_field.rs` (ligne 164 dans les sources figées)
fonction : `FormField::bounds`
mutation : replace FormField::bounds -> FieldBounds with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/forms/traits/form_field.rs -F 'replace FormField::bounds -> FieldBounds with Default::default\(\)'`

```diff
@@ -156,17 +156,17 @@
     /// Holds an integer field to what its Rust column type can store. `false`
     /// if this isn't an integer field.
     fn set_type_bounds(&mut self, _min: i128, _max: i128) -> bool {
         false
     }
 
     /// The lengths or values this field accepts; none by default.
     fn bounds(&self) -> FieldBounds {
-        FieldBounds::default()
+        Default::default() /* ~ changed by cargo-mutants ~ */
     }
 
     /// Lowers the accepted upload size to the column's, if the field allows more.
     fn cap_max_size(&mut self, _bytes: u64) {}
 
     /// Model-defined ceiling for max_size (file fields only). None for other field types.
     fn model_max_size(&self) -> Option<u64> {
         None
```
</mutant>

<mutant id="M294" module="forms" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : rien ne vérifie le défaut `allow_get = false` : tous les tests GET surchargent `allow_get`. Le mutant ferait valider un formulaire par simple GET forgé, sans CSRF (protection explicite de password.rs).
à faire : dans `runique/tests/forms/test_validation_form.rs` : formulaire sans surcharge (ex. `PriceForm`), GET avec son nom et des données valides → `ValidationForm::try_form` renvoie `Err`.
</analyse>
fichier : `runique/src/forms/traits/runique_form.rs` (ligne 216 dans les sources figées)
fonction : `RuniqueForm::allow_get`
mutation : replace RuniqueForm::allow_get -> bool with true
rejouer : `cargo mutants -p runique -f runique/src/forms/traits/runique_form.rs -F 'replace RuniqueForm::allow_get -> bool with true'`

```diff
@@ -208,17 +208,17 @@
     /// A read-only GET search/filter form is the one legitimate case that
     /// *should* auto-validate — override explicitly:
     /// ```ignore
     /// fn allow_get(&self, _request: &Request) -> bool {
     ///     self.is_submitted()
     /// }
     /// ```
     fn allow_get(&self, _request: &Request) -> bool {
-        false
+        true /* ~ changed by cargo-mutants ~ */
     }
 
     /// Whether [`ValidationForm`](crate::forms::ValidationForm) should attempt
     /// validation on a POST-class request (POST, PUT, PATCH, DELETE, CONNECT).
     /// Default: reuses [`is_submitted`](Self::is_submitted) — effectively
     /// always `true`, since these methods are always submissions regardless
     /// of field content.
     fn allow_post(&self, _request: &Request) -> bool {
```
</mutant>

<mutant id="M295" module="forms" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `try_form` exige ensuite `is_valid()`, qui renvoie `false` si `!is_submitted()`. Remplacer `is_submitted()` par `true` ne change donc pas le résultat.
à faire : exclude_re : `replace RuniqueForm::allow_post -> bool with true`
</analyse>
fichier : `runique/src/forms/traits/runique_form.rs` (ligne 225 dans les sources figées)
fonction : `RuniqueForm::allow_post`
mutation : replace RuniqueForm::allow_post -> bool with true
rejouer : `cargo mutants -p runique -f runique/src/forms/traits/runique_form.rs -F 'replace RuniqueForm::allow_post -> bool with true'`

```diff
@@ -217,17 +217,17 @@
     }
 
     /// Whether [`ValidationForm`](crate::forms::ValidationForm) should attempt
     /// validation on a POST-class request (POST, PUT, PATCH, DELETE, CONNECT).
     /// Default: reuses [`is_submitted`](Self::is_submitted) — effectively
     /// always `true`, since these methods are always submissions regardless
     /// of field content.
     fn allow_post(&self, _request: &Request) -> bool {
-        self.is_submitted()
+        true /* ~ changed by cargo-mutants ~ */
     }
 
     async fn is_valid(&mut self) -> bool {
         // If the form has no submitted data (e.g. first GET with no params), return false
         // without setting any field errors. This prevents showing validation errors on the
         // initial page load, and lets GET search forms fall through to their else branch
         // cleanly. Note: Forms::is_valid() (sync) does not have this guard.
         // A form that was not submitted also leaves staged files alone: they belong
```
</mutant>

<mutant id="M296" module="http" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `Drop for Request` ne fait que `take()` sur `prisme.staging` (`Option<Arc<StagingDir>>`) ; sans lui, ce champ est quand même libéré juste après, avec le reste de la structure. Seul l'ordre de libération des champs change, et rien ne s'observe entre les deux.
à faire : supprimer l'`impl Drop` (elle empêche en plus de déplacer des champs hors de `Request`) ; sinon `exclude_re = 'replace <impl Drop for Request>::drop with \(\)'`.
</analyse>
fichier : `runique/src/http/request.rs` (ligne 84 dans les sources figées)
fonction : `<impl Drop for Request>::drop`
mutation : replace <impl Drop for Request>::drop with ()
rejouer : `cargo mutants -p runique -f runique/src/http/request.rs -F 'replace <impl Drop for Request>::drop with \(\)'`

```diff
@@ -76,17 +76,17 @@
     pub(crate) admin_constraint: Option<CurrentUser>,
 }
 
 impl Drop for Request {
     fn drop(&mut self) {
         // The handler has returned: every form has either moved its files out
         // or discarded them. Releasing the directory here removes what is left.
         // A cloned request still holds its own `Arc` until that clone drops too.
-        drop(self.prisme.staging.take());
+        () /* ~ changed by cargo-mutants ~ */
     }
 }
 
 impl<S> FromRequest<S> for Request
 where
     S: Send + Sync,
 {
     type Rejection = Response;
```
</mutant>

<mutant id="M297" module="http" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : `sent` ne choisit que le motif tracé par `log_refusal` (MISMATCH ou MISSING) ; `force_invalid` et le message d'erreur sont les mêmes dans les deux cas.
à faire : rien.
</analyse>
fichier : `runique/src/http/request.rs` (ligne 482 dans les sources figées)
fonction : `Request::form`
mutation : replace || with && in Request::form
rejouer : `cargo mutants -p runique -f runique/src/http/request.rs -F 'replace \|\| with && in Request::form'`

```diff
@@ -474,17 +474,17 @@
         // `force_invalid` short-circuits `Forms::is_valid()` before field validation
         // ever runs — `HiddenField::validate()`'s own CSRF branch (`csrf.missing`/
         // `csrf.invalid`) never fires this way, and never did (its `expected_value`
         // is set by nothing outside unit tests). Push a message here directly so a
         // failed submission isn't silently indistinguishable from an untouched form —
         // reuses the same key already shown by the admin CSRF check (`admin/router/routes.rs`).
         if csrf_required(&self.method) && !self.prisme.csrf_valid {
             let sent = self.prisme.data.contains_key(CSRF_TOKEN_KEY)
-                || self.headers.contains_key("x-csrf-token");
+                && /* ~ changed by cargo-mutants ~ */ self.headers.contains_key("x-csrf-token");
             log_refusal(
                 name,
                 if sent {
                     runique_i18n::keys::framework::csrf::log::REASON_FORM_MISMATCH
                 } else {
                     runique_i18n::keys::framework::csrf::log::REASON_FORM_MISSING
                 },
             );
```
</mutant>

<mutant id="M298" module="http" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : mutation dans `load_user_rights_tests` ; sans `id`, SQLite attribue de toute façon 1 puis 2, les mêmes valeurs que `pk(1)` et `pk(2)`. cargo-mutants ne reconnaît pas `#[cfg(all(test, feature = "sqlite"))]` comme code de test (il ne saute que `#[cfg(test)]`).
à faire : écrire `#[cfg(test)] mod load_user_rights_tests { #![cfg(feature = "sqlite")] … }`, ou `exclude_re = 'in load_user_rights_tests::'`.
</analyse>
fichier : `runique/src/http/request.rs` (ligne 717 dans les sources figées)
fonction : `load_user_rights_tests::request`
mutation : delete field id from struct user::ActiveModel expression in load_user_rights_tests::request
rejouer : `cargo mutants -p runique -f runique/src/http/request.rs -F 'delete field id from struct user::ActiveModel expression in load_user_rights_tests::request'`

```diff
@@ -709,17 +709,17 @@
         conn.execute(&schema.create_table_from_entity(user_groups::Entity))
             .await
             .unwrap();
         conn.execute(&schema.create_table_from_entity(group_rights::Entity))
             .await
             .unwrap();
         for n in [1, 2] {
             user::ActiveModel {
-                id: Set(pk(n)),
+                 /* ~ changed by cargo-mutants ~ */
                 username: Set(format!("account{n}")),
                 email: Set(format!("account{n}@example.com")),
                 password: Set("x".into()),
                 is_active: Set(true),
                 is_dirigeant: Set(false),
                 is_admin: Set(true),
                 is_superuser: Set(false),
                 ..Default::default()
```
</mutant>

<mutant id="M299" module="log" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `subscriber_level(..)` muté renvoie une config vide et efface tout ce qui a été réglé avant. Le test `test_subscriber_level_builder` ne vérifie rien (simple `drop`).
à faire : dans `runique/tests/utils/test_runique_log.rs`, `RuniqueLog::new().db(|d| d.connect(Level::INFO)).subscriber_level("info")` doit garder `log.db...connect == Some(Level::INFO)`. Dans `log/mod.rs`, un test de module peut aussi vérifier `subscriber_level == Some("info")`.
</analyse>
fichier : `runique/src/log/mod.rs` (ligne 115 dans les sources figées)
fonction : `RuniqueLog::subscriber_level`
mutation : replace RuniqueLog::subscriber_level -> Self with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/log/mod.rs -F 'replace RuniqueLog::subscriber_level -> Self with Default::default\(\)'`

```diff
@@ -107,18 +107,17 @@
     pub fn new() -> Self {
         Self::default()
     }
 
     /// Overrides the tracing subscriber level.
     /// `RUST_LOG` always has priority over this value.
     #[must_use]
     pub fn subscriber_level(mut self, level: impl Into<String>) -> Self {
-        self.subscriber_level = Some(level.into());
-        self
+        Default::default() /* ~ changed by cargo-mutants ~ */
     }
 
     /// Adds a log destination. Repeatable — outputs are cumulative.
     ///
     /// With no `output`, logs go to a single colored `Stdout`. The
     /// `RUNIQUE_LOG_FILE` env var adds a file output at runtime without recompiling.
     ///
     /// ```rust,ignore
```
</mutant>

<mutant id="M300" module="log" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `external()` muté renvoie `Default` (`external = false`). Le test `external_installs_no_subscriber` passe quand même, car une sortie Stdout ne donne jamais de guard.
à faire : `RuniqueLog::new().db(|d| d.connect(Level::INFO)).external()` doit garder `db`. Dans le `mod tests` de `log/mod.rs`, ajouter `assert!(RuniqueLog::new().external().external)`.
</analyse>
fichier : `runique/src/log/mod.rs` (ligne 157 dans les sources figées)
fonction : `RuniqueLog::external`
mutation : replace RuniqueLog::external -> Self with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/log/mod.rs -F 'replace RuniqueLog::external -> Self with Default::default\(\)'`

```diff
@@ -149,18 +149,17 @@
     ///
     /// RuniqueApp::builder(config)
     ///     .with_log(|l| l.external())
     ///     .build().await?
     ///     .run().await
     /// ```
     #[must_use]
     pub fn external(mut self) -> Self {
-        self.external = true;
-        self
+        Default::default() /* ~ changed by cargo-mutants ~ */
     }
 
     /// Keeps only the channels set here: `DEBUG` and `RUNIQUE_ENV` no longer
     /// turn any channel on by themselves.
     ///
     /// ```rust,ignore
     /// .with_log(|l| l.manual().auth(|a| a.login(LogLevel::INFO)))
     /// ```
```
</mutant>

<mutant id="M301" module="log" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : la condition ne commande qu'un `tracing::warn!` (EXTERNAL_OUTPUTS_IGNORED). Le `return` de `external` est piloté par la ligne suivante.
à faire : rien
</analyse>
fichier : `runique/src/log/mod.rs` (ligne 269 dans les sources figées)
fonction : `RuniqueLog::init_subscriber`
mutation : replace && with || in RuniqueLog::init_subscriber
rejouer : `cargo mutants -p runique -f runique/src/log/mod.rs -F 'replace && with \|\| in RuniqueLog::init_subscriber'`

```diff
@@ -261,17 +261,17 @@
     /// guards. Called automatically by `build()` — no effect if already initialized.
     ///
     /// The returned [`WorkerGuard`]s keep the non-blocking file-writer threads
     /// alive: they **must** be held for the lifetime of the app (stored in
     /// `RuniqueApp`), otherwise buffered log lines are dropped on shutdown.
     #[must_use]
     pub fn init_subscriber(&self) -> Vec<WorkerGuard> {
         // The application owns the subscriber: install nothing, keep emitting.
-        if self.external && !self.outputs.is_empty() {
+        if self.external || /* ~ changed by cargo-mutants ~ */ !self.outputs.is_empty() {
             tracing::warn!(
                 "{}",
                 crate::translation::t(
                     runique_i18n::keys::framework::build::error::EXTERNAL_OUTPUTS_IGNORED
                 )
             );
         }
         if self.external {
```
</mutant>

<mutant id="M302" module="log" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : un `init_subscriber` vide n'installe aucun subscriber et ne rend aucun guard de fichier. Les tests se contentent de vérifier l'absence de panique. Le subscriber global ne s'installe qu'une fois par processus, et un autre test du binaire l'installe déjà : c'est difficile à tester.
à faire : écrire un binaire de test dédié (par exemple `runique/tests/log_file_output.rs`, un seul test) : `RuniqueLog::new().output(LogOutput::file(tmp)).init_subscriber()` doit rendre 1 guard ; un `tracing::warn!`, puis `drop(guards)`, et le fichier doit contenir la ligne.
</analyse>
fichier : `runique/src/log/mod.rs` (ligne 269 dans les sources figées)
fonction : `RuniqueLog::init_subscriber`
mutation : replace RuniqueLog::init_subscriber -> Vec<WorkerGuard> with vec![]
rejouer : `cargo mutants -p runique -f runique/src/log/mod.rs -F 'replace RuniqueLog::init_subscriber -> Vec<WorkerGuard> with vec!\[\]'`

```diff
@@ -261,75 +261,17 @@
     /// guards. Called automatically by `build()` — no effect if already initialized.
     ///
     /// The returned [`WorkerGuard`]s keep the non-blocking file-writer threads
     /// alive: they **must** be held for the lifetime of the app (stored in
     /// `RuniqueApp`), otherwise buffered log lines are dropped on shutdown.
     #[must_use]
     pub fn init_subscriber(&self) -> Vec<WorkerGuard> {
         // The application owns the subscriber: install nothing, keep emitting.
-        if self.external && !self.outputs.is_empty() {
-            tracing::warn!(
-                "{}",
-                crate::translation::t(
-                    runique_i18n::keys::framework::build::error::EXTERNAL_OUTPUTS_IGNORED
-                )
-            );
-        }
-        if self.external {
-            return Vec::new();
-        }
-
-        // `DEBUG=true` has to let its channels through in production too.
-        let default = self.subscriber_level.as_deref().unwrap_or_else(|| {
-            if is_dev() || is_debug() {
-                "debug"
-            } else {
-                "warn"
-            }
-        });
-
-        let filter =
-            std::env::var("RUST_LOG").map_or_else(|_| EnvFilter::new(default), EnvFilter::new);
-
-        // Configured outputs, defaulting to a single stdout. The RUNIQUE_LOG_FILE
-        // env var adds a file output at runtime (ops override, no recompile).
-        let mut outputs = if self.outputs.is_empty() {
-            vec![LogOutput::Stdout]
-        } else {
-            self.outputs.clone()
-        };
-        if let Ok(path) = std::env::var("RUNIQUE_LOG_FILE")
-            && !path.is_empty()
-        {
-            outputs.push(LogOutput::file(path));
-        }
-
-        let (layers, guards) = Self::build_layers(outputs);
-
-        let already_installed = tracing_subscriber::registry()
-            .with(layers)
-            .with(filter)
-            .try_init()
-            .is_err();
-
-        // A global tracing subscriber can only be set once per process, and the library
-        // forbids replacing it. If the host app already installed one, Runique's config
-        // is inactive — surface it instead of failing silently (the warning is captured
-        // by the already-installed subscriber).
-        if already_installed {
-            tracing::warn!(
-                "{}",
-                crate::translation::t(
-                    runique_i18n::keys::framework::build::error::SUBSCRIBER_ALREADY_INSTALLED
-                )
-            );
-            return Vec::new();
-        }
-        guards
+        vec![] /* ~ changed by cargo-mutants ~ */
     }
 
     /// Builds one `fmt` layer per output plus the matching non-blocking file
     /// guards. Split out from [`init_subscriber`](Self::init_subscriber) so it can
     /// be exercised with a thread-local subscriber in tests (the global one can
     /// only be installed once per process).
     fn build_layers(
         outputs: Vec<LogOutput>,
```
</mutant>

<mutant id="M303" module="log" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M301.
à faire : rien
</analyse>
fichier : `runique/src/log/mod.rs` (ligne 269 dans les sources figées)
fonction : `RuniqueLog::init_subscriber`
mutation : delete ! in RuniqueLog::init_subscriber
rejouer : `cargo mutants -p runique -f runique/src/log/mod.rs -F 'delete ! in RuniqueLog::init_subscriber'`

```diff
@@ -261,17 +261,17 @@
     /// guards. Called automatically by `build()` — no effect if already initialized.
     ///
     /// The returned [`WorkerGuard`]s keep the non-blocking file-writer threads
     /// alive: they **must** be held for the lifetime of the app (stored in
     /// `RuniqueApp`), otherwise buffered log lines are dropped on shutdown.
     #[must_use]
     pub fn init_subscriber(&self) -> Vec<WorkerGuard> {
         // The application owns the subscriber: install nothing, keep emitting.
-        if self.external && !self.outputs.is_empty() {
+        if self.external &&  /* ~ changed by cargo-mutants ~ */self.outputs.is_empty() {
             tracing::warn!(
                 "{}",
                 crate::translation::t(
                     runique_i18n::keys::framework::build::error::EXTERNAL_OUTPUTS_IGNORED
                 )
             );
         }
         if self.external {
```
</mutant>

<mutant id="M304" module="log" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `&&`, `RUNIQUE_ENV=dev` sans `DEBUG` (ou l'inverse) donne le niveau par défaut `warn` au lieu de `debug`. C'est observable, mais seulement avec le subscriber global et des `LazyLock` lus une fois par processus.
à faire : extraire `fn default_level(dev: bool, debug: bool) -> &'static str` (sur le modèle de `dev_from`/`debug_from`) et la tester sur les 4 combinaisons : `(true,false)` et `(false,true)` doivent donner `"debug"`.
</analyse>
fichier : `runique/src/log/mod.rs` (ligne 283 dans les sources figées)
fonction : `RuniqueLog::init_subscriber`
mutation : replace || with && in RuniqueLog::init_subscriber
rejouer : `cargo mutants -p runique -f runique/src/log/mod.rs -F 'replace \|\| with && in RuniqueLog::init_subscriber'`

```diff
@@ -275,17 +275,17 @@
             );
         }
         if self.external {
             return Vec::new();
         }
 
         // `DEBUG=true` has to let its channels through in production too.
         let default = self.subscriber_level.as_deref().unwrap_or_else(|| {
-            if is_dev() || is_debug() {
+            if is_dev() && /* ~ changed by cargo-mutants ~ */ is_debug() {
                 "debug"
             } else {
                 "warn"
             }
         });
 
         let filter =
             std::env::var("RUST_LOG").map_or_else(|_| EnvFilter::new(default), EnvFilter::new);
```
</mutant>

<mutant id="M305" module="log" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : la mutation inverse la condition : un `RUNIQUE_LOG_FILE` non vide n'ajoute plus de sortie fichier. Rien ne teste cette variable.
à faire : extraire la construction de la liste de sorties (`fn outputs(&self, env_file: Option<String>) -> Vec<LogOutput>`). Le test : `Some("x.log")` donne 2 sorties, `Some("")` en donne 1. Autre option : le binaire dédié de M302 avec `RUNIQUE_LOG_FILE` réglé, qui doit rendre 1 guard.
</analyse>
fichier : `runique/src/log/mod.rs` (ligne 301 dans les sources figées)
fonction : `RuniqueLog::init_subscriber`
mutation : delete ! in RuniqueLog::init_subscriber
rejouer : `cargo mutants -p runique -f runique/src/log/mod.rs -F 'delete ! in RuniqueLog::init_subscriber'`

```diff
@@ -293,17 +293,17 @@
         // Configured outputs, defaulting to a single stdout. The RUNIQUE_LOG_FILE
         // env var adds a file output at runtime (ops override, no recompile).
         let mut outputs = if self.outputs.is_empty() {
             vec![LogOutput::Stdout]
         } else {
             self.outputs.clone()
         };
         if let Ok(path) = std::env::var("RUNIQUE_LOG_FILE")
-            && !path.is_empty()
+            &&  /* ~ changed by cargo-mutants ~ */path.is_empty()
         {
             outputs.push(LogOutput::file(path));
         }
 
         let (layers, guards) = Self::build_layers(outputs);
 
         let already_installed = tracing_subscriber::registry()
             .with(layers)
```
</mutant>

<mutant id="M306" module="log" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `admin(..)` muté efface toute la config, et aucun test ne lit `log.admin`.
à faire : dans `test_runique_log.rs`, `RuniqueLog::new().db(|d| d.connect(Level::INFO)).admin(|a| a.crud(Level::INFO))` : vérifier `admin...crud == Some(INFO)` et `db` toujours présent.
</analyse>
fichier : `runique/src/log/mod.rs` (ligne 413 dans les sources figées)
fonction : `RuniqueLog::admin`
mutation : replace RuniqueLog::admin -> Self with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/log/mod.rs -F 'replace RuniqueLog::admin -> Self with Default::default\(\)'`

```diff
@@ -405,18 +405,17 @@
     pub fn auth(mut self, f: impl FnOnce(AuthTracing) -> AuthTracing) -> Self {
         self.auth = Some(f(self.auth.take().unwrap_or_default()));
         self
     }
 
     /// Configures admin panel tracing.
     #[must_use]
     pub fn admin(mut self, f: impl FnOnce(AdminTracing) -> AdminTracing) -> Self {
-        self.admin = Some(f(self.admin.take().unwrap_or_default()));
-        self
+        Default::default() /* ~ changed by cargo-mutants ~ */
     }
 
     /// Configures database tracing.
     #[must_use]
     pub fn db(mut self, f: impl FnOnce(DbTracing) -> DbTracing) -> Self {
         self.db = Some(f(self.db.take().unwrap_or_default()));
         self
     }
```
</mutant>

<mutant id="M307" module="log" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M306, ici pour `templates`.
à faire : `RuniqueLog::new().templates(|t| t.load(Level::INFO))` doit donner `log.templates...load == Some(Level::INFO)`.
</analyse>
fichier : `runique/src/log/mod.rs` (ligne 441 dans les sources figées)
fonction : `RuniqueLog::templates`
mutation : replace RuniqueLog::templates -> Self with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/log/mod.rs -F 'replace RuniqueLog::templates -> Self with Default::default\(\)'`

```diff
@@ -433,18 +433,17 @@
     pub fn migration(mut self, f: impl FnOnce(MigrationTracing) -> MigrationTracing) -> Self {
         self.migration = Some(f(self.migration.take().unwrap_or_default()));
         self
     }
 
     /// Configures template engine tracing.
     #[must_use]
     pub fn templates(mut self, f: impl FnOnce(TemplatesTracing) -> TemplatesTracing) -> Self {
-        self.templates = Some(f(self.templates.take().unwrap_or_default()));
-        self
+        Default::default() /* ~ changed by cargo-mutants ~ */
     }
 
     /// Configures HTTP error-handling tracing.
     #[must_use]
     pub fn errors(mut self, f: impl FnOnce(ErrorsTracing) -> ErrorsTracing) -> Self {
         self.errors = Some(f(self.errors.take().unwrap_or_default()));
         self
     }
```
</mutant>

<mutant id="M308" module="log" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `!` supprimé, `dev()` active tous les canaux hors développement et n'active rien en développement. `test_dev_does_not_panic` n'assure rien.
à faire : `let log = RuniqueLog::new().dev(); assert_eq!(log.forms.is_some(), runique::config::env::is_dev());` (vrai quel que soit l'environnement de test, si `is_dev` est accessible depuis les tests).
</analyse>
fichier : `runique/src/log/mod.rs` (ligne 471 dans les sources figées)
fonction : `RuniqueLog::dev`
mutation : delete ! in RuniqueLog::dev
rejouer : `cargo mutants -p runique -f runique/src/log/mod.rs -F 'delete ! in RuniqueLog::dev'`

```diff
@@ -463,17 +463,17 @@
     ///
     /// ```rust,ignore
     /// .with_log(|l| l.dev())
     /// // or with override
     /// .with_log(|l| l.dev().db(|d| d.connect(LogLevel::INFO)))
     /// ```
     #[must_use]
     pub fn dev(self) -> Self {
-        if !is_dev() {
+        if  /* ~ changed by cargo-mutants ~ */is_dev() {
             return self;
         }
         self.forms(|f| f.dev())
             .middleware(|m| m.dev())
             .session(|s| s.dev())
             .auth(|a| a.dev())
             .admin(|a| a.dev())
             .db(|d| d.dev())
```
</mutant>

<mutant id="M309" module="log" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `dev()` muté renvoie `Default`. Hors développement, l'original rend `self` intact, donc une config déjà réglée est perdue avec la mutation.
à faire : `RuniqueLog::new().db(|d| d.connect(Level::WARN)).dev()` doit garder `log.db.is_some()`, que l'on soit en développement ou non.
</analyse>
fichier : `runique/src/log/mod.rs` (ligne 471 dans les sources figées)
fonction : `RuniqueLog::dev`
mutation : replace RuniqueLog::dev -> Self with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/log/mod.rs -F 'replace RuniqueLog::dev -> Self with Default::default\(\)'`

```diff
@@ -463,30 +463,17 @@
     ///
     /// ```rust,ignore
     /// .with_log(|l| l.dev())
     /// // or with override
     /// .with_log(|l| l.dev().db(|d| d.connect(LogLevel::INFO)))
     /// ```
     #[must_use]
     pub fn dev(self) -> Self {
-        if !is_dev() {
-            return self;
-        }
-        self.forms(|f| f.dev())
-            .middleware(|m| m.dev())
-            .session(|s| s.dev())
-            .auth(|a| a.dev())
-            .admin(|a| a.dev())
-            .db(|d| d.dev())
-            .mailer(|m| m.dev())
-            .migration(|m| m.dev())
-            .templates(|t| t.dev())
-            .errors(|e| e.dev())
-            .builder(|b| b.dev())
+        Default::default() /* ~ changed by cargo-mutants ~ */
     }
 }
 
 static LOG_CONFIG: Mutex<Option<Arc<RuniqueLog>>> = Mutex::new(None);
 
 /// Initializes the log configuration — called once during `build()`.
 /// Silent no-op if already initialized.
 pub fn log_init(config: RuniqueLog) {
```
</mutant>

<mutant id="M310" module="log" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `init_logging` (CLI) muté n'installe plus rien. Le seul test, `init_logging_does_not_panic`, ne vérifie rien, et le binaire de test a déjà un subscriber global.
à faire : voir M302 : binaire dédié avec `RUNIQUE_LOG_FILE` réglé ; `init_logging()` doit rendre 1 guard.
</analyse>
fichier : `runique/src/log/init.rs` (ligne 13 dans les sources figées)
fonction : `init_logging`
mutation : replace init_logging -> Vec<WorkerGuard> with vec![]
rejouer : `cargo mutants -p runique -f runique/src/log/init.rs -F 'replace init_logging -> Vec<WorkerGuard> with vec!\[\]'`

```diff
@@ -5,10 +5,10 @@
 /// Initializes the tracing subscriber with default parameters.
 /// Used by the Runique CLI — web applications don't need to call it
 /// (the builder does it automatically via `RuniqueLog::init_subscriber`).
 ///
 /// Returns the file-writer guards: the caller must keep them alive (bind to a
 /// variable that lives until the program exits) or buffered file logs are lost.
 #[must_use]
 pub fn init_logging() -> Vec<WorkerGuard> {
-    RuniqueLog::default().init_subscriber()
+    vec![] /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M311" module="log" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : un champ `u64` n'arrive plus au `LogSink`. `sink_records_text_and_boolean_fields` ne couvre que str et bool.
à faire : dans `log/mod.rs`, étendre ce test (même montage `build_layers` + `with_default`) avec `tracing::info!(n = 42u64, x = 1.5f64, "m")`. Attendre `("n","42")` et `("x","1.5")`.
</analyse>
fichier : `runique/src/log/output.rs` (ligne 216 dans les sources figées)
fonction : `<impl Visit for RecordVisitor>::record_u64`
mutation : replace <impl Visit for RecordVisitor>::record_u64 with ()
rejouer : `cargo mutants -p runique -f runique/src/log/output.rs -F 'replace <impl Visit for RecordVisitor>::record_u64 with \(\)'`

```diff
@@ -208,17 +208,17 @@
         self.fields.push((field.name(), value.to_string()));
     }
 
     fn record_i64(&mut self, field: &Field, value: i64) {
         self.fields.push((field.name(), value.to_string()));
     }
 
     fn record_u64(&mut self, field: &Field, value: u64) {
-        self.fields.push((field.name(), value.to_string()));
+        () /* ~ changed by cargo-mutants ~ */
     }
 
     fn record_bool(&mut self, field: &Field, value: bool) {
         self.fields.push((field.name(), value.to_string()));
     }
 
     fn record_f64(&mut self, field: &Field, value: f64) {
         self.fields.push((field.name(), value.to_string()));
```
</mutant>

<mutant id="M312" module="log" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M311, ici pour un champ `f64`.
à faire : voir M311.
</analyse>
fichier : `runique/src/log/output.rs` (ligne 224 dans les sources figées)
fonction : `<impl Visit for RecordVisitor>::record_f64`
mutation : replace <impl Visit for RecordVisitor>::record_f64 with ()
rejouer : `cargo mutants -p runique -f runique/src/log/output.rs -F 'replace <impl Visit for RecordVisitor>::record_f64 with \(\)'`

```diff
@@ -216,11 +216,11 @@
         self.fields.push((field.name(), value.to_string()));
     }
 
     fn record_bool(&mut self, field: &Field, value: bool) {
         self.fields.push((field.name(), value.to_string()));
     }
 
     fn record_f64(&mut self, field: &Field, value: f64) {
-        self.fields.push((field.name(), value.to_string()));
+        () /* ~ changed by cargo-mutants ~ */
     }
 }
```
</mutant>

<mutant id="M313" module="middleware" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `custom()` vaut littéralement `Self::default()`, et `Default::default()` donne la même valeur.
à faire : exclude_re `'replace MiddlewareConfig::custom -> Self with Default::default\(\)'`
</analyse>
fichier : `runique/src/middleware/config/mod.rs` (ligne 105 dans les sources figées)
fonction : `MiddlewareConfig::custom`
mutation : replace MiddlewareConfig::custom -> Self with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/middleware/config/mod.rs -F 'replace MiddlewareConfig::custom -> Self with Default::default\(\)'`

```diff
@@ -97,17 +97,17 @@
             enable_debug_errors: true,
             enable_cache: true,
             exclusive_login: false,
         }
     }
 
     /// Builder pattern for customization
     pub fn custom() -> Self {
-        Self::default()
+        Default::default() /* ~ changed by cargo-mutants ~ */
     }
 
     // Chainable methods for fine-grained configuration
 
     /// Enables or disables debug error pages (4xx/5xx intercepted by `error_handler`).
     #[must_use]
     pub fn with_debug_errors(mut self, enable: bool) -> Self {
         self.enable_debug_errors = enable;
```
</mutant>

<mutant id="M314" module="middleware" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `production()` construit exactement les mêmes champs que `impl Default` (true, true, true, false).
à faire : exclude_re `'replace MiddlewareConfig::production -> Self with Default::default\(\)'`
</analyse>
fichier : `runique/src/middleware/config/mod.rs` (ligne 75 dans les sources figées)
fonction : `MiddlewareConfig::production`
mutation : replace MiddlewareConfig::production -> Self with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/middleware/config/mod.rs -F 'replace MiddlewareConfig::production -> Self with Default::default\(\)'`

```diff
@@ -67,22 +67,17 @@
             enable_debug_errors: true, // always mounted — config.debug handles content
             enable_cache: !dev_from(std::env::var("RUNIQUE_ENV").ok().as_deref()),
             exclusive_login: false,
         }
     }
 
     /// Configuration for production (maximum security)
     pub fn production() -> Self {
-        Self {
-            enable_host_validation: true,
-            enable_debug_errors: true,
-            enable_cache: true,
-            exclusive_login: false,
-        }
+        Default::default() /* ~ changed by cargo-mutants ~ */
     }
 
     /// Configuration for development (more permissive)
     pub fn development() -> Self {
         Self {
             enable_host_validation: false,
             enable_debug_errors: true,
             enable_cache: false,
```
</mutant>

<mutant id="M315" module="middleware" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `api()` est champ pour champ identique à `Default`. À noter : le préréglage « API (minimal) » est donc le même que production, ce qui mérite peut-être une revue de conception.
à faire : exclude_re `'replace MiddlewareConfig::api -> Self with Default::default\(\)'`
</analyse>
fichier : `runique/src/middleware/config/mod.rs` (ligne 95 dans les sources figées)
fonction : `MiddlewareConfig::api`
mutation : replace MiddlewareConfig::api -> Self with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/middleware/config/mod.rs -F 'replace MiddlewareConfig::api -> Self with Default::default\(\)'`

```diff
@@ -87,22 +87,17 @@
             enable_debug_errors: true,
             enable_cache: false,
             exclusive_login: false,
         }
     }
 
     /// Configuration for API (minimal)
     pub fn api() -> Self {
-        Self {
-            enable_host_validation: true,
-            enable_debug_errors: true,
-            enable_cache: true,
-            exclusive_login: false,
-        }
+        Default::default() /* ~ changed by cargo-mutants ~ */
     }
 
     /// Builder pattern for customization
     pub fn custom() -> Self {
         Self::default()
     }
 
     // Chainable methods for fine-grained configuration
```
</mutant>

<mutant id="M316" module="middleware" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `status_icon` est injecté dans le contexte (`error_icon`) et rendu dans `errors/status.html` (`<div id="error-icon">`). L'icône est donc visible dans le corps HTML, et aucun test ne la vérifie. Priorité faible.
à faire : dans `runique/tests/middleware/test_errors.rs`, une route inconnue (404 rendue par `error_handler`) doit avoir un corps contenant `🔍`. Un handler qui renvoie `StatusCode::SERVICE_UNAVAILABLE` doit donner un corps contenant `⏳`, et un 403 `⚠️`.
</analyse>
fichier : `runique/src/middleware/errors/error.rs` (ligne 296 dans les sources figées)
fonction : `status_icon`
mutation : replace status_icon -> &'static str with "xyzzy"
rejouer : `cargo mutants -p runique -f runique/src/middleware/errors/error.rs -F 'replace status_icon -> &'static str with "xyzzy"'`

```diff
@@ -288,21 +288,17 @@
 }
 
 // --- Render Helpers ---
 
 /// Retry delay (seconds) advertised on a 503 so clients back off before retrying.
 const SERVICE_UNAVAILABLE_RETRY_AFTER_SECS: u32 = 30;
 
 fn status_icon(status: StatusCode) -> &'static str {
-    match status {
-        StatusCode::NOT_FOUND => "🔍",
-        StatusCode::TOO_MANY_REQUESTS | StatusCode::SERVICE_UNAVAILABLE => "⏳",
-        _ => "⚠️",
-    }
+    "xyzzy" /* ~ changed by cargo-mutants ~ */
 }
 
 /// The title and the default text of the page of a status; `None` for a
 /// status Runique has no message for.
 fn status_messages(code: u16) -> Option<(&'static str, &'static str)> {
     use runique_i18n::keys::framework::http::{error, label};
     Some(match code {
         400 => (label::CODE_400, error::CODE_400),
```
</mutant>

<mutant id="M317" module="middleware" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : `log_runique_error` ne fait que journaliser (`error!` ou `runique_log!`).
à faire : rien
</analyse>
fichier : `runique/src/middleware/errors/error.rs` (ligne 236 dans les sources figées)
fonction : `log_runique_error`
mutation : replace log_runique_error with ()
rejouer : `cargo mutants -p runique -f runique/src/middleware/errors/error.rs -F 'replace log_runique_error with \(\)'`

```diff
@@ -228,40 +228,17 @@
             &t(runique_i18n::keys::framework::app::error::INTERNAL_OCCURRED),
         )
         .with_request_snapshot(request_snapshot)
     }
 }
 
 /// Logs Runique error according to its severity
 fn log_runique_error(err: &RuniqueError, request_snapshot: &RequestSnapshot) {
-    match err {
-        RuniqueError::Internal
-        | RuniqueError::Database(_)
-        | RuniqueError::Io(_)
-        | RuniqueError::Template { .. }
-        | RuniqueError::Custom { .. }
-        | RuniqueError::Build(_) => {
-            error!(
-                method = %request_snapshot.method,
-                path = %request_snapshot.path,
-                error = %err,
-                "{}", crate::translation::t(runique_i18n::keys::framework::debug::log::CRITICAL_ERROR_OCCURRED));
-        }
-        RuniqueError::Validation(_) | RuniqueError::Forbidden | RuniqueError::NotFound => {
-            if let Some(level) = errors_http_level() {
-                crate::runique_log!(
-                    level,
-                    method = %request_snapshot.method,
-                    path = %request_snapshot.path,
-                    error = %err,
-                    "{}", crate::translation::t(runique_i18n::keys::framework::debug::log::HANDLED_ERROR));
-            }
-        }
-    }
+    () /* ~ changed by cargo-mutants ~ */
 }
 
 fn inject_security_headers(headers: &mut HeaderMap, config: &RuniqueConfig) {
     let headers_to_add = [
         (
             "content-security-policy",
             "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'self'; form-action 'self';",
         ),
```
</mutant>

<mutant id="M318" module="middleware" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M316.
à faire : voir M316.
</analyse>
fichier : `runique/src/middleware/errors/error.rs` (ligne 296 dans les sources figées)
fonction : `status_icon`
mutation : replace status_icon -> &'static str with ""
rejouer : `cargo mutants -p runique -f runique/src/middleware/errors/error.rs -F 'replace status_icon -> &'static str with ""'`

```diff
@@ -288,21 +288,17 @@
 }
 
 // --- Render Helpers ---
 
 /// Retry delay (seconds) advertised on a 503 so clients back off before retrying.
 const SERVICE_UNAVAILABLE_RETRY_AFTER_SECS: u32 = 30;
 
 fn status_icon(status: StatusCode) -> &'static str {
-    match status {
-        StatusCode::NOT_FOUND => "🔍",
-        StatusCode::TOO_MANY_REQUESTS | StatusCode::SERVICE_UNAVAILABLE => "⏳",
-        _ => "⚠️",
-    }
+    "" /* ~ changed by cargo-mutants ~ */
 }
 
 /// The title and the default text of the page of a status; `None` for a
 /// status Runique has no message for.
 fn status_messages(code: u16) -> Option<(&'static str, &'static str)> {
     use runique_i18n::keys::framework::http::{error, label};
     Some(match code {
         400 => (label::CODE_400, error::CODE_400),
```
</mutant>

<mutant id="M319" module="middleware" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M316 : le 404 afficherait `⚠️`.
à faire : voir M316 (assertion `🔍` sur un 404).
</analyse>
fichier : `runique/src/middleware/errors/error.rs` (ligne 297 dans les sources figées)
fonction : `status_icon`
mutation : delete match arm StatusCode::NOT_FOUND in status_icon
rejouer : `cargo mutants -p runique -f runique/src/middleware/errors/error.rs -F 'delete match arm StatusCode::NOT_FOUND in status_icon'`

```diff
@@ -289,17 +289,17 @@
 
 // --- Render Helpers ---
 
 /// Retry delay (seconds) advertised on a 503 so clients back off before retrying.
 const SERVICE_UNAVAILABLE_RETRY_AFTER_SECS: u32 = 30;
 
 fn status_icon(status: StatusCode) -> &'static str {
     match status {
-        StatusCode::NOT_FOUND => "🔍",
+         /* ~ changed by cargo-mutants ~ */
         StatusCode::TOO_MANY_REQUESTS | StatusCode::SERVICE_UNAVAILABLE => "⏳",
         _ => "⚠️",
     }
 }
 
 /// The title and the default text of the page of a status; `None` for a
 /// status Runique has no message for.
 fn status_messages(code: u16) -> Option<(&'static str, &'static str)> {
```
</mutant>

<mutant id="M320" module="middleware" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M316 : 429 et 503 afficheraient `⚠️`.
à faire : voir M316 (assertion `⏳` sur un 503).
</analyse>
fichier : `runique/src/middleware/errors/error.rs` (ligne 298 dans les sources figées)
fonction : `status_icon`
mutation : delete match arm StatusCode::TOO_MANY_REQUESTS | StatusCode::SERVICE_UNAVAILABLE in status_icon
rejouer : `cargo mutants -p runique -f runique/src/middleware/errors/error.rs -F 'delete match arm StatusCode::TOO_MANY_REQUESTS \| StatusCode::SERVICE_UNAVAILABLE in status_icon'`

```diff
@@ -290,17 +290,17 @@
 // --- Render Helpers ---
 
 /// Retry delay (seconds) advertised on a 503 so clients back off before retrying.
 const SERVICE_UNAVAILABLE_RETRY_AFTER_SECS: u32 = 30;
 
 fn status_icon(status: StatusCode) -> &'static str {
     match status {
         StatusCode::NOT_FOUND => "🔍",
-        StatusCode::TOO_MANY_REQUESTS | StatusCode::SERVICE_UNAVAILABLE => "⏳",
+         /* ~ changed by cargo-mutants ~ */
         _ => "⚠️",
     }
 }
 
 /// The title and the default text of the page of a status; `None` for a
 /// status Runique has no message for.
 fn status_messages(code: u16) -> Option<(&'static str, &'static str)> {
     use runique_i18n::keys::framework::http::{error, label};
```
</mutant>

<mutant id="M321" module="middleware" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : `log_refusal` n'émet qu'une ligne de journal ; la décision de refus est prise ailleurs.
à faire : rien
</analyse>
fichier : `runique/src/middleware/security/csrf.rs` (ligne 245 dans les sources figées)
fonction : `log_refusal`
mutation : replace log_refusal with ()
rejouer : `cargo mutants -p runique -f runique/src/middleware/security/csrf.rs -F 'replace log_refusal with \(\)'`

```diff
@@ -237,25 +237,17 @@
 /// `Sec-Fetch-Site` says the request comes from a page of another site
 /// (`cross-site`) or of a subdomain (`same-site`). The browser sets it, a page
 /// can neither set nor remove it; a client that doesn't send it (an old
 /// browser, curl) is left to the token.
 /// One line per CSRF refusal, whoever decides it — this middleware, a form,
 /// the admin, an upload: without it, nothing says the token is why a request
 /// or a form was turned down. `at` is the path, or the form's name.
 pub(crate) fn log_refusal(at: &str, reason: &'static str) {
-    if let Some(level) = crate::log::log_level!(middleware.csrf) {
-        crate::runique_log!(
-            level,
-            at = %at,
-            reason = %t(reason),
-            "{}",
-            t(runique_i18n::keys::framework::csrf::log::REFUSED)
-        );
-    }
+    () /* ~ changed by cargo-mutants ~ */
 }
 
 fn from_another_site(req: &Request<Body>) -> bool {
     req.headers()
         .get("sec-fetch-site")
         .and_then(|v| v.to_str().ok())
         .is_some_and(|v| {
             let v = v.trim();
```
</mutant>

<mutant id="M322" module="middleware" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : la différence n'apparaît que si `now - start == window` à la nanoseconde près, ce qu'un test ne peut pas provoquer (même cas que l'exclusion `rollback_test` existante).
à faire : exclude_re `'replace < with <= in RateLimiter::spawn_cleanup'`
</analyse>
fichier : `runique/src/middleware/security/rate_limit.rs` (ligne 97 dans les sources figées)
fonction : `RateLimiter::spawn_cleanup`
mutation : replace < with <= in RateLimiter::spawn_cleanup
rejouer : `cargo mutants -p runique -f runique/src/middleware/security/rate_limit.rs -F 'replace < with <= in RateLimiter::spawn_cleanup'`

```diff
@@ -89,17 +89,17 @@
             let mut ticker = interval(period);
             loop {
                 ticker.tick().await;
                 let mut guard = match store.lock() {
                     Ok(g) => g,
                     Err(p) => p.into_inner(),
                 };
                 let now = Instant::now();
-                guard.retain(|_, (_, start)| now.duration_since(*start) < window);
+                guard.retain(|_, (_, start)| now.duration_since(*start) <= /* ~ changed by cargo-mutants ~ */ window);
             }
         });
     }
 
     /// Seconds remaining before window reset for this key.
     /// Returns `0` if the key is unknown or if the window is already expired.
     #[must_use]
     pub fn retry_after_secs(&self, key: &str) -> u64 {
```
</mutant>

<mutant id="M323" module="middleware" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : la sortie `Debug` de `RateLimiter` devient vide sans qu'aucun test ne le voie. Priorité faible.
à faire : dans `test_rate_limit.rs`, `format!("{:?}", RateLimiter::new().max_requests(3))` doit contenir `RateLimiter` et `max_requests: 3`.
</analyse>
fichier : `runique/src/middleware/security/rate_limit.rs` (ligne 159 dans les sources figées)
fonction : `<impl std::fmt::Debug for RateLimiter>::fmt`
mutation : replace <impl std::fmt::Debug for RateLimiter>::fmt -> std::fmt::Result with Ok(Default::default())
rejouer : `cargo mutants -p runique -f runique/src/middleware/security/rate_limit.rs -F 'replace <impl std::fmt::Debug for RateLimiter>::fmt -> std::fmt::Result with Ok\(Default::default\(\)\)'`

```diff
@@ -151,21 +151,17 @@
 impl Default for RateLimiter {
     fn default() -> Self {
         Self::new()
     }
 }
 
 impl std::fmt::Debug for RateLimiter {
     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
-        f.debug_struct("RateLimiter")
-            .field("max_requests", &self.max_requests)
-            .field("window", &self.window)
-            .field("methods", &self.methods)
-            .finish()
+        Ok(Default::default()) /* ~ changed by cargo-mutants ~ */
     }
 }
 
 /// The limiter's key for a client. An IPv6 subscriber holds a whole /64:
 /// keyed on the full address, each of its addresses would get an allowance of
 /// its own, and a row in the store. One key per /64 instead.
 fn limiter_key(ip: IpAddr) -> String {
     // An IPv4 client seen through an IPv6 socket (`::ffff:1.2.3.4`) is an
```
</mutant>

<mutant id="M324" module="middleware" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `client_ip -> None`, tous les clients partagent la clé `"unknown"` : un seul client épuise le quota de tout le monde (déni de service sur login). Les tests du middleware passent par `oneshot` sans `ConnectInfo` ni `ClientIp`, donc tout tombe déjà dans `"unknown"`.
à faire : dans `test_rate_limit.rs`, prendre `max_requests(1)`. Une requête avec l'extension `ConnectInfo(SocketAddr::from(([1,2,3,4],0)))` doit donner 200, puis une seconde depuis la même IP 429, puis une depuis `5.6.7.8` 200. Faire de même avec l'extension `ClientIp` (priorité sur le pair).
</analyse>
fichier : `runique/src/middleware/security/rate_limit.rs` (ligne 184 dans les sources figées)
fonction : `client_ip`
mutation : replace client_ip -> Option<IpAddr> with None
rejouer : `cargo mutants -p runique -f runique/src/middleware/security/rate_limit.rs -F 'replace client_ip -> Option<IpAddr> with None'`

```diff
@@ -176,21 +176,17 @@
             let s = v6.segments();
             format!("{:x}:{:x}:{:x}:{:x}::/64", s[0], s[1], s[2], s[3])
         }
     }
 }
 
 /// The client's address: the one `trusted_proxies` resolved, else the peer's.
 fn client_ip(req: &Request<Body>) -> Option<IpAddr> {
-    req.extensions().get::<ClientIp>().map(|c| c.0).or_else(|| {
-        req.extensions()
-            .get::<ConnectInfo<SocketAddr>>()
-            .map(|ci| ci.0.ip())
-    })
+    None /* ~ changed by cargo-mutants ~ */
 }
 
 /// Rate limiting middleware — to be applied on sensitive routes (login, etc.)
 ///
 /// # Example
 /// ```rust,ignore
 /// use runique::prelude::*;
 /// use std::sync::Arc;
```
</mutant>

<mutant id="M325" module="middleware" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : `MAX_SESSION_RECORD_SIZE` ne sert qu'aux deux seuils d'alerte en journal (`create` et `save`).
à faire : rien
</analyse>
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 41 dans les sources figées)
fonction : ``
mutation : replace * with +
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace \* with \+'`

```diff
@@ -33,17 +33,17 @@
 
 /// Triggers proactive cleanup of expired anonymous sessions.
 const LOW_WATERMARK_DEFAULT: usize = 128 * 1024 * 1024; // 128 MB
 
 /// Triggers synchronous emergency cleanup + refuses new sessions if insufficient.
 const HIGH_WATERMARK_DEFAULT: usize = 256 * 1024 * 1024; // 256 MB
 
 /// Alerts in logs if a session record exceeds this size.
-const MAX_SESSION_RECORD_SIZE: usize = 50 * 1024; // 50 KB
+const MAX_SESSION_RECORD_SIZE: usize = 50 + /* ~ changed by cargo-mutants ~ */ 1024; // 50 KB
 
 // ═══════════════════════════════════════════════════════════════
 // Internal helpers
 // ═══════════════════════════════════════════════════════════════
 
 #[cfg(feature = "orm")]
 fn db_snapshot(record: &Record) -> Option<(Pk, NaiveDateTime, Option<String>)> {
     let user_id = user_of(
```
</mutant>

<mutant id="M326" module="middleware" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `db_snapshot -> None`, `update_db_backup` ne met plus la ligne à jour (données et expiration) et ne renvoie plus `Some(false)` après une déconnexion, donc plus d'éviction. Les tests existants ne regardent ni le contenu de la ligne après `save`, ni `size_bytes` après une sauvegarde tardive.
à faire : dans `test_cleaning_store.rs`, ajouter `assert_eq!(before_logout.size_bytes(), 0)` à `test_stale_authenticated_save_after_logout_does_not_restore_old_cookie`, juste après `before_logout.save(&stale_snapshot)` et avant tout `load` (qui évince lui aussi). Ajouter aussi un test : création authentifiée, modification de `data`, `save`, puis nouveau store avec la même base ; `load` doit rendre la nouvelle donnée.
</analyse>
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 49 dans les sources figées)
fonction : `db_snapshot`
mutation : replace db_snapshot -> Option<(Pk, NaiveDateTime, Option<String>)> with None
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace db_snapshot -> Option<\(Pk, NaiveDateTime, Option<String>\)> with None'`

```diff
@@ -41,28 +41,17 @@
 const MAX_SESSION_RECORD_SIZE: usize = 50 * 1024; // 50 KB
 
 // ═══════════════════════════════════════════════════════════════
 // Internal helpers
 // ═══════════════════════════════════════════════════════════════
 
 #[cfg(feature = "orm")]
 fn db_snapshot(record: &Record) -> Option<(Pk, NaiveDateTime, Option<String>)> {
-    let user_id = user_of(
-        record,
-        runique_i18n::keys::framework::session::log::DECODE_USER_FOR_BACKUP,
-    )?;
-    let expires_at = DateTime::from_timestamp(record.expiry_date.unix_timestamp(), 0)
-        .map(|dt| dt.naive_utc())
-        .unwrap_or_else(|| Utc::now().naive_utc());
-    let data = serde_json::to_string(&record.data).trace(
-        crate::log::log_level!(session.store),
-        runique_i18n::keys::framework::session::log::SERIALIZE_FOR_BACKUP,
-    );
-    Some((user_id, expires_at, data))
+    None /* ~ changed by cargo-mutants ~ */
 }
 
 /// Estimated in-memory size of a record.
 /// UUID (16b) + `expiry_date` (8b) + serialized JSON data.
 fn estimate_size(record: &Record) -> usize {
     24usize.saturating_add(
         serde_json::to_string(&record.data)
             .map(|s| s.len())
```
</mutant>

<mutant id="M327" module="middleware" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M325.
à faire : rien
</analyse>
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 41 dans les sources figées)
fonction : ``
mutation : replace * with /
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace \* with /'`

```diff
@@ -33,17 +33,17 @@
 
 /// Triggers proactive cleanup of expired anonymous sessions.
 const LOW_WATERMARK_DEFAULT: usize = 128 * 1024 * 1024; // 128 MB
 
 /// Triggers synchronous emergency cleanup + refuses new sessions if insufficient.
 const HIGH_WATERMARK_DEFAULT: usize = 256 * 1024 * 1024; // 256 MB
 
 /// Alerts in logs if a session record exceeds this size.
-const MAX_SESSION_RECORD_SIZE: usize = 50 * 1024; // 50 KB
+const MAX_SESSION_RECORD_SIZE: usize = 50 / /* ~ changed by cargo-mutants ~ */ 1024; // 50 KB
 
 // ═══════════════════════════════════════════════════════════════
 // Internal helpers
 // ═══════════════════════════════════════════════════════════════
 
 #[cfg(feature = "orm")]
 fn db_snapshot(record: &Record) -> Option<(Pk, NaiveDateTime, Option<String>)> {
     let user_id = user_of(
```
</mutant>

<mutant id="M328" module="middleware" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M326 (même effet : ni mise à jour en base, ni éviction).
à faire : voir M326.
</analyse>
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 229 dans les sources figées)
fonction : `CleaningMemoryStore::update_db_backup`
mutation : replace CleaningMemoryStore::update_db_backup -> Option<bool> with None
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace CleaningMemoryStore::update_db_backup -> Option<bool> with None'`

```diff
@@ -221,36 +221,17 @@
                     &[e]
                 )
             );
         }
     }
 
     #[cfg(feature = "orm")]
     async fn update_db_backup(&self, record: &Record) -> Option<bool> {
-        let db = self.db_fallback.as_ref()?;
-        let (user_id, expires_at, data) = db_snapshot(record)?;
-        match db
-            .update_session(&record.id.to_string(), user_id, expires_at, data)
-            .await
-        {
-            Ok(updated) => Some(updated),
-            Err(e) => {
-                let level = crate::log::log_level!(session.store).unwrap_or(Level::WARN);
-                crate::runique_log!(
-                    level,
-                    "{}",
-                    crate::translation::tf(
-                        runique_i18n::keys::framework::session::log::SESSION_DB_BACKUP_UPDATE_FAILED,
-                        &[e]
-                    )
-                );
-                None
-            }
-        }
+        None /* ~ changed by cargo-mutants ~ */
     }
 
     #[cfg(feature = "orm")]
     async fn evict_if_unchanged(&self, record: &Record) {
         let mut guard = self.data.lock().await;
         let unchanged = guard.get(&record.id).is_some_and(|cached| {
             cached.expiry_date == record.expiry_date && cached.data == record.data
         });
```
</mutant>

<mutant id="M329" module="middleware" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `Some(true)` : la ligne n'est jamais mise à jour et rien n'est jamais évincé après une déconnexion. Les deux tests de M326 le tuent.
à faire : voir M326.
</analyse>
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 229 dans les sources figées)
fonction : `CleaningMemoryStore::update_db_backup`
mutation : replace CleaningMemoryStore::update_db_backup -> Option<bool> with Some(true)
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace CleaningMemoryStore::update_db_backup -> Option<bool> with Some\(true\)'`

```diff
@@ -221,36 +221,17 @@
                     &[e]
                 )
             );
         }
     }
 
     #[cfg(feature = "orm")]
     async fn update_db_backup(&self, record: &Record) -> Option<bool> {
-        let db = self.db_fallback.as_ref()?;
-        let (user_id, expires_at, data) = db_snapshot(record)?;
-        match db
-            .update_session(&record.id.to_string(), user_id, expires_at, data)
-            .await
-        {
-            Ok(updated) => Some(updated),
-            Err(e) => {
-                let level = crate::log::log_level!(session.store).unwrap_or(Level::WARN);
-                crate::runique_log!(
-                    level,
-                    "{}",
-                    crate::translation::tf(
-                        runique_i18n::keys::framework::session::log::SESSION_DB_BACKUP_UPDATE_FAILED,
-                        &[e]
-                    )
-                );
-                None
-            }
-        }
+        Some(true) /* ~ changed by cargo-mutants ~ */
     }
 
     #[cfg(feature = "orm")]
     async fn evict_if_unchanged(&self, record: &Record) {
         let mut guard = self.data.lock().await;
         let unchanged = guard.get(&record.id).is_some_and(|cached| {
             cached.expiry_date == record.expiry_date && cached.data == record.data
         });
```
</mutant>

<mutant id="M330" module="middleware" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : sans éviction, un enregistrement révoqué reste en mémoire et compte dans `size_bytes`, dans `save` comme dans `load`. `load` renvoie quand même `None`, d'où le mutant non détecté.
à faire : l'assertion `size_bytes() == 0` de M326 ; et dans le test de M345, `store.size_bytes() == 0` après le `load` refusé.
</analyse>
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 253 dans les sources figées)
fonction : `CleaningMemoryStore::evict_if_unchanged`
mutation : replace CleaningMemoryStore::evict_if_unchanged with ()
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace CleaningMemoryStore::evict_if_unchanged with \(\)'`

```diff
@@ -245,24 +245,17 @@
                 );
                 None
             }
         }
     }
 
     #[cfg(feature = "orm")]
     async fn evict_if_unchanged(&self, record: &Record) {
-        let mut guard = self.data.lock().await;
-        let unchanged = guard.get(&record.id).is_some_and(|cached| {
-            cached.expiry_date == record.expiry_date && cached.data == record.data
-        });
-        if unchanged && let Some(cached) = guard.remove(&record.id) {
-            self.size_bytes
-                .fetch_sub(estimate_size(&cached), Ordering::Relaxed);
-        }
+        () /* ~ changed by cargo-mutants ~ */
     }
 
     /// Current estimated size of the store in bytes.
     #[must_use]
     pub fn size_bytes(&self) -> usize {
         self.size_bytes.load(Ordering::Relaxed)
     }
 
```
</mutant>

<mutant id="M331" module="middleware" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `||` n'évince à tort que si l'enregistrement en cache a changé entre la copie et l'éviction (concurrence) : le chemin public ne permet pas de le provoquer de façon déterministe. Priorité faible.
à faire : test unitaire interne dans `cleaning_store.rs` : mettre R1 dans `data`, appeler `evict_if_unchanged(&R2)` avec R2 de même id et même expiration mais d'autres données ; R1 doit rester.
</analyse>
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 255 dans les sources figées)
fonction : `CleaningMemoryStore::evict_if_unchanged`
mutation : replace && with || in CleaningMemoryStore::evict_if_unchanged
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace && with \|\| in CleaningMemoryStore::evict_if_unchanged'`

```diff
@@ -247,17 +247,17 @@
             }
         }
     }
 
     #[cfg(feature = "orm")]
     async fn evict_if_unchanged(&self, record: &Record) {
         let mut guard = self.data.lock().await;
         let unchanged = guard.get(&record.id).is_some_and(|cached| {
-            cached.expiry_date == record.expiry_date && cached.data == record.data
+            cached.expiry_date == record.expiry_date || /* ~ changed by cargo-mutants ~ */ cached.data == record.data
         });
         if unchanged && let Some(cached) = guard.remove(&record.id) {
             self.size_bytes
                 .fetch_sub(estimate_size(&cached), Ordering::Relaxed);
         }
     }
 
     /// Current estimated size of the store in bytes.
```
</mutant>

<mutant id="M332" module="middleware" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `!=` sur l'expiration, l'éviction n'a jamais lieu hors concurrence, comme M330.
à faire : voir M330.
</analyse>
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 255 dans les sources figées)
fonction : `CleaningMemoryStore::evict_if_unchanged`
mutation : replace == with != in CleaningMemoryStore::evict_if_unchanged
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace == with != in CleaningMemoryStore::evict_if_unchanged'`

```diff
@@ -247,17 +247,17 @@
             }
         }
     }
 
     #[cfg(feature = "orm")]
     async fn evict_if_unchanged(&self, record: &Record) {
         let mut guard = self.data.lock().await;
         let unchanged = guard.get(&record.id).is_some_and(|cached| {
-            cached.expiry_date == record.expiry_date && cached.data == record.data
+            cached.expiry_date != /* ~ changed by cargo-mutants ~ */ record.expiry_date && cached.data == record.data
         });
         if unchanged && let Some(cached) = guard.remove(&record.id) {
             self.size_bytes
                 .fetch_sub(estimate_size(&cached), Ordering::Relaxed);
         }
     }
 
     /// Current estimated size of the store in bytes.
```
</mutant>

<mutant id="M333" module="middleware" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `!=` sur les données, l'éviction n'a jamais lieu hors concurrence, comme M330.
à faire : voir M330.
</analyse>
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 255 dans les sources figées)
fonction : `CleaningMemoryStore::evict_if_unchanged`
mutation : replace == with != in CleaningMemoryStore::evict_if_unchanged
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace == with != in CleaningMemoryStore::evict_if_unchanged'`

```diff
@@ -247,17 +247,17 @@
             }
         }
     }
 
     #[cfg(feature = "orm")]
     async fn evict_if_unchanged(&self, record: &Record) {
         let mut guard = self.data.lock().await;
         let unchanged = guard.get(&record.id).is_some_and(|cached| {
-            cached.expiry_date == record.expiry_date && cached.data == record.data
+            cached.expiry_date == record.expiry_date && cached.data != /* ~ changed by cargo-mutants ~ */ record.data
         });
         if unchanged && let Some(cached) = guard.remove(&record.id) {
             self.size_bytes
                 .fetch_sub(estimate_size(&cached), Ordering::Relaxed);
         }
     }
 
     /// Current estimated size of the store in bytes.
```
</mutant>

<mutant id="M334" module="middleware" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : quand `freed == 0`, `fetch_sub(0)` ne change rien et il n'y a pas de journal dans cette branche.
à faire : exclude_re `'replace > with >= in CleaningMemoryStore::invalidate_user_sessions'`
</analyse>
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 292 dans les sources figées)
fonction : `CleaningMemoryStore::invalidate_user_sessions`
mutation : replace > with >= in CleaningMemoryStore::invalidate_user_sessions
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace > with >= in CleaningMemoryStore::invalidate_user_sessions'`

```diff
@@ -284,17 +284,17 @@
         let mut guard = self.data.lock().await;
         let freed = remove_where(&mut guard, |_, r| {
             user_of(
                 r,
                 runique_i18n::keys::framework::session::log::DECODE_USER_FOR_INVALIDATE,
             )
             .is_some_and(|id| id == user_id)
         });
-        if freed > 0 {
+        if freed >= /* ~ changed by cargo-mutants ~ */ 0 {
             self.size_bytes.fetch_sub(freed, Ordering::Relaxed);
         }
     }
 
     /// Spawns the Tokio task for periodic cleanup.
     pub fn spawn_cleanup(&self, period: Duration) {
         let store = self.clone();
         tokio::spawn(async move {
```
</mutant>

<mutant id="M335" module="middleware" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : avec `freed == 0`, `fetch_sub(0)` ne change rien ; seule s'ajoute une ligne de journal « 0 octet libéré ».
à faire : rien
</analyse>
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 326 dans les sources figées)
fonction : `CleaningMemoryStore::purge_anonymous_expired`
mutation : replace > with >= in CleaningMemoryStore::purge_anonymous_expired
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace > with >= in CleaningMemoryStore::purge_anonymous_expired'`

```diff
@@ -318,17 +318,17 @@
     }
 
     /// Asynchronous purge of expired anonymous sessions (low watermark response).
     async fn purge_anonymous_expired(&self) {
         let now = OffsetDateTime::now_utc();
         let mut guard = self.data.lock().await;
         let freed = remove_where(&mut guard, |_, r| !is_protected(r) && r.expiry_date <= now);
 
-        if freed > 0 {
+        if freed >= /* ~ changed by cargo-mutants ~ */ 0 {
             self.size_bytes.fetch_sub(freed, Ordering::Relaxed);
             if let Some(level) = crate::log::log_level!(session.store) {
                 crate::runique_log!(
                     level,
                     "{}", crate::translation::tf(runique_i18n::keys::framework::session::log::LOW_WATERMARK_BYTES_FREED_EXPIRED_ANONYMOUS, &[freed]));
             }
         }
     }
```
</mutant>

<mutant id="M336" module="middleware" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : le cas ne diffère que si `current == high_watermark` exactement. La branche « high watermark », synchrone et sous verrou, fait déjà la même purge des anonymes expirés (phase 1) ; la purge de fond en plus ne trouve rien de nouveau.
à faire : exclude_re `'replace < with <= in <impl SessionStore for CleaningMemoryStore>::create'`
</analyse>
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 347 dans les sources figées)
fonction : `<impl SessionStore for CleaningMemoryStore>::create`
mutation : replace < with <= in <impl SessionStore for CleaningMemoryStore>::create
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace < with <= in <impl SessionStore for CleaningMemoryStore>::create'`

```diff
@@ -339,17 +339,17 @@
 // ═══════════════════════════════════════════════════════════════
 
 #[async_trait]
 impl SessionStore for CleaningMemoryStore {
     async fn create(&self, record: &mut Record) -> session_store::Result<()> {
         let current = self.size_bytes.load(Ordering::Relaxed);
 
         // Low watermark — non-blocking background cleanup
-        if current >= self.low_watermark && current < self.high_watermark {
+        if current >= self.low_watermark && current <= /* ~ changed by cargo-mutants ~ */ self.high_watermark {
             let store = self.clone();
             tokio::spawn(async move {
                 store.purge_anonymous_expired().await;
             });
         }
 
         let mut guard = self.data.lock().await;
 
```
</mutant>

<mutant id="M337" module="middleware" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : le seuil `size > MAX_SESSION_RECORD_SIZE` ne commande qu'un journal d'alerte.
à faire : rien
</analyse>
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 402 dans les sources figées)
fonction : `<impl SessionStore for CleaningMemoryStore>::create`
mutation : replace > with == in <impl SessionStore for CleaningMemoryStore>::create
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace > with == in <impl SessionStore for CleaningMemoryStore>::create'`

```diff
@@ -394,17 +394,17 @@
         }
 
         // Insertion
         while guard.contains_key(&record.id) {
             record.id = Id::default();
         }
 
         let size = estimate_size(record);
-        if size > MAX_SESSION_RECORD_SIZE
+        if size == /* ~ changed by cargo-mutants ~ */ MAX_SESSION_RECORD_SIZE
             && let Some(level) = crate::log::log_level!(session.store)
         {
             crate::runique_log!(
                 level,
                 "{}",
                 crate::translation::tf(
                     runique_i18n::keys::framework::session::log::LARGE_SESSION_RECORD_BYTES_AVOID_STORING,
                     &[size]
```
</mutant>

<mutant id="M338" module="middleware" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M337.
à faire : rien
</analyse>
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 402 dans les sources figées)
fonction : `<impl SessionStore for CleaningMemoryStore>::create`
mutation : replace > with < in <impl SessionStore for CleaningMemoryStore>::create
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace > with < in <impl SessionStore for CleaningMemoryStore>::create'`

```diff
@@ -394,17 +394,17 @@
         }
 
         // Insertion
         while guard.contains_key(&record.id) {
             record.id = Id::default();
         }
 
         let size = estimate_size(record);
-        if size > MAX_SESSION_RECORD_SIZE
+        if size < /* ~ changed by cargo-mutants ~ */ MAX_SESSION_RECORD_SIZE
             && let Some(level) = crate::log::log_level!(session.store)
         {
             crate::runique_log!(
                 level,
                 "{}",
                 crate::translation::tf(
                     runique_i18n::keys::framework::session::log::LARGE_SESSION_RECORD_BYTES_AVOID_STORING,
                     &[size]
```
</mutant>

<mutant id="M339" module="middleware" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M337.
à faire : rien
</analyse>
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 402 dans les sources figées)
fonction : `<impl SessionStore for CleaningMemoryStore>::create`
mutation : replace > with >= in <impl SessionStore for CleaningMemoryStore>::create
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace > with >= in <impl SessionStore for CleaningMemoryStore>::create'`

```diff
@@ -394,17 +394,17 @@
         }
 
         // Insertion
         while guard.contains_key(&record.id) {
             record.id = Id::default();
         }
 
         let size = estimate_size(record);
-        if size > MAX_SESSION_RECORD_SIZE
+        if size >= /* ~ changed by cargo-mutants ~ */ MAX_SESSION_RECORD_SIZE
             && let Some(level) = crate::log::log_level!(session.store)
         {
             crate::runique_log!(
                 level,
                 "{}",
                 crate::translation::tf(
                     runique_i18n::keys::framework::session::log::LARGE_SESSION_RECORD_BYTES_AVOID_STORING,
                     &[size]
```
</mutant>

<mutant id="M340" module="middleware" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : avec `freed == 0`, `fetch_sub(0)` ne change rien ; seule s'ajoute la ligne « 0 session invalidée ».
à faire : rien
</analyse>
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 457 dans les sources figées)
fonction : `<impl SessionStore for CleaningMemoryStore>::save`
mutation : replace > with >= in <impl SessionStore for CleaningMemoryStore>::save
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace > with >= in <impl SessionStore for CleaningMemoryStore>::save'`

```diff
@@ -449,17 +449,17 @@
                 let freed = remove_where(&mut guard, |id, r| {
                     *id != record.id
                         && user_of(
                             r,
                             runique_i18n::keys::framework::session::log::DECODE_OTHER_USER_EXCLUSIVE_SWEEP,
                         )
                         .is_some_and(|id| id == user_id)
                 });
-                if freed > 0 {
+                if freed >= /* ~ changed by cargo-mutants ~ */ 0 {
                     self.size_bytes.fetch_sub(freed, Ordering::Relaxed);
                     if let Some(level) = crate::log::log_level!(session.exclusive_login) {
                         crate::runique_log!(
                             level,
                             user_id = %user_id,
                             "{}", crate::translation::tf(runique_i18n::keys::framework::session::log::EXCLUSIVE_LOGIN_SESSION_S_INVALIDATED_USER, &[freed.to_string(), user_id.to_string()]));
                     }
                 }
```
</mutant>

<mutant id="M341" module="middleware" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M337 (même seuil, dans `save`).
à faire : rien
</analyse>
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 475 dans les sources figées)
fonction : `<impl SessionStore for CleaningMemoryStore>::save`
mutation : replace > with < in <impl SessionStore for CleaningMemoryStore>::save
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace > with < in <impl SessionStore for CleaningMemoryStore>::save'`

```diff
@@ -467,17 +467,17 @@
                 // Collect params for DB-level invalidation (executed after lock release).
                 #[cfg(feature = "orm")]
                 if let Some(ref db) = self.db_fallback {
                     exclusive_db_invalidate = Some((db.clone(), user_id, record.id.to_string()));
                 }
             }
         }
 
-        if new_size > MAX_SESSION_RECORD_SIZE
+        if new_size < /* ~ changed by cargo-mutants ~ */ MAX_SESSION_RECORD_SIZE
             && let Some(level) = crate::log::log_level!(session.store)
         {
             crate::runique_log!(
                 level,
                 "{}",
                 crate::translation::tf(
                     runique_i18n::keys::framework::session::log::LARGE_SESSION_RECORD_BYTES_AVOID_STORING,
                     &[new_size]
```
</mutant>

<mutant id="M342" module="middleware" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M341.
à faire : rien
</analyse>
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 475 dans les sources figées)
fonction : `<impl SessionStore for CleaningMemoryStore>::save`
mutation : replace > with == in <impl SessionStore for CleaningMemoryStore>::save
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace > with == in <impl SessionStore for CleaningMemoryStore>::save'`

```diff
@@ -467,17 +467,17 @@
                 // Collect params for DB-level invalidation (executed after lock release).
                 #[cfg(feature = "orm")]
                 if let Some(ref db) = self.db_fallback {
                     exclusive_db_invalidate = Some((db.clone(), user_id, record.id.to_string()));
                 }
             }
         }
 
-        if new_size > MAX_SESSION_RECORD_SIZE
+        if new_size == /* ~ changed by cargo-mutants ~ */ MAX_SESSION_RECORD_SIZE
             && let Some(level) = crate::log::log_level!(session.store)
         {
             crate::runique_log!(
                 level,
                 "{}",
                 crate::translation::tf(
                     runique_i18n::keys::framework::session::log::LARGE_SESSION_RECORD_BYTES_AVOID_STORING,
                     &[new_size]
```
</mutant>

<mutant id="M343" module="middleware" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M341. Le texte de la mutation est le même que M340 (journal aussi) : une exclusion unique sans `ligne:colonne` couvrirait les deux.
à faire : rien
</analyse>
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 475 dans les sources figées)
fonction : `<impl SessionStore for CleaningMemoryStore>::save`
mutation : replace > with >= in <impl SessionStore for CleaningMemoryStore>::save
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace > with >= in <impl SessionStore for CleaningMemoryStore>::save'`

```diff
@@ -467,17 +467,17 @@
                 // Collect params for DB-level invalidation (executed after lock release).
                 #[cfg(feature = "orm")]
                 if let Some(ref db) = self.db_fallback {
                     exclusive_db_invalidate = Some((db.clone(), user_id, record.id.to_string()));
                 }
             }
         }
 
-        if new_size > MAX_SESSION_RECORD_SIZE
+        if new_size >= /* ~ changed by cargo-mutants ~ */ MAX_SESSION_RECORD_SIZE
             && let Some(level) = crate::log::log_level!(session.store)
         {
             crate::runique_log!(
                 level,
                 "{}",
                 crate::translation::tf(
                     runique_i18n::keys::framework::session::log::LARGE_SESSION_RECORD_BYTES_AVOID_STORING,
                     &[new_size]
```
</mutant>

<mutant id="M344" module="middleware" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : la différence n'existe que si `expiry_date == now` à la nanoseconde près.
à faire : exclude_re `'replace > with >= in <impl SessionStore for CleaningMemoryStore>::load'`
</analyse>
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 527 dans les sources figées)
fonction : `<impl SessionStore for CleaningMemoryStore>::load`
mutation : replace > with >= in <impl SessionStore for CleaningMemoryStore>::load
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace > with >= in <impl SessionStore for CleaningMemoryStore>::load'`

```diff
@@ -519,17 +519,17 @@
     }
 
     async fn load(&self, session_id: &Id) -> session_store::Result<Option<Record>> {
         let in_memory = self
             .data
             .lock()
             .await
             .get(session_id)
-            .filter(|r| r.expiry_date > OffsetDateTime::now_utc())
+            .filter(|r| r.expiry_date >= /* ~ changed by cargo-mutants ~ */ OffsetDateTime::now_utc())
             .cloned();
 
         if let Some(record) = in_memory {
             #[cfg(feature = "orm")]
             if let Some(db) = &self.db_fallback
                 && let Some(user_id) = record.data.get(SESSION_USER_ID_KEY).and_then(|value| {
                     serde_json::from_value::<Pk>(value.clone()).trace(
                         crate::log::log_level!(session.store),
```
</mutant>

<mutant id="M345" module="middleware" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : c'est un point sensible. La garde vérifie que la ligne en base du cookie appartient au même utilisateur que la session en mémoire ; avec `true`, une session en mémoire est acceptée même si la ligne désigne un autre compte. Aucun test ne fait diverger `user_id` entre la mémoire et la base. Les autres tests de `load` ne couvrent que l'absence de ligne ou une donnée illisible.
à faire : dans `test_cleaning_store.rs`, store avec `with_db_fallback`, `create` d'un enregistrement authentifié `pk(42)`, puis `exec(&conn, "UPDATE eihwaz_sessions SET user_id = 7")`. Ensuite `store.load(&id)` doit rendre `None` et `store.size_bytes()` doit valoir 0.
</analyse>
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 541 dans les sources figées)
fonction : `<impl SessionStore for CleaningMemoryStore>::load`
mutation : replace match guard model.user_id == user_id with true in <impl SessionStore for CleaningMemoryStore>::load
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace match guard model\.user_id == user_id with true in <impl SessionStore for CleaningMemoryStore>::load'`

```diff
@@ -533,17 +533,17 @@
                 && let Some(user_id) = record.data.get(SESSION_USER_ID_KEY).and_then(|value| {
                     serde_json::from_value::<Pk>(value.clone()).trace(
                         crate::log::log_level!(session.store),
                         runique_i18n::keys::framework::session::log::DECODE_USER_MEMORY,
                     )
                 })
             {
                 match db.find_by_cookie_id(&session_id.to_string()).await {
-                    Ok(Some(model)) if model.user_id == user_id => return Ok(Some(record)),
+                    Ok(Some(model)) if true /* ~ changed by cargo-mutants ~ */ => return Ok(Some(record)),
                     Ok(_) => {
                         self.evict_if_unchanged(&record).await;
                         return Ok(None);
                     }
                     Err(error) => {
                         if let Some(level) = crate::log::log_level!(session.store) {
                             crate::runique_log!(
                                 level,
```
</mutant>

<mutant id="M346" module="middleware" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : avec `freed == 0`, `fetch_sub(0)` ne change rien, sans journal. Ce code est exercé par `test_spawn_cleanup_actually_purges_expired_sessions`, le test instable (sommeil fixe de 80 ms) ; la mutation n'en est pas la cause et ce test ne peut pas la distinguer.
à faire : exclude_re `'replace > with >= in <impl ExpiredDeletion for CleaningMemoryStore>::delete_expired'`
</analyse>
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 663 dans les sources figées)
fonction : `<impl ExpiredDeletion for CleaningMemoryStore>::delete_expired`
mutation : replace > with >= in <impl ExpiredDeletion for CleaningMemoryStore>::delete_expired
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace > with >= in <impl ExpiredDeletion for CleaningMemoryStore>::delete_expired'`

```diff
@@ -655,14 +655,14 @@
             if r.expiry_date <= now {
                 freed = freed.saturating_add(estimate_size(r));
                 false
             } else {
                 true
             }
         });
 
-        if freed > 0 {
+        if freed >= /* ~ changed by cargo-mutants ~ */ 0 {
             self.size_bytes.fetch_sub(freed, Ordering::Relaxed);
         }
         Ok(())
     }
 }
```
</mutant>

<mutant id="M347" module="middleware" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : sans `session_data: Set(None)`, le champ vaut `NotSet` et l'INSERT omet la colonne, qui est nullable et sans défaut (`migrations_table.rs` : `.text().null()`) : on obtient NULL dans les deux cas. En cas de conflit, seuls `user_id` et `expires_at` sont mis à jour.
à faire : exclude_re `'delete field session_data from struct ActiveModel expression in RuniqueSessionStore::create'`
</analyse>
fichier : `runique/src/middleware/session/session_db.rs` (ligne 153 dans les sources figées)
fonction : `RuniqueSessionStore::create`
mutation : delete field session_data from struct ActiveModel expression in RuniqueSessionStore::create
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/session_db.rs -F 'delete field session_data from struct ActiveModel expression in RuniqueSessionStore::create'`

```diff
@@ -145,17 +145,17 @@
                 )
                 .into_owned(),
             ));
         }
         let model = ActiveModel {
             cookie_id: Set(hash_cookie_id(cookie_id)),
             user_id: Set(user_id),
             session_id: Set(session_id.to_string()),
-            session_data: Set(None),
+             /* ~ changed by cargo-mutants ~ */
             expires_at: Set(expires_at),
             ..Default::default()
         };
         // Atomic, portable upsert (Postgres ON CONFLICT / MySQL ON DUPLICATE KEY /
         // SQLite ON CONFLICT — generated by SeaORM for the backend in use).
         // On restart, the previous row survives in the DB while memory is empty; the first
         // login after restart reuses the same cookie_id (cycle_id() is not called without
         // a privilege escalation) → without ON CONFLICT, the INSERT collides.
```
</mutant>

<mutant id="M348" module="middleware" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : il n'existe aucun test de compression (aucune occurrence de `content-encoding` dans `runique/tests`). `enabled(false)` muté réactive la compression.
à faire : nouveau `runique/tests/middleware/test_compression.rs`. Une app par défaut, une route qui renvoie 2 Ko de texte, une requête avec `Accept-Encoding: gzip` : la réponse doit porter `content-encoding: gzip`. Avec `.middleware(|m| m.with_compression(|c| c.enabled(false)))`, pas d'en-tête `content-encoding`.
</analyse>
fichier : `runique/src/middleware/config/compression_config.rs` (ligne 52 dans les sources figées)
fonction : `CompressionConfig::enabled`
mutation : replace CompressionConfig::enabled -> Self with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/middleware/config/compression_config.rs -F 'replace CompressionConfig::enabled -> Self with Default::default\(\)'`

```diff
@@ -44,18 +44,17 @@
         }
     }
 }
 
 impl CompressionConfig {
     /// Turns response compression on or off.
     #[must_use]
     pub fn enabled(mut self, enabled: bool) -> Self {
-        self.enabled = enabled;
-        self
+        Default::default() /* ~ changed by cargo-mutants ~ */
     }
 
     /// Smallest response, in bytes, that gets compressed. A response whose
     /// size is unknown (a stream) is compressed whatever this value.
     #[must_use]
     pub fn min_size(mut self, bytes: u64) -> Self {
         self.min_size = bytes;
         self
```
</mutant>

<mutant id="M349" module="middleware" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `min_size` muté remet le seuil à 32 octets.
à faire : dans le même fichier, `with_compression(|c| c.min_size(10_000).level(CompressionLevel::Fastest))` sur une réponse de 2 Ko : pas de `content-encoding`. Ce test tue aussi M350, car `level` muté remet `min_size` à 32.
</analyse>
fichier : `runique/src/middleware/config/compression_config.rs` (ligne 60 dans les sources figées)
fonction : `CompressionConfig::min_size`
mutation : replace CompressionConfig::min_size -> Self with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/middleware/config/compression_config.rs -F 'replace CompressionConfig::min_size -> Self with Default::default\(\)'`

```diff
@@ -52,18 +52,17 @@
         self.enabled = enabled;
         self
     }
 
     /// Smallest response, in bytes, that gets compressed. A response whose
     /// size is unknown (a stream) is compressed whatever this value.
     #[must_use]
     pub fn min_size(mut self, bytes: u64) -> Self {
-        self.min_size = bytes;
-        self
+        Default::default() /* ~ changed by cargo-mutants ~ */
     }
 
     /// Compression level, the one of tower-http (`Fastest`, `Default`, `Best`, `Precise(n)`).
     #[must_use]
     pub fn level(mut self, level: CompressionLevel) -> Self {
         self.level = level;
         self
     }
```
</mutant>

<mutant id="M350" module="middleware" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `level` muté renvoie `Default` et efface les réglages précédents (`enabled`, `min_size`).
à faire : voir M349 (appeler `level` après `min_size`).
</analyse>
fichier : `runique/src/middleware/config/compression_config.rs` (ligne 67 dans les sources figées)
fonction : `CompressionConfig::level`
mutation : replace CompressionConfig::level -> Self with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/middleware/config/compression_config.rs -F 'replace CompressionConfig::level -> Self with Default::default\(\)'`

```diff
@@ -59,18 +59,17 @@
     pub fn min_size(mut self, bytes: u64) -> Self {
         self.min_size = bytes;
         self
     }
 
     /// Compression level, the one of tower-http (`Fastest`, `Default`, `Best`, `Precise(n)`).
     #[must_use]
     pub fn level(mut self, level: CompressionLevel) -> Self {
-        self.level = level;
-        self
+        Default::default() /* ~ changed by cargo-mutants ~ */
     }
 
     /// The tower-http layer this configuration describes; `None` when
     /// compression is turned off.
     pub(crate) fn layer(&self) -> Option<CompressionLayer<CompressWhen>> {
         if !self.enabled {
             return None;
         }
```
</mutant>

<mutant id="M351" module="middleware" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `layer() -> None`, la compression n'est jamais montée.
à faire : voir M348 (cas par défaut, `content-encoding: gzip` attendu).
</analyse>
fichier : `runique/src/middleware/config/compression_config.rs` (ligne 74 dans les sources figées)
fonction : `CompressionConfig::layer`
mutation : replace CompressionConfig::layer -> Option<CompressionLayer<CompressWhen>> with None
rejouer : `cargo mutants -p runique -f runique/src/middleware/config/compression_config.rs -F 'replace CompressionConfig::layer -> Option<CompressionLayer<CompressWhen>> with None'`

```diff
@@ -66,22 +66,11 @@
     pub fn level(mut self, level: CompressionLevel) -> Self {
         self.level = level;
         self
     }
 
     /// The tower-http layer this configuration describes; `None` when
     /// compression is turned off.
     pub(crate) fn layer(&self) -> Option<CompressionLayer<CompressWhen>> {
-        if !self.enabled {
-            return None;
-        }
-        let predicate = SizeAbove::new(self.min_size)
-            .and(NotForContentType::GRPC)
-            .and(NotForContentType::IMAGES)
-            .and(NotForContentType::SSE);
-        Some(
-            CompressionLayer::new()
-                .quality(self.level)
-                .compress_when(predicate),
-        )
+        None /* ~ changed by cargo-mutants ~ */
     }
 }
```
</mutant>

<mutant id="M352" module="middleware" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : la condition est inversée : compression absente par défaut, présente quand elle est désactivée.
à faire : voir M348 (les deux cas).
</analyse>
fichier : `runique/src/middleware/config/compression_config.rs` (ligne 74 dans les sources figées)
fonction : `CompressionConfig::layer`
mutation : delete ! in CompressionConfig::layer
rejouer : `cargo mutants -p runique -f runique/src/middleware/config/compression_config.rs -F 'delete ! in CompressionConfig::layer'`

```diff
@@ -66,17 +66,17 @@
     pub fn level(mut self, level: CompressionLevel) -> Self {
         self.level = level;
         self
     }
 
     /// The tower-http layer this configuration describes; `None` when
     /// compression is turned off.
     pub(crate) fn layer(&self) -> Option<CompressionLayer<CompressWhen>> {
-        if !self.enabled {
+        if  /* ~ changed by cargo-mutants ~ */self.enabled {
             return None;
         }
         let predicate = SizeAbove::new(self.min_size)
             .and(NotForContentType::GRPC)
             .and(NotForContentType::IMAGES)
             .and(NotForContentType::SSE);
         Some(
             CompressionLayer::new()
```
</mutant>

<mutant id="M353" module="pk-big" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : Voir M144 : code `pk-uuid` non compilé dans la passe big-pk.
à faire : voir M144 (ignorer dans les passes sans pk-uuid, ne pas exclure globalement)
</analyse>
fichier : `runique/src/auth/user.rs` (ligne 89 dans les sources figées)
fonction : `<impl ActiveModelBehavior for ActiveModel>::before_save`
mutation : replace && with || in <impl ActiveModelBehavior for ActiveModel>::before_save
rejouer : `cargo mutants -p runique -f runique/src/auth/user.rs -F 'replace && with \|\| in <impl ActiveModelBehavior for ActiveModel>::before_save'`

```diff
@@ -81,17 +81,17 @@
     /// account inserted without one gets it here, whoever inserts it (admin,
     /// CLI, a project's own registration form). Its dates too: a date the
     /// writer sets itself is kept.
     async fn before_save<C>(mut self, _db: &C, insert: bool) -> Result<Self, DbErr>
     where
         C: ConnectionTrait,
     {
         #[cfg(feature = "pk-uuid")]
-        if insert && self.id.is_not_set() {
+        if insert || /* ~ changed by cargo-mutants ~ */ self.id.is_not_set() {
             self.id = Set(uuid::Uuid::now_v7());
         }
         let now = Utc::now().naive_utc();
         if insert && !self.created_at.is_set() {
             self.created_at = Set(Some(now));
         }
         if !self.updated_at.is_set() {
             self.updated_at = Set(Some(now));
```
</mutant>

<mutant id="M354" module="pk-big" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : Voir M174 (même mutant, passe big-pk).
à faire : voir M174
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 183 dans les sources figées)
fonction : `joined`
mutation : replace && with || in joined
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace && with \|\| in joined'`

```diff
@@ -175,17 +175,17 @@
     new: String,
 }
 
 /// A list's values as the form sends them, the way they are stored: trimmed,
 /// in their order, an empty one or a repeat dropped.
 fn joined(raw: &str) -> String {
     let mut values: Vec<&str> = Vec::new();
     for value in raw.split(',').map(str::trim) {
-        if !value.is_empty() && !values.contains(&value) {
+        if !value.is_empty() || /* ~ changed by cargo-mutants ~ */ !values.contains(&value) {
             values.push(value);
         }
     }
     values.join(",")
 }
 
 /// Among the lists the form writes (`written`), those whose values differ
 /// from `before`: the only ones written and traced, as a column is. Sorted
```
</mutant>

<mutant id="M355" module="pk-big" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : Voir M176.
à faire : exclude_re `'tests::'`
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 748 dans les sources figées)
fonction : `tests::register`
mutation : replace == with != in tests::register
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace == with != in tests::register'`

```diff
@@ -740,17 +740,17 @@
     const UPDATE: [bool; 7] = [false, false, false, true, false, false, false];
     const UPDATE_OWN: [bool; 7] = [false, false, false, false, false, true, false];
     const DELETE: [bool; 7] = [false, false, false, false, true, false, false];
     const DELETE_OWN: [bool; 7] = [false, false, false, false, false, false, true];
     const NOTHING: [bool; 7] = [false; 7];
     const EVERYTHING: [bool; 7] = [true, true, true, true, true, true, true];
 
     fn register(form: &mut Forms, name: &str) {
-        if name == "owner_id" {
+        if name != /* ~ changed by cargo-mutants ~ */ "owner_id" {
             #[cfg(feature = "pk-uuid")]
             form.field(&UUIDField::new(name));
             #[cfg(not(feature = "pk-uuid"))]
             form.field(&NumericField::integer(name));
         } else {
             form.field(&TextField::text(name));
         }
     }
```
</mutant>

<mutant id="M356" module="pk-big" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : Voir M175.
à faire : exclude_re `'tests::'`
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 689 dans les sources figées)
fonction : `tests::setup`
mutation : delete field id from struct ticket::ActiveModel expression in tests::setup
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'delete field id from struct ticket::ActiveModel expression in tests::setup'`

```diff
@@ -681,17 +681,17 @@
     async fn setup() -> ADb {
         let db = db().await;
         let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
         db.execute(&schema.create_table_from_entity(ticket::Entity))
             .await
             .unwrap();
         for (id, owner, title) in [(1, pk(10), "one"), (2, pk(20), "two")] {
             ticket::ActiveModel {
-                id: Set(id),
+                 /* ~ changed by cargo-mutants ~ */
                 owner_id: Set(Some(owner)),
                 title: Set(title.into()),
                 ..Default::default()
             }
             .insert(&db)
             .await
             .unwrap();
         }
```
</mutant>

<mutant id="M357" module="pk-big" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : Voir M178.
à faire : exclude_re `'tests::'`
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 815 dans les sources figées)
fonction : `tests::assert_refused`
mutation : replace tests::assert_refused with ()
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::assert_refused with \(\)'`

```diff
@@ -807,20 +807,17 @@
         ticket::Entity::find_by_id(id).one(&**db).await.unwrap()
     }
 
     fn refusal_message() -> String {
         Refusal::new(RefusalReason::NoRight).message()
     }
 
     fn assert_refused(result: Result<(), DbErr>) {
-        match result {
-            Err(DbErr::Custom(message)) => assert_eq!(message, refusal_message()),
-            other => panic!("expected the gate's refusal, got {other:?}"),
-        }
+        () /* ~ changed by cargo-mutants ~ */
     }
 
     fn assert_fields_refused(result: Result<(), DbErr>) {
         match result {
             Err(DbErr::Custom(message)) => assert!(message.contains("fields refused"), "{message}"),
             other => panic!("expected the fields' refusal, got {other:?}"),
         }
     }
```
</mutant>

<mutant id="M358" module="pk-big" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : Voir M177.
à faire : exclude_re `'tests::'`
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 822 dans les sources figées)
fonction : `tests::assert_fields_refused`
mutation : replace tests::assert_fields_refused with ()
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::assert_fields_refused with \(\)'`

```diff
@@ -814,20 +814,17 @@
     fn assert_refused(result: Result<(), DbErr>) {
         match result {
             Err(DbErr::Custom(message)) => assert_eq!(message, refusal_message()),
             other => panic!("expected the gate's refusal, got {other:?}"),
         }
     }
 
     fn assert_fields_refused(result: Result<(), DbErr>) {
-        match result {
-            Err(DbErr::Custom(message)) => assert!(message.contains("fields refused"), "{message}"),
-            other => panic!("expected the fields' refusal, got {other:?}"),
-        }
+        () /* ~ changed by cargo-mutants ~ */
     }
 
     // --- the form must be gated ---
 
     #[tokio::test]
     async fn an_open_form_is_refused_on_every_context_and_writes_nothing() {
         let db = setup().await;
         let before = tickets(&db).await;
```
</mutant>

<mutant id="M359" module="pk-big" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : Voir M179.
à faire : exclude_re `'tests::'`
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 1416 dans les sources figées)
fonction : `tests::setup_vaults`
mutation : delete field id from struct vault::ActiveModel expression in tests::setup_vaults
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'delete field id from struct vault::ActiveModel expression in tests::setup_vaults'`

```diff
@@ -1408,17 +1408,17 @@
             nick: Set(Some("Al".into())),
             api_token: Set(Some("tok-old".into())),
             hash: Set(Some("H1".into())),
         }
         .insert(&db)
         .await
         .unwrap();
         vault::ActiveModel {
-            id: Set(2),
+             /* ~ changed by cargo-mutants ~ */
             name: Set("beta".into()),
             ..Default::default()
         }
         .insert(&db)
         .await
         .unwrap();
         locked::ActiveModel {
             id: Set(1),
```
</mutant>

<mutant id="M360" module="pk-big" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : Voir M180.
à faire : exclude_re `'tests::'`
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 1475 dans les sources figées)
fonction : `tests::assert_trace`
mutation : replace tests::assert_trace with ()
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::assert_trace with \(\)'`

```diff
@@ -1467,23 +1467,17 @@
     fn assert_trace(
         row: &crate::auth::history::Model,
         action: &str,
         resource_key: &str,
         object_pk: &str,
         object_repr: &str,
         user: &CurrentUser,
     ) {
-        assert_eq!(row.action, action);
-        assert_eq!(row.resource_key, resource_key);
-        assert_eq!(row.object_pk, object_pk);
-        assert_eq!(row.object_repr, object_repr);
-        assert_eq!(row.user_id, user.id);
-        assert_eq!(row.username, user.username);
-        assert_eq!(row.batch_id, None);
+        () /* ~ changed by cargo-mutants ~ */
     }
 
     fn summary_of(row: &crate::auth::history::Model) -> serde_json::Value {
         serde_json::from_str(row.summary.as_deref().expect("a summary")).unwrap()
     }
 
     // --- the trace: create ---
 
```
</mutant>

<mutant id="M361" module="pk-big" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : Voir M181.
à faire : exclude_re `'tests::'`
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 1965 dans les sources figées)
fonction : `tests::account_exists`
mutation : replace tests::account_exists -> bool with false
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::account_exists -> bool with false'`

```diff
@@ -1957,21 +1957,17 @@
         .unwrap();
         let mut su = ranked(member(pk(30), NOTHING), Rang::Superuser);
         su.groupes.clear();
         (db, su)
     }
 
     #[cfg(feature = "admin")]
     async fn account_exists(db: &ADb, n: u8) -> bool {
-        crate::auth::user::Entity::find_by_id(pk(n))
-            .one(db)
-            .await
-            .unwrap()
-            .is_some()
+        false /* ~ changed by cargo-mutants ~ */
     }
 
     #[cfg(feature = "admin")]
     async fn group_one(db: &ADb) -> crate::auth::permissions::group::Model {
         crate::auth::permissions::group::Entity::find_by_id(1)
             .one(db)
             .await
             .unwrap()
```
</mutant>

<mutant id="M362" module="pk-uuid" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : Voir M174 (passe pk-uuid).
à faire : voir M174
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 183 dans les sources figées)
fonction : `joined`
mutation : replace && with || in joined
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace && with \|\| in joined'`

```diff
@@ -175,17 +175,17 @@
     new: String,
 }
 
 /// A list's values as the form sends them, the way they are stored: trimmed,
 /// in their order, an empty one or a repeat dropped.
 fn joined(raw: &str) -> String {
     let mut values: Vec<&str> = Vec::new();
     for value in raw.split(',').map(str::trim) {
-        if !value.is_empty() && !values.contains(&value) {
+        if !value.is_empty() || /* ~ changed by cargo-mutants ~ */ !values.contains(&value) {
             values.push(value);
         }
     }
     values.join(",")
 }
 
 /// Among the lists the form writes (`written`), those whose values differ
 /// from `before`: the only ones written and traced, as a column is. Sorted
```
</mutant>

<mutant id="M363" module="pk-uuid" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : Voir M175.
à faire : exclude_re `'tests::'`
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 689 dans les sources figées)
fonction : `tests::setup`
mutation : delete field id from struct ticket::ActiveModel expression in tests::setup
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'delete field id from struct ticket::ActiveModel expression in tests::setup'`

```diff
@@ -681,17 +681,17 @@
     async fn setup() -> ADb {
         let db = db().await;
         let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
         db.execute(&schema.create_table_from_entity(ticket::Entity))
             .await
             .unwrap();
         for (id, owner, title) in [(1, pk(10), "one"), (2, pk(20), "two")] {
             ticket::ActiveModel {
-                id: Set(id),
+                 /* ~ changed by cargo-mutants ~ */
                 owner_id: Set(Some(owner)),
                 title: Set(title.into()),
                 ..Default::default()
             }
             .insert(&db)
             .await
             .unwrap();
         }
```
</mutant>

<mutant id="M364" module="pk-uuid" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : Voir M176.
à faire : exclude_re `'tests::'`
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 748 dans les sources figées)
fonction : `tests::register`
mutation : replace == with != in tests::register
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace == with != in tests::register'`

```diff
@@ -740,17 +740,17 @@
     const UPDATE: [bool; 7] = [false, false, false, true, false, false, false];
     const UPDATE_OWN: [bool; 7] = [false, false, false, false, false, true, false];
     const DELETE: [bool; 7] = [false, false, false, false, true, false, false];
     const DELETE_OWN: [bool; 7] = [false, false, false, false, false, false, true];
     const NOTHING: [bool; 7] = [false; 7];
     const EVERYTHING: [bool; 7] = [true, true, true, true, true, true, true];
 
     fn register(form: &mut Forms, name: &str) {
-        if name == "owner_id" {
+        if name != /* ~ changed by cargo-mutants ~ */ "owner_id" {
             #[cfg(feature = "pk-uuid")]
             form.field(&UUIDField::new(name));
             #[cfg(not(feature = "pk-uuid"))]
             form.field(&NumericField::integer(name));
         } else {
             form.field(&TextField::text(name));
         }
     }
```
</mutant>

<mutant id="M365" module="pk-uuid" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : Voir M178.
à faire : exclude_re `'tests::'`
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 815 dans les sources figées)
fonction : `tests::assert_refused`
mutation : replace tests::assert_refused with ()
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::assert_refused with \(\)'`

```diff
@@ -807,20 +807,17 @@
         ticket::Entity::find_by_id(id).one(&**db).await.unwrap()
     }
 
     fn refusal_message() -> String {
         Refusal::new(RefusalReason::NoRight).message()
     }
 
     fn assert_refused(result: Result<(), DbErr>) {
-        match result {
-            Err(DbErr::Custom(message)) => assert_eq!(message, refusal_message()),
-            other => panic!("expected the gate's refusal, got {other:?}"),
-        }
+        () /* ~ changed by cargo-mutants ~ */
     }
 
     fn assert_fields_refused(result: Result<(), DbErr>) {
         match result {
             Err(DbErr::Custom(message)) => assert!(message.contains("fields refused"), "{message}"),
             other => panic!("expected the fields' refusal, got {other:?}"),
         }
     }
```
</mutant>

<mutant id="M366" module="pk-uuid" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : Voir M177.
à faire : exclude_re `'tests::'`
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 822 dans les sources figées)
fonction : `tests::assert_fields_refused`
mutation : replace tests::assert_fields_refused with ()
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::assert_fields_refused with \(\)'`

```diff
@@ -814,20 +814,17 @@
     fn assert_refused(result: Result<(), DbErr>) {
         match result {
             Err(DbErr::Custom(message)) => assert_eq!(message, refusal_message()),
             other => panic!("expected the gate's refusal, got {other:?}"),
         }
     }
 
     fn assert_fields_refused(result: Result<(), DbErr>) {
-        match result {
-            Err(DbErr::Custom(message)) => assert!(message.contains("fields refused"), "{message}"),
-            other => panic!("expected the fields' refusal, got {other:?}"),
-        }
+        () /* ~ changed by cargo-mutants ~ */
     }
 
     // --- the form must be gated ---
 
     #[tokio::test]
     async fn an_open_form_is_refused_on_every_context_and_writes_nothing() {
         let db = setup().await;
         let before = tickets(&db).await;
```
</mutant>

<mutant id="M367" module="pk-uuid" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : Voir M179.
à faire : exclude_re `'tests::'`
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 1416 dans les sources figées)
fonction : `tests::setup_vaults`
mutation : delete field id from struct vault::ActiveModel expression in tests::setup_vaults
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'delete field id from struct vault::ActiveModel expression in tests::setup_vaults'`

```diff
@@ -1408,17 +1408,17 @@
             nick: Set(Some("Al".into())),
             api_token: Set(Some("tok-old".into())),
             hash: Set(Some("H1".into())),
         }
         .insert(&db)
         .await
         .unwrap();
         vault::ActiveModel {
-            id: Set(2),
+             /* ~ changed by cargo-mutants ~ */
             name: Set("beta".into()),
             ..Default::default()
         }
         .insert(&db)
         .await
         .unwrap();
         locked::ActiveModel {
             id: Set(1),
```
</mutant>

<mutant id="M368" module="pk-uuid" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : Voir M180.
à faire : exclude_re `'tests::'`
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 1475 dans les sources figées)
fonction : `tests::assert_trace`
mutation : replace tests::assert_trace with ()
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::assert_trace with \(\)'`

```diff
@@ -1467,23 +1467,17 @@
     fn assert_trace(
         row: &crate::auth::history::Model,
         action: &str,
         resource_key: &str,
         object_pk: &str,
         object_repr: &str,
         user: &CurrentUser,
     ) {
-        assert_eq!(row.action, action);
-        assert_eq!(row.resource_key, resource_key);
-        assert_eq!(row.object_pk, object_pk);
-        assert_eq!(row.object_repr, object_repr);
-        assert_eq!(row.user_id, user.id);
-        assert_eq!(row.username, user.username);
-        assert_eq!(row.batch_id, None);
+        () /* ~ changed by cargo-mutants ~ */
     }
 
     fn summary_of(row: &crate::auth::history::Model) -> serde_json::Value {
         serde_json::from_str(row.summary.as_deref().expect("a summary")).unwrap()
     }
 
     // --- the trace: create ---
 
```
</mutant>

<mutant id="M369" module="pk-uuid" verdict="raté">
<analyse>
catégorie : code de test
pourquoi : Voir M181.
à faire : exclude_re `'tests::'`
</analyse>
fichier : `runique/src/auth/gate/save.rs` (ligne 1965 dans les sources figées)
fonction : `tests::account_exists`
mutation : replace tests::account_exists -> bool with false
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::account_exists -> bool with false'`

```diff
@@ -1957,21 +1957,17 @@
         .unwrap();
         let mut su = ranked(member(pk(30), NOTHING), Rang::Superuser);
         su.groupes.clear();
         (db, su)
     }
 
     #[cfg(feature = "admin")]
     async fn account_exists(db: &ADb, n: u8) -> bool {
-        crate::auth::user::Entity::find_by_id(pk(n))
-            .one(db)
-            .await
-            .unwrap()
-            .is_some()
+        false /* ~ changed by cargo-mutants ~ */
     }
 
     #[cfg(feature = "admin")]
     async fn group_one(db: &ADb) -> crate::auth::permissions::group::Model {
         crate::auth::permissions::group::Entity::find_by_id(1)
             .one(db)
             .await
             .unwrap()
```
</mutant>

<mutant id="M370" module="runique_test" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : `use_color` décide des codes ANSI dans la sortie de `runique test` (respect de `NO_COLOR`, sortie redirigée). Sa valeur dépend du terminal et de variables d'environnement globales : non testable en l'état. Priorité faible.
à faire : extraire `fn color_from(no_color: bool, forced: bool, tty: bool) -> bool` et la tester sur sa table : `(true,_,_)` → false, `(false,true,false)` → true, `(false,false,true)` → true, `(false,false,false)` → false. `use_color` ne ferait plus que lire l'environnement.
</analyse>
fichier : `runique/src/runique_test/outcome.rs` (ligne 190 dans les sources figées)
fonction : `use_color`
mutation : replace use_color -> bool with true
rejouer : `cargo mutants -p runique -f runique/src/runique_test/outcome.rs -F 'replace use_color -> bool with true'`

```diff
@@ -182,18 +182,17 @@
         Ok(())
     }
 }
 
 /// Colors only when someone is reading: not in CI logs or piped output, and
 /// never when `NO_COLOR` is set. `runique test` pipes the output to space it
 /// out, so it tells us through an env var that a terminal is on the other end.
 fn use_color() -> bool {
-    std::env::var_os("NO_COLOR").is_none()
-        && (std::env::var_os(TEST_COLOR_ENV).is_some() || std::io::stdout().is_terminal())
+    true /* ~ changed by cargo-mutants ~ */
 }
 
 /// Drops what makes a query long without telling you anything: a `SELECT`'s
 /// column list (shown as `…`) and a write's `RETURNING` clause.
 fn shorten_sql(sql: &str) -> String {
     let sql = sql.split_once(" RETURNING ").map_or(sql, |(head, _)| head);
     match (sql.starts_with("SELECT "), sql.find(" FROM ")) {
         (true, Some(from)) => format!("SELECT …{}", &sql[from..]),
```
</mutant>

<mutant id="M371" module="runique_test" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M370.
à faire : voir M370.
</analyse>
fichier : `runique/src/runique_test/outcome.rs` (ligne 190 dans les sources figées)
fonction : `use_color`
mutation : replace use_color -> bool with false
rejouer : `cargo mutants -p runique -f runique/src/runique_test/outcome.rs -F 'replace use_color -> bool with false'`

```diff
@@ -182,18 +182,17 @@
         Ok(())
     }
 }
 
 /// Colors only when someone is reading: not in CI logs or piped output, and
 /// never when `NO_COLOR` is set. `runique test` pipes the output to space it
 /// out, so it tells us through an env var that a terminal is on the other end.
 fn use_color() -> bool {
-    std::env::var_os("NO_COLOR").is_none()
-        && (std::env::var_os(TEST_COLOR_ENV).is_some() || std::io::stdout().is_terminal())
+    false /* ~ changed by cargo-mutants ~ */
 }
 
 /// Drops what makes a query long without telling you anything: a `SELECT`'s
 /// column list (shown as `…`) and a write's `RETURNING` clause.
 fn shorten_sql(sql: &str) -> String {
     let sql = sql.split_once(" RETURNING ").map_or(sql, |(head, _)| head);
     match (sql.starts_with("SELECT "), sql.find(" FROM ")) {
         (true, Some(from)) => format!("SELECT …{}", &sql[from..]),
```
</mutant>

<mutant id="M372" module="runique_test" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M370 (cas `(false,true,false)`).
à faire : voir M370.
</analyse>
fichier : `runique/src/runique_test/outcome.rs` (ligne 191 dans les sources figées)
fonction : `use_color`
mutation : replace || with && in use_color
rejouer : `cargo mutants -p runique -f runique/src/runique_test/outcome.rs -F 'replace \|\| with && in use_color'`

```diff
@@ -183,17 +183,17 @@
     }
 }
 
 /// Colors only when someone is reading: not in CI logs or piped output, and
 /// never when `NO_COLOR` is set. `runique test` pipes the output to space it
 /// out, so it tells us through an env var that a terminal is on the other end.
 fn use_color() -> bool {
     std::env::var_os("NO_COLOR").is_none()
-        && (std::env::var_os(TEST_COLOR_ENV).is_some() || std::io::stdout().is_terminal())
+        && (std::env::var_os(TEST_COLOR_ENV).is_some() && /* ~ changed by cargo-mutants ~ */ std::io::stdout().is_terminal())
 }
 
 /// Drops what makes a query long without telling you anything: a `SELECT`'s
 /// column list (shown as `…`) and a write's `RETURNING` clause.
 fn shorten_sql(sql: &str) -> String {
     let sql = sql.split_once(" RETURNING ").map_or(sql, |(head, _)| head);
     match (sql.starts_with("SELECT "), sql.find(" FROM ")) {
         (true, Some(from)) => format!("SELECT …{}", &sql[from..]),
```
</mutant>

<mutant id="M373" module="runique_test" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : voir M370 (cas `NO_COLOR` réglé sur un terminal).
à faire : voir M370.
</analyse>
fichier : `runique/src/runique_test/outcome.rs` (ligne 191 dans les sources figées)
fonction : `use_color`
mutation : replace && with || in use_color
rejouer : `cargo mutants -p runique -f runique/src/runique_test/outcome.rs -F 'replace && with \|\| in use_color'`

```diff
@@ -183,17 +183,17 @@
     }
 }
 
 /// Colors only when someone is reading: not in CI logs or piped output, and
 /// never when `NO_COLOR` is set. `runique test` pipes the output to space it
 /// out, so it tells us through an env var that a terminal is on the other end.
 fn use_color() -> bool {
     std::env::var_os("NO_COLOR").is_none()
-        && (std::env::var_os(TEST_COLOR_ENV).is_some() || std::io::stdout().is_terminal())
+        || /* ~ changed by cargo-mutants ~ */ (std::env::var_os(TEST_COLOR_ENV).is_some() || std::io::stdout().is_terminal())
 }
 
 /// Drops what makes a query long without telling you anything: a `SELECT`'s
 /// column list (shown as `…`) and a write's `RETURNING` clause.
 fn shorten_sql(sql: &str) -> String {
     let sql = sql.split_once(" RETURNING ").map_or(sql, |(head, _)| head);
     match (sql.starts_with("SELECT "), sql.find(" FROM ")) {
         (true, Some(from)) => format!("SELECT …{}", &sql[from..]),
```
</mutant>

<mutant id="M374" module="security" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : Le test existant `an_argon2_hash_at_runiques_cost_verifies_one_asking_for_more_is_refused` (`tests/utils/test_password.rs`) ne prouve rien : en remplaçant `m=19456` par `m=4194304` dans un hash existant, il le rend faux, donc `verify` renvoie `false` même sans la garde (après avoir alloué 4 Gio). Aucun test ne présente un hash *valide* aux paramètres excessifs. Le risque est un déni de service par un hash forgé.
à faire : test unitaire dans `security/password.rs` (accès direct à `argon2`) : calculer un vrai hash de « secret » avec `argon2::Params::new(1024, 9, 1, None)` (t=9 > 8, bon marché), puis `BaseHash::new().verify("secret", &h)` → `false` ; un contrôle avec `t=2` → `true`. Ajouter p=5 (m=1024, t=1) → `false`. Le même défaut existe pour le test scrypt (`ln=17`→`ln=30`, hors tranche).
</analyse>
fichier : `runique/src/security/password.rs` (ligne 63 dans les sources figées)
fonction : `argon2_cost_allowed`
mutation : replace argon2_cost_allowed -> bool with true
rejouer : `cargo mutants -p runique -f runique/src/security/password.rs -F 'replace argon2_cost_allowed -> bool with true'`

```diff
@@ -55,21 +55,17 @@
 const MAX_ARGON2_T_COST: u32 = 8;
 const MAX_ARGON2_P_COST: u32 = 4;
 const MAX_SCRYPT_LOG_N: u8 = 17;
 const MAX_SCRYPT_R: u32 = 8;
 const MAX_SCRYPT_P: u32 = 4;
 const MAX_BCRYPT_COST: u32 = 14;
 
 fn argon2_cost_allowed(hash: &PasswordHash) -> bool {
-    argon2::Params::try_from(hash).is_ok_and(|p| {
-        p.m_cost() <= MAX_ARGON2_M_COST_KIB
-            && p.t_cost() <= MAX_ARGON2_T_COST
-            && p.p_cost() <= MAX_ARGON2_P_COST
-    })
+    true /* ~ changed by cargo-mutants ~ */
 }
 
 fn scrypt_cost_allowed(hash: &PasswordHash) -> bool {
     scrypt::Params::try_from(hash).is_ok_and(|p| {
         p.log_n() <= MAX_SCRYPT_LOG_N && p.r() <= MAX_SCRYPT_R && p.p() <= MAX_SCRYPT_P
     })
 }
 
```
</mutant>

<mutant id="M375" module="security" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `impl Default for PasswordConfig` renvoie exactement `Self::Auto(AutoConfig::default())`, le corps de `auto()`.
à faire : exclude_re `'replace PasswordConfig::auto -> Self with Default::default\(\)'`
</analyse>
fichier : `runique/src/security/password.rs` (ligne 404 dans les sources figées)
fonction : `PasswordConfig::auto`
mutation : replace PasswordConfig::auto -> Self with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/security/password.rs -F 'replace PasswordConfig::auto -> Self with Default::default\(\)'`

```diff
@@ -396,17 +396,17 @@
             pre_hash_hook: None,
         }
     }
 }
 
 impl PasswordConfig {
     /// `Auto` mode with the default algorithm (Argon2) and `allow_empty: false`.
     pub fn auto() -> Self {
-        Self::Auto(AutoConfig::default())
+        Default::default() /* ~ changed by cargo-mutants ~ */
     }
     /// `Auto` mode using the given algorithm (other `AutoConfig` fields default).
     pub fn auto_with(algorithm: Manual) -> Self {
         Self::Auto(AutoConfig {
             algorithm,
             ..Default::default()
         })
     }
```
</mutant>

<mutant id="M376" module="security" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : Voir M374 : avec `m_ok || (t_ok && p_ok)`, un `m_cost` raisonnable suffit à accepter t ou p excessifs.
à faire : le hash valide t=9, m=1024, p=1 de M374 → `false` (le mutant l'accepte).
</analyse>
fichier : `runique/src/security/password.rs` (ligne 65 dans les sources figées)
fonction : `argon2_cost_allowed`
mutation : replace && with || in argon2_cost_allowed
rejouer : `cargo mutants -p runique -f runique/src/security/password.rs -F 'replace && with \|\| in argon2_cost_allowed'`

```diff
@@ -57,17 +57,17 @@
 const MAX_SCRYPT_LOG_N: u8 = 17;
 const MAX_SCRYPT_R: u32 = 8;
 const MAX_SCRYPT_P: u32 = 4;
 const MAX_BCRYPT_COST: u32 = 14;
 
 fn argon2_cost_allowed(hash: &PasswordHash) -> bool {
     argon2::Params::try_from(hash).is_ok_and(|p| {
         p.m_cost() <= MAX_ARGON2_M_COST_KIB
-            && p.t_cost() <= MAX_ARGON2_T_COST
+            || /* ~ changed by cargo-mutants ~ */ p.t_cost() <= MAX_ARGON2_T_COST
             && p.p_cost() <= MAX_ARGON2_P_COST
     })
 }
 
 fn scrypt_cost_allowed(hash: &PasswordHash) -> bool {
     scrypt::Params::try_from(hash).is_ok_and(|p| {
         p.log_n() <= MAX_SCRYPT_LOG_N && p.r() <= MAX_SCRYPT_R && p.p() <= MAX_SCRYPT_P
     })
```
</mutant>

<mutant id="M377" module="security" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : Voir M374 : avec `(m_ok && t_ok) || p_ok`, un `p_cost` raisonnable suffit à accepter m ou t excessifs.
à faire : le même hash t=9, p=1 de M374 → `false` (le mutant l'accepte).
</analyse>
fichier : `runique/src/security/password.rs` (ligne 66 dans les sources figées)
fonction : `argon2_cost_allowed`
mutation : replace && with || in argon2_cost_allowed
rejouer : `cargo mutants -p runique -f runique/src/security/password.rs -F 'replace && with \|\| in argon2_cost_allowed'`

```diff
@@ -58,17 +58,17 @@
 const MAX_SCRYPT_R: u32 = 8;
 const MAX_SCRYPT_P: u32 = 4;
 const MAX_BCRYPT_COST: u32 = 14;
 
 fn argon2_cost_allowed(hash: &PasswordHash) -> bool {
     argon2::Params::try_from(hash).is_ok_and(|p| {
         p.m_cost() <= MAX_ARGON2_M_COST_KIB
             && p.t_cost() <= MAX_ARGON2_T_COST
-            && p.p_cost() <= MAX_ARGON2_P_COST
+            || /* ~ changed by cargo-mutants ~ */ p.p_cost() <= MAX_ARGON2_P_COST
     })
 }
 
 fn scrypt_cost_allowed(hash: &PasswordHash) -> bool {
     scrypt::Params::try_from(hash).is_ok_and(|p| {
         p.log_n() <= MAX_SCRYPT_LOG_N && p.r() <= MAX_SCRYPT_R && p.p() <= MAX_SCRYPT_P
     })
 }
```
</mutant>

<mutant id="M378" module="security" verdict="délai">
<analyse>
catégorie : délai attendu
pourquoi : Sans la garde, le test bcrypt de coût 31 lance 2^31 tours : le délai est la détection attendue.
à faire : rien
</analyse>
fichier : `runique/src/security/password.rs` (ligne 78 dans les sources figées)
fonction : `bcrypt_cost_allowed`
mutation : replace bcrypt_cost_allowed -> bool with true
rejouer : `cargo mutants -p runique -f runique/src/security/password.rs -F 'replace bcrypt_cost_allowed -> bool with true'`

```diff
@@ -70,19 +70,17 @@
 fn scrypt_cost_allowed(hash: &PasswordHash) -> bool {
     scrypt::Params::try_from(hash).is_ok_and(|p| {
         p.log_n() <= MAX_SCRYPT_LOG_N && p.r() <= MAX_SCRYPT_R && p.p() <= MAX_SCRYPT_P
     })
 }
 
 /// `$2b$12$…`: the cost is the two digits after the version.
 fn bcrypt_cost_allowed(hash: &str) -> bool {
-    hash.get(4..6)
-        .and_then(|cost| cost.parse::<u32>().ok())
-        .is_some_and(|cost| cost <= MAX_BCRYPT_COST)
+    true /* ~ changed by cargo-mutants ~ */
 }
 
 fn verify_constant_time<E>(
     verify_once: impl Fn(&str) -> Result<bool, E>,
     hash: &str,
     dummy: &str,
 ) -> bool {
     match verify_once(hash) {
```
</mutant>

<mutant id="M379" module="security" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : Le cas `allow_empty: true` n'est testé que via `auto_process`, jamais via `PasswordService::hash`. Avec le mutant, le refus vient toujours de la politique (`PASSWORD_EMPTY_REFUSED`). Sans lui, avec Argon2/bcrypt/scrypt, l'erreur vient du hasher (`PASSWORD_EMPTY`) ; avec `Manual::Custom`, le hash réussit. À noter : avec les algorithmes intégrés, `allow_empty` ne permet donc jamais de hacher un mot de passe vide, contrairement à la doc de `hash()` (« Rejects an empty password unless Auto mode has allow_empty set »). C'est une incohérence doc/code à trancher, pas le mutant lui-même.
à faire : test dans `tests/utils/test_password.rs` : `AutoConfig { allow_empty: true, algorithm: Manual::Custom(Box::new(<hasher de test qui accepte "">)), .. }` → `hash("")` est `Ok`. Ou, avec Argon2, vérifier que le message d'erreur n'est pas celui de la politique (`!err.contains("Empty password not allowed")`).
</analyse>
fichier : `runique/src/security/password.rs` (ligne 505 dans les sources figées)
fonction : `PasswordService::hash`
mutation : replace match guard !config.allow_empty with true in PasswordService::hash
rejouer : `cargo mutants -p runique -f runique/src/security/password.rs -F 'replace match guard !config\.allow_empty with true in PasswordService::hash'`

```diff
@@ -497,17 +497,17 @@
     /// for `Custom`, and always an error for `Delegated` (no password is ever
     /// hashed when authentication is external). Rejects an empty password
     /// unless `Auto` mode has `allow_empty` set, and rejects a password that
     /// already looks like a hash (prevents accidental double-hashing).
     pub fn hash(&self, password: &str) -> Result<String, String> {
         // check allow_empty policy for Auto mode
         if password.is_empty() {
             match &self.config {
-                PasswordConfig::Auto(config) if !config.allow_empty => {
+                PasswordConfig::Auto(config) if true /* ~ changed by cargo-mutants ~ */ => {
                     return Err(t(
                         runique_i18n::keys::framework::forms::error::PASSWORD_EMPTY_REFUSED,
                     )
                     .into_owned());
                 }
                 _ => {}
             }
         }
```
</mutant>

<mutant id="M380" module="templates" verdict="raté">
<analyse>
catégorie : test manquant
pourquoi : avec `==`, un fuseau non UTC n'est jamais enregistré : `display_time` reste en UTC. `tests/app/test_timezone.rs` ne vérifie que l'acceptation ou le refus au démarrage, pas le rendu.
à faire : dans `test_timezone.rs`, une app avec `config.timezone = "Europe/Paris"`. Rendre `{{ "2026-01-15T12:00:00" | display_time }}` (format accepté par `display_time_text`) via le Tera de l'engine : le résultat doit contenir `13:00`, et `12:00` en `UTC`.
</analyse>
fichier : `runique/src/templates/loader.rs` (ligne 103 dans les sources figées)
fonction : `TemplateLoader::load`
mutation : replace != with == in TemplateLoader::load
rejouer : `cargo mutants -p runique -f runique/src/templates/loader.rs -F 'replace != with == in TemplateLoader::load'`

```diff
@@ -95,17 +95,17 @@
             config.static_files.media_url.clone(),
             config.static_files.static_runique_url.clone(),
             config.static_files.media_runique.clone(),
             url_registry.clone(),
         );
 
         // `UTC`, the default, changes nothing: dates are stored in it.
         if let Ok(zone) = config.timezone.parse::<chrono_tz::Tz>()
-            && zone != chrono_tz::UTC
+            && zone == /* ~ changed by cargo-mutants ~ */ chrono_tz::UTC
         {
             static_tera::register_time_zone(&mut tera, zone);
         }
 
         static_tera::register_integrity_filter(&mut tera, integrity_map.site.clone());
 
         // 3. Runique's templates, the admin's with their block includes
         //    rewritten, then the developer's (WITH preprocess). One batch:
```
</mutant>

<mutant id="M381" module="templates" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : `internal_count` ne sert qu'aux champs du journal `TEMPLATES_LOADED`. Ce canal (`builder.templates`) est coupé dans les tests, donc même un éventuel dépassement en `-` n'est pas exécuté.
à faire : rien
</analyse>
fichier : `runique/src/templates/loader.rs` (ligne 154 dans les sources figées)
fonction : `TemplateLoader::load`
mutation : replace + with - in TemplateLoader::load
rejouer : `cargo mutants -p runique -f runique/src/templates/loader.rs -F 'replace \+ with - in TemplateLoader::load'`

```diff
@@ -146,17 +146,17 @@
             tracing::error!(error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::build::log::TEMPLATES_FAILED_LOAD));
             return Err(Box::new(e));
         }
 
         if let Some(level) = crate::log::log_level!(builder.templates) {
             let internal_count = SIMPLE_TEMPLATES.len()
                 + ERROR_CORPS.len()
                 + FIELD_TEMPLATES.len()
-                + AUTH_TEMPLATES.len()
+                - /* ~ changed by cargo-mutants ~ */ AUTH_TEMPLATES.len()
                 + ADMIN_TEMPLATES.len();
             crate::runique_log!(
                 level,
                 internal = internal_count,
                 user = user_count,
                 total = internal_count + user_count,
                 "{}",
                 crate::translation::t(runique_i18n::keys::framework::build::log::TEMPLATES_LOADED)
```
</mutant>

<mutant id="M382" module="templates" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M381.
à faire : rien
</analyse>
fichier : `runique/src/templates/loader.rs` (ligne 154 dans les sources figées)
fonction : `TemplateLoader::load`
mutation : replace + with * in TemplateLoader::load
rejouer : `cargo mutants -p runique -f runique/src/templates/loader.rs -F 'replace \+ with \* in TemplateLoader::load'`

```diff
@@ -146,17 +146,17 @@
             tracing::error!(error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::build::log::TEMPLATES_FAILED_LOAD));
             return Err(Box::new(e));
         }
 
         if let Some(level) = crate::log::log_level!(builder.templates) {
             let internal_count = SIMPLE_TEMPLATES.len()
                 + ERROR_CORPS.len()
                 + FIELD_TEMPLATES.len()
-                + AUTH_TEMPLATES.len()
+                * /* ~ changed by cargo-mutants ~ */ AUTH_TEMPLATES.len()
                 + ADMIN_TEMPLATES.len();
             crate::runique_log!(
                 level,
                 internal = internal_count,
                 user = user_count,
                 total = internal_count + user_count,
                 "{}",
                 crate::translation::t(runique_i18n::keys::framework::build::log::TEMPLATES_LOADED)
```
</mutant>

<mutant id="M383" module="templates" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M381.
à faire : rien
</analyse>
fichier : `runique/src/templates/loader.rs` (ligne 155 dans les sources figées)
fonction : `TemplateLoader::load`
mutation : replace + with * in TemplateLoader::load
rejouer : `cargo mutants -p runique -f runique/src/templates/loader.rs -F 'replace \+ with \* in TemplateLoader::load'`

```diff
@@ -147,17 +147,17 @@
             return Err(Box::new(e));
         }
 
         if let Some(level) = crate::log::log_level!(builder.templates) {
             let internal_count = SIMPLE_TEMPLATES.len()
                 + ERROR_CORPS.len()
                 + FIELD_TEMPLATES.len()
                 + AUTH_TEMPLATES.len()
-                + ADMIN_TEMPLATES.len();
+                * /* ~ changed by cargo-mutants ~ */ ADMIN_TEMPLATES.len();
             crate::runique_log!(
                 level,
                 internal = internal_count,
                 user = user_count,
                 total = internal_count + user_count,
                 "{}",
                 crate::translation::t(runique_i18n::keys::framework::build::log::TEMPLATES_LOADED)
             );
```
</mutant>

<mutant id="M384" module="templates" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M381.
à faire : rien
</analyse>
fichier : `runique/src/templates/loader.rs` (ligne 153 dans les sources figées)
fonction : `TemplateLoader::load`
mutation : replace + with - in TemplateLoader::load
rejouer : `cargo mutants -p runique -f runique/src/templates/loader.rs -F 'replace \+ with - in TemplateLoader::load'`

```diff
@@ -145,17 +145,17 @@
             // Tera's error message already contains the template name and line number
             tracing::error!(error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::build::log::TEMPLATES_FAILED_LOAD));
             return Err(Box::new(e));
         }
 
         if let Some(level) = crate::log::log_level!(builder.templates) {
             let internal_count = SIMPLE_TEMPLATES.len()
                 + ERROR_CORPS.len()
-                + FIELD_TEMPLATES.len()
+                - /* ~ changed by cargo-mutants ~ */ FIELD_TEMPLATES.len()
                 + AUTH_TEMPLATES.len()
                 + ADMIN_TEMPLATES.len();
             crate::runique_log!(
                 level,
                 internal = internal_count,
                 user = user_count,
                 total = internal_count + user_count,
                 "{}",
```
</mutant>

<mutant id="M385" module="templates" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : `user_count` ne sert qu'au même journal.
à faire : rien
</analyse>
fichier : `runique/src/templates/loader.rs` (ligne 143 dans les sources figées)
fonction : `TemplateLoader::load`
mutation : replace - with + in TemplateLoader::load
rejouer : `cargo mutants -p runique -f runique/src/templates/loader.rs -F 'replace - with \+ in TemplateLoader::load'`

```diff
@@ -135,17 +135,17 @@
                             .replace("\\", "/");
 
                         all_templates.push((name, processed));
                     }
                 }
             }
         }
 
-        let user_count = all_templates.len() - internal_loaded;
+        let user_count = all_templates.len() + /* ~ changed by cargo-mutants ~ */ internal_loaded;
         if let Err(e) = tera.add_raw_templates(all_templates) {
             // Tera's error message already contains the template name and line number
             tracing::error!(error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::build::log::TEMPLATES_FAILED_LOAD));
             return Err(Box::new(e));
         }
 
         if let Some(level) = crate::log::log_level!(builder.templates) {
             let internal_count = SIMPLE_TEMPLATES.len()
```
</mutant>

<mutant id="M386" module="templates" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M381.
à faire : rien
</analyse>
fichier : `runique/src/templates/loader.rs` (ligne 153 dans les sources figées)
fonction : `TemplateLoader::load`
mutation : replace + with * in TemplateLoader::load
rejouer : `cargo mutants -p runique -f runique/src/templates/loader.rs -F 'replace \+ with \* in TemplateLoader::load'`

```diff
@@ -145,17 +145,17 @@
             // Tera's error message already contains the template name and line number
             tracing::error!(error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::build::log::TEMPLATES_FAILED_LOAD));
             return Err(Box::new(e));
         }
 
         if let Some(level) = crate::log::log_level!(builder.templates) {
             let internal_count = SIMPLE_TEMPLATES.len()
                 + ERROR_CORPS.len()
-                + FIELD_TEMPLATES.len()
+                * /* ~ changed by cargo-mutants ~ */ FIELD_TEMPLATES.len()
                 + AUTH_TEMPLATES.len()
                 + ADMIN_TEMPLATES.len();
             crate::runique_log!(
                 level,
                 internal = internal_count,
                 user = user_count,
                 total = internal_count + user_count,
                 "{}",
```
</mutant>

<mutant id="M387" module="templates" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M381.
à faire : rien
</analyse>
fichier : `runique/src/templates/loader.rs` (ligne 152 dans les sources figées)
fonction : `TemplateLoader::load`
mutation : replace + with - in TemplateLoader::load
rejouer : `cargo mutants -p runique -f runique/src/templates/loader.rs -F 'replace \+ with - in TemplateLoader::load'`

```diff
@@ -144,17 +144,17 @@
         if let Err(e) = tera.add_raw_templates(all_templates) {
             // Tera's error message already contains the template name and line number
             tracing::error!(error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::build::log::TEMPLATES_FAILED_LOAD));
             return Err(Box::new(e));
         }
 
         if let Some(level) = crate::log::log_level!(builder.templates) {
             let internal_count = SIMPLE_TEMPLATES.len()
-                + ERROR_CORPS.len()
+                - /* ~ changed by cargo-mutants ~ */ ERROR_CORPS.len()
                 + FIELD_TEMPLATES.len()
                 + AUTH_TEMPLATES.len()
                 + ADMIN_TEMPLATES.len();
             crate::runique_log!(
                 level,
                 internal = internal_count,
                 user = user_count,
                 total = internal_count + user_count,
```
</mutant>

<mutant id="M388" module="templates" verdict="raté">
<analyse>
catégorie : journal/message
pourquoi : voir M381.
à faire : rien
</analyse>
fichier : `runique/src/templates/loader.rs` (ligne 152 dans les sources figées)
fonction : `TemplateLoader::load`
mutation : replace + with * in TemplateLoader::load
rejouer : `cargo mutants -p runique -f runique/src/templates/loader.rs -F 'replace \+ with \* in TemplateLoader::load'`

```diff
@@ -144,17 +144,17 @@
         if let Err(e) = tera.add_raw_templates(all_templates) {
             // Tera's error message already contains the template name and line number
             tracing::error!(error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::build::log::TEMPLATES_FAILED_LOAD));
             return Err(Box::new(e));
         }
 
         if let Some(level) = crate::log::log_level!(builder.templates) {
             let internal_count = SIMPLE_TEMPLATES.len()
-                + ERROR_CORPS.len()
+                * /* ~ changed by cargo-mutants ~ */ ERROR_CORPS.len()
                 + FIELD_TEMPLATES.len()
                 + AUTH_TEMPLATES.len()
                 + ADMIN_TEMPLATES.len();
             crate::runique_log!(
                 level,
                 internal = internal_count,
                 user = user_count,
                 total = internal_count + user_count,
```
</mutant>

<mutant id="M389" module="templates" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : dans Tera 2.4 (`vm/interpreter.rs`, `ApplyFilter`), `f.is_safe()` ne sert qu'à appeler `val.mark_safe()`. Or `call` rend déjà `Value::safe_string(..)`, et `mark_safe` ne fait que reposer le même marqueur : le rendu est identique.
à faire : exclude_re `'replace <impl Filter<&str, TeraResult<Value>> for CsrfFieldFilter>::is_safe -> bool with false'`
</analyse>
fichier : `runique/src/templates/static_tera.rs` (ligne 30 dans les sources figées)
fonction : `<impl Filter<&str, TeraResult<Value>> for CsrfFieldFilter>::is_safe`
mutation : replace <impl Filter<&str, TeraResult<Value>> for CsrfFieldFilter>::is_safe -> bool with false
rejouer : `cargo mutants -p runique -f runique/src/templates/static_tera.rs -F 'replace <impl Filter<&str, TeraResult<Value>> for CsrfFieldFilter>::is_safe -> bool with false'`

```diff
@@ -22,17 +22,17 @@
 // the preprocessor used to inject into the template source. The rule for every
 // filter below is the same — sanitize (or build) the HTML first, mark it safe last.
 /// Tera filter rendering a hidden `<input type="hidden" name="csrf_token">` field
 /// from a raw CSRF token, HTML-escaping the token and marking the output safe.
 pub struct CsrfFieldFilter;
 
 impl Filter<&str, TeraResult<Value>> for CsrfFieldFilter {
     fn is_safe(&self) -> bool {
-        true
+        false /* ~ changed by cargo-mutants ~ */
     }
 
     fn call(&self, token: &str, _: Kwargs, _: &State) -> TeraResult<Value> {
         // The token comes from Runique's own generator, so its alphabet is already
         // attribute-safe. It is escaped anyway: the surrounding string is emitted
         // unescaped, so the safety of this tag must not rest on a guarantee made
         // in another module.
         let mut escaped = Vec::new();
```
</mutant>

<mutant id="M390" module="templates" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : voir M389 (`call` rend `Value::safe_string(&sanitize_rich(raw))`).
à faire : exclude_re `'replace <impl Filter<&str, Value> for SanitizeFilter>::is_safe -> bool with false'`
</analyse>
fichier : `runique/src/templates/static_tera.rs` (ligne 137 dans les sources figées)
fonction : `<impl Filter<&str, Value> for SanitizeFilter>::is_safe`
mutation : replace <impl Filter<&str, Value> for SanitizeFilter>::is_safe -> bool with false
rejouer : `cargo mutants -p runique -f runique/src/templates/static_tera.rs -F 'replace <impl Filter<&str, Value> for SanitizeFilter>::is_safe -> bool with false'`

```diff
@@ -129,17 +129,17 @@
 // Re-sanitizes stored rich HTML at render time. The output is ammonia's own
 // (XSS-free by construction), re-cleaned here regardless of how the value reached
 // storage — sanitization happens on output, storage is never trusted.
 /// Tera filter that re-sanitizes stored rich-text HTML at render time via `sanitize_rich`.
 pub struct SanitizeFilter;
 
 impl Filter<&str, Value> for SanitizeFilter {
     fn is_safe(&self) -> bool {
-        true
+        false /* ~ changed by cargo-mutants ~ */
     }
 
     fn call(&self, raw: &str, _: Kwargs, _: &State) -> Value {
         Value::safe_string(&sanitize_rich(raw))
     }
 }
 
 // Plain-text projection of a (possibly rich) value: strips every tag and decodes
```
</mutant>

<mutant id="M391" module="templates" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : voir M389 (`call` rend `Value::safe_string(&sanitize_markdown(..))`).
à faire : exclude_re `'replace <impl Filter<&str, Value> for MarkdownFilter>::is_safe -> bool with false'`
</analyse>
fichier : `runique/src/templates/static_tera.rs` (ligne 111 dans les sources figées)
fonction : `<impl Filter<&str, Value> for MarkdownFilter>::is_safe`
mutation : replace <impl Filter<&str, Value> for MarkdownFilter>::is_safe -> bool with false
rejouer : `cargo mutants -p runique -f runique/src/templates/static_tera.rs -F 'replace <impl Filter<&str, Value> for MarkdownFilter>::is_safe -> bool with false'`

```diff
@@ -103,17 +103,17 @@
 }
 
 // Markdown filter → HTML (tables, strikethrough, heading ids)
 /// Tera filter that renders Markdown to sanitized HTML, marked safe for direct output.
 pub struct MarkdownFilter;
 
 impl Filter<&str, Value> for MarkdownFilter {
     fn is_safe(&self) -> bool {
-        true
+        false /* ~ changed by cargo-mutants ~ */
     }
 
     fn call(&self, md: &str, _: Kwargs, _: &State) -> Value {
         let mut opts = Options::empty();
         opts.insert(Options::ENABLE_TABLES);
         opts.insert(Options::ENABLE_STRIKETHROUGH);
         opts.insert(Options::ENABLE_HEADING_ATTRIBUTES);
         let parser = Parser::new_ext(md, opts);
```
</mutant>

<mutant id="M392" module="templates" verdict="raté">
<analyse>
catégorie : équivalent
pourquoi : `n.to_string()` d'un `serde_json::Number` ne contient que des chiffres, `-`, `.`, `e` (par exemple `1e20`, `-1.5`), tous non réservés. `urlencoding::encode` les rend donc tels quels, et la branche par défaut donne le même texte.
à faire : exclude_re `'delete match arm Value::Number\(n\) in link_function'`
</analyse>
fichier : `runique/src/templates/url.rs` (ligne 58 dans les sources figées)
fonction : `link_function`
mutation : delete match arm Value::Number(n) in link_function
rejouer : `cargo mutants -p runique -f runique/src/templates/url.rs -F 'delete match arm Value::Number\(n\) in link_function'`

```diff
@@ -50,17 +50,17 @@
         let query_str = match query_val {
             Value::String(s) => s.clone(),
             Value::Object(map) => {
                 // Build ?k1=v1&k2=v2
                 map.iter()
                     .map(|(k, v)| {
                         let v_encoded: String = match v {
                             Value::String(s) => urlencoding::encode(s).into_owned(),
-                            Value::Number(n) => n.to_string(),
+                             /* ~ changed by cargo-mutants ~ */
                             _ => urlencoding::encode(&v.to_string()).into_owned(),
                         };
                         format!("{}={}", k, v_encoded)
                     })
                     .collect::<Vec<_>>()
                     .join("&")
             }
             _ => query_val.to_string(),
```
</mutant>

