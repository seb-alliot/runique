# Mutants ratés de runique : 239 à traiter

<contexte>
Passe cargo-mutants sur la crate `runique` (pas `runique_cli` ni `derive_form`), features de
`.cargo/mutants.toml` : `all-databases`, `test-utils`, `admin`, plus deux passes `big-pk` et
`pk-uuid` sur les fichiers qui en dépendent. Tests lancés sur SQLite, Postgres et MySQL (Docker).
Sources figées le 06/12/2026 00:54 ; commit 532bc490 fix test on windows + modifications locales non commitées.
Un mutant **raté** est une modification du code que toute la suite de tests laisse passer : un
comportement que rien ne vérifie. Un mutant en **délai** a fait dépasser le temps limite aux tests,
le plus souvent une boucle qui ne se termine plus.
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

## Index

| id | module | fichier | fonction | verdict |
|---|---|---|---|---|
| M001 | admin | `runique/src/admin/builder/model_admin.rs` | `ModelAdmin<E, F>::fetch_list` | raté |
| M002 | admin | `runique/src/admin/builder/model_admin.rs` | `ModelAdmin<E, F>::fetch_list` | raté |
| M003 | admin | `runique/src/admin/builder/model_admin.rs` | `ModelAdmin<E, F>::fetch_list` | raté |
| M004 | admin | `runique/src/admin/builder/registered.rs` | `log_crud` | raté |
| M005 | admin | `runique/src/admin/middleware/access.rs` | `admin_access_constraint_tests::who` | raté |
| M006 | admin | `runique/src/admin/middleware/access.rs` | `admin_access_constraint_tests::named` | raté |
| M007 | admin | `runique/src/admin/middleware/access.rs` | `declared_route_constraint_tests::engine` | raté |
| M008 | admin | `runique/src/admin/middleware/access.rs` | `admin_access_constraint_tests::named` | raté |
| M009 | admin | `runique/src/admin/middleware/access.rs` | `declared_route_constraint_tests::who` | raté |
| M010 | admin | `runique/src/admin/middleware/access.rs` | `declared_route_constraint_tests::who` | raté |
| M011 | admin | `runique/src/admin/middleware/access.rs` | `declared_route_constraint_tests::who` | raté |
| M012 | admin | `runique/src/admin/router/crud/list.rs` | `log_page` | raté |
| M013 | admin | `runique/src/admin/template/stylesheet.rs` | `PageSheets::build` | raté |
| M014 | admin | `runique/src/admin/router/permission/rights.rs` | `sent_grid` | raté |
| M015 | app | `runique/src/app/runique_app.rs` | `shutdown_tests::resolves_after` | raté |
| M016 | app | `runique/src/app/runique_app.rs` | `shutdown_tests::resolves_after` | raté |
| M017 | app | `runique/src/app/runique_app.rs` | `shutdown_tests::resolves_after` | raté |
| M018 | app | `runique/src/app/builder/checks.rs` | `RuniqueAppBuilder<P>::admin_is_ready` | raté |
| M019 | app | `runique/src/app/staging/admin.rs` | `log_boot_tests::no_guard` | raté |
| M020 | app | `runique/src/app/staging/admin.rs` | `log_boot_tests::options_without_effect` | raté |
| M021 | app | `runique/src/app/staging/applicator.rs` | `https_redirect_tests::stack` | raté |
| M022 | app | `runique/src/app/staging/applicator.rs` | `https_redirect_tests::stack` | raté |
| M023 | auth | `runique/src/auth/guard.rs` | `LoginGuard::remaining_lockout_secs` | raté |
| M024 | auth | `runique/src/auth/user.rs` | `<impl ActiveModelBehavior for ActiveModel>::before_save` | raté |
| M025 | auth | `runique/src/auth/user.rs` | `rehash_if_outdated` | raté |
| M026 | auth | `runique/src/auth/password.rs` | `handle_password_reset` | raté |
| M027 | auth | `runique/src/auth/user.rs` | `rehash_race_tests::long_ago` | raté |
| M028 | auth | `runique/src/auth/user.rs` | `rehash_race_tests::account_under_bcrypt` | raté |
| M029 | auth | `runique/src/auth/gate/rank.rs` | `tests::grid_row` | raté |
| M030 | auth | `runique/src/auth/user.rs` | `rehash_race_tests::account_under_bcrypt` | raté |
| M031 | auth | `runique/src/auth/user.rs` | `rehash_race_tests::account_under_bcrypt` | raté |
| M032 | auth | `runique/src/auth/gate/rights_grid.rs` | `set_admin_rights` | raté |
| M033 | auth | `runique/src/auth/gate/rights_grid.rs` | `set_admin_rights` | raté |
| M034 | auth | `runique/src/auth/gate/save.rs` | `tests::setup` | raté |
| M035 | auth | `runique/src/auth/gate/save.rs` | `tests::register` | raté |
| M036 | auth | `runique/src/auth/gate/save.rs` | `tests::assert_refused` | raté |
| M037 | auth | `runique/src/auth/gate/save.rs` | `tests::assert_fields_refused` | raté |
| M038 | auth | `runique/src/auth/gate/save.rs` | `tests::assert_trace` | raté |
| M039 | auth | `runique/src/auth/gate/save.rs` | `tests::setup_vaults` | raté |
| M040 | auth | `runique/src/auth/gate/save.rs` | `tests::account_exists` | raté |
| M041 | auth | `runique/src/auth/gate/write.rs` | `driver_reports_foreign_key` | raté |
| M042 | autres | `runique/src/mailer/mod.rs` | `Email::send_console` | raté |
| M043 | cli-autres | `runique/runique_cli/src/main.rs` | `main` | raté |
| M044 | cli-autres | `runique/runique_cli/src/create_superuser.rs` | `<impl Prompter for Terminal>::text` | raté |
| M045 | cli-autres | `runique/runique_cli/src/create_superuser.rs` | `<impl Prompter for Terminal>::password` | raté |
| M046 | cli-autres | `runique/runique_cli/src/create_superuser.rs` | `<impl Prompter for Terminal>::select` | raté |
| M047 | cli-autres | `runique/runique_cli/src/create_superuser.rs` | `<impl Prompter for Terminal>::password` | raté |
| M048 | cli-autres | `runique/runique_cli/src/create_superuser.rs` | `<impl Prompter for Terminal>::password` | raté |
| M049 | cli-autres | `runique/runique_cli/src/create_superuser.rs` | `<impl Prompter for Terminal>::select` | raté |
| M050 | cli-autres | `runique/runique_cli/src/create_superuser.rs` | `<impl Prompter for Terminal>::text` | raté |
| M051 | cli-autres | `runique/runique_cli/src/create_superuser.rs` | `step_algorithm` | raté |
| M052 | cli-autres | `runique/runique_cli/src/create_superuser.rs` | `step_algorithm` | raté |
| M053 | cli-autres | `runique/runique_cli/src/create_superuser.rs` | `step_review` | raté |
| M054 | cli-autres | `runique/runique_cli/src/create_superuser.rs` | `hash_via_provider` | raté |
| M055 | cli-autres | `runique/runique_cli/src/create_superuser.rs` | `hash_via_provider` | raté |
| M056 | cli-autres | `runique/runique_cli/src/create_superuser.rs` | `hash_via_provider` | raté |
| M057 | cli-autres | `runique/runique_cli/src/create_superuser.rs` | `hash_via_provider` | raté |
| M058 | cli-autres | `runique/runique_cli/src/create_superuser.rs` | `hash_via_provider` | raté |
| M059 | cli-autres | `runique/runique_cli/src/test_runner.rs` | `run_tests` | raté |
| M060 | cli-autres | `runique/runique_cli/src/master/mod.rs` | `execute` | raté |
| M061 | cli-autres | `runique/runique_cli/src/test_runner.rs` | `run_tests` | raté |
| M062 | cli-autres | `runique/runique_cli/src/test_runner.rs` | `run_tests` | raté |
| M063 | cli-autres | `runique/runique_cli/src/test_runner.rs` | `run_tests` | raté |
| M064 | cli-autres | `runique/runique_cli/src/test_runner.rs` | `run_tests` | raté |
| M065 | cli-autres | `runique/runique_cli/src/test_runner.rs` | `run_tests` | raté |
| M066 | cli-autres | `runique/runique_cli/src/test_runner.rs` | `run_tests` | raté |
| M067 | cli-autres | `runique/runique_cli/src/test_runner.rs` | `run_tests` | raté |
| M068 | cli-autres | `runique/runique_cli/src/test_runner.rs` | `run_tests` | raté |
| M069 | cli-autres | `runique/runique_cli/src/test_runner.rs` | `run_tests` | raté |
| M070 | cli-autres | `runique/runique_cli/src/test_runner.rs` | `run_tests` | raté |
| M071 | cli-autres | `runique/runique_cli/src/test_runner.rs` | `check_test_exists` | raté |
| M072 | cli-autres | `runique/runique_cli/src/test_runner.rs` | `check_test_exists` | raté |
| M073 | cli-autres | `runique/runique_cli/src/test_runner.rs` | `check_test_exists` | raté |
| M074 | cli-autres | `runique/runique_cli/src/test_runner.rs` | `check_test_exists` | raté |
| M075 | cli-autres | `runique/runique_cli/src/utils/mod.rs` | `config::env::flag_from` | raté |
| M076 | cli-autres | `runique/runique_cli/src/utils/mod.rs` | `config::env::flag_from` | raté |
| M077 | cli-autres | `runique/runique_cli/src/utils/mod.rs` | `config::env::flag_from` | raté |
| M078 | cli-autres | `runique/runique_cli/src/utils/mod.rs` | `config::env::flag_from` | raté |
| M079 | cli-autres | `runique/runique_cli/src/db/config.rs` | `redact_url` | raté |
| M080 | cli-autres | `runique/runique_cli/src/utils/mod.rs` | `config::env::flag_from` | raté |
| M081 | cli-autres | `runique/runique_cli/src/db/engine.rs` | `verify_database_driver` | raté |
| M082 | cli-autres | `runique/runique_cli/src/db/engine.rs` | `verify_database_driver` | raté |
| M083 | cli-autres | `runique/runique_cli/src/db/engine.rs` | `driver_not_enabled` | raté |
| M084 | cli-autres | `runique/runique_cli/src/db/engine.rs` | `driver_not_enabled` | raté |
| M085 | cli-autres | `runique/runique_cli/src/db/engine.rs` | `compiled_engines` | raté |
| M086 | cli-autres | `runique/runique_cli/src/db/engine.rs` | `compiled_engines` | raté |
| M087 | cli-autres | `runique/runique_cli/src/utils/lock.rs` | `lock_project` | raté |
| M088 | cli-autres | `runique/runique_cli/src/utils/password.rs` | `argon2_cost_allowed` | raté |
| M089 | cli-autres | `runique/runique_cli/src/utils/password.rs` | `argon2_cost_allowed` | raté |
| M090 | cli-autres | `runique/runique_cli/src/utils/password.rs` | `argon2_cost_allowed` | raté |
| M091 | cli-autres | `runique/runique_cli/src/utils/password.rs` | `scrypt_cost_allowed` | raté |
| M092 | cli-autres | `runique/runique_cli/src/utils/password.rs` | `scrypt_cost_allowed` | raté |
| M093 | cli-autres | `runique/runique_cli/src/utils/password.rs` | `scrypt_cost_allowed` | raté |
| M094 | cli-autres | `runique/runique_cli/src/utils/password.rs` | `scrypt_cost_allowed` | raté |
| M095 | cli-autres | `runique/runique_cli/src/utils/password.rs` | `scrypt_cost_allowed` | raté |
| M096 | cli-autres | `runique/runique_cli/src/utils/password.rs` | `scrypt_cost_allowed` | raté |
| M097 | cli-autres | `runique/runique_cli/src/utils/password.rs` | `bcrypt_cost_allowed` | raté |
| M098 | cli-autres | `runique/runique_cli/src/utils/password.rs` | `BaseHash::detect_algorithm` | raté |
| M099 | cli-autres | `runique/runique_cli/src/utils/password.rs` | `BaseHash::detect_algorithm` | raté |
| M100 | cli-autres | `runique/runique_cli/src/utils/password.rs` | `BaseHash::detect_algorithm` | raté |
| M101 | cli-autres | `runique/runique_cli/src/utils/password.rs` | `BaseHash::hash_scrypt` | raté |
| M102 | cli-autres | `runique/runique_cli/src/utils/password.rs` | `BaseHash::verify_scrypt` | raté |
| M103 | cli-autres | `runique/runique_cli/src/utils/password.rs` | `BaseHash::verify_scrypt` | raté |
| M104 | cli-autres | `runique/runique_cli/src/utils/password.rs` | `BaseHash::hash_scrypt` | raté |
| M105 | cli-autres | `runique/runique_cli/src/utils/password.rs` | `BaseHash::verify_scrypt` | raté |
| M106 | cli-autres | `runique/runique_cli/src/utils/password.rs` | `dummy_hash` | raté |
| M107 | cli-autres | `runique/runique_cli/src/utils/password.rs` | `dummy_hash` | raté |
| M108 | cli-autres | `runique/runique_cli/src/master/apply/display/mod.rs` | `Display::show` | raté |
| M109 | cli-autres | `runique/runique_cli/src/master/apply/display/mod.rs` | `Display::show` | raté |
| M110 | cli-autres | `runique/runique_cli/src/master/apply/transmit/mod.rs` | `Command::locked` | raté |
| M111 | cli-autres | `runique/runique_cli/src/master/apply/display/mod.rs` | `Display::show` | raté |
| M112 | cli-autres | `runique/runique_cli/src/master/apply/display/run_repaired.rs` | `run_repaired` | raté |
| M113 | cli-autres | `runique/runique_cli/src/master/apply/display/warn_unmigrated_type_changes.rs` | `warn_unmigrated_type_changes` | raté |
| M114 | cli-autres | `runique/runique_cli/src/master/apply/display/warn_unmigrated_type_changes.rs` | `warn_unmigrated_type_changes` | raté |
| M115 | cli-autres | `runique/runique_cli/src/master/apply/display/warn_unmigrated_type_changes.rs` | `warn_unmigrated_type_changes` | raté |
| M116 | cli-autres | `runique/runique_cli/src/master/apply/display/warn_unmigrated_type_changes.rs` | `warn_unmigrated_type_changes` | raté |
| M117 | cli-data | `runique/runique_cli/src/migration/data/enum_type/rename/execute.rs` | `execute` | raté |
| M118 | cli-data | `runique/runique_cli/src/migration/data/enum_type/rename/postgres.rs` | `rename_in_place` | raté |
| M119 | cli-data | `runique/runique_cli/src/migration/data/column/update/redefined.rs` | `redefined` | raté |
| M120 | cli-data | `runique/runique_cli/src/migration/data/enum_value/create/execute.rs` | `execute` | raté |
| M121 | cli-data | `runique/runique_cli/src/migration/data/enum_value/create/postgres.rs` | `add_to_type` | raté |
| M122 | cli-data | `runique/runique_cli/src/migration/data/enum_type/create/execute.rs` | `execute` | raté |
| M123 | cli-data | `runique/runique_cli/src/migration/data/enum_type/delete/postgres.rs` | `drop_if_unused` | raté |
| M124 | cli-data | `runique/runique_cli/src/migration/data/enum_type/delete/execute.rs` | `execute` | raté |
| M125 | cli-data | `runique/runique_cli/src/migration/data/enum_value/rename/postgres.rs` | `rename_in_type` | raté |
| M126 | cli-data | `runique/runique_cli/src/migration/data/key/rename/execute.rs` | `execute` | raté |
| M127 | cli-data | `runique/runique_cli/src/migration/data/enum_column/update/write.rs` | `write` | raté |
| M128 | cli-data | `runique/runique_cli/src/migration/data/enum_type/create/postgres.rs` | `create_if_missing` | raté |
| M129 | cli-migration | `runique/runique_cli/src/migration/runtime/engine/postgres.rs` | `finds` | raté |
| M130 | cli-migration | `runique/runique_cli/src/migration/utils/lib_file/extract_box_entries.rs` | `extract_box_entries` | raté |
| M131 | cli-migration | `runique/runique_cli/src/migration/utils/lib_file/extract_box_entries.rs` | `extract_box_entries` | raté |
| M132 | cli-migration | `runique/runique_cli/src/migration/runtime/engine/postgres.rs` | `finds` | raté |
| M133 | cli-migration | `runique/runique_cli/src/migration/up/apply/prepare/batch.rs` | `prepare` | raté |
| M134 | cli-migration | `runique/runique_cli/src/migration/up/apply/prepare/drop_unused_enum_snapshots.rs` | `drop_unused_enum_snapshots` | raté |
| M135 | cli-migration | `runique/runique_cli/src/migration/utils/migration_status/collect_data/applied.rs` | `tests::migrations_src` | raté |
| M136 | cli-migration | `runique/runique_cli/src/migration/utils/treat/destructive/treat/follows_pause.rs` | `follows_pause` | raté |
| M137 | cli-migration | `runique/runique_cli/src/migration/up/apply/applied_renames.rs` | `collect_values` | raté |
| M138 | cli-migration | `runique/runique_cli/src/migration/up/collect_data/status/mod.rs` | `CollectStatus::not_finished` | raté |
| M139 | cli-migration | `runique/runique_cli/src/migration/up/collect_data/status/mod.rs` | `CollectStatus::not_finished` | raté |
| M140 | cli-migration | `runique/runique_cli/src/migration/up/collect_data/status/mod.rs` | `CollectStatus::not_finished` | raté |
| M141 | cli-migration | `runique/runique_cli/src/migration/utils/treat/destructive/treat/follows_pause.rs` | `follows_pause` | raté |
| M142 | cli-migration | `runique/runique_cli/src/migration/up/collect_data/status/mod.rs` | `CollectStatus::not_finished` | raté |
| M143 | cli-migration | `runique/runique_cli/src/migration/utils/treat/destructive/validate/console.rs` | `Console::terminal` | raté |
| M144 | cli-migration | `runique/runique_cli/src/migration/utils/treat/destructive/validate/console.rs` | `ask_in_terminal` | raté |
| M145 | cli-migration | `runique/runique_cli/src/migration/utils/treat/destructive/validate/console.rs` | `ask_in_terminal` | raté |
| M146 | cli-orchestrator | `runique/runique_cli/src/migration/orchestrator/builder_order/treat/mod.rs` | `TreatOrder::run_tables` | raté |
| M147 | cli-orchestrator | `runique/runique_cli/src/migration/orchestrator/builder_order/validate/destructive/mod.rs` | `SortDestructive::ask_per_table` | raté |
| M148 | cli-orchestrator | `runique/runique_cli/src/migration/orchestrator/collect_data/from_master/mod.rs` | `BuilderOrchestrator<'a>::entities_path` | raté |
| M149 | cli-orchestrator | `runique/runique_cli/src/migration/orchestrator/builder_order/validate/destructive/mod.rs` | `next_table` | délai |
| M150 | cli-orchestrator | `runique/runique_cli/src/migration/orchestrator/builder_order/validate/destructive/mod.rs` | `next_table` | délai |
| M151 | cli-orchestrator | `runique/runique_cli/src/migration/orchestrator/builder_order/validate/destructive/mod.rs` | `SortDestructive::of` | raté |
| M152 | cli-orchestrator | `runique/runique_cli/src/migration/orchestrator/builder_order/treat/mod.rs` | `TreatOrder::run_tables` | raté |
| M153 | cli-orchestrator | `runique/runique_cli/src/migration/orchestrator/collect_data/route/mod.rs` | `CollectRoute::changed` | raté |
| M154 | cli-orchestrator | `runique/runique_cli/src/migration/orchestrator/collect_data/answers/mod.rs` | `answers_of` | raté |
| M155 | cli-orchestrator | `runique/runique_cli/src/migration/orchestrator/treat/build/seaorm_alter_file_path.rs` | `seaorm_alter_file_path` | raté |
| M156 | cli-orchestrator | `runique/runique_cli/src/migration/orchestrator/collect_data/from_master/mod.rs` | `BuilderOrchestrator<'a>::entities_path` | raté |
| M157 | cli-orchestrator | `runique/runique_cli/src/migration/orchestrator/builder_order/treat/mod.rs` | `TreatOrder::run_tables` | raté |
| M158 | cli-orchestrator | `runique/runique_cli/src/migration/orchestrator/treat/build/seaorm_alter_file_path.rs` | `seaorm_alter_file_path` | raté |
| M159 | cli-orchestrator | `runique/runique_cli/src/migration/orchestrator/builder_order/treat/order/file_changes.rs` | `FileChanges::table` | raté |
| M160 | cli-orchestrator | `runique/runique_cli/src/migration/orchestrator/builder_order/treat/order/file_changes.rs` | `FileChanges::table` | raté |
| M161 | cli-orchestrator | `runique/runique_cli/src/migration/orchestrator/builder_order/treat/order/file_changes.rs` | `FileChanges::table` | raté |
| M162 | cli-orchestrator | `runique/runique_cli/src/migration/orchestrator/builder_order/treat/order/timestamp.rs` | `timestamp` | délai |
| M163 | db | `runique/src/db/config.rs` | `redact_url` | raté |
| M164 | db | `runique/src/db/engine.rs` | `verify_database_driver` | raté |
| M165 | db | `runique/src/db/engine.rs` | `verify_database_driver` | raté |
| M166 | db | `runique/src/db/engine.rs` | `verify_database_driver` | raté |
| M167 | db | `runique/src/db/engine.rs` | `verify_database_driver` | raté |
| M168 | db | `runique/src/db/engine.rs` | `driver_not_enabled` | raté |
| M169 | db | `runique/src/db/engine.rs` | `compiled_engines` | raté |
| M170 | db | `runique/src/db/engine.rs` | `compiled_engines` | raté |
| M171 | forms | `runique/src/forms/database_error.rs` | `driver_error_tests::<impl DatabaseError for FakeDb>::message` | raté |
| M172 | forms | `runique/src/forms/database_error.rs` | `driver_error_tests::hides` | raté |
| M173 | forms | `runique/src/forms/database_error.rs` | `driver_error_tests::<impl std::fmt::Display for FakeDb>::fmt` | raté |
| M174 | forms | `runique/src/forms/database_error.rs` | `driver_error_tests::<impl DatabaseError for FakeDb>::message` | raté |
| M175 | forms | `runique/src/forms/fields/binary.rs` | `<impl FormField for BinaryField>::cap_max_size` | raté |
| M176 | forms | `runique/src/forms/fields/file.rs` | `cleanup_files` | raté |
| M177 | forms | `runique/src/forms/fields/file.rs` | `checked_upload_relative` | raté |
| M178 | forms | `runique/src/forms/fields/file.rs` | `ensure_safe_upload_dir` | raté |
| M179 | forms | `runique/src/forms/fields/file.rs` | `ensure_safe_upload_dir` | raté |
| M180 | forms | `runique/src/forms/fields/file.rs` | `discard_binary_value` | raté |
| M181 | forms | `runique/src/forms/fields/media.rs` | `Upload::cap_max_size` | raté |
| M182 | forms | `runique/src/forms/fields/media.rs` | `Upload::submitted_is_staged` | raté |
| M183 | forms | `runique/src/forms/fields/media.rs` | `Upload::rollback` | raté |
| M184 | forms | `runique/src/forms/fields/number.rs` | `<impl FormField for NumericField>::validate` | raté |
| M185 | forms | `runique/src/forms/prisme/multipart.rs` | `<impl Drop for StagingDir>::drop` | raté |
| M186 | forms | `runique/src/forms/prisme/multipart.rs` | `lock_exclusive` | raté |
| M187 | forms | `runique/src/forms/prisme/multipart.rs` | `remove_staging_dir` | raté |
| M188 | forms | `runique/src/forms/prisme/multipart.rs` | `lock_exclusive` | raté |
| M189 | forms | `runique/src/forms/prisme/multipart.rs` | `open_staging_lock` | raté |
| M190 | forms | `runique/src/forms/prisme/multipart.rs` | `try_lock_exclusive` | raté |
| M191 | forms | `runique/src/forms/prisme/multipart.rs` | `try_lock_exclusive` | raté |
| M192 | forms | `runique/src/forms/prisme/multipart.rs` | `try_lock_exclusive` | raté |
| M193 | forms | `runique/src/forms/prisme/multipart.rs` | `try_lock_exclusive` | raté |
| M194 | forms | `runique/src/forms/prisme/multipart.rs` | `try_lock_exclusive` | raté |
| M195 | forms | `runique/src/forms/prisme/multipart.rs` | `try_lock_exclusive` | raté |
| M196 | forms | `runique/src/forms/prisme/multipart.rs` | `has_recent_staged_file` | raté |
| M197 | forms | `runique/src/forms/prisme/multipart.rs` | `sweep_stale_staging` | raté |
| M198 | forms | `runique/src/forms/traits/form_field.rs` | `FormField::bounds` | raté |
| M199 | forms | `runique/src/forms/prisme/multipart.rs` | `try_lock_exclusive` | délai |
| M200 | forms | `runique/src/forms/traits/form_entity.rs` | `__same_name` | délai |
| M201 | http | `runique/src/http/request.rs` | `<impl Drop for Request>::drop` | raté |
| M202 | http | `runique/src/http/request.rs` | `load_user_rights_tests::request` | raté |
| M203 | middleware | `runique/src/middleware/config/mod.rs` | `MiddlewareConfig::custom` | raté |
| M204 | middleware | `runique/src/middleware/config/mod.rs` | `MiddlewareConfig::production` | raté |
| M205 | middleware | `runique/src/middleware/security/rate_limit.rs` | `RateLimiter::spawn_cleanup` | raté |
| M206 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `CleaningMemoryStore::invalidate_user_sessions` | délai |
| M207 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `<impl SessionStore for CleaningMemoryStore>::create` | raté |
| M208 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `<impl ExpiredDeletion for CleaningMemoryStore>::delete_expired` | raté |
| M209 | middleware | `runique/src/middleware/session/cleaning_store.rs` | `<impl SessionStore for CleaningMemoryStore>::load` | raté |
| M210 | middleware | `runique/src/middleware/session/session_db.rs` | `RuniqueSessionStore::create` | raté |
| M211 | pk-big | `runique/src/auth/user.rs` | `<impl ActiveModelBehavior for ActiveModel>::before_save` | raté |
| M212 | pk-big | `runique/src/auth/user.rs` | `rehash_if_outdated` | raté |
| M213 | pk-big | `runique/src/auth/user.rs` | `rehash_race_tests::long_ago` | raté |
| M214 | pk-big | `runique/src/auth/user.rs` | `rehash_race_tests::account_under_bcrypt` | raté |
| M215 | pk-big | `runique/src/auth/user.rs` | `rehash_race_tests::account_under_bcrypt` | raté |
| M216 | pk-big | `runique/src/auth/user.rs` | `rehash_race_tests::account_under_bcrypt` | raté |
| M217 | pk-big | `runique/src/auth/gate/save.rs` | `tests::register` | raté |
| M218 | pk-big | `runique/src/auth/gate/save.rs` | `tests::setup` | raté |
| M219 | pk-big | `runique/src/auth/gate/save.rs` | `tests::assert_refused` | raté |
| M220 | pk-big | `runique/src/auth/gate/save.rs` | `tests::setup_vaults` | raté |
| M221 | pk-big | `runique/src/auth/gate/save.rs` | `tests::assert_fields_refused` | raté |
| M222 | pk-big | `runique/src/auth/gate/save.rs` | `tests::assert_trace` | raté |
| M223 | pk-big | `runique/src/auth/gate/save.rs` | `tests::account_exists` | raté |
| M224 | pk-uuid | `runique/src/auth/user.rs` | `rehash_if_outdated` | raté |
| M225 | pk-uuid | `runique/src/auth/user.rs` | `rehash_race_tests::long_ago` | raté |
| M226 | pk-uuid | `runique/src/auth/user.rs` | `rehash_race_tests::account_under_bcrypt` | raté |
| M227 | pk-uuid | `runique/src/auth/user.rs` | `rehash_race_tests::account_under_bcrypt` | raté |
| M228 | pk-uuid | `runique/src/auth/gate/save.rs` | `tests::setup` | raté |
| M229 | pk-uuid | `runique/src/auth/gate/save.rs` | `tests::register` | raté |
| M230 | pk-uuid | `runique/src/auth/gate/save.rs` | `tests::assert_fields_refused` | raté |
| M231 | pk-uuid | `runique/src/auth/gate/save.rs` | `tests::assert_refused` | raté |
| M232 | pk-uuid | `runique/src/auth/gate/save.rs` | `tests::setup_vaults` | raté |
| M233 | pk-uuid | `runique/src/auth/gate/save.rs` | `tests::assert_trace` | raté |
| M234 | pk-uuid | `runique/src/auth/gate/save.rs` | `tests::account_exists` | raté |
| M235 | security | `runique/src/security/password.rs` | `<impl PasswordHasher for Manual>::verify` | raté |
| M236 | security | `runique/src/security/password.rs` | `PasswordHandler::is_hash` | raté |
| M237 | security | `runique/src/security/password.rs` | `PasswordHandler::is_hash` | raté |
| M238 | security | `runique/src/security/password.rs` | `PasswordConfig::auto` | raté |
| M239 | templates | `runique/src/templates/url.rs` | `link_function` | raté |

## Mutants

<mutant id="M001" module="admin" verdict="raté">
fichier : `runique/src/admin/builder/model_admin.rs` (ligne 414 dans les sources figées)
fonction : `ModelAdmin<E, F>::fetch_list`
mutation : replace match guard page > 1 with true in ModelAdmin<E, F>::fetch_list
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/model_admin.rs -F 'replace match guard page > 1 with true in ModelAdmin<E, F>::fetch_list'`

```diff
@@ -406,17 +406,17 @@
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

<mutant id="M002" module="admin" verdict="raté">
fichier : `runique/src/admin/builder/model_admin.rs` (ligne 414 dans les sources figées)
fonction : `ModelAdmin<E, F>::fetch_list`
mutation : replace > with >= in ModelAdmin<E, F>::fetch_list
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/model_admin.rs -F 'replace > with >= in ModelAdmin<E, F>::fetch_list'`

```diff
@@ -406,17 +406,17 @@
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

<mutant id="M003" module="admin" verdict="raté">
fichier : `runique/src/admin/builder/model_admin.rs` (ligne 455 dans les sources figées)
fonction : `ModelAdmin<E, F>::fetch_list`
mutation : replace > with >= in ModelAdmin<E, F>::fetch_list
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/model_admin.rs -F 'replace > with >= in ModelAdmin<E, F>::fetch_list'`

```diff
@@ -447,17 +447,17 @@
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

<mutant id="M004" module="admin" verdict="raté">
fichier : `runique/src/admin/builder/registered.rs` (ligne 621 dans les sources figées)
fonction : `log_crud`
mutation : replace log_crud with ()
rejouer : `cargo mutants -p runique -f runique/src/admin/builder/registered.rs -F 'replace log_crud with \(\)'`

```diff
@@ -613,25 +613,17 @@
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

<mutant id="M005" module="admin" verdict="raté">
fichier : `runique/src/admin/middleware/access.rs` (ligne 425 dans les sources figées)
fonction : `admin_access_constraint_tests::who`
mutation : replace && with || in admin_access_constraint_tests::who
rejouer : `cargo mutants -p runique -f runique/src/admin/middleware/access.rs -F 'replace && with \|\| in admin_access_constraint_tests::who'`

```diff
@@ -417,17 +417,17 @@
         (status, location, crate::utils::response_text(resp).await)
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

<mutant id="M006" module="admin" verdict="raté">
fichier : `runique/src/admin/middleware/access.rs` (ligne 435 dans les sources figées)
fonction : `admin_access_constraint_tests::named`
mutation : delete field username from struct CurrentUser expression in admin_access_constraint_tests::named
rejouer : `cargo mutants -p runique -f runique/src/admin/middleware/access.rs -F 'delete field username from struct CurrentUser expression in admin_access_constraint_tests::named'`

```diff
@@ -427,17 +427,17 @@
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

<mutant id="M007" module="admin" verdict="raté">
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

<mutant id="M008" module="admin" verdict="raté">
fichier : `runique/src/admin/middleware/access.rs` (ligne 434 dans les sources figées)
fonction : `admin_access_constraint_tests::named`
mutation : delete field id from struct CurrentUser expression in admin_access_constraint_tests::named
rejouer : `cargo mutants -p runique -f runique/src/admin/middleware/access.rs -F 'delete field id from struct CurrentUser expression in admin_access_constraint_tests::named'`

```diff
@@ -426,17 +426,17 @@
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

<mutant id="M009" module="admin" verdict="raté">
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

<mutant id="M010" module="admin" verdict="raté">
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

<mutant id="M011" module="admin" verdict="raté">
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

<mutant id="M012" module="admin" verdict="raté">
fichier : `runique/src/admin/router/crud/list.rs` (ligne 106 dans les sources figées)
fonction : `log_page`
mutation : replace log_page with ()
rejouer : `cargo mutants -p runique -f runique/src/admin/router/crud/list.rs -F 'replace log_page with \(\)'`

```diff
@@ -98,29 +98,17 @@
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

<mutant id="M013" module="admin" verdict="raté">
fichier : `runique/src/admin/template/stylesheet.rs` (ligne 272 dans les sources figées)
fonction : `PageSheets::build`
mutation : delete ! in PageSheets::build
rejouer : `cargo mutants -p runique -f runique/src/admin/template/stylesheet.rs -F 'delete ! in PageSheets::build'`

```diff
@@ -264,17 +264,17 @@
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

<mutant id="M014" module="admin" verdict="raté">
fichier : `runique/src/admin/router/permission/rights.rs` (ligne 193 dans les sources figées)
fonction : `sent_grid`
mutation : delete ! in sent_grid
rejouer : `cargo mutants -p runique -f runique/src/admin/router/permission/rights.rs -F 'delete ! in sent_grid'`

```diff
@@ -185,17 +185,17 @@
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

<mutant id="M015" module="app" verdict="raté">
fichier : `runique/src/app/runique_app.rs` (ligne 213 dans les sources figées)
fonction : `shutdown_tests::resolves_after`
mutation : replace shutdown_tests::resolves_after -> (bool, bool) with (false, false)
rejouer : `cargo mutants -p runique -f runique/src/app/runique_app.rs -F 'replace shutdown_tests::resolves_after -> \(bool, bool\) with \(false, false\)'`

```diff
@@ -205,25 +205,17 @@
 
     use super::shutdown_signal;
 
     /// Whether `shutdown_signal` resolves after `signal` is sent to this
     /// process. Without a signal it must still be waiting: the first poll also
     /// installs the handlers, so that the signal below never reaches the
     /// default action, which would end the test process.
     async fn resolves_after(signal: libc::c_int) -> (bool, bool) {
-        let mut stop = Box::pin(shutdown_signal());
-        let waits_without_signal = timeout(Duration::from_millis(200), &mut stop)
-            .await
-            .is_err();
-        // SAFETY: `kill` on our own pid with a plain signal number.
-        let sent = unsafe { libc::kill(libc::getpid(), signal) };
-        assert_eq!(sent, 0, "kill failed");
-        let resolved = timeout(Duration::from_secs(5), &mut stop).await.is_ok();
-        (waits_without_signal, resolved)
+        (false, false) /* ~ changed by cargo-mutants ~ */
     }
 
     // Serial: a signal goes to the whole process, so any other waiting
     // `shutdown_signal` would resolve with it.
     #[tokio::test]
     #[serial]
     async fn it_waits_for_a_signal_then_stops_on_sigterm() {
         assert_eq!(resolves_after(libc::SIGTERM).await, (true, true));
```
</mutant>

<mutant id="M016" module="app" verdict="raté">
fichier : `runique/src/app/runique_app.rs` (ligne 213 dans les sources figées)
fonction : `shutdown_tests::resolves_after`
mutation : replace shutdown_tests::resolves_after -> (bool, bool) with (true, false)
rejouer : `cargo mutants -p runique -f runique/src/app/runique_app.rs -F 'replace shutdown_tests::resolves_after -> \(bool, bool\) with \(true, false\)'`

```diff
@@ -205,25 +205,17 @@
 
     use super::shutdown_signal;
 
     /// Whether `shutdown_signal` resolves after `signal` is sent to this
     /// process. Without a signal it must still be waiting: the first poll also
     /// installs the handlers, so that the signal below never reaches the
     /// default action, which would end the test process.
     async fn resolves_after(signal: libc::c_int) -> (bool, bool) {
-        let mut stop = Box::pin(shutdown_signal());
-        let waits_without_signal = timeout(Duration::from_millis(200), &mut stop)
-            .await
-            .is_err();
-        // SAFETY: `kill` on our own pid with a plain signal number.
-        let sent = unsafe { libc::kill(libc::getpid(), signal) };
-        assert_eq!(sent, 0, "kill failed");
-        let resolved = timeout(Duration::from_secs(5), &mut stop).await.is_ok();
-        (waits_without_signal, resolved)
+        (true, false) /* ~ changed by cargo-mutants ~ */
     }
 
     // Serial: a signal goes to the whole process, so any other waiting
     // `shutdown_signal` would resolve with it.
     #[tokio::test]
     #[serial]
     async fn it_waits_for_a_signal_then_stops_on_sigterm() {
         assert_eq!(resolves_after(libc::SIGTERM).await, (true, true));
```
</mutant>

<mutant id="M017" module="app" verdict="raté">
fichier : `runique/src/app/runique_app.rs` (ligne 213 dans les sources figées)
fonction : `shutdown_tests::resolves_after`
mutation : replace shutdown_tests::resolves_after -> (bool, bool) with (true, true)
rejouer : `cargo mutants -p runique -f runique/src/app/runique_app.rs -F 'replace shutdown_tests::resolves_after -> \(bool, bool\) with \(true, true\)'`

```diff
@@ -205,25 +205,17 @@
 
     use super::shutdown_signal;
 
     /// Whether `shutdown_signal` resolves after `signal` is sent to this
     /// process. Without a signal it must still be waiting: the first poll also
     /// installs the handlers, so that the signal below never reaches the
     /// default action, which would end the test process.
     async fn resolves_after(signal: libc::c_int) -> (bool, bool) {
-        let mut stop = Box::pin(shutdown_signal());
-        let waits_without_signal = timeout(Duration::from_millis(200), &mut stop)
-            .await
-            .is_err();
-        // SAFETY: `kill` on our own pid with a plain signal number.
-        let sent = unsafe { libc::kill(libc::getpid(), signal) };
-        assert_eq!(sent, 0, "kill failed");
-        let resolved = timeout(Duration::from_secs(5), &mut stop).await.is_ok();
-        (waits_without_signal, resolved)
+        (true, true) /* ~ changed by cargo-mutants ~ */
     }
 
     // Serial: a signal goes to the whole process, so any other waiting
     // `shutdown_signal` would resolve with it.
     #[tokio::test]
     #[serial]
     async fn it_waits_for_a_signal_then_stops_on_sigterm() {
         assert_eq!(resolves_after(libc::SIGTERM).await, (true, true));
```
</mutant>

<mutant id="M018" module="app" verdict="raté">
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

<mutant id="M019" module="app" verdict="raté">
fichier : `runique/src/app/staging/admin.rs` (ligne 680 dans les sources figées)
fonction : `log_boot_tests::no_guard`
mutation : replace log_boot_tests::no_guard -> String with String::new()
rejouer : `cargo mutants -p runique -f runique/src/app/staging/admin.rs -F 'replace log_boot_tests::no_guard -> String with String::new\(\)'`

```diff
@@ -672,17 +672,17 @@
             guard::LoginGuard,
         },
         log::{RuniqueLog, log_init, reset_log_for_test},
         middleware::security::RateLimiter,
         translation::t,
     };
 
     fn no_guard() -> String {
-        t(runique_i18n::keys::admin::log::BOOT_NO_GUARD).into_owned()
+        String::new() /* ~ changed by cargo-mutants ~ */
     }
 
     fn options_without_effect() -> String {
         t(runique_i18n::keys::admin::log::BOOT_OPTIONS_WITHOUT_EFFECT).into_owned()
     }
 
     fn registry_channel(level: Option<Level>) {
         reset_log_for_test();
```
</mutant>

<mutant id="M020" module="app" verdict="raté">
fichier : `runique/src/app/staging/admin.rs` (ligne 684 dans les sources figées)
fonction : `log_boot_tests::options_without_effect`
mutation : replace log_boot_tests::options_without_effect -> String with String::new()
rejouer : `cargo mutants -p runique -f runique/src/app/staging/admin.rs -F 'replace log_boot_tests::options_without_effect -> String with String::new\(\)'`

```diff
@@ -676,17 +676,17 @@
         translation::t,
     };
 
     fn no_guard() -> String {
         t(runique_i18n::keys::admin::log::BOOT_NO_GUARD).into_owned()
     }
 
     fn options_without_effect() -> String {
-        t(runique_i18n::keys::admin::log::BOOT_OPTIONS_WITHOUT_EFFECT).into_owned()
+        String::new() /* ~ changed by cargo-mutants ~ */
     }
 
     fn registry_channel(level: Option<Level>) {
         reset_log_for_test();
         log_init(match level {
             Some(level) => RuniqueLog::new().builder(|b| b.registry(level)),
             None => RuniqueLog::new(),
         });
```
</mutant>

<mutant id="M021" module="app" verdict="raté">
fichier : `runique/src/app/staging/applicator.rs` (ligne 463 dans les sources figées)
fonction : `https_redirect_tests::stack`
mutation : delete field dev from struct RuniqueConfig expression in https_redirect_tests::stack
rejouer : `cargo mutants -p runique -f runique/src/app/staging/applicator.rs -F 'delete field dev from struct RuniqueConfig expression in https_redirect_tests::stack'`

```diff
@@ -455,17 +455,17 @@
         engine::RuniqueEngine,
         log::{RuniqueLog, log_init, reset_log_for_test},
     };
 
     /// Applies the stack of a development app with the given settings, the
     /// slots traced: whether `HttpsRedirect` stands in the stack is read there.
     async fn stack(enforce_https: bool, acme_enabled: bool) {
         let config = RuniqueConfig {
-            dev: true,
+             /* ~ changed by cargo-mutants ~ */
             security: crate::config::SecurityConfig {
                 enforce_https,
                 acme_enabled,
                 ..Default::default()
             },
             ..RuniqueConfig::default()
         };
         let db = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
```
</mutant>

<mutant id="M022" module="app" verdict="raté">
fichier : `runique/src/app/staging/applicator.rs` (ligne 466 dans les sources figées)
fonction : `https_redirect_tests::stack`
mutation : delete field acme_enabled from struct crate::config::SecurityConfig expression in https_redirect_tests::stack
rejouer : `cargo mutants -p runique -f runique/src/app/staging/applicator.rs -F 'delete field acme_enabled from struct crate::config::SecurityConfig expression in https_redirect_tests::stack'`

```diff
@@ -458,17 +458,17 @@
 
     /// Applies the stack of a development app with the given settings, the
     /// slots traced: whether `HttpsRedirect` stands in the stack is read there.
     async fn stack(enforce_https: bool, acme_enabled: bool) {
         let config = RuniqueConfig {
             dev: true,
             security: crate::config::SecurityConfig {
                 enforce_https,
-                acme_enabled,
+                 /* ~ changed by cargo-mutants ~ */
                 ..Default::default()
             },
             ..RuniqueConfig::default()
         };
         let db = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
         let mut engine = RuniqueEngine::new(config, tera::Tera::default(), db);
         let staging = MiddlewareStaging::new(true);
         engine.sessions = staging.session_stores(None);
```
</mutant>

<mutant id="M023" module="auth" verdict="raté">
fichier : `runique/src/auth/guard.rs` (ligne 201 dans les sources figées)
fonction : `LoginGuard::remaining_lockout_secs`
mutation : replace < with <= in LoginGuard::remaining_lockout_secs
rejouer : `cargo mutants -p runique -f runique/src/auth/guard.rs -F 'replace < with <= in LoginGuard::remaining_lockout_secs'`

```diff
@@ -193,17 +193,17 @@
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

<mutant id="M024" module="auth" verdict="raté">
fichier : `runique/src/auth/user.rs` (ligne 90 dans les sources figées)
fonction : `<impl ActiveModelBehavior for ActiveModel>::before_save`
mutation : replace && with || in <impl ActiveModelBehavior for ActiveModel>::before_save
rejouer : `cargo mutants -p runique -f runique/src/auth/user.rs -F 'replace && with \|\| in <impl ActiveModelBehavior for ActiveModel>::before_save'`

```diff
@@ -82,17 +82,17 @@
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

<mutant id="M025" module="auth" verdict="raté">
fichier : `runique/src/auth/user.rs` (ligne 326 dans les sources figées)
fonction : `rehash_if_outdated`
mutation : replace match guard result.rows_affected == 1 with true in rehash_if_outdated
rejouer : `cargo mutants -p runique -f runique/src/auth/user.rs -F 'replace match guard result\.rows_affected == 1 with true in rehash_if_outdated'`

```diff
@@ -318,17 +318,17 @@
     let replaced = Entity::update_many()
         .col_expr(Column::Password, Expr::value(rehashed.clone()))
         .col_expr(Column::UpdatedAt, Expr::value(Utc::now().naive_utc()))
         .filter(Column::Id.eq(user.id))
         .filter(Column::Password.eq(user.password.as_str()))
         .exec(db)
         .await;
     match replaced {
-        Ok(result) if result.rows_affected == 1 => user.password = rehashed,
+        Ok(result) if true /* ~ changed by cargo-mutants ~ */ => user.password = rehashed,
         Ok(_) => {}
         Err(e) => {
             tracing::error!(user_id = %user.id, error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::auth::log::SAVING_REHASHED_PASSWORD_FAILED))
         }
     }
     user
 }
 
```
</mutant>

<mutant id="M026" module="auth" verdict="raté">
fichier : `runique/src/auth/password.rs` (ligne 650 dans les sources figées)
fonction : `handle_password_reset`
mutation : replace match guard user_id == user.id with true in handle_password_reset
rejouer : `cargo mutants -p runique -f runique/src/auth/password.rs -F 'replace match guard user_id == user\.id with true in handle_password_reset'`

```diff
@@ -642,17 +642,17 @@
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

<mutant id="M027" module="auth" verdict="raté">
fichier : `runique/src/auth/user.rs` (ligne 427 dans les sources figées)
fonction : `rehash_race_tests::long_ago`
mutation : replace rehash_race_tests::long_ago -> NaiveDateTime with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/auth/user.rs -F 'replace rehash_race_tests::long_ago -> NaiveDateTime with Default::default\(\)'`

```diff
@@ -419,20 +419,17 @@
 
     use super::*;
     use crate::{auth::gate::test_support::fixtures::pk, security::password::hash};
 
     const OLD: &str = "old-password";
     const NEW: &str = "new-password";
 
     fn long_ago() -> NaiveDateTime {
-        chrono::NaiveDate::from_ymd_opt(2000, 1, 1)
-            .unwrap()
-            .and_hms_opt(0, 0, 0)
-            .unwrap()
+        Default::default() /* ~ changed by cargo-mutants ~ */
     }
 
     /// An account whose hash is a bcrypt one: outdated under the default
     /// configuration (`Auto` with Argon2), so a sign-in rewrites it.
     async fn account_under_bcrypt() -> ADb {
         let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
         let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
         conn.execute(&schema.create_table_from_entity(Entity))
```
</mutant>

<mutant id="M028" module="auth" verdict="raté">
fichier : `runique/src/auth/user.rs` (ligne 442 dans les sources figées)
fonction : `rehash_race_tests::account_under_bcrypt`
mutation : delete field id from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt
rejouer : `cargo mutants -p runique -f runique/src/auth/user.rs -F 'delete field id from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt'`

```diff
@@ -434,17 +434,17 @@
     /// configuration (`Auto` with Argon2), so a sign-in rewrites it.
     async fn account_under_bcrypt() -> ADb {
         let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
         let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
         conn.execute(&schema.create_table_from_entity(Entity))
             .await
             .unwrap();
         ActiveModel {
-            id: Set(pk(1)),
+             /* ~ changed by cargo-mutants ~ */
             username: Set("alice".into()),
             email: Set("alice@example.com".into()),
             password: Set(bcrypt::hash(OLD, 4).unwrap()),
             is_active: Set(true),
             is_dirigeant: Set(false),
             is_admin: Set(false),
             is_superuser: Set(false),
             activated_at: Set(Some(Utc::now().naive_utc())),
```
</mutant>

<mutant id="M029" module="auth" verdict="raté">
fichier : `runique/src/auth/gate/rank.rs` (ligne 177 dans les sources figées)
fonction : `tests::grid_row`
mutation : delete field groupe_id from struct group_rights::ActiveModel expression in tests::grid_row
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rank.rs -F 'delete field groupe_id from struct group_rights::ActiveModel expression in tests::grid_row'`

```diff
@@ -169,17 +169,17 @@
                 .unwrap()
                 .unwrap(),
         )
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

<mutant id="M030" module="auth" verdict="raté">
fichier : `runique/src/auth/user.rs` (ligne 451 dans les sources figées)
fonction : `rehash_race_tests::account_under_bcrypt`
mutation : delete field updated_at from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt
rejouer : `cargo mutants -p runique -f runique/src/auth/user.rs -F 'delete field updated_at from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt'`

```diff
@@ -443,17 +443,17 @@
             username: Set("alice".into()),
             email: Set("alice@example.com".into()),
             password: Set(bcrypt::hash(OLD, 4).unwrap()),
             is_active: Set(true),
             is_dirigeant: Set(false),
             is_admin: Set(false),
             is_superuser: Set(false),
             activated_at: Set(Some(Utc::now().naive_utc())),
-            updated_at: Set(Some(long_ago())),
+             /* ~ changed by cargo-mutants ~ */
             ..Default::default()
         }
         .insert(&conn)
         .await
         .unwrap();
         ADb::from_connection(conn)
     }
 
```
</mutant>

<mutant id="M031" module="auth" verdict="raté">
fichier : `runique/src/auth/user.rs` (ligne 450 dans les sources figées)
fonction : `rehash_race_tests::account_under_bcrypt`
mutation : delete field activated_at from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt
rejouer : `cargo mutants -p runique -f runique/src/auth/user.rs -F 'delete field activated_at from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt'`

```diff
@@ -442,17 +442,17 @@
             id: Set(pk(1)),
             username: Set("alice".into()),
             email: Set("alice@example.com".into()),
             password: Set(bcrypt::hash(OLD, 4).unwrap()),
             is_active: Set(true),
             is_dirigeant: Set(false),
             is_admin: Set(false),
             is_superuser: Set(false),
-            activated_at: Set(Some(Utc::now().naive_utc())),
+             /* ~ changed by cargo-mutants ~ */
             updated_at: Set(Some(long_ago())),
             ..Default::default()
         }
         .insert(&conn)
         .await
         .unwrap();
         ADb::from_connection(conn)
     }
```
</mutant>

<mutant id="M032" module="auth" verdict="raté">
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 210 dans les sources figées)
fonction : `set_admin_rights`
mutation : delete field groupe_id from struct group_rights::ActiveModel expression in set_admin_rights
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'delete field groupe_id from struct group_rights::ActiveModel expression in set_admin_rights'`

```diff
@@ -202,17 +202,17 @@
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

<mutant id="M033" module="auth" verdict="raté">
fichier : `runique/src/auth/gate/rights_grid.rs` (ligne 231 dans les sources figées)
fonction : `set_admin_rights`
mutation : delete field groupe_id from struct group_rights::ActiveModel expression in set_admin_rights
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/rights_grid.rs -F 'delete field groupe_id from struct group_rights::ActiveModel expression in set_admin_rights'`

```diff
@@ -223,17 +223,17 @@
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

<mutant id="M034" module="auth" verdict="raté">
fichier : `runique/src/auth/gate/save.rs` (ligne 693 dans les sources figées)
fonction : `tests::setup`
mutation : delete field id from struct ticket::ActiveModel expression in tests::setup
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'delete field id from struct ticket::ActiveModel expression in tests::setup'`

```diff
@@ -685,17 +685,17 @@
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

<mutant id="M035" module="auth" verdict="raté">
fichier : `runique/src/auth/gate/save.rs` (ligne 752 dans les sources figées)
fonction : `tests::register`
mutation : replace == with != in tests::register
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace == with != in tests::register'`

```diff
@@ -744,17 +744,17 @@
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

<mutant id="M036" module="auth" verdict="raté">
fichier : `runique/src/auth/gate/save.rs` (ligne 819 dans les sources figées)
fonction : `tests::assert_refused`
mutation : replace tests::assert_refused with ()
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::assert_refused with \(\)'`

```diff
@@ -811,20 +811,17 @@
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

<mutant id="M037" module="auth" verdict="raté">
fichier : `runique/src/auth/gate/save.rs` (ligne 826 dans les sources figées)
fonction : `tests::assert_fields_refused`
mutation : replace tests::assert_fields_refused with ()
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::assert_fields_refused with \(\)'`

```diff
@@ -818,20 +818,17 @@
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

<mutant id="M038" module="auth" verdict="raté">
fichier : `runique/src/auth/gate/save.rs` (ligne 1479 dans les sources figées)
fonction : `tests::assert_trace`
mutation : replace tests::assert_trace with ()
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::assert_trace with \(\)'`

```diff
@@ -1471,23 +1471,17 @@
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

<mutant id="M039" module="auth" verdict="raté">
fichier : `runique/src/auth/gate/save.rs` (ligne 1420 dans les sources figées)
fonction : `tests::setup_vaults`
mutation : delete field id from struct vault::ActiveModel expression in tests::setup_vaults
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'delete field id from struct vault::ActiveModel expression in tests::setup_vaults'`

```diff
@@ -1412,17 +1412,17 @@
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

<mutant id="M040" module="auth" verdict="raté">
fichier : `runique/src/auth/gate/save.rs` (ligne 1970 dans les sources figées)
fonction : `tests::account_exists`
mutation : replace tests::account_exists -> bool with false
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::account_exists -> bool with false'`

```diff
@@ -1962,21 +1962,17 @@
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

<mutant id="M041" module="auth" verdict="raté">
fichier : `runique/src/auth/gate/write.rs` (ligne 53 dans les sources figées)
fonction : `driver_reports_foreign_key`
mutation : replace driver_reports_foreign_key -> bool with true
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/write.rs -F 'replace driver_reports_foreign_key -> bool with true'`

```diff
@@ -45,17 +45,17 @@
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

<mutant id="M042" module="autres" verdict="raté">
fichier : `runique/src/mailer/mod.rs` (ligne 291 dans les sources figées)
fonction : `Email::send_console`
mutation : replace Email::send_console -> Result<(), String> with Ok(())
rejouer : `cargo mutants -p runique -f runique/src/mailer/mod.rs -F 'replace Email::send_console -> Result<\(\), String> with Ok\(\(\)\)'`

```diff
@@ -283,17 +283,17 @@
             && let Some(level) = crate::log::log_level!(mailer.send)
         {
             crate::runique_log!(level, error = %e, backend, "{}", crate::translation::t(runique_i18n::keys::framework::mailer::log::SEND_ERROR));
         }
         result
     }
 
     fn send_console(self, config: &MailerConfig) -> Result<(), String> {
-        self.send_console_to(config, &mut std::io::stdout())
+        Ok(()) /* ~ changed by cargo-mutants ~ */
     }
 
     /// Writes the mail the console backend shows into `out`.
     fn send_console_to(
         self,
         config: &MailerConfig,
         out: &mut impl std::io::Write,
     ) -> Result<(), String> {
```
</mutant>

<mutant id="M043" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/main.rs` (ligne 85 dans les sources figées)
fonction : `main`
mutation : replace main -> Result<()> with Ok(())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/main.rs -F 'replace main -> Result<\(\)> with Ok\(\(\)\)'`

```diff
@@ -77,74 +77,10 @@
         entities: String,
         #[arg(long, default_value = Paths::MIGRATIONS)]
         migrations: String,
     },
 }
 
 #[tokio::main]
 async fn main() -> Result<()> {
-    dotenvy::dotenv().ok();
-
-    // The project's own translations first: `LANG=nl` names a language only
-    // once its folder is read.
-    if let Err(error) = runique_i18n::load_project(&runique_i18n::project_dir()) {
-        anyhow::bail!(
-            "{}",
-            runique_i18n::tf(
-                runique_i18n::keys::framework::build::error::LOCALES_INVALID,
-                &[error]
-            )
-        );
-    }
-    if let Some(lang) = Lang::from_dotenv().or_else(Lang::from_env) {
-        runique_i18n::set_lang(lang);
-    }
-
-    let cli = Cli::parse();
-
-    match cli.command {
-        Commands::New { name } => create_new_project(&name)?,
-        Commands::CreateSuperuser => execute(Command::CreateSuperuser, None).await?,
-        Commands::Test { file, test } => run_tests(file.as_deref(), test.as_deref())?,
-        Commands::Migration { action } => {
-            let (command, entities, migrations) = match action {
-                MigrateAction::Up {
-                    entities,
-                    migrations,
-                } => (Command::Up, entities, migrations),
-                MigrateAction::Down {
-                    n,
-                    entities,
-                    migrations,
-                } => (Command::Down { count: n }, entities, migrations),
-                MigrateAction::Status {
-                    entities,
-                    migrations,
-                } => (Command::Status, entities, migrations),
-            };
-            execute(
-                command,
-                Some(Paths {
-                    entities,
-                    migrations,
-                }),
-            )
-            .await?;
-        }
-        Commands::Makemigrations {
-            entities,
-            migrations,
-            force,
-        } => {
-            execute(
-                Command::MakeMigrations { force },
-                Some(Paths {
-                    entities,
-                    migrations,
-                }),
-            )
-            .await?;
-        }
-    }
-
-    Ok(())
+    Ok(()) /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M044" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/create_superuser.rs` (ligne 100 dans les sources figées)
fonction : `<impl Prompter for Terminal>::text`
mutation : replace <impl Prompter for Terminal>::text -> Option<String> with Some("xyzzy".into())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/create_superuser.rs -F 'replace <impl Prompter for Terminal>::text -> Option<String> with Some\("xyzzy"\.into\(\)\)'`

```diff
@@ -92,20 +92,17 @@
             .with_prompt(prompt)
             .items(items)
             .default(default)
             .interact_opt()
             .ok()?
     }
 
     fn text(&mut self, prompt: &str) -> Option<String> {
-        Input::with_theme(&ColorfulTheme::default())
-            .with_prompt(prompt)
-            .interact_text()
-            .ok()
+        Some("xyzzy".into()) /* ~ changed by cargo-mutants ~ */
     }
 
     fn password(&mut self, prompt: &str) -> Option<String> {
         Password::with_theme(&ColorfulTheme::default())
             .with_prompt(prompt)
             .interact()
             .ok()
     }
```
</mutant>

<mutant id="M045" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/create_superuser.rs` (ligne 107 dans les sources figées)
fonction : `<impl Prompter for Terminal>::password`
mutation : replace <impl Prompter for Terminal>::password -> Option<String> with None
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/create_superuser.rs -F 'replace <impl Prompter for Terminal>::password -> Option<String> with None'`

```diff
@@ -99,20 +99,17 @@
     fn text(&mut self, prompt: &str) -> Option<String> {
         Input::with_theme(&ColorfulTheme::default())
             .with_prompt(prompt)
             .interact_text()
             .ok()
     }
 
     fn password(&mut self, prompt: &str) -> Option<String> {
-        Password::with_theme(&ColorfulTheme::default())
-            .with_prompt(prompt)
-            .interact()
-            .ok()
+        None /* ~ changed by cargo-mutants ~ */
     }
 }
 
 // ─── Steps ────────────────────────────────────────────────────────────────────
 
 fn step_algorithm(prompter: &mut dyn Prompter) -> Option<AlgoChoice> {
     let items = vec![
         t(runique_i18n::keys::cli::superuser::label::ALGO_ARGON2).to_string(),
```
</mutant>

<mutant id="M046" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/create_superuser.rs` (ligne 91 dans les sources figées)
fonction : `<impl Prompter for Terminal>::select`
mutation : replace <impl Prompter for Terminal>::select -> Option<usize> with Some(1)
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/create_superuser.rs -F 'replace <impl Prompter for Terminal>::select -> Option<usize> with Some\(1\)'`

```diff
@@ -83,22 +83,17 @@
     fn password(&mut self, prompt: &str) -> Option<String>;
 }
 
 /// The terminal the command runs in.
 pub(crate) struct Terminal;
 
 impl Prompter for Terminal {
     fn select(&mut self, prompt: &str, items: &[String], default: usize) -> Option<usize> {
-        Select::with_theme(&ColorfulTheme::default())
-            .with_prompt(prompt)
-            .items(items)
-            .default(default)
-            .interact_opt()
-            .ok()?
+        Some(1) /* ~ changed by cargo-mutants ~ */
     }
 
     fn text(&mut self, prompt: &str) -> Option<String> {
         Input::with_theme(&ColorfulTheme::default())
             .with_prompt(prompt)
             .interact_text()
             .ok()
     }
```
</mutant>

<mutant id="M047" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/create_superuser.rs` (ligne 107 dans les sources figées)
fonction : `<impl Prompter for Terminal>::password`
mutation : replace <impl Prompter for Terminal>::password -> Option<String> with Some(String::new())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/create_superuser.rs -F 'replace <impl Prompter for Terminal>::password -> Option<String> with Some\(String::new\(\)\)'`

```diff
@@ -99,20 +99,17 @@
     fn text(&mut self, prompt: &str) -> Option<String> {
         Input::with_theme(&ColorfulTheme::default())
             .with_prompt(prompt)
             .interact_text()
             .ok()
     }
 
     fn password(&mut self, prompt: &str) -> Option<String> {
-        Password::with_theme(&ColorfulTheme::default())
-            .with_prompt(prompt)
-            .interact()
-            .ok()
+        Some(String::new()) /* ~ changed by cargo-mutants ~ */
     }
 }
 
 // ─── Steps ────────────────────────────────────────────────────────────────────
 
 fn step_algorithm(prompter: &mut dyn Prompter) -> Option<AlgoChoice> {
     let items = vec![
         t(runique_i18n::keys::cli::superuser::label::ALGO_ARGON2).to_string(),
```
</mutant>

<mutant id="M048" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/create_superuser.rs` (ligne 107 dans les sources figées)
fonction : `<impl Prompter for Terminal>::password`
mutation : replace <impl Prompter for Terminal>::password -> Option<String> with Some("xyzzy".into())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/create_superuser.rs -F 'replace <impl Prompter for Terminal>::password -> Option<String> with Some\("xyzzy"\.into\(\)\)'`

```diff
@@ -99,20 +99,17 @@
     fn text(&mut self, prompt: &str) -> Option<String> {
         Input::with_theme(&ColorfulTheme::default())
             .with_prompt(prompt)
             .interact_text()
             .ok()
     }
 
     fn password(&mut self, prompt: &str) -> Option<String> {
-        Password::with_theme(&ColorfulTheme::default())
-            .with_prompt(prompt)
-            .interact()
-            .ok()
+        Some("xyzzy".into()) /* ~ changed by cargo-mutants ~ */
     }
 }
 
 // ─── Steps ────────────────────────────────────────────────────────────────────
 
 fn step_algorithm(prompter: &mut dyn Prompter) -> Option<AlgoChoice> {
     let items = vec![
         t(runique_i18n::keys::cli::superuser::label::ALGO_ARGON2).to_string(),
```
</mutant>

<mutant id="M049" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/create_superuser.rs` (ligne 91 dans les sources figées)
fonction : `<impl Prompter for Terminal>::select`
mutation : replace <impl Prompter for Terminal>::select -> Option<usize> with Some(0)
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/create_superuser.rs -F 'replace <impl Prompter for Terminal>::select -> Option<usize> with Some\(0\)'`

```diff
@@ -83,22 +83,17 @@
     fn password(&mut self, prompt: &str) -> Option<String>;
 }
 
 /// The terminal the command runs in.
 pub(crate) struct Terminal;
 
 impl Prompter for Terminal {
     fn select(&mut self, prompt: &str, items: &[String], default: usize) -> Option<usize> {
-        Select::with_theme(&ColorfulTheme::default())
-            .with_prompt(prompt)
-            .items(items)
-            .default(default)
-            .interact_opt()
-            .ok()?
+        Some(0) /* ~ changed by cargo-mutants ~ */
     }
 
     fn text(&mut self, prompt: &str) -> Option<String> {
         Input::with_theme(&ColorfulTheme::default())
             .with_prompt(prompt)
             .interact_text()
             .ok()
     }
```
</mutant>

<mutant id="M050" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/create_superuser.rs` (ligne 100 dans les sources figées)
fonction : `<impl Prompter for Terminal>::text`
mutation : replace <impl Prompter for Terminal>::text -> Option<String> with Some(String::new())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/create_superuser.rs -F 'replace <impl Prompter for Terminal>::text -> Option<String> with Some\(String::new\(\)\)'`

```diff
@@ -92,20 +92,17 @@
             .with_prompt(prompt)
             .items(items)
             .default(default)
             .interact_opt()
             .ok()?
     }
 
     fn text(&mut self, prompt: &str) -> Option<String> {
-        Input::with_theme(&ColorfulTheme::default())
-            .with_prompt(prompt)
-            .interact_text()
-            .ok()
+        Some(String::new()) /* ~ changed by cargo-mutants ~ */
     }
 
     fn password(&mut self, prompt: &str) -> Option<String> {
         Password::with_theme(&ColorfulTheme::default())
             .with_prompt(prompt)
             .interact()
             .ok()
     }
```
</mutant>

<mutant id="M051" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/create_superuser.rs` (ligne 134 dans les sources figées)
fonction : `step_algorithm`
mutation : delete match arm 3 in step_algorithm
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/create_superuser.rs -F 'delete match arm 3 in step_algorithm'`

```diff
@@ -126,29 +126,17 @@
         &items,
         0,
     )?;
 
     match selection {
         0 => Some(AlgoChoice::Argon2),
         1 => Some(AlgoChoice::Bcrypt),
         2 => Some(AlgoChoice::Scrypt),
-        3 => {
-            let path =
-                prompter.text(&t(runique_i18n::keys::cli::superuser::label::PROVIDER_PATH))?;
-            if path.trim().is_empty() {
-                println!(
-                    "{}",
-                    t(runique_i18n::keys::cli::superuser::error::INVALID_PATH)
-                );
-                None
-            } else {
-                Some(AlgoChoice::Custom(path))
-            }
-        }
+         /* ~ changed by cargo-mutants ~ */
         _ => None,
     }
 }
 
 async fn step_username(db: &ADb, prompter: &mut dyn Prompter) -> Option<String> {
     loop {
         let input = prompter.text(&t(
             runique_i18n::keys::cli::superuser::label::USERNAME_PROMPT,
```
</mutant>

<mutant id="M052" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/create_superuser.rs` (ligne 133 dans les sources figées)
fonction : `step_algorithm`
mutation : delete match arm 2 in step_algorithm
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/create_superuser.rs -F 'delete match arm 2 in step_algorithm'`

```diff
@@ -125,17 +125,17 @@
         &t(runique_i18n::keys::cli::superuser::label::ALGO_PROMPT),
         &items,
         0,
     )?;
 
     match selection {
         0 => Some(AlgoChoice::Argon2),
         1 => Some(AlgoChoice::Bcrypt),
-        2 => Some(AlgoChoice::Scrypt),
+         /* ~ changed by cargo-mutants ~ */
         3 => {
             let path =
                 prompter.text(&t(runique_i18n::keys::cli::superuser::label::PROVIDER_PATH))?;
             if path.trim().is_empty() {
                 println!(
                     "{}",
                     t(runique_i18n::keys::cli::superuser::error::INVALID_PATH)
                 );
```
</mutant>

<mutant id="M053" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/create_superuser.rs` (ligne 308 dans les sources figées)
fonction : `step_review`
mutation : delete match arm Some(2) in step_review
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/create_superuser.rs -F 'delete match arm Some\(2\) in step_review'`

```diff
@@ -300,17 +300,17 @@
 
     match prompter.select(
         &t(runique_i18n::keys::cli::superuser::info::REVIEW_ACTION),
         &items,
         0,
     ) {
         Some(0) => ReviewAction::Confirm,
         Some(1) => ReviewAction::ChangeAlgo,
-        Some(2) => ReviewAction::Back,
+         /* ~ changed by cargo-mutants ~ */
         // Left without an answer: back to the password, never a creation.
         _ => ReviewAction::Back,
     }
 }
 
 // ─── Hashing ──────────────────────────────────────────────────────────────────
 
 fn hash_password(password: &str, algo: &AlgoChoice) -> Result<String, String> {
```
</mutant>

<mutant id="M054" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/create_superuser.rs` (ligne 327 dans les sources figées)
fonction : `hash_via_provider`
mutation : replace hash_via_provider -> Result<String, String> with Ok(String::new())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/create_superuser.rs -F 'replace hash_via_provider -> Result<String, String> with Ok\(String::new\(\)\)'`

```diff
@@ -319,113 +319,17 @@
         AlgoChoice::Argon2 => hasher.hash(password, &Manual::Argon2),
         AlgoChoice::Bcrypt => hasher.hash(password, &Manual::Bcrypt),
         AlgoChoice::Scrypt => hasher.hash(password, &Manual::Scrypt),
         AlgoChoice::Custom(path) => hash_via_provider(password, path),
     }
 }
 
 fn hash_via_provider(password: &str, provider_path: &str) -> Result<String, String> {
-    use std::{
-        path::Path,
-        process::{Command, Stdio},
-    };
-
-    // Verify that the path is an existing and executable file — no shell injection
-    let path = Path::new(provider_path);
-    if !path.exists() {
-        return Err(tf(
-            runique_i18n::keys::cli::superuser::error::PROVIDER_NOT_FOUND,
-            &[provider_path],
-        ));
-    }
-    if !path.is_file() {
-        return Err(tf(
-            runique_i18n::keys::cli::superuser::error::PROVIDER_NOT_A_FILE,
-            &[provider_path],
-        ));
-    }
-    if path.is_symlink() {
-        return Err(tf(
-            runique_i18n::keys::cli::superuser::error::PROVIDER_SYMLINK,
-            &[provider_path],
-        ));
-    }
-
-    use std::{sync::mpsc, thread};
-    const PROVIDER_TIMEOUT_SECS: u64 = 10;
-
-    let mut child = Command::new(path)
-        .stdin(Stdio::piped())
-        .stdout(Stdio::piped())
-        .spawn()
-        .map_err(|e| {
-            tf(
-                runique_i18n::keys::cli::superuser::error::PROVIDER_LAUNCH_FAILED,
-                &[provider_path.to_string(), e.to_string()],
-            )
-        })?;
-
-    // A provider that exits before reading stdin makes this write fail with
-    // BrokenPipe depending on scheduling: its exit status is the real answer,
-    // so the write error is only reported once the status is known.
-    let write_result = match child.stdin.as_mut() {
-        Some(stdin) => stdin.write_all(password.as_bytes()),
-        None => Ok(()),
-    };
-    // Explicitly close stdin to signal EOF to the child process
-    drop(child.stdin.take());
-
-    let (tx, rx) = mpsc::channel();
-    thread::spawn(move || {
-        let _ = tx.send(child.wait_with_output());
-    });
-
-    let output = rx
-        .recv_timeout(std::time::Duration::from_secs(PROVIDER_TIMEOUT_SECS))
-        .map_err(|_| {
-            tf(
-                runique_i18n::keys::cli::superuser::error::PROVIDER_TIMEOUT,
-                &[provider_path.to_string(), PROVIDER_TIMEOUT_SECS.to_string()],
-            )
-        })?
-        .map_err(|e| {
-            tf(
-                runique_i18n::keys::cli::superuser::error::PROVIDER_WAIT_FAILED,
-                &[e],
-            )
-        })?;
-
-    if !output.status.success() {
-        return Err(tf(
-            runique_i18n::keys::cli::superuser::error::PROVIDER_EXIT_CODE,
-            &[format!("{:?}", output.status.code())],
-        ));
-    }
-    write_result.map_err(|e| {
-        tf(
-            runique_i18n::keys::cli::superuser::error::PROVIDER_STDIN_FAILED,
-            &[e],
-        )
-    })?;
-
-    let hashed = String::from_utf8(output.stdout)
-        .map(|s| s.trim().to_string())
-        .map_err(|e| {
-            tf(
-                runique_i18n::keys::cli::superuser::error::PROVIDER_OUTPUT_INVALID,
-                &[e],
-            )
-        })?;
-    if hashed.is_empty() {
-        return Err(
-            t(runique_i18n::keys::cli::superuser::error::PROVIDER_OUTPUT_EMPTY).into_owned(),
-        );
-    }
-    Ok(hashed)
+    Ok(String::new()) /* ~ changed by cargo-mutants ~ */
 }
 
 /// The questions, then the account. `db` is the project's database, `pk`
 /// the type of the key of its accounts table, `migrations_path` the `src`
 /// of its migration crate: all come from the master, which read the
 /// project. The lock is taken once the questions are answered.
 pub(crate) async fn wizard(
     db: &ADb,
```
</mutant>

<mutant id="M055" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/create_superuser.rs` (ligne 327 dans les sources figées)
fonction : `hash_via_provider`
mutation : replace hash_via_provider -> Result<String, String> with Ok("xyzzy".into())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/create_superuser.rs -F 'replace hash_via_provider -> Result<String, String> with Ok\("xyzzy"\.into\(\)\)'`

```diff
@@ -319,113 +319,17 @@
         AlgoChoice::Argon2 => hasher.hash(password, &Manual::Argon2),
         AlgoChoice::Bcrypt => hasher.hash(password, &Manual::Bcrypt),
         AlgoChoice::Scrypt => hasher.hash(password, &Manual::Scrypt),
         AlgoChoice::Custom(path) => hash_via_provider(password, path),
     }
 }
 
 fn hash_via_provider(password: &str, provider_path: &str) -> Result<String, String> {
-    use std::{
-        path::Path,
-        process::{Command, Stdio},
-    };
-
-    // Verify that the path is an existing and executable file — no shell injection
-    let path = Path::new(provider_path);
-    if !path.exists() {
-        return Err(tf(
-            runique_i18n::keys::cli::superuser::error::PROVIDER_NOT_FOUND,
-            &[provider_path],
-        ));
-    }
-    if !path.is_file() {
-        return Err(tf(
-            runique_i18n::keys::cli::superuser::error::PROVIDER_NOT_A_FILE,
-            &[provider_path],
-        ));
-    }
-    if path.is_symlink() {
-        return Err(tf(
-            runique_i18n::keys::cli::superuser::error::PROVIDER_SYMLINK,
-            &[provider_path],
-        ));
-    }
-
-    use std::{sync::mpsc, thread};
-    const PROVIDER_TIMEOUT_SECS: u64 = 10;
-
-    let mut child = Command::new(path)
-        .stdin(Stdio::piped())
-        .stdout(Stdio::piped())
-        .spawn()
-        .map_err(|e| {
-            tf(
-                runique_i18n::keys::cli::superuser::error::PROVIDER_LAUNCH_FAILED,
-                &[provider_path.to_string(), e.to_string()],
-            )
-        })?;
-
-    // A provider that exits before reading stdin makes this write fail with
-    // BrokenPipe depending on scheduling: its exit status is the real answer,
-    // so the write error is only reported once the status is known.
-    let write_result = match child.stdin.as_mut() {
-        Some(stdin) => stdin.write_all(password.as_bytes()),
-        None => Ok(()),
-    };
-    // Explicitly close stdin to signal EOF to the child process
-    drop(child.stdin.take());
-
-    let (tx, rx) = mpsc::channel();
-    thread::spawn(move || {
-        let _ = tx.send(child.wait_with_output());
-    });
-
-    let output = rx
-        .recv_timeout(std::time::Duration::from_secs(PROVIDER_TIMEOUT_SECS))
-        .map_err(|_| {
-            tf(
-                runique_i18n::keys::cli::superuser::error::PROVIDER_TIMEOUT,
-                &[provider_path.to_string(), PROVIDER_TIMEOUT_SECS.to_string()],
-            )
-        })?
-        .map_err(|e| {
-            tf(
-                runique_i18n::keys::cli::superuser::error::PROVIDER_WAIT_FAILED,
-                &[e],
-            )
-        })?;
-
-    if !output.status.success() {
-        return Err(tf(
-            runique_i18n::keys::cli::superuser::error::PROVIDER_EXIT_CODE,
-            &[format!("{:?}", output.status.code())],
-        ));
-    }
-    write_result.map_err(|e| {
-        tf(
-            runique_i18n::keys::cli::superuser::error::PROVIDER_STDIN_FAILED,
-            &[e],
-        )
-    })?;
-
-    let hashed = String::from_utf8(output.stdout)
-        .map(|s| s.trim().to_string())
-        .map_err(|e| {
-            tf(
-                runique_i18n::keys::cli::superuser::error::PROVIDER_OUTPUT_INVALID,
-                &[e],
-            )
-        })?;
-    if hashed.is_empty() {
-        return Err(
-            t(runique_i18n::keys::cli::superuser::error::PROVIDER_OUTPUT_EMPTY).into_owned(),
-        );
-    }
-    Ok(hashed)
+    Ok("xyzzy".into()) /* ~ changed by cargo-mutants ~ */
 }
 
 /// The questions, then the account. `db` is the project's database, `pk`
 /// the type of the key of its accounts table, `migrations_path` the `src`
 /// of its migration crate: all come from the master, which read the
 /// project. The lock is taken once the questions are answered.
 pub(crate) async fn wizard(
     db: &ADb,
```
</mutant>

<mutant id="M056" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/create_superuser.rs` (ligne 334 dans les sources figées)
fonction : `hash_via_provider`
mutation : delete ! in hash_via_provider
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/create_superuser.rs -F 'delete ! in hash_via_provider'`

```diff
@@ -326,17 +326,17 @@
 fn hash_via_provider(password: &str, provider_path: &str) -> Result<String, String> {
     use std::{
         path::Path,
         process::{Command, Stdio},
     };
 
     // Verify that the path is an existing and executable file — no shell injection
     let path = Path::new(provider_path);
-    if !path.exists() {
+    if  /* ~ changed by cargo-mutants ~ */path.exists() {
         return Err(tf(
             runique_i18n::keys::cli::superuser::error::PROVIDER_NOT_FOUND,
             &[provider_path],
         ));
     }
     if !path.is_file() {
         return Err(tf(
             runique_i18n::keys::cli::superuser::error::PROVIDER_NOT_A_FILE,
```
</mutant>

<mutant id="M057" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/create_superuser.rs` (ligne 397 dans les sources figées)
fonction : `hash_via_provider`
mutation : delete ! in hash_via_provider
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/create_superuser.rs -F 'delete ! in hash_via_provider'`

```diff
@@ -389,17 +389,17 @@
         })?
         .map_err(|e| {
             tf(
                 runique_i18n::keys::cli::superuser::error::PROVIDER_WAIT_FAILED,
                 &[e],
             )
         })?;
 
-    if !output.status.success() {
+    if  /* ~ changed by cargo-mutants ~ */output.status.success() {
         return Err(tf(
             runique_i18n::keys::cli::superuser::error::PROVIDER_EXIT_CODE,
             &[format!("{:?}", output.status.code())],
         ));
     }
     write_result.map_err(|e| {
         tf(
             runique_i18n::keys::cli::superuser::error::PROVIDER_STDIN_FAILED,
```
</mutant>

<mutant id="M058" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/create_superuser.rs` (ligne 340 dans les sources figées)
fonction : `hash_via_provider`
mutation : delete ! in hash_via_provider
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/create_superuser.rs -F 'delete ! in hash_via_provider'`

```diff
@@ -332,17 +332,17 @@
     // Verify that the path is an existing and executable file — no shell injection
     let path = Path::new(provider_path);
     if !path.exists() {
         return Err(tf(
             runique_i18n::keys::cli::superuser::error::PROVIDER_NOT_FOUND,
             &[provider_path],
         ));
     }
-    if !path.is_file() {
+    if  /* ~ changed by cargo-mutants ~ */path.is_file() {
         return Err(tf(
             runique_i18n::keys::cli::superuser::error::PROVIDER_NOT_A_FILE,
             &[provider_path],
         ));
     }
     if path.is_symlink() {
         return Err(tf(
             runique_i18n::keys::cli::superuser::error::PROVIDER_SYMLINK,
```
</mutant>

<mutant id="M059" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/test_runner.rs` (ligne 57 dans les sources figées)
fonction : `run_tests`
mutation : replace match guard !module_file_is_gated(&mod_src) with true in run_tests
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/test_runner.rs -F 'replace match guard !module_file_is_gated\(&mod_src\) with true in run_tests'`

```diff
@@ -49,17 +49,17 @@
         .iter()
         .filter_map(|path| fs::read_to_string(path).ok())
         .find_map(|src| test_module_declaration(&src));
     match declaration {
         None => bail!(
             "{}",
             t(runique_i18n::keys::cli::test_runner::error::MODULE_NOT_DECLARED)
         ),
-        Some(false) if !module_file_is_gated(&mod_src) => {
+        Some(false) if true /* ~ changed by cargo-mutants ~ */ => {
             bail!(
                 "{}",
                 t(runique_i18n::keys::cli::test_runner::error::MODULE_NOT_GATED)
             )
         }
         Some(_) => {}
     }
 
```
</mutant>

<mutant id="M060" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/master/mod.rs` (ligne 121 dans les sources figées)
fonction : `execute`
mutation : replace execute -> Result<()> with Ok(())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/master/mod.rs -F 'replace execute -> Result<\(\)> with Ok\(\(\)\)'`

```diff
@@ -113,37 +113,10 @@
 }
 
 /// `makemigrations`, `migration up | down | status` and `create-superuser`,
 /// as the command line starts them: on the project the command runs in,
 /// with its `.env`. A `makemigrations`, `migration up` or `migration down`
 /// that is refused leaves its reason in its folder of `errors/`
 /// (`display::refused`).
 pub async fn execute(command: Command, paths: Option<Paths>) -> Result<()> {
-    let paths = paths.unwrap_or_default();
-    let migrations = paths.migrations.clone();
-    let _lock = match command.locked() {
-        Some(locked) => lock_project(Path::new(crate_dir(&migrations)), locked)?,
-        None => None,
-    };
-    let done = BuilderMaster::of_project()
-        .console(Console::terminal())
-        .execute(command, Some(paths))
-        .await;
-    match command {
-        Command::Up => {
-            done.map_err(|error| display::refused(error, &migrations, UP))?;
-            println!("{}", t(runique_i18n::keys::cli::migrate::info::COMPLETE_UP));
-        }
-        Command::Down { .. } => {
-            done.map_err(|error| display::refused(error, &migrations, DOWN))?;
-            println!(
-                "{}",
-                t(runique_i18n::keys::cli::migrate::info::COMPLETE_DOWN)
-            );
-        }
-        Command::MakeMigrations { .. } => {
-            done.map_err(|error| display::refused(error, &migrations, MAKEMIGRATIONS))?;
-        }
-        Command::Status | Command::CreateSuperuser => done?,
-    }
-    Ok(())
+    Ok(()) /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M061" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/test_runner.rs` (ligne 29 dans les sources figées)
fonction : `run_tests`
mutation : replace run_tests -> Result<()> with Ok(())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/test_runner.rs -F 'replace run_tests -> Result<\(\)> with Ok\(\(\)\)'`

```diff
@@ -21,124 +21,17 @@
 /// code reads it (`runique::versions`).
 pub const COLOR_ENV: &str = crate::versions::TEST_COLOR_ENV;
 
 /// Entry point of `runique test [file] [test]`, run from the project root.
 ///
 /// No argument runs every test in `src/runique_test/`, `file` only the tests of
 /// `src/runique_test/<file>.rs`, and `file` + `test` that single test.
 pub fn run_tests(file: Option<&str>, test: Option<&str>) -> Result<()> {
-    let cargo_toml = fs::read_to_string("Cargo.toml").context(t(
-        runique_i18n::keys::cli::test_runner::error::NO_CARGO_TOML,
-    ))?;
-    match test_utils_placement(&cargo_toml) {
-        TestUtils::DevOnly => {}
-        TestUtils::Missing => bail!(
-            "{}",
-            t(runique_i18n::keys::cli::test_runner::error::TEST_UTILS_MISSING)
-        ),
-        TestUtils::Shipped => bail!(
-            "{}",
-            t(runique_i18n::keys::cli::test_runner::error::TEST_UTILS_SHIPPED)
-        ),
-    }
-
-    let dir = Path::new(TEST_DIR);
-    let mod_src = fs::read_to_string(dir.join("mod.rs"))
-        .context(t(runique_i18n::keys::cli::test_runner::error::NO_MOD_FILE))?;
-
-    let declaration = ["src/main.rs", "src/lib.rs"]
-        .iter()
-        .filter_map(|path| fs::read_to_string(path).ok())
-        .find_map(|src| test_module_declaration(&src));
-    match declaration {
-        None => bail!(
-            "{}",
-            t(runique_i18n::keys::cli::test_runner::error::MODULE_NOT_DECLARED)
-        ),
-        Some(false) if !module_file_is_gated(&mod_src) => {
-            bail!(
-                "{}",
-                t(runique_i18n::keys::cli::test_runner::error::MODULE_NOT_GATED)
-            )
-        }
-        Some(_) => {}
-    }
-
-    let declared = declared_modules(&mod_src);
-    let files = test_files(dir)?;
-    for stem in files.iter().filter(|stem| !declared.contains(stem)) {
-        eprintln!(
-            "{}",
-            tf(
-                runique_i18n::keys::cli::test_runner::error::FILE_NOT_DECLARED_WARNING,
-                &[stem, stem]
-            )
-        );
-    }
-    if let Some(file) = file {
-        if !files.iter().any(|stem| stem == file) {
-            bail!(
-                "{}",
-                tf(
-                    runique_i18n::keys::cli::test_runner::error::NO_TEST_FILE,
-                    &[file, files.join(", ").as_str()]
-                )
-            );
-        }
-        if !declared.iter().any(|stem| stem == file) {
-            bail!(
-                "{}",
-                tf(
-                    runique_i18n::keys::cli::test_runner::error::FILE_NOT_DECLARED,
-                    &[file, file]
-                )
-            );
-        }
-    }
-
-    let (filter, exact) = cargo_filter(file, test);
-    if let (Some(file), Some(test)) = (file, test) {
-        check_test_exists(file, test, &filter)?;
-    }
-
-    let _lock = lock_project(Path::new(crate_dir(Paths::MIGRATIONS)), Locked::Test)?;
-    let color = std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none();
-    let mut args = vec!["test".to_string(), "--".to_string(), filter];
-    if exact {
-        args.push("--exact".to_string());
-    }
-    args.extend(["--nocapture".to_string(), "--test-threads=1".to_string()]);
-    if color {
-        args.extend(["--color".to_string(), "always".to_string()]);
-    }
-
-    let mut command = Command::new("cargo");
-    command.args(&args).stdout(Stdio::piped());
-    if color {
-        command.env(COLOR_ENV, "1");
-    }
-    let mut child = command.spawn().context(t(
-        runique_i18n::keys::cli::test_runner::error::CARGO_SPAWN_FAILED,
-    ))?;
-    if let Some(output) = child.stdout.take() {
-        forward_spaced(output, &mut std::io::stdout(), color).context(t(
-            runique_i18n::keys::cli::test_runner::error::OUTPUT_FAILED,
-        ))?;
-    }
-    let status = child.wait().context(t(
-        runique_i18n::keys::cli::test_runner::error::CARGO_WAIT_FAILED,
-    ))?;
-    if !status.success() {
-        bail!(
-            "{}",
-            t(runique_i18n::keys::cli::test_runner::error::TESTS_FAILED)
-        );
-    }
-    Ok(())
+    Ok(()) /* ~ changed by cargo-mutants ~ */
 }
 
 /// How cargo opens each test's line, and what ends that opening part.
 const HEADER_PREFIX: &[u8] = b"test runique_test::";
 const HEADER_END: &[u8] = b" ... ";
 /// A soft orange (256-color palette): easy on the eyes on a dark terminal,
 /// and apart from the cyan step numbers of the trace underneath.
 const TEST_NAME_COLOR: &str = "\x1b[38;5;215m";
```
</mutant>

<mutant id="M062" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/test_runner.rs` (ligne 57 dans les sources figées)
fonction : `run_tests`
mutation : replace match guard !module_file_is_gated(&mod_src) with false in run_tests
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/test_runner.rs -F 'replace match guard !module_file_is_gated\(&mod_src\) with false in run_tests'`

```diff
@@ -49,17 +49,17 @@
         .iter()
         .filter_map(|path| fs::read_to_string(path).ok())
         .find_map(|src| test_module_declaration(&src));
     match declaration {
         None => bail!(
             "{}",
             t(runique_i18n::keys::cli::test_runner::error::MODULE_NOT_DECLARED)
         ),
-        Some(false) if !module_file_is_gated(&mod_src) => {
+        Some(false) if false /* ~ changed by cargo-mutants ~ */ => {
             bail!(
                 "{}",
                 t(runique_i18n::keys::cli::test_runner::error::MODULE_NOT_GATED)
             )
         }
         Some(_) => {}
     }
 
```
</mutant>

<mutant id="M063" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/test_runner.rs` (ligne 57 dans les sources figées)
fonction : `run_tests`
mutation : delete ! in run_tests
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/test_runner.rs -F 'delete ! in run_tests'`

```diff
@@ -49,17 +49,17 @@
         .iter()
         .filter_map(|path| fs::read_to_string(path).ok())
         .find_map(|src| test_module_declaration(&src));
     match declaration {
         None => bail!(
             "{}",
             t(runique_i18n::keys::cli::test_runner::error::MODULE_NOT_DECLARED)
         ),
-        Some(false) if !module_file_is_gated(&mod_src) => {
+        Some(false) if  /* ~ changed by cargo-mutants ~ */module_file_is_gated(&mod_src) => {
             bail!(
                 "{}",
                 t(runique_i18n::keys::cli::test_runner::error::MODULE_NOT_GATED)
             )
         }
         Some(_) => {}
     }
 
```
</mutant>

<mutant id="M064" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/test_runner.rs` (ligne 68 dans les sources figées)
fonction : `run_tests`
mutation : delete ! in run_tests
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/test_runner.rs -F 'delete ! in run_tests'`

```diff
@@ -60,17 +60,17 @@
                 t(runique_i18n::keys::cli::test_runner::error::MODULE_NOT_GATED)
             )
         }
         Some(_) => {}
     }
 
     let declared = declared_modules(&mod_src);
     let files = test_files(dir)?;
-    for stem in files.iter().filter(|stem| !declared.contains(stem)) {
+    for stem in files.iter().filter(|stem|  /* ~ changed by cargo-mutants ~ */declared.contains(stem)) {
         eprintln!(
             "{}",
             tf(
                 runique_i18n::keys::cli::test_runner::error::FILE_NOT_DECLARED_WARNING,
                 &[stem, stem]
             )
         );
     }
```
</mutant>

<mutant id="M065" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/test_runner.rs` (ligne 78 dans les sources figées)
fonction : `run_tests`
mutation : delete ! in run_tests
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/test_runner.rs -F 'delete ! in run_tests'`

```diff
@@ -70,17 +70,17 @@
             "{}",
             tf(
                 runique_i18n::keys::cli::test_runner::error::FILE_NOT_DECLARED_WARNING,
                 &[stem, stem]
             )
         );
     }
     if let Some(file) = file {
-        if !files.iter().any(|stem| stem == file) {
+        if  /* ~ changed by cargo-mutants ~ */files.iter().any(|stem| stem == file) {
             bail!(
                 "{}",
                 tf(
                     runique_i18n::keys::cli::test_runner::error::NO_TEST_FILE,
                     &[file, files.join(", ").as_str()]
                 )
             );
         }
```
</mutant>

<mutant id="M066" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/test_runner.rs` (ligne 78 dans les sources figées)
fonction : `run_tests`
mutation : replace == with != in run_tests
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/test_runner.rs -F 'replace == with != in run_tests'`

```diff
@@ -70,17 +70,17 @@
             "{}",
             tf(
                 runique_i18n::keys::cli::test_runner::error::FILE_NOT_DECLARED_WARNING,
                 &[stem, stem]
             )
         );
     }
     if let Some(file) = file {
-        if !files.iter().any(|stem| stem == file) {
+        if !files.iter().any(|stem| stem != /* ~ changed by cargo-mutants ~ */ file) {
             bail!(
                 "{}",
                 tf(
                     runique_i18n::keys::cli::test_runner::error::NO_TEST_FILE,
                     &[file, files.join(", ").as_str()]
                 )
             );
         }
```
</mutant>

<mutant id="M067" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/test_runner.rs` (ligne 87 dans les sources figées)
fonction : `run_tests`
mutation : delete ! in run_tests
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/test_runner.rs -F 'delete ! in run_tests'`

```diff
@@ -79,17 +79,17 @@
             bail!(
                 "{}",
                 tf(
                     runique_i18n::keys::cli::test_runner::error::NO_TEST_FILE,
                     &[file, files.join(", ").as_str()]
                 )
             );
         }
-        if !declared.iter().any(|stem| stem == file) {
+        if  /* ~ changed by cargo-mutants ~ */declared.iter().any(|stem| stem == file) {
             bail!(
                 "{}",
                 tf(
                     runique_i18n::keys::cli::test_runner::error::FILE_NOT_DECLARED,
                     &[file, file]
                 )
             );
         }
```
</mutant>

<mutant id="M068" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/test_runner.rs` (ligne 87 dans les sources figées)
fonction : `run_tests`
mutation : replace == with != in run_tests
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/test_runner.rs -F 'replace == with != in run_tests'`

```diff
@@ -79,17 +79,17 @@
             bail!(
                 "{}",
                 tf(
                     runique_i18n::keys::cli::test_runner::error::NO_TEST_FILE,
                     &[file, files.join(", ").as_str()]
                 )
             );
         }
-        if !declared.iter().any(|stem| stem == file) {
+        if !declared.iter().any(|stem| stem != /* ~ changed by cargo-mutants ~ */ file) {
             bail!(
                 "{}",
                 tf(
                     runique_i18n::keys::cli::test_runner::error::FILE_NOT_DECLARED,
                     &[file, file]
                 )
             );
         }
```
</mutant>

<mutant id="M069" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/test_runner.rs` (ligne 130 dans les sources figées)
fonction : `run_tests`
mutation : delete ! in run_tests
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/test_runner.rs -F 'delete ! in run_tests'`

```diff
@@ -122,17 +122,17 @@
     if let Some(output) = child.stdout.take() {
         forward_spaced(output, &mut std::io::stdout(), color).context(t(
             runique_i18n::keys::cli::test_runner::error::OUTPUT_FAILED,
         ))?;
     }
     let status = child.wait().context(t(
         runique_i18n::keys::cli::test_runner::error::CARGO_WAIT_FAILED,
     ))?;
-    if !status.success() {
+    if  /* ~ changed by cargo-mutants ~ */status.success() {
         bail!(
             "{}",
             t(runique_i18n::keys::cli::test_runner::error::TESTS_FAILED)
         );
     }
     Ok(())
 }
 
```
</mutant>

<mutant id="M070" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/test_runner.rs` (ligne 104 dans les sources figées)
fonction : `run_tests`
mutation : replace && with || in run_tests
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/test_runner.rs -F 'replace && with \|\| in run_tests'`

```diff
@@ -96,17 +96,17 @@
     }
 
     let (filter, exact) = cargo_filter(file, test);
     if let (Some(file), Some(test)) = (file, test) {
         check_test_exists(file, test, &filter)?;
     }
 
     let _lock = lock_project(Path::new(crate_dir(Paths::MIGRATIONS)), Locked::Test)?;
-    let color = std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none();
+    let color = std::io::stdout().is_terminal() || /* ~ changed by cargo-mutants ~ */ std::env::var_os("NO_COLOR").is_none();
     let mut args = vec!["test".to_string(), "--".to_string(), filter];
     if exact {
         args.push("--exact".to_string());
     }
     args.extend(["--nocapture".to_string(), "--test-threads=1".to_string()]);
     if color {
         args.extend(["--color".to_string(), "always".to_string()]);
     }
```
</mutant>

<mutant id="M071" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/test_runner.rs` (ligne 259 dans les sources figées)
fonction : `check_test_exists`
mutation : delete ! in check_test_exists
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/test_runner.rs -F 'delete ! in check_test_exists'`

```diff
@@ -251,17 +251,17 @@
             &format!("runique_test::{file}::"),
             "--list",
         ])
         .stderr(Stdio::inherit())
         .output()
         .context(t(
             runique_i18n::keys::cli::test_runner::error::CARGO_SPAWN_FAILED,
         ))?;
-    if !output.status.success() {
+    if  /* ~ changed by cargo-mutants ~ */output.status.success() {
         bail!(
             "{}",
             t(runique_i18n::keys::cli::test_runner::error::BUILD_FAILED)
         );
     }
     let names = parse_test_list(&String::from_utf8_lossy(&output.stdout));
     if !names.iter().any(|name| name == full_name) {
         let available: Vec<&str> = names
```
</mutant>

<mutant id="M072" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/test_runner.rs` (ligne 246 dans les sources figées)
fonction : `check_test_exists`
mutation : replace check_test_exists -> Result<()> with Ok(())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/test_runner.rs -F 'replace check_test_exists -> Result<\(\)> with Ok\(\(\)\)'`

```diff
@@ -238,50 +238,17 @@
         }
     }
     plain
 }
 
 /// Asks cargo for the tests of `file` and fails with the list of real names
 /// when `test` isn't one of them: cargo alone would just report 0 tests run.
 fn check_test_exists(file: &str, test: &str, full_name: &str) -> Result<()> {
-    let output = Command::new("cargo")
-        .args([
-            "test",
-            "--quiet",
-            "--",
-            &format!("runique_test::{file}::"),
-            "--list",
-        ])
-        .stderr(Stdio::inherit())
-        .output()
-        .context(t(
-            runique_i18n::keys::cli::test_runner::error::CARGO_SPAWN_FAILED,
-        ))?;
-    if !output.status.success() {
-        bail!(
-            "{}",
-            t(runique_i18n::keys::cli::test_runner::error::BUILD_FAILED)
-        );
-    }
-    let names = parse_test_list(&String::from_utf8_lossy(&output.stdout));
-    if !names.iter().any(|name| name == full_name) {
-        let available: Vec<&str> = names
-            .iter()
-            .map(|name| name.rsplit("::").next().unwrap_or(name))
-            .collect();
-        bail!(
-            "{}",
-            tf(
-                runique_i18n::keys::cli::test_runner::error::NO_SUCH_TEST,
-                &[test, file, available.join(", ").as_str()]
-            )
-        );
-    }
-    Ok(())
+    Ok(()) /* ~ changed by cargo-mutants ~ */
 }
 
 /// Where Cargo.toml turns `test-utils` on.
 #[derive(Debug, PartialEq)]
 enum TestUtils {
     Missing,
     /// Only in `[dev-dependencies]`: test builds get it, release builds don't.
     DevOnly,
```
</mutant>

<mutant id="M073" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/test_runner.rs` (ligne 266 dans les sources figées)
fonction : `check_test_exists`
mutation : replace == with != in check_test_exists
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/test_runner.rs -F 'replace == with != in check_test_exists'`

```diff
@@ -258,17 +258,17 @@
         ))?;
     if !output.status.success() {
         bail!(
             "{}",
             t(runique_i18n::keys::cli::test_runner::error::BUILD_FAILED)
         );
     }
     let names = parse_test_list(&String::from_utf8_lossy(&output.stdout));
-    if !names.iter().any(|name| name == full_name) {
+    if !names.iter().any(|name| name != /* ~ changed by cargo-mutants ~ */ full_name) {
         let available: Vec<&str> = names
             .iter()
             .map(|name| name.rsplit("::").next().unwrap_or(name))
             .collect();
         bail!(
             "{}",
             tf(
                 runique_i18n::keys::cli::test_runner::error::NO_SUCH_TEST,
```
</mutant>

<mutant id="M074" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/test_runner.rs` (ligne 266 dans les sources figées)
fonction : `check_test_exists`
mutation : delete ! in check_test_exists
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/test_runner.rs -F 'delete ! in check_test_exists'`

```diff
@@ -258,17 +258,17 @@
         ))?;
     if !output.status.success() {
         bail!(
             "{}",
             t(runique_i18n::keys::cli::test_runner::error::BUILD_FAILED)
         );
     }
     let names = parse_test_list(&String::from_utf8_lossy(&output.stdout));
-    if !names.iter().any(|name| name == full_name) {
+    if  /* ~ changed by cargo-mutants ~ */names.iter().any(|name| name == full_name) {
         let available: Vec<&str> = names
             .iter()
             .map(|name| name.rsplit("::").next().unwrap_or(name))
             .collect();
         bail!(
             "{}",
             tf(
                 runique_i18n::keys::cli::test_runner::error::NO_SUCH_TEST,
```
</mutant>

<mutant id="M075" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/mod.rs` (ligne 32 dans les sources figées)
fonction : `config::env::flag_from`
mutation : replace config::env::flag_from -> Option<bool> with None
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/mod.rs -F 'replace config::env::flag_from -> Option<bool> with None'`

```diff
@@ -24,16 +24,12 @@
     pub(crate) mod env {
         /// Reads a yes/no value, whatever its case and surrounding spaces: `true`,
         /// `1`, `yes`, `on` or `false`, `0`, `no`, `off`. `None` for anything else.
         ///
         /// Rust's own `str::parse::<bool>()` only takes `true`/`false` exactly: with it,
         /// `ENFORCE_HTTPS=True` was quietly read as the default, and HTTPS wasn't enforced.
         #[must_use]
         pub fn flag_from(value: &str) -> Option<bool> {
-            match value.trim().to_ascii_lowercase().as_str() {
-                "true" | "1" | "yes" | "on" => Some(true),
-                "false" | "0" | "no" | "off" => Some(false),
-                _ => None,
-            }
+            None /* ~ changed by cargo-mutants ~ */
         }
     }
 }
```
</mutant>

<mutant id="M076" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/mod.rs` (ligne 32 dans les sources figées)
fonction : `config::env::flag_from`
mutation : replace config::env::flag_from -> Option<bool> with Some(true)
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/mod.rs -F 'replace config::env::flag_from -> Option<bool> with Some\(true\)'`

```diff
@@ -24,16 +24,12 @@
     pub(crate) mod env {
         /// Reads a yes/no value, whatever its case and surrounding spaces: `true`,
         /// `1`, `yes`, `on` or `false`, `0`, `no`, `off`. `None` for anything else.
         ///
         /// Rust's own `str::parse::<bool>()` only takes `true`/`false` exactly: with it,
         /// `ENFORCE_HTTPS=True` was quietly read as the default, and HTTPS wasn't enforced.
         #[must_use]
         pub fn flag_from(value: &str) -> Option<bool> {
-            match value.trim().to_ascii_lowercase().as_str() {
-                "true" | "1" | "yes" | "on" => Some(true),
-                "false" | "0" | "no" | "off" => Some(false),
-                _ => None,
-            }
+            Some(true) /* ~ changed by cargo-mutants ~ */
         }
     }
 }
```
</mutant>

<mutant id="M077" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/mod.rs` (ligne 32 dans les sources figées)
fonction : `config::env::flag_from`
mutation : replace config::env::flag_from -> Option<bool> with Some(false)
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/mod.rs -F 'replace config::env::flag_from -> Option<bool> with Some\(false\)'`

```diff
@@ -24,16 +24,12 @@
     pub(crate) mod env {
         /// Reads a yes/no value, whatever its case and surrounding spaces: `true`,
         /// `1`, `yes`, `on` or `false`, `0`, `no`, `off`. `None` for anything else.
         ///
         /// Rust's own `str::parse::<bool>()` only takes `true`/`false` exactly: with it,
         /// `ENFORCE_HTTPS=True` was quietly read as the default, and HTTPS wasn't enforced.
         #[must_use]
         pub fn flag_from(value: &str) -> Option<bool> {
-            match value.trim().to_ascii_lowercase().as_str() {
-                "true" | "1" | "yes" | "on" => Some(true),
-                "false" | "0" | "no" | "off" => Some(false),
-                _ => None,
-            }
+            Some(false) /* ~ changed by cargo-mutants ~ */
         }
     }
 }
```
</mutant>

<mutant id="M078" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/mod.rs` (ligne 33 dans les sources figées)
fonction : `config::env::flag_from`
mutation : delete match arm "true" | "1" | "yes" | "on" in config::env::flag_from
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/mod.rs -F 'delete match arm "true" \| "1" \| "yes" \| "on" in config::env::flag_from'`

```diff
@@ -25,15 +25,15 @@
         /// Reads a yes/no value, whatever its case and surrounding spaces: `true`,
         /// `1`, `yes`, `on` or `false`, `0`, `no`, `off`. `None` for anything else.
         ///
         /// Rust's own `str::parse::<bool>()` only takes `true`/`false` exactly: with it,
         /// `ENFORCE_HTTPS=True` was quietly read as the default, and HTTPS wasn't enforced.
         #[must_use]
         pub fn flag_from(value: &str) -> Option<bool> {
             match value.trim().to_ascii_lowercase().as_str() {
-                "true" | "1" | "yes" | "on" => Some(true),
+                 /* ~ changed by cargo-mutants ~ */
                 "false" | "0" | "no" | "off" => Some(false),
                 _ => None,
             }
         }
     }
 }
```
</mutant>

<mutant id="M079" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/db/config.rs` (ligne 660 dans les sources figées)
fonction : `redact_url`
mutation : replace match guard msg.contains(url) with true in redact_url
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/db/config.rs -F 'replace match guard msg\.contains\(url\) with true in redact_url'`

```diff
@@ -652,17 +652,17 @@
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

<mutant id="M080" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/mod.rs` (ligne 34 dans les sources figées)
fonction : `config::env::flag_from`
mutation : delete match arm "false" | "0" | "no" | "off" in config::env::flag_from
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/mod.rs -F 'delete match arm "false" \| "0" \| "no" \| "off" in config::env::flag_from'`

```diff
@@ -26,14 +26,14 @@
         /// `1`, `yes`, `on` or `false`, `0`, `no`, `off`. `None` for anything else.
         ///
         /// Rust's own `str::parse::<bool>()` only takes `true`/`false` exactly: with it,
         /// `ENFORCE_HTTPS=True` was quietly read as the default, and HTTPS wasn't enforced.
         #[must_use]
         pub fn flag_from(value: &str) -> Option<bool> {
             match value.trim().to_ascii_lowercase().as_str() {
                 "true" | "1" | "yes" | "on" => Some(true),
-                "false" | "0" | "no" | "off" => Some(false),
+                 /* ~ changed by cargo-mutants ~ */
                 _ => None,
             }
         }
     }
 }
```
</mutant>

<mutant id="M081" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/db/engine.rs` (ligne 148 dans les sources figées)
fonction : `verify_database_driver`
mutation : delete match arm DatabaseEngine::MySQL in verify_database_driver
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/db/engine.rs -F 'delete match arm DatabaseEngine::MySQL in verify_database_driver'`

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

<mutant id="M082" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/db/engine.rs` (ligne 150 dans les sources figées)
fonction : `verify_database_driver`
mutation : delete match arm DatabaseEngine::SQLite in verify_database_driver
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/db/engine.rs -F 'delete match arm DatabaseEngine::SQLite in verify_database_driver'`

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

<mutant id="M083" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/db/engine.rs` (ligne 162 dans les sources figées)
fonction : `driver_not_enabled`
mutation : replace driver_not_enabled -> String with String::new()
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/db/engine.rs -F 'replace driver_not_enabled -> String with String::new\(\)'`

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
-    runique_i18n::tf(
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

<mutant id="M084" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/db/engine.rs` (ligne 162 dans les sources figées)
fonction : `driver_not_enabled`
mutation : replace driver_not_enabled -> String with "xyzzy".into()
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/db/engine.rs -F 'replace driver_not_enabled -> String with "xyzzy"\.into\(\)'`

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
-    runique_i18n::tf(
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

<mutant id="M085" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/db/engine.rs` (ligne 181 dans les sources figées)
fonction : `compiled_engines`
mutation : replace compiled_engines -> String with "xyzzy".into()
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/db/engine.rs -F 'replace compiled_engines -> String with "xyzzy"\.into\(\)'`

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

<mutant id="M086" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/db/engine.rs` (ligne 181 dans les sources figées)
fonction : `compiled_engines`
mutation : replace compiled_engines -> String with String::new()
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/db/engine.rs -F 'replace compiled_engines -> String with String::new\(\)'`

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

<mutant id="M087" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/lock.rs` (ligne 112 dans les sources figées)
fonction : `lock_project`
mutation : delete ! in lock_project
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/lock.rs -F 'delete ! in lock_project'`

```diff
@@ -104,17 +104,17 @@
             .open(dir.join(lock.file))?;
         let tried = match lock.shared {
             true => file.try_lock_shared(),
             false => file.try_lock(),
         };
         match tried {
             Ok(()) => {}
             Err(TryLockError::WouldBlock) => {
-                if !told {
+                if  /* ~ changed by cargo-mutants ~ */told {
                     eprintln!("{}", t(runique_i18n::keys::cli::master::info::WAITING_LOCK));
                     told = true;
                 }
                 match lock.shared {
                     true => file.lock_shared()?,
                     false => file.lock()?,
                 }
             }
```
</mutant>

<mutant id="M088" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/password.rs` (ligne 83 dans les sources figées)
fonction : `argon2_cost_allowed`
mutation : replace && with || in argon2_cost_allowed
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/password.rs -F 'replace && with \|\| in argon2_cost_allowed'`

```diff
@@ -75,17 +75,17 @@
         )
     })
 }
 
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

<mutant id="M089" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/password.rs` (ligne 80 dans les sources figées)
fonction : `argon2_cost_allowed`
mutation : replace argon2_cost_allowed -> bool with true
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/password.rs -F 'replace argon2_cost_allowed -> bool with true'`

```diff
@@ -72,21 +72,17 @@
         tf(
             runique_i18n::keys::framework::forms::error::HASH,
             &[&e.to_string()],
         )
     })
 }
 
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

<mutant id="M090" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/password.rs` (ligne 82 dans les sources figées)
fonction : `argon2_cost_allowed`
mutation : replace && with || in argon2_cost_allowed
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/password.rs -F 'replace && with \|\| in argon2_cost_allowed'`

```diff
@@ -74,17 +74,17 @@
             &[&e.to_string()],
         )
     })
 }
 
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

<mutant id="M091" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/password.rs` (ligne 88 dans les sources figées)
fonction : `scrypt_cost_allowed`
mutation : replace scrypt_cost_allowed -> bool with true
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/password.rs -F 'replace scrypt_cost_allowed -> bool with true'`

```diff
@@ -80,19 +80,17 @@
     argon2::Params::try_from(hash).is_ok_and(|p| {
         p.m_cost() <= MAX_ARGON2_M_COST_KIB
             && p.t_cost() <= MAX_ARGON2_T_COST
             && p.p_cost() <= MAX_ARGON2_P_COST
     })
 }
 
 fn scrypt_cost_allowed(hash: &PasswordHash) -> bool {
-    scrypt::Params::try_from(hash).is_ok_and(|p| {
-        p.log_n() <= MAX_SCRYPT_LOG_N && p.r() <= MAX_SCRYPT_R && p.p() <= MAX_SCRYPT_P
-    })
+    true /* ~ changed by cargo-mutants ~ */
 }
 
 /// `$2b$12$…`: the cost is the two digits after the version.
 fn bcrypt_cost_allowed(hash: &str) -> bool {
     hash.get(4..6)
         .and_then(|cost| cost.parse::<u32>().ok())
         .is_some_and(|cost| cost <= MAX_BCRYPT_COST)
 }
```
</mutant>

<mutant id="M092" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/password.rs` (ligne 89 dans les sources figées)
fonction : `scrypt_cost_allowed`
mutation : replace <= with > in scrypt_cost_allowed
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/password.rs -F 'replace <= with > in scrypt_cost_allowed'`

```diff
@@ -81,17 +81,17 @@
         p.m_cost() <= MAX_ARGON2_M_COST_KIB
             && p.t_cost() <= MAX_ARGON2_T_COST
             && p.p_cost() <= MAX_ARGON2_P_COST
     })
 }
 
 fn scrypt_cost_allowed(hash: &PasswordHash) -> bool {
     scrypt::Params::try_from(hash).is_ok_and(|p| {
-        p.log_n() <= MAX_SCRYPT_LOG_N && p.r() <= MAX_SCRYPT_R && p.p() <= MAX_SCRYPT_P
+        p.log_n() > /* ~ changed by cargo-mutants ~ */ MAX_SCRYPT_LOG_N && p.r() <= MAX_SCRYPT_R && p.p() <= MAX_SCRYPT_P
     })
 }
 
 /// `$2b$12$…`: the cost is the two digits after the version.
 fn bcrypt_cost_allowed(hash: &str) -> bool {
     hash.get(4..6)
         .and_then(|cost| cost.parse::<u32>().ok())
         .is_some_and(|cost| cost <= MAX_BCRYPT_COST)
```
</mutant>

<mutant id="M093" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/password.rs` (ligne 88 dans les sources figées)
fonction : `scrypt_cost_allowed`
mutation : replace scrypt_cost_allowed -> bool with false
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/password.rs -F 'replace scrypt_cost_allowed -> bool with false'`

```diff
@@ -80,19 +80,17 @@
     argon2::Params::try_from(hash).is_ok_and(|p| {
         p.m_cost() <= MAX_ARGON2_M_COST_KIB
             && p.t_cost() <= MAX_ARGON2_T_COST
             && p.p_cost() <= MAX_ARGON2_P_COST
     })
 }
 
 fn scrypt_cost_allowed(hash: &PasswordHash) -> bool {
-    scrypt::Params::try_from(hash).is_ok_and(|p| {
-        p.log_n() <= MAX_SCRYPT_LOG_N && p.r() <= MAX_SCRYPT_R && p.p() <= MAX_SCRYPT_P
-    })
+    false /* ~ changed by cargo-mutants ~ */
 }
 
 /// `$2b$12$…`: the cost is the two digits after the version.
 fn bcrypt_cost_allowed(hash: &str) -> bool {
     hash.get(4..6)
         .and_then(|cost| cost.parse::<u32>().ok())
         .is_some_and(|cost| cost <= MAX_BCRYPT_COST)
 }
```
</mutant>

<mutant id="M094" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/password.rs` (ligne 89 dans les sources figées)
fonction : `scrypt_cost_allowed`
mutation : replace && with || in scrypt_cost_allowed
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/password.rs -F 'replace && with \|\| in scrypt_cost_allowed'`

```diff
@@ -81,17 +81,17 @@
         p.m_cost() <= MAX_ARGON2_M_COST_KIB
             && p.t_cost() <= MAX_ARGON2_T_COST
             && p.p_cost() <= MAX_ARGON2_P_COST
     })
 }
 
 fn scrypt_cost_allowed(hash: &PasswordHash) -> bool {
     scrypt::Params::try_from(hash).is_ok_and(|p| {
-        p.log_n() <= MAX_SCRYPT_LOG_N && p.r() <= MAX_SCRYPT_R && p.p() <= MAX_SCRYPT_P
+        p.log_n() <= MAX_SCRYPT_LOG_N || /* ~ changed by cargo-mutants ~ */ p.r() <= MAX_SCRYPT_R && p.p() <= MAX_SCRYPT_P
     })
 }
 
 /// `$2b$12$…`: the cost is the two digits after the version.
 fn bcrypt_cost_allowed(hash: &str) -> bool {
     hash.get(4..6)
         .and_then(|cost| cost.parse::<u32>().ok())
         .is_some_and(|cost| cost <= MAX_BCRYPT_COST)
```
</mutant>

<mutant id="M095" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/password.rs` (ligne 89 dans les sources figées)
fonction : `scrypt_cost_allowed`
mutation : replace <= with > in scrypt_cost_allowed
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/password.rs -F 'replace <= with > in scrypt_cost_allowed'`

```diff
@@ -81,17 +81,17 @@
         p.m_cost() <= MAX_ARGON2_M_COST_KIB
             && p.t_cost() <= MAX_ARGON2_T_COST
             && p.p_cost() <= MAX_ARGON2_P_COST
     })
 }
 
 fn scrypt_cost_allowed(hash: &PasswordHash) -> bool {
     scrypt::Params::try_from(hash).is_ok_and(|p| {
-        p.log_n() <= MAX_SCRYPT_LOG_N && p.r() <= MAX_SCRYPT_R && p.p() <= MAX_SCRYPT_P
+        p.log_n() <= MAX_SCRYPT_LOG_N && p.r() > /* ~ changed by cargo-mutants ~ */ MAX_SCRYPT_R && p.p() <= MAX_SCRYPT_P
     })
 }
 
 /// `$2b$12$…`: the cost is the two digits after the version.
 fn bcrypt_cost_allowed(hash: &str) -> bool {
     hash.get(4..6)
         .and_then(|cost| cost.parse::<u32>().ok())
         .is_some_and(|cost| cost <= MAX_BCRYPT_COST)
```
</mutant>

<mutant id="M096" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/password.rs` (ligne 89 dans les sources figées)
fonction : `scrypt_cost_allowed`
mutation : replace <= with > in scrypt_cost_allowed
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/password.rs -F 'replace <= with > in scrypt_cost_allowed'`

```diff
@@ -81,17 +81,17 @@
         p.m_cost() <= MAX_ARGON2_M_COST_KIB
             && p.t_cost() <= MAX_ARGON2_T_COST
             && p.p_cost() <= MAX_ARGON2_P_COST
     })
 }
 
 fn scrypt_cost_allowed(hash: &PasswordHash) -> bool {
     scrypt::Params::try_from(hash).is_ok_and(|p| {
-        p.log_n() <= MAX_SCRYPT_LOG_N && p.r() <= MAX_SCRYPT_R && p.p() <= MAX_SCRYPT_P
+        p.log_n() <= MAX_SCRYPT_LOG_N && p.r() <= MAX_SCRYPT_R && p.p() > /* ~ changed by cargo-mutants ~ */ MAX_SCRYPT_P
     })
 }
 
 /// `$2b$12$…`: the cost is the two digits after the version.
 fn bcrypt_cost_allowed(hash: &str) -> bool {
     hash.get(4..6)
         .and_then(|cost| cost.parse::<u32>().ok())
         .is_some_and(|cost| cost <= MAX_BCRYPT_COST)
```
</mutant>

<mutant id="M097" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/password.rs` (ligne 95 dans les sources figées)
fonction : `bcrypt_cost_allowed`
mutation : replace bcrypt_cost_allowed -> bool with true
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/password.rs -F 'replace bcrypt_cost_allowed -> bool with true'`

```diff
@@ -87,19 +87,17 @@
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

<mutant id="M098" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/password.rs` (ligne 156 dans les sources figées)
fonction : `BaseHash::detect_algorithm`
mutation : replace BaseHash::detect_algorithm -> Option<&'static str> with None
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/password.rs -F 'replace BaseHash::detect_algorithm -> Option<&'static str> with None'`

```diff
@@ -148,25 +148,17 @@
             let _ = self.verify_argon2(password, dummy_hash());
             false
         }
     }
     /// Returns the algorithm name (`"argon2"`, `"bcrypt"` or `"scrypt"`)
     /// inferred from the hash's prefix, or `None` if it matches none of them.
     #[must_use]
     pub fn detect_algorithm(&self, hash: &str) -> Option<&'static str> {
-        if hash.starts_with("$argon2") {
-            Some("argon2")
-        } else if hash.starts_with("$2") {
-            Some("bcrypt")
-        } else if hash.starts_with("$scrypt") {
-            Some("scrypt")
-        } else {
-            None
-        }
+        None /* ~ changed by cargo-mutants ~ */
     }
 
     fn hash_argon2(&self, password: &str) -> Result<String, String> {
         // argon2 0.6: `hash_password` generates the salt internally (via `getrandom`),
         // it no longer takes an explicit `SaltString`/RNG.
         hashed(password, |p| {
             Argon2::default()
                 .hash_password(p.as_bytes())
```
</mutant>

<mutant id="M099" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/password.rs` (ligne 156 dans les sources figées)
fonction : `BaseHash::detect_algorithm`
mutation : replace BaseHash::detect_algorithm -> Option<&'static str> with Some("xyzzy")
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/password.rs -F 'replace BaseHash::detect_algorithm -> Option<&'static str> with Some\("xyzzy"\)'`

```diff
@@ -148,25 +148,17 @@
             let _ = self.verify_argon2(password, dummy_hash());
             false
         }
     }
     /// Returns the algorithm name (`"argon2"`, `"bcrypt"` or `"scrypt"`)
     /// inferred from the hash's prefix, or `None` if it matches none of them.
     #[must_use]
     pub fn detect_algorithm(&self, hash: &str) -> Option<&'static str> {
-        if hash.starts_with("$argon2") {
-            Some("argon2")
-        } else if hash.starts_with("$2") {
-            Some("bcrypt")
-        } else if hash.starts_with("$scrypt") {
-            Some("scrypt")
-        } else {
-            None
-        }
+        Some("xyzzy") /* ~ changed by cargo-mutants ~ */
     }
 
     fn hash_argon2(&self, password: &str) -> Result<String, String> {
         // argon2 0.6: `hash_password` generates the salt internally (via `getrandom`),
         // it no longer takes an explicit `SaltString`/RNG.
         hashed(password, |p| {
             Argon2::default()
                 .hash_password(p.as_bytes())
```
</mutant>

<mutant id="M100" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/password.rs` (ligne 156 dans les sources figées)
fonction : `BaseHash::detect_algorithm`
mutation : replace BaseHash::detect_algorithm -> Option<&'static str> with Some("")
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/password.rs -F 'replace BaseHash::detect_algorithm -> Option<&'static str> with Some\(""\)'`

```diff
@@ -148,25 +148,17 @@
             let _ = self.verify_argon2(password, dummy_hash());
             false
         }
     }
     /// Returns the algorithm name (`"argon2"`, `"bcrypt"` or `"scrypt"`)
     /// inferred from the hash's prefix, or `None` if it matches none of them.
     #[must_use]
     pub fn detect_algorithm(&self, hash: &str) -> Option<&'static str> {
-        if hash.starts_with("$argon2") {
-            Some("argon2")
-        } else if hash.starts_with("$2") {
-            Some("bcrypt")
-        } else if hash.starts_with("$scrypt") {
-            Some("scrypt")
-        } else {
-            None
-        }
+        Some("") /* ~ changed by cargo-mutants ~ */
     }
 
     fn hash_argon2(&self, password: &str) -> Result<String, String> {
         // argon2 0.6: `hash_password` generates the salt internally (via `getrandom`),
         // it no longer takes an explicit `SaltString`/RNG.
         hashed(password, |p| {
             Argon2::default()
                 .hash_password(p.as_bytes())
```
</mutant>

<mutant id="M101" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/password.rs` (ligne 216 dans les sources figées)
fonction : `BaseHash::hash_scrypt`
mutation : replace BaseHash::hash_scrypt -> Result<String, String> with Ok(String::new())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/password.rs -F 'replace BaseHash::hash_scrypt -> Result<String, String> with Ok\(String::new\(\)\)'`

```diff
@@ -208,21 +208,17 @@
             hash,
             &DUMMY_HASH_BCRYPT,
         )
     }
 
     fn hash_scrypt(&self, password: &str) -> Result<String, String> {
         // Like argon2 0.6, `hash_password` generates the salt internally (`getrandom`).
         // `Scrypt` 0.12 is no longer a unit struct (private `params` field) — go through `default()`.
-        hashed(password, |p| {
-            Scrypt::default()
-                .hash_password(p.as_bytes())
-                .map(|h| h.to_string())
-        })
+        Ok(String::new()) /* ~ changed by cargo-mutants ~ */
     }
 
     fn verify_scrypt(&self, password: &str, hash: &str) -> bool {
         verify_constant_time(
             |h| {
                 let p = PasswordHash::new(h).map_err(|_| ())?;
                 if !scrypt_cost_allowed(&p) {
                     return Err(());
```
</mutant>

<mutant id="M102" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/password.rs` (ligne 224 dans les sources figées)
fonction : `BaseHash::verify_scrypt`
mutation : replace BaseHash::verify_scrypt -> bool with false
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/password.rs -F 'replace BaseHash::verify_scrypt -> bool with false'`

```diff
@@ -216,29 +216,17 @@
         hashed(password, |p| {
             Scrypt::default()
                 .hash_password(p.as_bytes())
                 .map(|h| h.to_string())
         })
     }
 
     fn verify_scrypt(&self, password: &str, hash: &str) -> bool {
-        verify_constant_time(
-            |h| {
-                let p = PasswordHash::new(h).map_err(|_| ())?;
-                if !scrypt_cost_allowed(&p) {
-                    return Err(());
-                }
-                Ok(Scrypt::default()
-                    .verify_password(password.as_bytes(), &p)
-                    .is_ok())
-            },
-            hash,
-            &DUMMY_HASH_SCRYPT,
-        )
+        false /* ~ changed by cargo-mutants ~ */
     }
 }
 
 impl Default for BaseHash {
     fn default() -> Self {
         Self::new()
     }
 }
```
</mutant>

<mutant id="M103" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/password.rs` (ligne 224 dans les sources figées)
fonction : `BaseHash::verify_scrypt`
mutation : replace BaseHash::verify_scrypt -> bool with true
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/password.rs -F 'replace BaseHash::verify_scrypt -> bool with true'`

```diff
@@ -216,29 +216,17 @@
         hashed(password, |p| {
             Scrypt::default()
                 .hash_password(p.as_bytes())
                 .map(|h| h.to_string())
         })
     }
 
     fn verify_scrypt(&self, password: &str, hash: &str) -> bool {
-        verify_constant_time(
-            |h| {
-                let p = PasswordHash::new(h).map_err(|_| ())?;
-                if !scrypt_cost_allowed(&p) {
-                    return Err(());
-                }
-                Ok(Scrypt::default()
-                    .verify_password(password.as_bytes(), &p)
-                    .is_ok())
-            },
-            hash,
-            &DUMMY_HASH_SCRYPT,
-        )
+        true /* ~ changed by cargo-mutants ~ */
     }
 }
 
 impl Default for BaseHash {
     fn default() -> Self {
         Self::new()
     }
 }
```
</mutant>

<mutant id="M104" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/password.rs` (ligne 216 dans les sources figées)
fonction : `BaseHash::hash_scrypt`
mutation : replace BaseHash::hash_scrypt -> Result<String, String> with Ok("xyzzy".into())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/password.rs -F 'replace BaseHash::hash_scrypt -> Result<String, String> with Ok\("xyzzy"\.into\(\)\)'`

```diff
@@ -208,21 +208,17 @@
             hash,
             &DUMMY_HASH_BCRYPT,
         )
     }
 
     fn hash_scrypt(&self, password: &str) -> Result<String, String> {
         // Like argon2 0.6, `hash_password` generates the salt internally (`getrandom`).
         // `Scrypt` 0.12 is no longer a unit struct (private `params` field) — go through `default()`.
-        hashed(password, |p| {
-            Scrypt::default()
-                .hash_password(p.as_bytes())
-                .map(|h| h.to_string())
-        })
+        Ok("xyzzy".into()) /* ~ changed by cargo-mutants ~ */
     }
 
     fn verify_scrypt(&self, password: &str, hash: &str) -> bool {
         verify_constant_time(
             |h| {
                 let p = PasswordHash::new(h).map_err(|_| ())?;
                 if !scrypt_cost_allowed(&p) {
                     return Err(());
```
</mutant>

<mutant id="M105" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/password.rs` (ligne 227 dans les sources figées)
fonction : `BaseHash::verify_scrypt`
mutation : delete ! in BaseHash::verify_scrypt
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/password.rs -F 'delete ! in BaseHash::verify_scrypt'`

```diff
@@ -219,17 +219,17 @@
                 .map(|h| h.to_string())
         })
     }
 
     fn verify_scrypt(&self, password: &str, hash: &str) -> bool {
         verify_constant_time(
             |h| {
                 let p = PasswordHash::new(h).map_err(|_| ())?;
-                if !scrypt_cost_allowed(&p) {
+                if  /* ~ changed by cargo-mutants ~ */scrypt_cost_allowed(&p) {
                     return Err(());
                 }
                 Ok(Scrypt::default()
                     .verify_password(password.as_bytes(), &p)
                     .is_ok())
             },
             hash,
             &DUMMY_HASH_SCRYPT,
```
</mutant>

<mutant id="M106" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/password.rs` (ligne 272 dans les sources figées)
fonction : `dummy_hash`
mutation : replace dummy_hash -> &'static str with "xyzzy"
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/password.rs -F 'replace dummy_hash -> &'static str with "xyzzy"'`

```diff
@@ -264,17 +264,17 @@
                 .to_string()
         })
 });
 
 /// Returns a pre-computed dummy hash for constant-time authentication.
 /// Always use this when the user is not found — never short-circuit before `verify()`.
 #[must_use]
 pub fn dummy_hash() -> &'static str {
-    &DUMMY_HASH
+    "xyzzy" /* ~ changed by cargo-mutants ~ */
 }
 
 // Dummy hashes for bcrypt/scrypt — used only by `verify_constant_time` to burn the
 // same computation time when a stored hash fails to parse for that algorithm.
 // Unlike `dummy_hash()` (public, algorithm-agnostic, used for user-enumeration
 // defense), these are private: each `verify_*` needs a dummy in its own format.
 static DUMMY_HASH_BCRYPT: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
     bcrypt_hash("__runique_dummy__", DEFAULT_COST)
```
</mutant>

<mutant id="M107" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/utils/password.rs` (ligne 272 dans les sources figées)
fonction : `dummy_hash`
mutation : replace dummy_hash -> &'static str with ""
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/utils/password.rs -F 'replace dummy_hash -> &'static str with ""'`

```diff
@@ -264,17 +264,17 @@
                 .to_string()
         })
 });
 
 /// Returns a pre-computed dummy hash for constant-time authentication.
 /// Always use this when the user is not found — never short-circuit before `verify()`.
 #[must_use]
 pub fn dummy_hash() -> &'static str {
-    &DUMMY_HASH
+    "" /* ~ changed by cargo-mutants ~ */
 }
 
 // Dummy hashes for bcrypt/scrypt — used only by `verify_constant_time` to burn the
 // same computation time when a stored hash fails to parse for that algorithm.
 // Unlike `dummy_hash()` (public, algorithm-agnostic, used for user-enumeration
 // defense), these are private: each `verify_*` needs a dummy in its own format.
 static DUMMY_HASH_BCRYPT: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
     bcrypt_hash("__runique_dummy__", DEFAULT_COST)
```
</mutant>

<mutant id="M108" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/master/apply/display/mod.rs` (ligne 54 dans les sources figées)
fonction : `Display::show`
mutation : replace Display::show with ()
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/master/apply/display/mod.rs -F 'replace Display::show with \(\)'`

```diff
@@ -46,68 +46,11 @@
             unmigrated_types: written.unmigrated_types,
         }
     }
 
     /// Shows it: the run taken back, the tables set aside, those refused
     /// for this run and those that followed them, then what the run came
     /// to.
     pub(in crate::master) fn show(&self) {
-        if let Some(folder) = &self.repaired {
-            run_repaired(Path::new(folder));
-        }
-        if !self.paused.is_empty() {
-            println!(
-                "{}",
-                tf(
-                    runique_i18n::keys::cli::makemigrations::info::PAUSED_TABLES,
-                    &[self.paused.join(", ")]
-                )
-            );
-        }
-        if !self.refused.is_empty() {
-            println!(
-                "{}",
-                tf(
-                    runique_i18n::keys::cli::makemigrations::info::REFUSED_TABLES,
-                    &[self.refused.join(", ")]
-                )
-            );
-        }
-        for Followed { table, on } in &self.followed {
-            println!(
-                "{}",
-                tf(
-                    runique_i18n::keys::cli::makemigrations::info::FOLLOWED_TABLE,
-                    &[table, on]
-                )
-            );
-        }
-        match &self.result {
-            MigrateResult::NothingToMigrate => {
-                // Silent, a run looked like it did nothing at all; the
-                // framework's tables may still be waiting to be applied.
-                println!(
-                    "{}",
-                    t(runique_i18n::keys::cli::makemigrations::info::NO_CHANGES)
-                );
-                println!(
-                    "{}",
-                    t(runique_i18n::keys::cli::makemigrations::hint::APPLY)
-                );
-            }
-            MigrateResult::FilesReady { modules } => {
-                println!(
-                    "{}",
-                    tf(
-                        runique_i18n::keys::cli::makemigrations::info::FILES_READY,
-                        &[modules.len()]
-                    )
-                );
-                println!(
-                    "{}",
-                    t(runique_i18n::keys::cli::makemigrations::hint::APPLY)
-                );
-                warn_unmigrated_type_changes(&self.unmigrated_types);
-            }
-        }
+        () /* ~ changed by cargo-mutants ~ */
     }
 }
```
</mutant>

<mutant id="M109" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/master/apply/display/mod.rs` (ligne 57 dans les sources figées)
fonction : `Display::show`
mutation : delete ! in Display::show
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/master/apply/display/mod.rs -F 'delete ! in Display::show'`

```diff
@@ -49,17 +49,17 @@
 
     /// Shows it: the run taken back, the tables set aside, those refused
     /// for this run and those that followed them, then what the run came
     /// to.
     pub(in crate::master) fn show(&self) {
         if let Some(folder) = &self.repaired {
             run_repaired(Path::new(folder));
         }
-        if !self.paused.is_empty() {
+        if  /* ~ changed by cargo-mutants ~ */self.paused.is_empty() {
             println!(
                 "{}",
                 tf(
                     runique_i18n::keys::cli::makemigrations::info::PAUSED_TABLES,
                     &[self.paused.join(", ")]
                 )
             );
         }
```
</mutant>

<mutant id="M110" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/master/apply/transmit/mod.rs` (ligne 43 dans les sources figées)
fonction : `Command::locked`
mutation : replace Command::locked -> Option<Locked> with None
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/master/apply/transmit/mod.rs -F 'replace Command::locked -> Option<Locked> with None'`

```diff
@@ -35,23 +35,17 @@
     CreateSuperuser,
 }
 
 impl Command {
     /// The lock the command takes for its whole run. `create-superuser`
     /// takes its own only once its questions are answered (`wizard`): the
     /// answers take long, and nothing changes the tables meanwhile.
     pub(crate) fn locked(self) -> Option<Locked> {
-        match self {
-            Self::MakeMigrations { .. } => Some(Locked::MakeMigrations),
-            Self::Up => Some(Locked::Up),
-            Self::Down { .. } => Some(Locked::Down),
-            Self::Status => Some(Locked::Status),
-            Self::CreateSuperuser => None,
-        }
+        None /* ~ changed by cargo-mutants ~ */
     }
 }
 
 /// The two folders of the project a command works in.
 #[derive(Clone, Debug, PartialEq, Eq)]
 pub struct Paths {
     /// Where the models are.
     pub entities: String,
```
</mutant>

<mutant id="M111" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/master/apply/display/mod.rs` (ligne 66 dans les sources figées)
fonction : `Display::show`
mutation : delete ! in Display::show
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/master/apply/display/mod.rs -F 'delete ! in Display::show'`

```diff
@@ -58,17 +58,17 @@
             println!(
                 "{}",
                 tf(
                     runique_i18n::keys::cli::makemigrations::info::PAUSED_TABLES,
                     &[self.paused.join(", ")]
                 )
             );
         }
-        if !self.refused.is_empty() {
+        if  /* ~ changed by cargo-mutants ~ */self.refused.is_empty() {
             println!(
                 "{}",
                 tf(
                     runique_i18n::keys::cli::makemigrations::info::REFUSED_TABLES,
                     &[self.refused.join(", ")]
                 )
             );
         }
```
</mutant>

<mutant id="M112" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/master/apply/display/run_repaired.rs` (ligne 7 dans les sources figées)
fonction : `run_repaired`
mutation : replace run_repaired with ()
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/master/apply/display/run_repaired.rs -F 'replace run_repaired with \(\)'`

```diff
@@ -1,14 +1,8 @@
 use std::path::Path;
 
 use runique_i18n::tf;
 
 /// Says that a run the power cut short was taken back in `dir`.
 pub(crate) fn run_repaired(dir: &Path) {
-    println!(
-        "{}",
-        tf(
-            runique_i18n::keys::cli::recover::info::RUN_REPAIRED,
-            &[dir.display()]
-        )
-    );
+    () /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M113" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/master/apply/display/warn_unmigrated_type_changes.rs` (ligne 6 dans les sources figées)
fonction : `warn_unmigrated_type_changes`
mutation : replace warn_unmigrated_type_changes with ()
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/master/apply/display/warn_unmigrated_type_changes.rs -F 'replace warn_unmigrated_type_changes with \(\)'`

```diff
@@ -1,34 +1,7 @@
 use runique_i18n::t;
 
 /// Says so loudly, in yellow on a terminal (crossterm: ANSI, or the Windows
 /// console API on a terminal without it), plain when piped or with `NO_COLOR`.
 pub(crate) fn warn_unmigrated_type_changes(lines: &[String]) {
-    use std::io::IsTerminal;
-
-    use crossterm::style::{Attribute, Color, Print, ResetColor, SetAttribute, SetForegroundColor};
-
-    if lines.is_empty() {
-        return;
-    }
-    let text = format!(
-        "\n{}\n{}\n{}\n",
-        t(runique_i18n::keys::cli::makemigrations::error::TYPE_CHANGE_NOT_MIGRATED),
-        lines.join("\n"),
-        t(runique_i18n::keys::cli::makemigrations::error::TYPE_CHANGE_WRITE_BY_HAND)
-    );
-    let mut err = std::io::stderr();
-    let colored = err.is_terminal() && std::env::var_os("NO_COLOR").is_none();
-    let printed = colored
-        && crossterm::execute!(
-            err,
-            SetForegroundColor(Color::Yellow),
-            SetAttribute(Attribute::Bold),
-            Print(&text),
-            SetAttribute(Attribute::Reset),
-            ResetColor
-        )
-        .is_ok();
-    if !printed {
-        eprint!("{text}");
-    }
+    () /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M114" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/master/apply/display/warn_unmigrated_type_changes.rs` (ligne 20 dans les sources figées)
fonction : `warn_unmigrated_type_changes`
mutation : replace && with || in warn_unmigrated_type_changes
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/master/apply/display/warn_unmigrated_type_changes.rs -F 'replace && with \|\| in warn_unmigrated_type_changes'`

```diff
@@ -12,17 +12,17 @@
     }
     let text = format!(
         "\n{}\n{}\n{}\n",
         t(runique_i18n::keys::cli::makemigrations::error::TYPE_CHANGE_NOT_MIGRATED),
         lines.join("\n"),
         t(runique_i18n::keys::cli::makemigrations::error::TYPE_CHANGE_WRITE_BY_HAND)
     );
     let mut err = std::io::stderr();
-    let colored = err.is_terminal() && std::env::var_os("NO_COLOR").is_none();
+    let colored = err.is_terminal() || /* ~ changed by cargo-mutants ~ */ std::env::var_os("NO_COLOR").is_none();
     let printed = colored
         && crossterm::execute!(
             err,
             SetForegroundColor(Color::Yellow),
             SetAttribute(Attribute::Bold),
             Print(&text),
             SetAttribute(Attribute::Reset),
             ResetColor
```
</mutant>

<mutant id="M115" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/master/apply/display/warn_unmigrated_type_changes.rs` (ligne 22 dans les sources figées)
fonction : `warn_unmigrated_type_changes`
mutation : replace && with || in warn_unmigrated_type_changes
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/master/apply/display/warn_unmigrated_type_changes.rs -F 'replace && with \|\| in warn_unmigrated_type_changes'`

```diff
@@ -14,17 +14,17 @@
         "\n{}\n{}\n{}\n",
         t(runique_i18n::keys::cli::makemigrations::error::TYPE_CHANGE_NOT_MIGRATED),
         lines.join("\n"),
         t(runique_i18n::keys::cli::makemigrations::error::TYPE_CHANGE_WRITE_BY_HAND)
     );
     let mut err = std::io::stderr();
     let colored = err.is_terminal() && std::env::var_os("NO_COLOR").is_none();
     let printed = colored
-        && crossterm::execute!(
+        || /* ~ changed by cargo-mutants ~ */ crossterm::execute!(
             err,
             SetForegroundColor(Color::Yellow),
             SetAttribute(Attribute::Bold),
             Print(&text),
             SetAttribute(Attribute::Reset),
             ResetColor
         )
         .is_ok();
```
</mutant>

<mutant id="M116" module="cli-autres" verdict="raté">
fichier : `runique/runique_cli/src/master/apply/display/warn_unmigrated_type_changes.rs` (ligne 31 dans les sources figées)
fonction : `warn_unmigrated_type_changes`
mutation : delete ! in warn_unmigrated_type_changes
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/master/apply/display/warn_unmigrated_type_changes.rs -F 'delete ! in warn_unmigrated_type_changes'`

```diff
@@ -23,12 +23,12 @@
             err,
             SetForegroundColor(Color::Yellow),
             SetAttribute(Attribute::Bold),
             Print(&text),
             SetAttribute(Attribute::Reset),
             ResetColor
         )
         .is_ok();
-    if !printed {
+    if  /* ~ changed by cargo-mutants ~ */printed {
         eprint!("{text}");
     }
 }
```
</mutant>

<mutant id="M117" module="cli-data" verdict="raté">
fichier : `runique/runique_cli/src/migration/data/enum_type/rename/execute.rs` (ligne 11 dans les sources figées)
fonction : `execute`
mutation : replace execute -> Result<(), DbErr> with Ok(())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/data/enum_type/rename/execute.rs -F 'replace execute -> Result<\(\), DbErr> with Ok\(\(\)\)'`

```diff
@@ -3,13 +3,10 @@
 
 use super::postgres::rename_in_place;
 use crate::migration::{runtime::engine::enum_storage, types::EnumStorage};
 
 /// Gives the enum `from` the name `to`. Under PostgreSQL its type is renamed
 /// in place: every column that uses it follows, their rows untouched.
 /// Elsewhere an enum column is plain text and no object carries the name.
 pub async fn execute(manager: &SchemaManager<'_>, from: &str, to: &str) -> Result<(), DbErr> {
-    match enum_storage(manager)? {
-        EnumStorage::Database => rename_in_place(manager, from, to).await,
-        EnumStorage::Text => Ok(()),
-    }
+    Ok(()) /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M118" module="cli-data" verdict="raté">
fichier : `runique/runique_cli/src/migration/data/enum_type/rename/postgres.rs` (ligne 14 dans les sources figées)
fonction : `rename_in_place`
mutation : replace rename_in_place -> Result<(), DbErr> with Ok(())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/data/enum_type/rename/postgres.rs -F 'replace rename_in_place -> Result<\(\), DbErr> with Ok\(\(\)\)'`

```diff
@@ -6,17 +6,10 @@
 
 /// Renames the enum type `from` to `to`, in place: columns hold a type by
 /// what it is, not by its name, and follow without being written to.
 pub(super) async fn rename_in_place(
     manager: &SchemaManager<'_>,
     from: &str,
     to: &str,
 ) -> Result<(), DbErr> {
-    manager
-        .alter_type(
-            Type::alter()
-                .name(Alias::new(type_name(from)))
-                .rename_to(Alias::new(type_name(to)))
-                .to_owned(),
-        )
-        .await
+    Ok(()) /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M119" module="cli-data" verdict="raté">
fichier : `runique/runique_cli/src/migration/data/column/update/redefined.rs` (ligne 9 dans les sources figées)
fonction : `redefined`
mutation : replace || with && in redefined
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/data/column/update/redefined.rs -F 'replace \|\| with && in redefined'`

```diff
@@ -1,16 +1,16 @@
 use crate::migration::types::ParsedColumn;
 
 /// Whether a column's definition changed, its name aside.
 pub(super) fn redefined(prev: &ParsedColumn, curr: &ParsedColumn) -> bool {
     prev.col_type != curr.col_type
         || prev.nullable != curr.nullable
         || prev.unique != curr.unique
         || prev.has_default_now != curr.has_default_now
-        || prev.default_value != curr.default_value
+        && /* ~ changed by cargo-mutants ~ */ prev.default_value != curr.default_value
         || prev.max_length != curr.max_length
         || prev.decimal_len != curr.decimal_len
         // Becoming (or stopping being) an enum: `col_type` alone doesn't
         // capture this (an enum column keeps col_type "String"). Two enums
         // with different values are handled by the enum diff, not here.
         || prev.enum_string_values.is_empty() != curr.enum_string_values.is_empty()
 }
```
</mutant>

<mutant id="M120" module="cli-data" verdict="raté">
fichier : `runique/runique_cli/src/migration/data/enum_value/create/execute.rs` (ligne 11 dans les sources figées)
fonction : `execute`
mutation : replace execute -> Result<(), DbErr> with Ok(())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/data/enum_value/create/execute.rs -F 'replace execute -> Result<\(\), DbErr> with Ok\(\(\)\)'`

```diff
@@ -3,13 +3,10 @@
 
 use super::postgres::add_to_type;
 use crate::migration::{runtime::engine::enum_storage, types::EnumStorage};
 
 /// Adds `value` to the enum `name`, unless it has it already. Under
 /// PostgreSQL the type has to learn the value; elsewhere the column is text
 /// and takes it as it is.
 pub async fn execute(manager: &SchemaManager<'_>, name: &str, value: &str) -> Result<(), DbErr> {
-    match enum_storage(manager)? {
-        EnumStorage::Database => add_to_type(manager, name, value).await,
-        EnumStorage::Text => Ok(()),
-    }
+    Ok(()) /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M121" module="cli-data" verdict="raté">
fichier : `runique/runique_cli/src/migration/data/enum_value/create/postgres.rs` (ligne 13 dans les sources figées)
fonction : `add_to_type`
mutation : replace add_to_type -> Result<(), DbErr> with Ok(())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/data/enum_value/create/postgres.rs -F 'replace add_to_type -> Result<\(\), DbErr> with Ok\(\(\)\)'`

```diff
@@ -5,18 +5,10 @@
 use crate::migration::data::enum_type::type_name;
 
 /// Adds `value` to the enum type `name`, unless it has it already.
 pub(super) async fn add_to_type(
     manager: &SchemaManager<'_>,
     name: &str,
     value: &str,
 ) -> Result<(), DbErr> {
-    manager
-        .alter_type(
-            Type::alter()
-                .name(Alias::new(type_name(name)))
-                .add_value(Alias::new(value))
-                .if_not_exists()
-                .to_owned(),
-        )
-        .await
+    Ok(()) /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M122" module="cli-data" verdict="raté">
fichier : `runique/runique_cli/src/migration/data/enum_type/create/execute.rs` (ligne 15 dans les sources figées)
fonction : `execute`
mutation : replace execute -> Result<(), DbErr> with Ok(())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/data/enum_type/create/execute.rs -F 'replace execute -> Result<\(\), DbErr> with Ok\(\(\)\)'`

```diff
@@ -7,13 +7,10 @@
 /// Creates the enum `name` with `values`, unless it exists already. Only
 /// PostgreSQL keeps an enum as an object of its own: elsewhere an enum
 /// column is plain text and there is nothing to create.
 pub async fn execute(
     manager: &SchemaManager<'_>,
     name: &str,
     values: &[&str],
 ) -> Result<(), DbErr> {
-    match enum_storage(manager)? {
-        EnumStorage::Database => create_if_missing(manager, name, values).await,
-        EnumStorage::Text => Ok(()),
-    }
+    Ok(()) /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M123" module="cli-data" verdict="raté">
fichier : `runique/runique_cli/src/migration/data/enum_type/delete/postgres.rs` (ligne 11 dans les sources figées)
fonction : `drop_if_unused`
mutation : replace drop_if_unused -> Result<(), DbErr> with Ok(())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/data/enum_type/delete/postgres.rs -F 'replace drop_if_unused -> Result<\(\), DbErr> with Ok\(\(\)\)'`

```diff
@@ -3,28 +3,10 @@
 use sea_query::{Alias, Expr, ExprTrait, Func, Query, extension::postgres::Type};
 
 use crate::migration::{data::enum_type::type_name, runtime::engine::postgres::finds};
 
 /// Drops the enum type `name` unless a column still uses it. Never a cascade:
 /// a type shared by several tables stays until its last column is gone. The
 /// current schema only, and the array form too (`_name`).
 pub(super) async fn drop_if_unused(manager: &SchemaManager<'_>, name: &str) -> Result<(), DbErr> {
-    let name = type_name(name);
-    let used = finds(
-        manager,
-        Query::select()
-            .expr(Expr::val(1))
-            .from((Alias::new("information_schema"), Alias::new("columns")))
-            .and_where(
-                Expr::col(Alias::new("udt_schema")).eq(Func::cust(Alias::new("current_schema"))),
-            )
-            .and_where(Expr::col(Alias::new("udt_name")).is_in([name.clone(), format!("_{name}")]))
-            .limit(1),
-    )
-    .await?;
-    if used {
-        return Ok(());
-    }
-    manager
-        .drop_type(Type::drop().if_exists().name(Alias::new(name)).to_owned())
-        .await
+    Ok(()) /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M124" module="cli-data" verdict="raté">
fichier : `runique/runique_cli/src/migration/data/enum_type/delete/execute.rs` (ligne 11 dans les sources figées)
fonction : `execute`
mutation : replace execute -> Result<(), DbErr> with Ok(())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/data/enum_type/delete/execute.rs -F 'replace execute -> Result<\(\), DbErr> with Ok\(\(\)\)'`

```diff
@@ -3,13 +3,10 @@
 
 use super::postgres::drop_if_unused;
 use crate::migration::{runtime::engine::enum_storage, types::EnumStorage};
 
 /// Drops the enum type `name` once no column uses it any more. Only
 /// PostgreSQL has such types: elsewhere an enum column is plain text and
 /// there is nothing to drop.
 pub async fn execute(manager: &SchemaManager<'_>, name: &str) -> Result<(), DbErr> {
-    match enum_storage(manager)? {
-        EnumStorage::Database => drop_if_unused(manager, name).await,
-        EnumStorage::Text => Ok(()),
-    }
+    Ok(()) /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M125" module="cli-data" verdict="raté">
fichier : `runique/runique_cli/src/migration/data/enum_value/rename/postgres.rs` (ligne 16 dans les sources figées)
fonction : `rename_in_type`
mutation : replace rename_in_type -> Result<(), DbErr> with Ok(())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/data/enum_value/rename/postgres.rs -F 'replace rename_in_type -> Result<\(\), DbErr> with Ok\(\(\)\)'`

```diff
@@ -8,17 +8,10 @@
 /// every column that uses it sees the new name at once, rows and defaults
 /// included, and nothing is written to the tables.
 pub(super) async fn rename_in_type(
     manager: &SchemaManager<'_>,
     name: &str,
     from: &str,
     to: &str,
 ) -> Result<(), DbErr> {
-    manager
-        .alter_type(
-            Type::alter()
-                .name(Alias::new(type_name(name)))
-                .rename_value(Alias::new(from), Alias::new(to))
-                .to_owned(),
-        )
-        .await
+    Ok(()) /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M126" module="cli-data" verdict="raté">
fichier : `runique/runique_cli/src/migration/data/key/rename/execute.rs` (ligne 22 dans les sources figées)
fonction : `execute`
mutation : replace execute -> Result<(), DbErr> with Ok(())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/data/key/rename/execute.rs -F 'replace execute -> Result<\(\), DbErr> with Ok\(\(\)\)'`

```diff
@@ -14,17 +14,10 @@
 /// removed and added again. Under SQLite a key follows its table by itself
 /// and its name is never used to reach it: nothing to do.
 pub async fn execute(
     manager: &SchemaManager<'_>,
     table: &str,
     old_name: &str,
     key: ForeignKeyCreateStatement,
 ) -> Result<(), DbErr> {
-    match key_support(manager)? {
-        KeySupport::InPlace => {
-            drop_in_place(manager, table, old_name).await?;
-            add_in_place(manager, key).await
-        }
-        // Not a refusal here: the key was never changed, there is nothing to rename.
-        KeySupport::Refused => Ok(()),
-    }
+    Ok(()) /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M127" module="cli-data" verdict="raté">
fichier : `runique/runique_cli/src/migration/data/enum_column/update/write.rs` (ligne 73 dans les sources figées)
fonction : `write`
mutation : replace && with || in write
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/data/enum_column/update/write.rs -F 'replace && with \|\| in write'`

```diff
@@ -65,15 +65,15 @@
         "modify_column({col_def}.using(Expr::col(Alias::new(\"{}\")).cast_as(Alias::new(\"{cast_target}\"))))",
         to.name,
     );
     out.push_str(&unless_sqlite(&alter_table(table, &change, "            ")));
     out.push('\n');
 
     // The old type is only droppable once nothing references it any more — after
     // the ALTER above has moved the column off it.
-    if from_is_enum && !to_is_enum {
+    if from_is_enum || /* ~ changed by cargo-mutants ~ */ !to_is_enum {
         let enum_name = from.enum_name.as_deref().unwrap_or(&from.name);
         out.push_str(&enum_type::delete::write(enum_name));
     }
 
     out
 }
```
</mutant>

<mutant id="M128" module="cli-data" verdict="raté">
fichier : `runique/runique_cli/src/migration/data/enum_type/create/postgres.rs` (ligne 16 dans les sources figées)
fonction : `create_if_missing`
mutation : replace create_if_missing -> Result<(), DbErr> with Ok(())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/data/enum_type/create/postgres.rs -F 'replace create_if_missing -> Result<\(\), DbErr> with Ok\(\(\)\)'`

```diff
@@ -8,35 +8,10 @@
 /// already there: PostgreSQL has no `CREATE TYPE IF NOT EXISTS`, so its
 /// catalogue is asked first. Only a type the current schema path reaches
 /// counts, as for a table.
 pub(super) async fn create_if_missing(
     manager: &SchemaManager<'_>,
     name: &str,
     values: &[&str],
 ) -> Result<(), DbErr> {
-    let name = type_name(name);
-    let exists = finds(
-        manager,
-        Query::select()
-            .expr(Expr::val(1))
-            .from((Alias::new("pg_catalog"), Alias::new("pg_type")))
-            .and_where(Expr::col(Alias::new("typname")).eq(name.clone()))
-            .and_where(
-                Func::cust(Alias::new("pg_type_is_visible"))
-                    .arg(Expr::col(Alias::new("oid")))
-                    .into(),
-            )
-            .limit(1),
-    )
-    .await?;
-    if exists {
-        return Ok(());
-    }
-    manager
-        .create_type(
-            Type::create()
-                .as_enum(Alias::new(name))
-                .values(values.iter().map(|value| Alias::new(*value)))
-                .to_owned(),
-        )
-        .await
+    Ok(()) /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M129" module="cli-migration" verdict="raté">
fichier : `runique/runique_cli/src/migration/runtime/engine/postgres.rs` (ligne 11 dans les sources figées)
fonction : `finds`
mutation : replace finds -> Result<bool, DbErr> with Ok(true)
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/runtime/engine/postgres.rs -F 'replace finds -> Result<bool, DbErr> with Ok\(true\)'`

```diff
@@ -3,10 +3,10 @@
 use sea_orm_migration::SchemaManager;
 use sea_query::SelectStatement;
 
 /// Whether `query` finds a row.
 pub(crate) async fn finds(
     manager: &SchemaManager<'_>,
     query: &SelectStatement,
 ) -> Result<bool, DbErr> {
-    Ok(manager.get_connection().query_one(query).await?.is_some())
+    Ok(true) /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M130" module="cli-migration" verdict="raté">
fichier : `runique/runique_cli/src/migration/utils/lib_file/extract_box_entries.rs` (ligne 11 dans les sources figées)
fonction : `extract_box_entries`
mutation : replace + with - in extract_box_entries
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/utils/lib_file/extract_box_entries.rs -F 'replace \+ with - in extract_box_entries'`

```diff
@@ -3,12 +3,12 @@
 /// per line, or all on a single line).
 pub(crate) fn extract_box_entries(vec_content: &str) -> Vec<String> {
     let mut entries = Vec::new();
     let mut rest = vec_content;
     while let Some(start) = rest.find("Box::new(") {
         let after = &rest[start + "Box::new(".len()..];
         let Some(end) = after.find(')') else { break };
         entries.push(format!("Box::new({})", &after[..end]));
-        rest = &after[end + 1..];
+        rest = &after[end - /* ~ changed by cargo-mutants ~ */ 1..];
     }
     entries
 }
```
</mutant>

<mutant id="M131" module="cli-migration" verdict="raté">
fichier : `runique/runique_cli/src/migration/utils/lib_file/extract_box_entries.rs` (ligne 11 dans les sources figées)
fonction : `extract_box_entries`
mutation : replace + with * in extract_box_entries
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/utils/lib_file/extract_box_entries.rs -F 'replace \+ with \* in extract_box_entries'`

```diff
@@ -3,12 +3,12 @@
 /// per line, or all on a single line).
 pub(crate) fn extract_box_entries(vec_content: &str) -> Vec<String> {
     let mut entries = Vec::new();
     let mut rest = vec_content;
     while let Some(start) = rest.find("Box::new(") {
         let after = &rest[start + "Box::new(".len()..];
         let Some(end) = after.find(')') else { break };
         entries.push(format!("Box::new({})", &after[..end]));
-        rest = &after[end + 1..];
+        rest = &after[end * /* ~ changed by cargo-mutants ~ */ 1..];
     }
     entries
 }
```
</mutant>

<mutant id="M132" module="cli-migration" verdict="raté">
fichier : `runique/runique_cli/src/migration/runtime/engine/postgres.rs` (ligne 11 dans les sources figées)
fonction : `finds`
mutation : replace finds -> Result<bool, DbErr> with Ok(false)
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/runtime/engine/postgres.rs -F 'replace finds -> Result<bool, DbErr> with Ok\(false\)'`

```diff
@@ -3,10 +3,10 @@
 use sea_orm_migration::SchemaManager;
 use sea_query::SelectStatement;
 
 /// Whether `query` finds a row.
 pub(crate) async fn finds(
     manager: &SchemaManager<'_>,
     query: &SelectStatement,
 ) -> Result<bool, DbErr> {
-    Ok(manager.get_connection().query_one(query).await?.is_some())
+    Ok(false) /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M133" module="cli-migration" verdict="raté">
fichier : `runique/runique_cli/src/migration/up/apply/prepare/batch.rs` (ligne 211 dans les sources figées)
fonction : `prepare`
mutation : replace == with != in prepare
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/up/apply/prepare/batch.rs -F 'replace == with != in prepare'`

```diff
@@ -203,17 +203,17 @@
             .into_iter()
             .map(|(path, content)| (path, SourceItems::Bytes(content.into_bytes()))),
     );
 
     drop_unused_enum_snapshots(migrations_path, &mut batch)?;
     // An enum snapshot the batch no longer writes is no upgrade.
     let upgraded = upgraded
         .iter()
-        .filter(|path| batch.iter().any(|(planned, _)| planned == *path))
+        .filter(|path| batch.iter().any(|(planned, _)| planned != /* ~ changed by cargo-mutants ~ */ *path))
         .count();
     // A run that comes this far stopped on no error: what a refused run
     // left in `errors/up/` goes with the batch.
     batch.extend(error_files(&errors_dir(migrations_path, UP), &[], ""));
     Ok(Prepare {
         batch,
         recorded: Recorded { finished, upgraded },
     })
```
</mutant>

<mutant id="M134" module="cli-migration" verdict="raté">
fichier : `runique/runique_cli/src/migration/up/apply/prepare/drop_unused_enum_snapshots.rs` (ligne 47 dans les sources figées)
fonction : `drop_unused_enum_snapshots`
mutation : replace == with != in drop_unused_enum_snapshots
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/up/apply/prepare/drop_unused_enum_snapshots.rs -F 'replace == with != in drop_unused_enum_snapshots'`

```diff
@@ -39,17 +39,17 @@
         .into_iter()
         .map(|found| {
             let path = enum_snapshot_file_path(migrations_path, &found.name);
             (PathBuf::from(path), found.name, true)
         })
         .collect();
     for (path, _) in written(&snapshot::enum_snapshot_dir(migrations_path)) {
         if let Some(name) = path.file_stem().and_then(|stem| stem.to_str())
-            && !recorded.iter().any(|(known, ..)| *known == path)
+            && !recorded.iter().any(|(known, ..)| *known != /* ~ changed by cargo-mutants ~ */ path)
         {
             recorded.push((path.clone(), name.to_string(), false));
         }
     }
     if recorded.is_empty() {
         return Ok(());
     }
 
```
</mutant>

<mutant id="M135" module="cli-migration" verdict="raté">
fichier : `runique/runique_cli/src/migration/utils/migration_status/collect_data/applied.rs` (ligne 60 dans les sources figées)
fonction : `tests::migrations_src`
mutation : replace tests::migrations_src -> String with String::new()
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/utils/migration_status/collect_data/applied.rs -F 'replace tests::migrations_src -> String with String::new\(\)'`

```diff
@@ -52,21 +52,17 @@
             .await
             .unwrap();
         }
         db
     }
 
     /// A `migration/src` with the framework's `lib.rs`, plus `OWN` when asked.
     fn migrations_src(dir: &TempDir, with_own: bool) -> String {
-        let lib = match with_own {
-            true => format!("mod {OWN};\n{}", initial_lib()),
-            false => initial_lib(),
-        };
-        plan_src(dir, Some(&lib))
+        String::new() /* ~ changed by cargo-mutants ~ */
     }
 
     #[tokio::test]
     async fn a_database_without_the_table_has_applied_nothing() {
         let db = Database::connect("sqlite::memory:").await.unwrap();
         assert!(read(&db).await.unwrap().is_empty());
     }
 
```
</mutant>

<mutant id="M136" module="cli-migration" verdict="raté">
fichier : `runique/runique_cli/src/migration/utils/treat/destructive/treat/follows_pause.rs` (ligne 22 dans les sources figées)
fonction : `follows_pause`
mutation : replace && with || in follows_pause
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/utils/treat/destructive/treat/follows_pause.rs -F 'replace && with \|\| in follows_pause'`

```diff
@@ -14,17 +14,17 @@
     delete: &DeleteAnswer,
 ) -> Option<(String, String)> {
     let dropped = delete.tables();
     for on in paused {
         let snapshot = state.snapshots.iter().find(|s| s.table_name == *on);
         if let Some(snapshot) = snapshot
             && let Some(key) = snapshot.foreign_keys.iter().find(|key| {
                 key.to_table != *on
-                    && dropped
+                    || /* ~ changed by cargo-mutants ~ */ dropped
                         .iter()
                         .any(|deleted| deleted.table.table_name == key.to_table)
             })
         {
             return Some((key.to_table.clone(), on.clone()));
         }
         let renamed_away = snapshot.is_none() && state.renames.iter().any(|c| c.to == *on);
         if !renamed_away {
```
</mutant>

<mutant id="M137" module="cli-migration" verdict="raté">
fichier : `runique/runique_cli/src/migration/up/apply/applied_renames.rs` (ligne 168 dans les sources figées)
fonction : `collect_values`
mutation : replace match guard group.delimiter() == Delimiter::Bracket with true in collect_values
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/up/apply/applied_renames.rs -F 'replace match guard group\.delimiter\(\) == Delimiter::Bracket with true in collect_values'`

```diff
@@ -160,17 +160,17 @@
             || !enum_targets.contains(&name.to_string().to_lowercase())
         {
             continue;
         }
         let values = entries[at + 2..]
             .iter()
             .take(2)
             .find_map(|tree| match tree {
-                TokenTree::Group(group) if group.delimiter() == Delimiter::Bracket => Some(group),
+                TokenTree::Group(group) if true /* ~ changed by cargo-mutants ~ */ => Some(group),
                 _ => None,
             });
         if let Some(values) = values {
             collect(values.stream(), ranges);
         }
     }
 }
 
```
</mutant>

<mutant id="M138" module="cli-migration" verdict="raté">
fichier : `runique/runique_cli/src/migration/up/collect_data/status/mod.rs` (ligne 20 dans les sources figées)
fonction : `CollectStatus::not_finished`
mutation : replace CollectStatus::not_finished -> Vec<String> with vec![String::new()]
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/up/collect_data/status/mod.rs -F 'replace CollectStatus::not_finished -> Vec<String> with vec!\[String::new\(\)\]'`

```diff
@@ -12,21 +12,17 @@
 pub(in crate::migration::up) struct CollectStatus {
     pub(in crate::migration::up) migrations: Vec<MigrationFile>,
 }
 
 impl CollectStatus {
     /// The migrations the database applied whose files are not finished:
     /// applied before this run.
     pub(in crate::migration::up) fn not_finished(&self) -> Vec<String> {
-        self.migrations
-            .iter()
-            .filter(|file| file.status == MigrationStatus::NotFinished)
-            .map(|file| file.name.clone())
-            .collect()
+        vec![String::new()] /* ~ changed by cargo-mutants ~ */
     }
 }
 
 /// `migration up` 1.3: reads the status of every migration (the shared
 /// reading). A migration the database applied that `lib.rs` doesn't name
 /// stops the command here, before the crate is launched. SeaORM finds on
 /// its own the ones to apply.
 pub(in crate::migration::up) async fn status(
```
</mutant>

<mutant id="M139" module="cli-migration" verdict="raté">
fichier : `runique/runique_cli/src/migration/up/collect_data/status/mod.rs` (ligne 20 dans les sources figées)
fonction : `CollectStatus::not_finished`
mutation : replace CollectStatus::not_finished -> Vec<String> with vec![]
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/up/collect_data/status/mod.rs -F 'replace CollectStatus::not_finished -> Vec<String> with vec!\[\]'`

```diff
@@ -12,21 +12,17 @@
 pub(in crate::migration::up) struct CollectStatus {
     pub(in crate::migration::up) migrations: Vec<MigrationFile>,
 }
 
 impl CollectStatus {
     /// The migrations the database applied whose files are not finished:
     /// applied before this run.
     pub(in crate::migration::up) fn not_finished(&self) -> Vec<String> {
-        self.migrations
-            .iter()
-            .filter(|file| file.status == MigrationStatus::NotFinished)
-            .map(|file| file.name.clone())
-            .collect()
+        vec![] /* ~ changed by cargo-mutants ~ */
     }
 }
 
 /// `migration up` 1.3: reads the status of every migration (the shared
 /// reading). A migration the database applied that `lib.rs` doesn't name
 /// stops the command here, before the crate is launched. SeaORM finds on
 /// its own the ones to apply.
 pub(in crate::migration::up) async fn status(
```
</mutant>

<mutant id="M140" module="cli-migration" verdict="raté">
fichier : `runique/runique_cli/src/migration/up/collect_data/status/mod.rs` (ligne 20 dans les sources figées)
fonction : `CollectStatus::not_finished`
mutation : replace CollectStatus::not_finished -> Vec<String> with vec!["xyzzy".into()]
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/up/collect_data/status/mod.rs -F 'replace CollectStatus::not_finished -> Vec<String> with vec!\["xyzzy"\.into\(\)\]'`

```diff
@@ -12,21 +12,17 @@
 pub(in crate::migration::up) struct CollectStatus {
     pub(in crate::migration::up) migrations: Vec<MigrationFile>,
 }
 
 impl CollectStatus {
     /// The migrations the database applied whose files are not finished:
     /// applied before this run.
     pub(in crate::migration::up) fn not_finished(&self) -> Vec<String> {
-        self.migrations
-            .iter()
-            .filter(|file| file.status == MigrationStatus::NotFinished)
-            .map(|file| file.name.clone())
-            .collect()
+        vec!["xyzzy".into()] /* ~ changed by cargo-mutants ~ */
     }
 }
 
 /// `migration up` 1.3: reads the status of every migration (the shared
 /// reading). A migration the database applied that `lib.rs` doesn't name
 /// stops the command here, before the crate is launched. SeaORM finds on
 /// its own the ones to apply.
 pub(in crate::migration::up) async fn status(
```
</mutant>

<mutant id="M141" module="cli-migration" verdict="raté">
fichier : `runique/runique_cli/src/migration/utils/treat/destructive/treat/follows_pause.rs` (ligne 29 dans les sources figées)
fonction : `follows_pause`
mutation : replace && with || in follows_pause
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/utils/treat/destructive/treat/follows_pause.rs -F 'replace && with \|\| in follows_pause'`

```diff
@@ -21,17 +21,17 @@
                 key.to_table != *on
                     && dropped
                         .iter()
                         .any(|deleted| deleted.table.table_name == key.to_table)
             })
         {
             return Some((key.to_table.clone(), on.clone()));
         }
-        let renamed_away = snapshot.is_none() && state.renames.iter().any(|c| c.to == *on);
+        let renamed_away = snapshot.is_none() || /* ~ changed by cargo-mutants ~ */ state.renames.iter().any(|c| c.to == *on);
         if !renamed_away {
             continue;
         }
         let created = create.tables().into_iter().find(|created| {
             created
                 .table
                 .foreign_keys
                 .iter()
```
</mutant>

<mutant id="M142" module="cli-migration" verdict="raté">
fichier : `runique/runique_cli/src/migration/up/collect_data/status/mod.rs` (ligne 22 dans les sources figées)
fonction : `CollectStatus::not_finished`
mutation : replace == with != in CollectStatus::not_finished
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/up/collect_data/status/mod.rs -F 'replace == with != in CollectStatus::not_finished'`

```diff
@@ -14,17 +14,17 @@
 }
 
 impl CollectStatus {
     /// The migrations the database applied whose files are not finished:
     /// applied before this run.
     pub(in crate::migration::up) fn not_finished(&self) -> Vec<String> {
         self.migrations
             .iter()
-            .filter(|file| file.status == MigrationStatus::NotFinished)
+            .filter(|file| file.status != /* ~ changed by cargo-mutants ~ */ MigrationStatus::NotFinished)
             .map(|file| file.name.clone())
             .collect()
     }
 }
 
 /// `migration up` 1.3: reads the status of every migration (the shared
 /// reading). A migration the database applied that `lib.rs` doesn't name
 /// stops the command here, before the crate is launched. SeaORM finds on
```
</mutant>

<mutant id="M143" module="cli-migration" verdict="raté">
fichier : `runique/runique_cli/src/migration/utils/treat/destructive/validate/console.rs` (ligne 24 dans les sources figées)
fonction : `Console::terminal`
mutation : replace && with || in Console::terminal
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/utils/treat/destructive/validate/console.rs -F 'replace && with \|\| in Console::terminal'`

```diff
@@ -16,17 +16,17 @@
     /// The developer in the terminal, or the answers a test gives.
     Ask(Ask),
 }
 
 impl Console {
     /// The terminal the command runs in; none when its input or its output
     /// is redirected (a CI, a script).
     pub(crate) fn terminal() -> Self {
-        if std::io::stdin().is_terminal() && std::io::stderr().is_terminal() {
+        if std::io::stdin().is_terminal() || /* ~ changed by cargo-mutants ~ */ std::io::stderr().is_terminal() {
             Self::Ask(Box::new(ask_in_terminal))
         } else {
             Self::None
         }
     }
 }
 
 /// Lists the destructive elements of `table`, then asks. Anything but a
```
</mutant>

<mutant id="M144" module="cli-migration" verdict="raté">
fichier : `runique/runique_cli/src/migration/utils/treat/destructive/validate/console.rs` (ligne 35 dans les sources figées)
fonction : `ask_in_terminal`
mutation : replace ask_in_terminal -> bool with false
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/utils/treat/destructive/validate/console.rs -F 'replace ask_in_terminal -> bool with false'`

```diff
@@ -27,26 +27,10 @@
             Self::None
         }
     }
 }
 
 /// Lists the destructive elements of `table`, then asks. Anything but a
 /// "yes", the question left (Esc) included, is a refusal.
 fn ask_in_terminal(table: &str, items: &[DestructiveItem]) -> bool {
-    use runique_i18n::keys::cli::makemigrations::{info, label};
-    eprintln!("\n{}", tf(info::DESTRUCTIVE_TABLE, &[table]));
-    for item in items {
-        eprintln!("{item}");
-    }
-    let choices = vec![
-        t(label::ANSWER_YES).to_string(),
-        t(label::ANSWER_NO).to_string(),
-    ];
-    matches!(
-        Select::with_theme(&ColorfulTheme::default())
-            .with_prompt(t(label::DESTRUCTIVE_APPLY))
-            .items(&choices)
-            .default(1)
-            .interact(),
-        Ok(0)
-    )
+    false /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M145" module="cli-migration" verdict="raté">
fichier : `runique/runique_cli/src/migration/utils/treat/destructive/validate/console.rs` (ligne 35 dans les sources figées)
fonction : `ask_in_terminal`
mutation : replace ask_in_terminal -> bool with true
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/utils/treat/destructive/validate/console.rs -F 'replace ask_in_terminal -> bool with true'`

```diff
@@ -27,26 +27,10 @@
             Self::None
         }
     }
 }
 
 /// Lists the destructive elements of `table`, then asks. Anything but a
 /// "yes", the question left (Esc) included, is a refusal.
 fn ask_in_terminal(table: &str, items: &[DestructiveItem]) -> bool {
-    use runique_i18n::keys::cli::makemigrations::{info, label};
-    eprintln!("\n{}", tf(info::DESTRUCTIVE_TABLE, &[table]));
-    for item in items {
-        eprintln!("{item}");
-    }
-    let choices = vec![
-        t(label::ANSWER_YES).to_string(),
-        t(label::ANSWER_NO).to_string(),
-    ];
-    matches!(
-        Select::with_theme(&ColorfulTheme::default())
-            .with_prompt(t(label::DESTRUCTIVE_APPLY))
-            .items(&choices)
-            .default(1)
-            .interact(),
-        Ok(0)
-    )
+    true /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M146" module="cli-orchestrator" verdict="raté">
fichier : `runique/runique_cli/src/migration/orchestrator/builder_order/treat/mod.rs` (ligne 67 dans les sources figées)
fonction : `TreatOrder::run_tables`
mutation : replace TreatOrder::run_tables -> Vec<&str> with vec![]
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/orchestrator/builder_order/treat/mod.rs -F 'replace TreatOrder::run_tables -> Vec<&str> with vec!\[\]'`

```diff
@@ -59,20 +59,17 @@
     /// The plan worked out again on answers given again (`diff`), on the
     /// state they were given on: what a question changed.
     pub(in crate::migration::orchestrator) fn again(&self, diff: Diff, state: ReadState) -> Self {
         Self::of(diff, state, self.starting_points.clone(), self.now)
     }
 
     /// The tables of the plan in the order their files run.
     pub(in crate::migration::orchestrator) fn run_tables(&self) -> Vec<&str> {
-        self.files
-            .iter()
-            .filter_map(|file| file.changes.table())
-            .collect()
+        vec![] /* ~ changed by cargo-mutants ~ */
     }
 }
 
 impl CollectOrder {
     /// Works out the provisional plan, before the developer is asked
     /// anything.
     pub(in crate::migration::orchestrator) fn treat(self) -> TreatOrder {
         TreatOrder::of(self.diff, self.state, self.starting_points, self.now)
```
</mutant>

<mutant id="M147" module="cli-orchestrator" verdict="raté">
fichier : `runique/runique_cli/src/migration/orchestrator/builder_order/validate/destructive/mod.rs` (ligne 80 dans les sources figées)
fonction : `SortDestructive::ask_per_table`
mutation : replace == with != in SortDestructive::ask_per_table
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/orchestrator/builder_order/validate/destructive/mod.rs -F 'replace == with != in SortDestructive::ask_per_table'`

```diff
@@ -72,17 +72,17 @@
     /// data builder answers without the engine's refusals of keys
     /// (`KeySupport::InPlace`): they are asked once, on what stays (`of`).
     fn ask_per_table(&mut self, ask: &Ask, set_aside_before: usize) -> Result<()> {
         let mut asked: Vec<String> = Vec::new();
         while let Some(table) = next_table(&self.plan, &asked) {
             asked.push(table.clone());
             let items: Vec<DestructiveItem> = in_run_order(&self.plan)
                 .into_iter()
-                .filter(|item| item.table() == table)
+                .filter(|item| item.table() != /* ~ changed by cargo-mutants ~ */ table)
                 .collect();
             if ask(table.as_str(), items.as_slice()) {
                 continue;
             }
             self.set_aside(&table)?;
             self.refused.push(table);
             while let Some((table, on)) = follows_pause(
                 &self.plan.state.paused[set_aside_before..],
```
</mutant>

<mutant id="M148" module="cli-orchestrator" verdict="raté">
fichier : `runique/runique_cli/src/migration/orchestrator/collect_data/from_master/mod.rs` (ligne 12 dans les sources figées)
fonction : `BuilderOrchestrator<'a>::entities_path`
mutation : replace BuilderOrchestrator<'a>::entities_path -> &'a str with "xyzzy"
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/orchestrator/collect_data/from_master/mod.rs -F 'replace BuilderOrchestrator<'a>::entities_path -> &'a str with "xyzzy"'`

```diff
@@ -4,17 +4,17 @@
 impl<'a> BuilderOrchestrator<'a> {
     /// The folder of the migration crate's sources.
     pub(in crate::migration::orchestrator) fn migrations_path(&self) -> &'a str {
         &self.from_master.paths.migrations
     }
 
     /// The folder of the models.
     pub(in crate::migration::orchestrator) fn entities_path(&self) -> &'a str {
-        &self.from_master.paths.entities
+        "xyzzy" /* ~ changed by cargo-mutants ~ */
     }
 
     /// Whether that database changes the keys of an existing table in
     /// place: under SQLite, the variants refuse a key added or removed.
     pub(in crate::migration::orchestrator) fn key_support(&self) -> KeySupport {
         KeySupport::of_engine(&self.from_master.project.config.engine)
     }
 
```
</mutant>

<mutant id="M149" module="cli-orchestrator" verdict="délai">
fichier : `runique/runique_cli/src/migration/orchestrator/builder_order/validate/destructive/mod.rs` (ligne 132 dans les sources figées)
fonction : `next_table`
mutation : replace next_table -> Option<String> with Some(String::new())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/orchestrator/builder_order/validate/destructive/mod.rs -F 'replace next_table -> Option<String> with Some\(String::new\(\)\)'`

```diff
@@ -124,13 +124,10 @@
             .unwrap_or(tables.len());
         (file, item.order())
     });
     items
 }
 
 /// The first table not asked yet that has destructive elements.
 fn next_table(plan: &TreatOrder, asked: &[String]) -> Option<String> {
-    in_run_order(plan)
-        .into_iter()
-        .map(|item| item.table().to_string())
-        .find(|table| !asked.contains(table))
+    Some(String::new()) /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M150" module="cli-orchestrator" verdict="délai">
fichier : `runique/runique_cli/src/migration/orchestrator/builder_order/validate/destructive/mod.rs` (ligne 132 dans les sources figées)
fonction : `next_table`
mutation : replace next_table -> Option<String> with Some("xyzzy".into())
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/orchestrator/builder_order/validate/destructive/mod.rs -F 'replace next_table -> Option<String> with Some\("xyzzy"\.into\(\)\)'`

```diff
@@ -124,13 +124,10 @@
             .unwrap_or(tables.len());
         (file, item.order())
     });
     items
 }
 
 /// The first table not asked yet that has destructive elements.
 fn next_table(plan: &TreatOrder, asked: &[String]) -> Option<String> {
-    in_run_order(plan)
-        .into_iter()
-        .map(|item| item.table().to_string())
-        .find(|table| !asked.contains(table))
+    Some("xyzzy".into()) /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M151" module="cli-orchestrator" verdict="raté">
fichier : `runique/runique_cli/src/migration/orchestrator/builder_order/validate/destructive/mod.rs` (ligne 60 dans les sources figées)
fonction : `SortDestructive::of`
mutation : delete ! in SortDestructive::of
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/orchestrator/builder_order/validate/destructive/mod.rs -F 'delete ! in SortDestructive::of'`

```diff
@@ -52,17 +52,17 @@
                     sorted.ask_per_table(ask, set_aside_before)?
                 }
             }
         }
         // Once every table is set aside, what stays is answered again with
         // the engine's own refusals, and the plan worked out a last time: a
         // key that only changed because the table it points to was set
         // aside left with the table that followed it.
-        if !sorted.refused.is_empty() {
+        if  /* ~ changed by cargo-mutants ~ */sorted.refused.is_empty() {
             let diff = answers_of(&sorted.plan.state, keys)?;
             let state = sorted.plan.state.clone();
             sorted.plan = sorted.plan.again(diff, state);
         }
         enum_value_without_change(&sorted.plan.state, &sorted.plan.diff.delete)?;
         Ok(sorted)
     }
 
```
</mutant>

<mutant id="M152" module="cli-orchestrator" verdict="raté">
fichier : `runique/runique_cli/src/migration/orchestrator/builder_order/treat/mod.rs` (ligne 67 dans les sources figées)
fonction : `TreatOrder::run_tables`
mutation : replace TreatOrder::run_tables -> Vec<&str> with vec!["xyzzy"]
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/orchestrator/builder_order/treat/mod.rs -F 'replace TreatOrder::run_tables -> Vec<&str> with vec!\["xyzzy"\]'`

```diff
@@ -59,20 +59,17 @@
     /// The plan worked out again on answers given again (`diff`), on the
     /// state they were given on: what a question changed.
     pub(in crate::migration::orchestrator) fn again(&self, diff: Diff, state: ReadState) -> Self {
         Self::of(diff, state, self.starting_points.clone(), self.now)
     }
 
     /// The tables of the plan in the order their files run.
     pub(in crate::migration::orchestrator) fn run_tables(&self) -> Vec<&str> {
-        self.files
-            .iter()
-            .filter_map(|file| file.changes.table())
-            .collect()
+        vec!["xyzzy"] /* ~ changed by cargo-mutants ~ */
     }
 }
 
 impl CollectOrder {
     /// Works out the provisional plan, before the developer is asked
     /// anything.
     pub(in crate::migration::orchestrator) fn treat(self) -> TreatOrder {
         TreatOrder::of(self.diff, self.state, self.starting_points, self.now)
```
</mutant>

<mutant id="M153" module="cli-orchestrator" verdict="raté">
fichier : `runique/runique_cli/src/migration/orchestrator/collect_data/route/mod.rs` (ligne 22 dans les sources figées)
fonction : `CollectRoute::changed`
mutation : replace CollectRoute::changed -> bool with true
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/orchestrator/collect_data/route/mod.rs -F 'replace CollectRoute::changed -> bool with true'`

```diff
@@ -14,11 +14,11 @@
         CollectRoute { diff: self }
     }
 }
 
 impl CollectRoute {
     /// True when a variant found something: the run goes on to the sort.
     /// False when there is nothing to migrate: it stops there.
     pub(in crate::migration::orchestrator) fn changed(&self) -> bool {
-        !self.diff.is_empty()
+        true /* ~ changed by cargo-mutants ~ */
     }
 }
```
</mutant>

<mutant id="M154" module="cli-orchestrator" verdict="raté">
fichier : `runique/runique_cli/src/migration/orchestrator/collect_data/answers/mod.rs` (ligne 43 dans les sources figées)
fonction : `answers_of`
mutation : delete field unmigrated_types from struct Diff expression in answers_of
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/orchestrator/collect_data/answers/mod.rs -F 'delete field unmigrated_types from struct Diff expression in answers_of'`

```diff
@@ -35,17 +35,17 @@
         .treat()
         .validate(keys)?
         .apply();
     // A primary key that changed stops the run here: the validation of
     // `update` refuses it.
     let update = UpdateFound::collect(state, &renamed).treat().validate()?;
     let mut diff = Diff {
         create,
-        unmigrated_types: update.unmigrated_types.clone(),
+         /* ~ changed by cargo-mutants ~ */
         update: update.apply(),
         delete: DeleteFound::collect(state, &renamed)
             .treat()
             .validate(keys)?
             .apply(),
         rename,
         ..Diff::default()
     };
```
</mutant>

<mutant id="M155" module="cli-orchestrator" verdict="raté">
fichier : `runique/runique_cli/src/migration/orchestrator/treat/build/seaorm_alter_file_path.rs` (ligne 6 dans les sources figées)
fonction : `seaorm_alter_file_path`
mutation : replace seaorm_alter_file_path -> String with String::new()
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/orchestrator/treat/build/seaorm_alter_file_path.rs -F 'replace seaorm_alter_file_path -> String with String::new\(\)'`

```diff
@@ -1,7 +1,7 @@
 use super::seaorm_alter_module_name;
 use crate::migration::utils::module_file_path;
 
 /// Builds the file path of the SeaORM ALTER migration for `table`.
 pub fn seaorm_alter_file_path(migrations_path: &str, timestamp: &str, table: &str) -> String {
-    module_file_path(migrations_path, &seaorm_alter_module_name(timestamp, table))
+    String::new() /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M156" module="cli-orchestrator" verdict="raté">
fichier : `runique/runique_cli/src/migration/orchestrator/collect_data/from_master/mod.rs` (ligne 12 dans les sources figées)
fonction : `BuilderOrchestrator<'a>::entities_path`
mutation : replace BuilderOrchestrator<'a>::entities_path -> &'a str with ""
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/orchestrator/collect_data/from_master/mod.rs -F 'replace BuilderOrchestrator<'a>::entities_path -> &'a str with ""'`

```diff
@@ -4,17 +4,17 @@
 impl<'a> BuilderOrchestrator<'a> {
     /// The folder of the migration crate's sources.
     pub(in crate::migration::orchestrator) fn migrations_path(&self) -> &'a str {
         &self.from_master.paths.migrations
     }
 
     /// The folder of the models.
     pub(in crate::migration::orchestrator) fn entities_path(&self) -> &'a str {
-        &self.from_master.paths.entities
+        "" /* ~ changed by cargo-mutants ~ */
     }
 
     /// Whether that database changes the keys of an existing table in
     /// place: under SQLite, the variants refuse a key added or removed.
     pub(in crate::migration::orchestrator) fn key_support(&self) -> KeySupport {
         KeySupport::of_engine(&self.from_master.project.config.engine)
     }
 
```
</mutant>

<mutant id="M157" module="cli-orchestrator" verdict="raté">
fichier : `runique/runique_cli/src/migration/orchestrator/builder_order/treat/mod.rs` (ligne 67 dans les sources figées)
fonction : `TreatOrder::run_tables`
mutation : replace TreatOrder::run_tables -> Vec<&str> with vec![""]
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/orchestrator/builder_order/treat/mod.rs -F 'replace TreatOrder::run_tables -> Vec<&str> with vec!\[""\]'`

```diff
@@ -59,20 +59,17 @@
     /// The plan worked out again on answers given again (`diff`), on the
     /// state they were given on: what a question changed.
     pub(in crate::migration::orchestrator) fn again(&self, diff: Diff, state: ReadState) -> Self {
         Self::of(diff, state, self.starting_points.clone(), self.now)
     }
 
     /// The tables of the plan in the order their files run.
     pub(in crate::migration::orchestrator) fn run_tables(&self) -> Vec<&str> {
-        self.files
-            .iter()
-            .filter_map(|file| file.changes.table())
-            .collect()
+        vec![""] /* ~ changed by cargo-mutants ~ */
     }
 }
 
 impl CollectOrder {
     /// Works out the provisional plan, before the developer is asked
     /// anything.
     pub(in crate::migration::orchestrator) fn treat(self) -> TreatOrder {
         TreatOrder::of(self.diff, self.state, self.starting_points, self.now)
```
</mutant>

<mutant id="M158" module="cli-orchestrator" verdict="raté">
fichier : `runique/runique_cli/src/migration/orchestrator/treat/build/seaorm_alter_file_path.rs` (ligne 6 dans les sources figées)
fonction : `seaorm_alter_file_path`
mutation : replace seaorm_alter_file_path -> String with "xyzzy".into()
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/orchestrator/treat/build/seaorm_alter_file_path.rs -F 'replace seaorm_alter_file_path -> String with "xyzzy"\.into\(\)'`

```diff
@@ -1,7 +1,7 @@
 use super::seaorm_alter_module_name;
 use crate::migration::utils::module_file_path;
 
 /// Builds the file path of the SeaORM ALTER migration for `table`.
 pub fn seaorm_alter_file_path(migrations_path: &str, timestamp: &str, table: &str) -> String {
-    module_file_path(migrations_path, &seaorm_alter_module_name(timestamp, table))
+    "xyzzy".into() /* ~ changed by cargo-mutants ~ */
 }
```
</mutant>

<mutant id="M159" module="cli-orchestrator" verdict="raté">
fichier : `runique/runique_cli/src/migration/orchestrator/builder_order/treat/order/file_changes.rs` (ligne 55 dans les sources figées)
fonction : `FileChanges::table`
mutation : replace FileChanges::table -> Option<&str> with Some("")
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/orchestrator/builder_order/treat/order/file_changes.rs -F 'replace FileChanges::table -> Option<&str> with Some\(""\)'`

```diff
@@ -47,22 +47,17 @@
             Self::CreateTable { .. } | Self::AlterTable { .. } => Stage::Tables,
             Self::EnumValues { .. } => Stage::EnumValues,
             Self::DropTable { .. } => Stage::DropTables,
         }
     }
 
     /// The table the file is about; none for a file of an enum.
     pub(crate) fn table(&self) -> Option<&str> {
-        match self {
-            Self::CreateTable { table, .. } => Some(&table.table.table_name),
-            Self::AlterTable { table, .. } => Some(table),
-            Self::DropTable { table, .. } => Some(&table.table.table_name),
-            Self::CreateEnum(_) | Self::RenameEnum(_) | Self::EnumValues { .. } => None,
-        }
+        Some("") /* ~ changed by cargo-mutants ~ */
     }
 
     /// For the tests of the order: the files `files`, each of its stage and
     /// beside its module, changing nothing.
     #[cfg(test)]
     pub(crate) fn listed(files: &[(Stage, &str)]) -> Vec<(Self, String)> {
         files
             .iter()
```
</mutant>

<mutant id="M160" module="cli-orchestrator" verdict="raté">
fichier : `runique/runique_cli/src/migration/orchestrator/builder_order/treat/order/file_changes.rs` (ligne 55 dans les sources figées)
fonction : `FileChanges::table`
mutation : replace FileChanges::table -> Option<&str> with None
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/orchestrator/builder_order/treat/order/file_changes.rs -F 'replace FileChanges::table -> Option<&str> with None'`

```diff
@@ -47,22 +47,17 @@
             Self::CreateTable { .. } | Self::AlterTable { .. } => Stage::Tables,
             Self::EnumValues { .. } => Stage::EnumValues,
             Self::DropTable { .. } => Stage::DropTables,
         }
     }
 
     /// The table the file is about; none for a file of an enum.
     pub(crate) fn table(&self) -> Option<&str> {
-        match self {
-            Self::CreateTable { table, .. } => Some(&table.table.table_name),
-            Self::AlterTable { table, .. } => Some(table),
-            Self::DropTable { table, .. } => Some(&table.table.table_name),
-            Self::CreateEnum(_) | Self::RenameEnum(_) | Self::EnumValues { .. } => None,
-        }
+        None /* ~ changed by cargo-mutants ~ */
     }
 
     /// For the tests of the order: the files `files`, each of its stage and
     /// beside its module, changing nothing.
     #[cfg(test)]
     pub(crate) fn listed(files: &[(Stage, &str)]) -> Vec<(Self, String)> {
         files
             .iter()
```
</mutant>

<mutant id="M161" module="cli-orchestrator" verdict="raté">
fichier : `runique/runique_cli/src/migration/orchestrator/builder_order/treat/order/file_changes.rs` (ligne 55 dans les sources figées)
fonction : `FileChanges::table`
mutation : replace FileChanges::table -> Option<&str> with Some("xyzzy")
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/orchestrator/builder_order/treat/order/file_changes.rs -F 'replace FileChanges::table -> Option<&str> with Some\("xyzzy"\)'`

```diff
@@ -47,22 +47,17 @@
             Self::CreateTable { .. } | Self::AlterTable { .. } => Stage::Tables,
             Self::EnumValues { .. } => Stage::EnumValues,
             Self::DropTable { .. } => Stage::DropTables,
         }
     }
 
     /// The table the file is about; none for a file of an enum.
     pub(crate) fn table(&self) -> Option<&str> {
-        match self {
-            Self::CreateTable { table, .. } => Some(&table.table.table_name),
-            Self::AlterTable { table, .. } => Some(table),
-            Self::DropTable { table, .. } => Some(&table.table.table_name),
-            Self::CreateEnum(_) | Self::RenameEnum(_) | Self::EnumValues { .. } => None,
-        }
+        Some("xyzzy") /* ~ changed by cargo-mutants ~ */
     }
 
     /// For the tests of the order: the files `files`, each of its stage and
     /// beside its module, changing nothing.
     #[cfg(test)]
     pub(crate) fn listed(files: &[(Stage, &str)]) -> Vec<(Self, String)> {
         files
             .iter()
```
</mutant>

<mutant id="M162" module="cli-orchestrator" verdict="délai">
fichier : `runique/runique_cli/src/migration/orchestrator/builder_order/treat/order/timestamp.rs` (ligne 13 dans les sources figées)
fonction : `timestamp`
mutation : delete ! in timestamp
rejouer : `cargo mutants -p runique-cli -f runique/runique_cli/src/migration/orchestrator/builder_order/treat/order/timestamp.rs -F 'delete ! in timestamp'`

```diff
@@ -5,17 +5,17 @@
 /// second of an applied migration would give its file the same name, and a
 /// migration that was applied is never written again: the run takes the
 /// next second. `applied` are the migrations that are not waiting.
 pub(crate) fn timestamp(now: DateTime<Utc>, applied: &[String]) -> String {
     let mut second = now;
     loop {
         let stamp = second.format("%Y%m%d_%H%M%S").to_string();
         let taken = format!("m{stamp}_");
-        if !applied.iter().any(|module| module.starts_with(&taken)) {
+        if  /* ~ changed by cargo-mutants ~ */applied.iter().any(|module| module.starts_with(&taken)) {
             return stamp;
         }
         second += Duration::seconds(1);
     }
 }
 
 #[cfg(test)]
 mod tests {
```
</mutant>

<mutant id="M163" module="db" verdict="raté">
fichier : `runique/src/db/config.rs` (ligne 750 dans les sources figées)
fonction : `redact_url`
mutation : replace match guard msg.contains(url) with true in redact_url
rejouer : `cargo mutants -p runique -f runique/src/db/config.rs -F 'replace match guard msg\.contains\(url\) with true in redact_url'`

```diff
@@ -742,17 +742,17 @@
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

<mutant id="M164" module="db" verdict="raté">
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

<mutant id="M165" module="db" verdict="raté">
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

<mutant id="M166" module="db" verdict="raté">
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

<mutant id="M167" module="db" verdict="raté">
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

<mutant id="M168" module="db" verdict="raté">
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

<mutant id="M169" module="db" verdict="raté">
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

<mutant id="M170" module="db" verdict="raté">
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

<mutant id="M171" module="forms" verdict="raté">
fichier : `runique/src/forms/database_error.rs` (ligne 235 dans les sources figées)
fonction : `driver_error_tests::<impl DatabaseError for FakeDb>::message`
mutation : replace driver_error_tests::<impl DatabaseError for FakeDb>::message -> &str with ""
rejouer : `cargo mutants -p runique -f runique/src/forms/database_error.rs -F 'replace driver_error_tests::<impl DatabaseError for FakeDb>::message -> &str with ""'`

```diff
@@ -227,17 +227,17 @@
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

<mutant id="M172" module="forms" verdict="raté">
fichier : `runique/src/forms/database_error.rs` (ligne 277 dans les sources figées)
fonction : `driver_error_tests::hides`
mutation : replace driver_error_tests::hides with ()
rejouer : `cargo mutants -p runique -f runique/src/forms/database_error.rs -F 'replace driver_error_tests::hides with \(\)'`

```diff
@@ -269,18 +269,17 @@
                 kind,
                 message,
                 constraint,
             })),
         )))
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

<mutant id="M173" module="forms" verdict="raté">
fichier : `runique/src/forms/database_error.rs` (ligne 227 dans les sources figées)
fonction : `driver_error_tests::<impl std::fmt::Display for FakeDb>::fmt`
mutation : replace driver_error_tests::<impl std::fmt::Display for FakeDb>::fmt -> std::fmt::Result with Ok(Default::default())
rejouer : `cargo mutants -p runique -f runique/src/forms/database_error.rs -F 'replace driver_error_tests::<impl std::fmt::Display for FakeDb>::fmt -> std::fmt::Result with Ok\(Default::default\(\)\)'`

```diff
@@ -219,17 +219,17 @@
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

<mutant id="M174" module="forms" verdict="raté">
fichier : `runique/src/forms/database_error.rs` (ligne 235 dans les sources figées)
fonction : `driver_error_tests::<impl DatabaseError for FakeDb>::message`
mutation : replace driver_error_tests::<impl DatabaseError for FakeDb>::message -> &str with "xyzzy"
rejouer : `cargo mutants -p runique -f runique/src/forms/database_error.rs -F 'replace driver_error_tests::<impl DatabaseError for FakeDb>::message -> &str with "xyzzy"'`

```diff
@@ -227,17 +227,17 @@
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

<mutant id="M175" module="forms" verdict="raté">
fichier : `runique/src/forms/fields/binary.rs` (ligne 62 dans les sources figées)
fonction : `<impl FormField for BinaryField>::cap_max_size`
mutation : replace > with >= in <impl FormField for BinaryField>::cap_max_size
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/binary.rs -F 'replace > with >= in <impl FormField for BinaryField>::cap_max_size'`

```diff
@@ -54,17 +54,17 @@
 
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

<mutant id="M176" module="forms" verdict="raté">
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

<mutant id="M177" module="forms" verdict="raté">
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

<mutant id="M178" module="forms" verdict="raté">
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

<mutant id="M179" module="forms" verdict="raté">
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

<mutant id="M180" module="forms" verdict="raté">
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

<mutant id="M181" module="forms" verdict="raté">
fichier : `runique/src/forms/fields/media.rs` (ligne 109 dans les sources figées)
fonction : `Upload::cap_max_size`
mutation : replace > with >= in Upload::cap_max_size
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/media.rs -F 'replace > with >= in Upload::cap_max_size'`

```diff
@@ -101,17 +101,17 @@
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
 
     /// The value of the field `base`: the paths of its files, as text unless
     /// a column was given to it.
     pub(crate) fn value_of(base: &FieldConfig) -> Result<Option<Value>, String> {
         read_field(base, &base.value, ColumnType::String(StringLen::None))
```
</mutant>

<mutant id="M182" module="forms" verdict="raté">
fichier : `runique/src/forms/fields/media.rs` (ligne 147 dans les sources figées)
fonction : `Upload::submitted_is_staged`
mutation : delete ! in Upload::submitted_is_staged
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/media.rs -F 'delete ! in Upload::submitted_is_staged'`

```diff
@@ -139,17 +139,17 @@
         }
     }
 
     /// Whether `value`, submitted to the field `base`, names only files this
     /// request staged. A path the client sent as text is not an upload: it is
     /// logged under `log` and refused.
     pub(crate) fn submitted_is_staged(base: &FieldConfig, value: &str, log: &str) -> bool {
         let staged = parse_file_list(value).iter().all(|p| is_staged_upload(p));
-        if !staged {
+        if  /* ~ changed by cargo-mutants ~ */staged {
             tracing::warn!(field = %base.name, "{}", t(log));
         }
         staged
     }
 
     /// What the template of a field taking files reads about its upload.
     pub(crate) fn insert_context(&self, context: &mut tera::Context) {
         context.insert("allowed_extensions", &self.allowed_extensions);
```
</mutant>

<mutant id="M183" module="forms" verdict="raté">
fichier : `runique/src/forms/fields/media.rs` (ligne 451 dans les sources figées)
fonction : `Upload::rollback`
mutation : replace != with == in Upload::rollback
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/media.rs -F 'replace != with == in Upload::rollback'`

```diff
@@ -443,17 +443,17 @@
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

<mutant id="M184" module="forms" verdict="raté">
fichier : `runique/src/forms/fields/number.rs` (ligne 478 dans les sources figées)
fonction : `<impl FormField for NumericField>::validate`
mutation : replace < with <= in <impl FormField for NumericField>::validate
rejouer : `cargo mutants -p runique -f runique/src/forms/fields/number.rs -F 'replace < with <= in <impl FormField for NumericField>::validate'`

```diff
@@ -470,17 +470,17 @@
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

<mutant id="M185" module="forms" verdict="raté">
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 134 dans les sources figées)
fonction : `<impl Drop for StagingDir>::drop`
mutation : replace <impl Drop for StagingDir>::drop with ()
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace <impl Drop for StagingDir>::drop with \(\)'`

```diff
@@ -126,17 +126,17 @@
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

<mutant id="M186" module="forms" verdict="raté">
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 218 dans les sources figées)
fonction : `lock_exclusive`
mutation : replace lock_exclusive -> std::io::Result<()> with Ok(())
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace lock_exclusive -> std::io::Result<\(\)> with Ok\(\(\)\)'`

```diff
@@ -210,25 +210,17 @@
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

<mutant id="M187" module="forms" verdict="raté">
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 151 dans les sources figées)
fonction : `remove_staging_dir`
mutation : replace || with && in remove_staging_dir
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace \|\| with && in remove_staging_dir'`

```diff
@@ -143,17 +143,17 @@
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

<mutant id="M188" module="forms" verdict="raté">
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 222 dans les sources figées)
fonction : `lock_exclusive`
mutation : replace == with != in lock_exclusive
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace == with != in lock_exclusive'`

```diff
@@ -214,17 +214,17 @@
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

<mutant id="M189" module="forms" verdict="raté">
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 180 dans les sources figées)
fonction : `open_staging_lock`
mutation : replace match guard error.kind() == std::io::ErrorKind::AlreadyExists with true in open_staging_lock
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace match guard error\.kind\(\) == std::io::ErrorKind::AlreadyExists with true in open_staging_lock'`

```diff
@@ -172,17 +172,17 @@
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

<mutant id="M190" module="forms" verdict="raté">
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 237 dans les sources figées)
fonction : `try_lock_exclusive`
mutation : replace try_lock_exclusive -> bool with true
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace try_lock_exclusive -> bool with true'`

```diff
@@ -229,19 +229,17 @@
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

<mutant id="M191" module="forms" verdict="raté">
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 237 dans les sources figées)
fonction : `try_lock_exclusive`
mutation : replace try_lock_exclusive -> bool with false
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace try_lock_exclusive -> bool with false'`

```diff
@@ -229,19 +229,17 @@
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

<mutant id="M192" module="forms" verdict="raté">
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 239 dans les sources figées)
fonction : `try_lock_exclusive`
mutation : replace == with != in try_lock_exclusive
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace == with != in try_lock_exclusive'`

```diff
@@ -231,17 +231,17 @@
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

<mutant id="M193" module="forms" verdict="raté">
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 239 dans les sources figées)
fonction : `try_lock_exclusive`
mutation : replace | with & in try_lock_exclusive
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace \| with & in try_lock_exclusive'`

```diff
@@ -231,17 +231,17 @@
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

<mutant id="M194" module="forms" verdict="raté">
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 239 dans les sources figées)
fonction : `try_lock_exclusive`
mutation : replace | with ^ in try_lock_exclusive
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace \| with \^ in try_lock_exclusive'`

```diff
@@ -231,17 +231,17 @@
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

<mutant id="M195" module="forms" verdict="raté">
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 244 dans les sources figées)
fonction : `try_lock_exclusive`
mutation : replace | with ^ in try_lock_exclusive
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace \| with \^ in try_lock_exclusive'`

```diff
@@ -236,17 +236,17 @@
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

<mutant id="M196" module="forms" verdict="raté">
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 607 dans les sources figées)
fonction : `has_recent_staged_file`
mutation : replace < with <= in has_recent_staged_file
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace < with <= in has_recent_staged_file'`

```diff
@@ -599,17 +599,17 @@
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

<mutant id="M197" module="forms" verdict="raté">
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 555 dans les sources figées)
fonction : `sweep_stale_staging`
mutation : replace || with && in sweep_stale_staging
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace \|\| with && in sweep_stale_staging'`

```diff
@@ -547,17 +547,17 @@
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

<mutant id="M198" module="forms" verdict="raté">
fichier : `runique/src/forms/traits/form_field.rs` (ligne 165 dans les sources figées)
fonction : `FormField::bounds`
mutation : replace FormField::bounds -> FieldBounds with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/forms/traits/form_field.rs -F 'replace FormField::bounds -> FieldBounds with Default::default\(\)'`

```diff
@@ -157,17 +157,17 @@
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

<mutant id="M199" module="forms" verdict="délai">
fichier : `runique/src/forms/prisme/multipart.rs` (ligne 244 dans les sources figées)
fonction : `try_lock_exclusive`
mutation : replace | with & in try_lock_exclusive
rejouer : `cargo mutants -p runique -f runique/src/forms/prisme/multipart.rs -F 'replace \| with & in try_lock_exclusive'`

```diff
@@ -236,17 +236,17 @@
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

<mutant id="M200" module="forms" verdict="délai">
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

<mutant id="M201" module="http" verdict="raté">
fichier : `runique/src/http/request.rs` (ligne 86 dans les sources figées)
fonction : `<impl Drop for Request>::drop`
mutation : replace <impl Drop for Request>::drop with ()
rejouer : `cargo mutants -p runique -f runique/src/http/request.rs -F 'replace <impl Drop for Request>::drop with \(\)'`

```diff
@@ -78,17 +78,17 @@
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

<mutant id="M202" module="http" verdict="raté">
fichier : `runique/src/http/request.rs` (ligne 705 dans les sources figées)
fonction : `load_user_rights_tests::request`
mutation : delete field id from struct user::ActiveModel expression in load_user_rights_tests::request
rejouer : `cargo mutants -p runique -f runique/src/http/request.rs -F 'delete field id from struct user::ActiveModel expression in load_user_rights_tests::request'`

```diff
@@ -697,17 +697,17 @@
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

<mutant id="M203" module="middleware" verdict="raté">
fichier : `runique/src/middleware/config/mod.rs` (ligne 96 dans les sources figées)
fonction : `MiddlewareConfig::custom`
mutation : replace MiddlewareConfig::custom -> Self with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/middleware/config/mod.rs -F 'replace MiddlewareConfig::custom -> Self with Default::default\(\)'`

```diff
@@ -88,17 +88,17 @@
             enable_debug_errors: true,
             enable_cache: false,
             exclusive_login: false,
         }
     }
 
     /// The production settings, to adjust one by one with the methods below.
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

<mutant id="M204" module="middleware" verdict="raté">
fichier : `runique/src/middleware/config/mod.rs` (ligne 75 dans les sources figées)
fonction : `MiddlewareConfig::production`
mutation : replace MiddlewareConfig::production -> Self with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/middleware/config/mod.rs -F 'replace MiddlewareConfig::production -> Self with Default::default\(\)'`

```diff
@@ -67,22 +67,17 @@
             enable_cache: !dev_from(std::env::var("RUNIQUE_ENV").ok().as_deref()),
             exclusive_login: false,
         }
     }
 
     /// Production: `Host` checked against the allowed hosts, error pages
     /// mounted, HTTP cache on, exclusive login off. The same as [`Default`].
     pub fn production() -> Self {
-        Self {
-            enable_host_validation: true,
-            enable_debug_errors: true,
-            enable_cache: true,
-            exclusive_login: false,
-        }
+        Default::default() /* ~ changed by cargo-mutants ~ */
     }
 
     /// Development: no `Host` check, error pages mounted, HTTP cache off (the
     /// pages are never served stale), exclusive login off.
     pub fn development() -> Self {
         Self {
             enable_host_validation: false,
             enable_debug_errors: true,
```
</mutant>

<mutant id="M205" module="middleware" verdict="raté">
fichier : `runique/src/middleware/security/rate_limit.rs` (ligne 99 dans les sources figées)
fonction : `RateLimiter::spawn_cleanup`
mutation : replace < with <= in RateLimiter::spawn_cleanup
rejouer : `cargo mutants -p runique -f runique/src/middleware/security/rate_limit.rs -F 'replace < with <= in RateLimiter::spawn_cleanup'`

```diff
@@ -91,17 +91,17 @@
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

<mutant id="M206" module="middleware" verdict="délai">
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 290 dans les sources figées)
fonction : `CleaningMemoryStore::invalidate_user_sessions`
mutation : replace > with >= in CleaningMemoryStore::invalidate_user_sessions
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace > with >= in CleaningMemoryStore::invalidate_user_sessions'`

```diff
@@ -282,17 +282,17 @@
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

<mutant id="M207" module="middleware" verdict="raté">
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 345 dans les sources figées)
fonction : `<impl SessionStore for CleaningMemoryStore>::create`
mutation : replace < with <= in <impl SessionStore for CleaningMemoryStore>::create
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace < with <= in <impl SessionStore for CleaningMemoryStore>::create'`

```diff
@@ -337,17 +337,17 @@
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

<mutant id="M208" module="middleware" verdict="raté">
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 661 dans les sources figées)
fonction : `<impl ExpiredDeletion for CleaningMemoryStore>::delete_expired`
mutation : replace > with >= in <impl ExpiredDeletion for CleaningMemoryStore>::delete_expired
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace > with >= in <impl ExpiredDeletion for CleaningMemoryStore>::delete_expired'`

```diff
@@ -653,17 +653,17 @@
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
 
 // ═══════════════════════════════════════════════════════════════
 // Tests — read from the logs and from the private state
```
</mutant>

<mutant id="M209" module="middleware" verdict="raté">
fichier : `runique/src/middleware/session/cleaning_store.rs` (ligne 525 dans les sources figées)
fonction : `<impl SessionStore for CleaningMemoryStore>::load`
mutation : replace > with >= in <impl SessionStore for CleaningMemoryStore>::load
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/cleaning_store.rs -F 'replace > with >= in <impl SessionStore for CleaningMemoryStore>::load'`

```diff
@@ -517,17 +517,17 @@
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

<mutant id="M210" module="middleware" verdict="raté">
fichier : `runique/src/middleware/session/session_db.rs` (ligne 154 dans les sources figées)
fonction : `RuniqueSessionStore::create`
mutation : delete field session_data from struct ActiveModel expression in RuniqueSessionStore::create
rejouer : `cargo mutants -p runique -f runique/src/middleware/session/session_db.rs -F 'delete field session_data from struct ActiveModel expression in RuniqueSessionStore::create'`

```diff
@@ -146,17 +146,17 @@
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

<mutant id="M211" module="pk-big" verdict="raté">
fichier : `runique/src/auth/user.rs` (ligne 90 dans les sources figées)
fonction : `<impl ActiveModelBehavior for ActiveModel>::before_save`
mutation : replace && with || in <impl ActiveModelBehavior for ActiveModel>::before_save
rejouer : `cargo mutants -p runique -f runique/src/auth/user.rs -F 'replace && with \|\| in <impl ActiveModelBehavior for ActiveModel>::before_save'`

```diff
@@ -82,17 +82,17 @@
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

<mutant id="M212" module="pk-big" verdict="raté">
fichier : `runique/src/auth/user.rs` (ligne 326 dans les sources figées)
fonction : `rehash_if_outdated`
mutation : replace match guard result.rows_affected == 1 with true in rehash_if_outdated
rejouer : `cargo mutants -p runique -f runique/src/auth/user.rs -F 'replace match guard result\.rows_affected == 1 with true in rehash_if_outdated'`

```diff
@@ -318,17 +318,17 @@
     let replaced = Entity::update_many()
         .col_expr(Column::Password, Expr::value(rehashed.clone()))
         .col_expr(Column::UpdatedAt, Expr::value(Utc::now().naive_utc()))
         .filter(Column::Id.eq(user.id))
         .filter(Column::Password.eq(user.password.as_str()))
         .exec(db)
         .await;
     match replaced {
-        Ok(result) if result.rows_affected == 1 => user.password = rehashed,
+        Ok(result) if true /* ~ changed by cargo-mutants ~ */ => user.password = rehashed,
         Ok(_) => {}
         Err(e) => {
             tracing::error!(user_id = %user.id, error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::auth::log::SAVING_REHASHED_PASSWORD_FAILED))
         }
     }
     user
 }
 
```
</mutant>

<mutant id="M213" module="pk-big" verdict="raté">
fichier : `runique/src/auth/user.rs` (ligne 427 dans les sources figées)
fonction : `rehash_race_tests::long_ago`
mutation : replace rehash_race_tests::long_ago -> NaiveDateTime with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/auth/user.rs -F 'replace rehash_race_tests::long_ago -> NaiveDateTime with Default::default\(\)'`

```diff
@@ -419,20 +419,17 @@
 
     use super::*;
     use crate::{auth::gate::test_support::fixtures::pk, security::password::hash};
 
     const OLD: &str = "old-password";
     const NEW: &str = "new-password";
 
     fn long_ago() -> NaiveDateTime {
-        chrono::NaiveDate::from_ymd_opt(2000, 1, 1)
-            .unwrap()
-            .and_hms_opt(0, 0, 0)
-            .unwrap()
+        Default::default() /* ~ changed by cargo-mutants ~ */
     }
 
     /// An account whose hash is a bcrypt one: outdated under the default
     /// configuration (`Auto` with Argon2), so a sign-in rewrites it.
     async fn account_under_bcrypt() -> ADb {
         let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
         let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
         conn.execute(&schema.create_table_from_entity(Entity))
```
</mutant>

<mutant id="M214" module="pk-big" verdict="raté">
fichier : `runique/src/auth/user.rs` (ligne 442 dans les sources figées)
fonction : `rehash_race_tests::account_under_bcrypt`
mutation : delete field id from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt
rejouer : `cargo mutants -p runique -f runique/src/auth/user.rs -F 'delete field id from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt'`

```diff
@@ -434,17 +434,17 @@
     /// configuration (`Auto` with Argon2), so a sign-in rewrites it.
     async fn account_under_bcrypt() -> ADb {
         let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
         let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
         conn.execute(&schema.create_table_from_entity(Entity))
             .await
             .unwrap();
         ActiveModel {
-            id: Set(pk(1)),
+             /* ~ changed by cargo-mutants ~ */
             username: Set("alice".into()),
             email: Set("alice@example.com".into()),
             password: Set(bcrypt::hash(OLD, 4).unwrap()),
             is_active: Set(true),
             is_dirigeant: Set(false),
             is_admin: Set(false),
             is_superuser: Set(false),
             activated_at: Set(Some(Utc::now().naive_utc())),
```
</mutant>

<mutant id="M215" module="pk-big" verdict="raté">
fichier : `runique/src/auth/user.rs` (ligne 450 dans les sources figées)
fonction : `rehash_race_tests::account_under_bcrypt`
mutation : delete field activated_at from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt
rejouer : `cargo mutants -p runique -f runique/src/auth/user.rs -F 'delete field activated_at from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt'`

```diff
@@ -442,17 +442,17 @@
             id: Set(pk(1)),
             username: Set("alice".into()),
             email: Set("alice@example.com".into()),
             password: Set(bcrypt::hash(OLD, 4).unwrap()),
             is_active: Set(true),
             is_dirigeant: Set(false),
             is_admin: Set(false),
             is_superuser: Set(false),
-            activated_at: Set(Some(Utc::now().naive_utc())),
+             /* ~ changed by cargo-mutants ~ */
             updated_at: Set(Some(long_ago())),
             ..Default::default()
         }
         .insert(&conn)
         .await
         .unwrap();
         ADb::from_connection(conn)
     }
```
</mutant>

<mutant id="M216" module="pk-big" verdict="raté">
fichier : `runique/src/auth/user.rs` (ligne 451 dans les sources figées)
fonction : `rehash_race_tests::account_under_bcrypt`
mutation : delete field updated_at from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt
rejouer : `cargo mutants -p runique -f runique/src/auth/user.rs -F 'delete field updated_at from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt'`

```diff
@@ -443,17 +443,17 @@
             username: Set("alice".into()),
             email: Set("alice@example.com".into()),
             password: Set(bcrypt::hash(OLD, 4).unwrap()),
             is_active: Set(true),
             is_dirigeant: Set(false),
             is_admin: Set(false),
             is_superuser: Set(false),
             activated_at: Set(Some(Utc::now().naive_utc())),
-            updated_at: Set(Some(long_ago())),
+             /* ~ changed by cargo-mutants ~ */
             ..Default::default()
         }
         .insert(&conn)
         .await
         .unwrap();
         ADb::from_connection(conn)
     }
 
```
</mutant>

<mutant id="M217" module="pk-big" verdict="raté">
fichier : `runique/src/auth/gate/save.rs` (ligne 752 dans les sources figées)
fonction : `tests::register`
mutation : replace == with != in tests::register
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace == with != in tests::register'`

```diff
@@ -744,17 +744,17 @@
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

<mutant id="M218" module="pk-big" verdict="raté">
fichier : `runique/src/auth/gate/save.rs` (ligne 693 dans les sources figées)
fonction : `tests::setup`
mutation : delete field id from struct ticket::ActiveModel expression in tests::setup
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'delete field id from struct ticket::ActiveModel expression in tests::setup'`

```diff
@@ -685,17 +685,17 @@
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

<mutant id="M219" module="pk-big" verdict="raté">
fichier : `runique/src/auth/gate/save.rs` (ligne 819 dans les sources figées)
fonction : `tests::assert_refused`
mutation : replace tests::assert_refused with ()
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::assert_refused with \(\)'`

```diff
@@ -811,20 +811,17 @@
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

<mutant id="M220" module="pk-big" verdict="raté">
fichier : `runique/src/auth/gate/save.rs` (ligne 1420 dans les sources figées)
fonction : `tests::setup_vaults`
mutation : delete field id from struct vault::ActiveModel expression in tests::setup_vaults
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'delete field id from struct vault::ActiveModel expression in tests::setup_vaults'`

```diff
@@ -1412,17 +1412,17 @@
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

<mutant id="M221" module="pk-big" verdict="raté">
fichier : `runique/src/auth/gate/save.rs` (ligne 826 dans les sources figées)
fonction : `tests::assert_fields_refused`
mutation : replace tests::assert_fields_refused with ()
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::assert_fields_refused with \(\)'`

```diff
@@ -818,20 +818,17 @@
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

<mutant id="M222" module="pk-big" verdict="raté">
fichier : `runique/src/auth/gate/save.rs` (ligne 1479 dans les sources figées)
fonction : `tests::assert_trace`
mutation : replace tests::assert_trace with ()
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::assert_trace with \(\)'`

```diff
@@ -1471,23 +1471,17 @@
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

<mutant id="M223" module="pk-big" verdict="raté">
fichier : `runique/src/auth/gate/save.rs` (ligne 1970 dans les sources figées)
fonction : `tests::account_exists`
mutation : replace tests::account_exists -> bool with false
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::account_exists -> bool with false'`

```diff
@@ -1962,21 +1962,17 @@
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

<mutant id="M224" module="pk-uuid" verdict="raté">
fichier : `runique/src/auth/user.rs` (ligne 326 dans les sources figées)
fonction : `rehash_if_outdated`
mutation : replace match guard result.rows_affected == 1 with true in rehash_if_outdated
rejouer : `cargo mutants -p runique -f runique/src/auth/user.rs -F 'replace match guard result\.rows_affected == 1 with true in rehash_if_outdated'`

```diff
@@ -318,17 +318,17 @@
     let replaced = Entity::update_many()
         .col_expr(Column::Password, Expr::value(rehashed.clone()))
         .col_expr(Column::UpdatedAt, Expr::value(Utc::now().naive_utc()))
         .filter(Column::Id.eq(user.id))
         .filter(Column::Password.eq(user.password.as_str()))
         .exec(db)
         .await;
     match replaced {
-        Ok(result) if result.rows_affected == 1 => user.password = rehashed,
+        Ok(result) if true /* ~ changed by cargo-mutants ~ */ => user.password = rehashed,
         Ok(_) => {}
         Err(e) => {
             tracing::error!(user_id = %user.id, error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::auth::log::SAVING_REHASHED_PASSWORD_FAILED))
         }
     }
     user
 }
 
```
</mutant>

<mutant id="M225" module="pk-uuid" verdict="raté">
fichier : `runique/src/auth/user.rs` (ligne 427 dans les sources figées)
fonction : `rehash_race_tests::long_ago`
mutation : replace rehash_race_tests::long_ago -> NaiveDateTime with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/auth/user.rs -F 'replace rehash_race_tests::long_ago -> NaiveDateTime with Default::default\(\)'`

```diff
@@ -419,20 +419,17 @@
 
     use super::*;
     use crate::{auth::gate::test_support::fixtures::pk, security::password::hash};
 
     const OLD: &str = "old-password";
     const NEW: &str = "new-password";
 
     fn long_ago() -> NaiveDateTime {
-        chrono::NaiveDate::from_ymd_opt(2000, 1, 1)
-            .unwrap()
-            .and_hms_opt(0, 0, 0)
-            .unwrap()
+        Default::default() /* ~ changed by cargo-mutants ~ */
     }
 
     /// An account whose hash is a bcrypt one: outdated under the default
     /// configuration (`Auto` with Argon2), so a sign-in rewrites it.
     async fn account_under_bcrypt() -> ADb {
         let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
         let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
         conn.execute(&schema.create_table_from_entity(Entity))
```
</mutant>

<mutant id="M226" module="pk-uuid" verdict="raté">
fichier : `runique/src/auth/user.rs` (ligne 450 dans les sources figées)
fonction : `rehash_race_tests::account_under_bcrypt`
mutation : delete field activated_at from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt
rejouer : `cargo mutants -p runique -f runique/src/auth/user.rs -F 'delete field activated_at from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt'`

```diff
@@ -442,17 +442,17 @@
             id: Set(pk(1)),
             username: Set("alice".into()),
             email: Set("alice@example.com".into()),
             password: Set(bcrypt::hash(OLD, 4).unwrap()),
             is_active: Set(true),
             is_dirigeant: Set(false),
             is_admin: Set(false),
             is_superuser: Set(false),
-            activated_at: Set(Some(Utc::now().naive_utc())),
+             /* ~ changed by cargo-mutants ~ */
             updated_at: Set(Some(long_ago())),
             ..Default::default()
         }
         .insert(&conn)
         .await
         .unwrap();
         ADb::from_connection(conn)
     }
```
</mutant>

<mutant id="M227" module="pk-uuid" verdict="raté">
fichier : `runique/src/auth/user.rs` (ligne 451 dans les sources figées)
fonction : `rehash_race_tests::account_under_bcrypt`
mutation : delete field updated_at from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt
rejouer : `cargo mutants -p runique -f runique/src/auth/user.rs -F 'delete field updated_at from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt'`

```diff
@@ -443,17 +443,17 @@
             username: Set("alice".into()),
             email: Set("alice@example.com".into()),
             password: Set(bcrypt::hash(OLD, 4).unwrap()),
             is_active: Set(true),
             is_dirigeant: Set(false),
             is_admin: Set(false),
             is_superuser: Set(false),
             activated_at: Set(Some(Utc::now().naive_utc())),
-            updated_at: Set(Some(long_ago())),
+             /* ~ changed by cargo-mutants ~ */
             ..Default::default()
         }
         .insert(&conn)
         .await
         .unwrap();
         ADb::from_connection(conn)
     }
 
```
</mutant>

<mutant id="M228" module="pk-uuid" verdict="raté">
fichier : `runique/src/auth/gate/save.rs` (ligne 693 dans les sources figées)
fonction : `tests::setup`
mutation : delete field id from struct ticket::ActiveModel expression in tests::setup
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'delete field id from struct ticket::ActiveModel expression in tests::setup'`

```diff
@@ -685,17 +685,17 @@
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

<mutant id="M229" module="pk-uuid" verdict="raté">
fichier : `runique/src/auth/gate/save.rs` (ligne 752 dans les sources figées)
fonction : `tests::register`
mutation : replace == with != in tests::register
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace == with != in tests::register'`

```diff
@@ -744,17 +744,17 @@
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

<mutant id="M230" module="pk-uuid" verdict="raté">
fichier : `runique/src/auth/gate/save.rs` (ligne 826 dans les sources figées)
fonction : `tests::assert_fields_refused`
mutation : replace tests::assert_fields_refused with ()
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::assert_fields_refused with \(\)'`

```diff
@@ -818,20 +818,17 @@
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

<mutant id="M231" module="pk-uuid" verdict="raté">
fichier : `runique/src/auth/gate/save.rs` (ligne 819 dans les sources figées)
fonction : `tests::assert_refused`
mutation : replace tests::assert_refused with ()
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::assert_refused with \(\)'`

```diff
@@ -811,20 +811,17 @@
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

<mutant id="M232" module="pk-uuid" verdict="raté">
fichier : `runique/src/auth/gate/save.rs` (ligne 1420 dans les sources figées)
fonction : `tests::setup_vaults`
mutation : delete field id from struct vault::ActiveModel expression in tests::setup_vaults
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'delete field id from struct vault::ActiveModel expression in tests::setup_vaults'`

```diff
@@ -1412,17 +1412,17 @@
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

<mutant id="M233" module="pk-uuid" verdict="raté">
fichier : `runique/src/auth/gate/save.rs` (ligne 1479 dans les sources figées)
fonction : `tests::assert_trace`
mutation : replace tests::assert_trace with ()
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::assert_trace with \(\)'`

```diff
@@ -1471,23 +1471,17 @@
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

<mutant id="M234" module="pk-uuid" verdict="raté">
fichier : `runique/src/auth/gate/save.rs` (ligne 1970 dans les sources figées)
fonction : `tests::account_exists`
mutation : replace tests::account_exists -> bool with false
rejouer : `cargo mutants -p runique -f runique/src/auth/gate/save.rs -F 'replace tests::account_exists -> bool with false'`

```diff
@@ -1962,21 +1962,17 @@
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

<mutant id="M235" module="security" verdict="raté">
fichier : `runique/src/security/password.rs` (ligne 338 dans les sources figées)
fonction : `<impl PasswordHasher for Manual>::verify`
mutation : replace match guard base.detect_algorithm(hash).is_none() with false in <impl PasswordHasher for Manual>::verify
rejouer : `cargo mutants -p runique -f runique/src/security/password.rs -F 'replace match guard base\.detect_algorithm\(hash\)\.is_none\(\) with false in <impl PasswordHasher for Manual>::verify'`

```diff
@@ -330,17 +330,17 @@
             Manual::Custom(hasher)
                 if !hasher.is_hash(hash) && base.detect_algorithm(hash).is_some() =>
             {
                 base.verify(password, hash)
             }
             Manual::Custom(hasher) => hasher.verify(password, hash),
             // An unreadable stored value takes as long to refuse as an
             // unknown name: both are checked against the same dummy.
-            _ if base.detect_algorithm(hash).is_none() => {
+            _ if false /* ~ changed by cargo-mutants ~ */ => {
                 let _ = base.verify(password, sign_in_dummy_hash());
                 false
             }
             _ => base.verify(password, hash),
         }
     }
     fn is_hash(&self, value: &str) -> bool {
         match self {
```
</mutant>

<mutant id="M236" module="security" verdict="raté">
fichier : `runique/src/security/password.rs` (ligne 441 dans les sources figées)
fonction : `PasswordHandler::is_hash`
mutation : replace PasswordHandler::is_hash -> bool with true
rejouer : `cargo mutants -p runique -f runique/src/security/password.rs -F 'replace PasswordHandler::is_hash -> bool with true'`

```diff
@@ -433,17 +433,17 @@
     /// refuse as a real account.
     fn dummy_hash(&self) -> Result<String, String> {
         self.transform("__runique_dummy__")
     }
     /// Whether `value` is one of this handler's stored values: a value the
     /// code set that answers `true` is stored as is. By default, the built-in
     /// hash prefixes.
     fn is_hash(&self, value: &str) -> bool {
-        is_builtin_hash(value)
+        true /* ~ changed by cargo-mutants ~ */
     }
 }
 
 dyn_clone::clone_trait_object!(PasswordHandler);
 
 impl Debug for dyn PasswordHandler {
     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
         f.debug_struct("PasswordHandler")
```
</mutant>

<mutant id="M237" module="security" verdict="raté">
fichier : `runique/src/security/password.rs` (ligne 441 dans les sources figées)
fonction : `PasswordHandler::is_hash`
mutation : replace PasswordHandler::is_hash -> bool with false
rejouer : `cargo mutants -p runique -f runique/src/security/password.rs -F 'replace PasswordHandler::is_hash -> bool with false'`

```diff
@@ -433,17 +433,17 @@
     /// refuse as a real account.
     fn dummy_hash(&self) -> Result<String, String> {
         self.transform("__runique_dummy__")
     }
     /// Whether `value` is one of this handler's stored values: a value the
     /// code set that answers `true` is stored as is. By default, the built-in
     /// hash prefixes.
     fn is_hash(&self, value: &str) -> bool {
-        is_builtin_hash(value)
+        false /* ~ changed by cargo-mutants ~ */
     }
 }
 
 dyn_clone::clone_trait_object!(PasswordHandler);
 
 impl Debug for dyn PasswordHandler {
     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
         f.debug_struct("PasswordHandler")
```
</mutant>

<mutant id="M238" module="security" verdict="raté">
fichier : `runique/src/security/password.rs` (ligne 467 dans les sources figées)
fonction : `PasswordConfig::auto`
mutation : replace PasswordConfig::auto -> Self with Default::default()
rejouer : `cargo mutants -p runique -f runique/src/security/password.rs -F 'replace PasswordConfig::auto -> Self with Default::default\(\)'`

```diff
@@ -459,17 +459,17 @@
             pre_hash_hook: None,
         }
     }
 }
 
 impl PasswordConfig {
     /// `Auto` mode with the default algorithm (Argon2).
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

<mutant id="M239" module="templates" verdict="raté">
fichier : `runique/src/templates/url.rs` (ligne 59 dans les sources figées)
fonction : `link_function`
mutation : delete match arm Value::Number(n) in link_function
rejouer : `cargo mutants -p runique -f runique/src/templates/url.rs -F 'delete match arm Value::Number\(n\) in link_function'`

```diff
@@ -51,17 +51,17 @@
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

