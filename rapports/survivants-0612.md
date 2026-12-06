# Mutants survivants (ratés et délais) au 06/12 ~15:50

Code : 532bc490 + changements non commités du fixe (sources-locales.patch, branche test-mutant).
Passe Windows : le code `#[cfg(unix)]` n est pas compilé (faux ratés possibles).
pk-uuid encore en cours (9 mutants restants).
Total : 239


## cli-data : 12 ratés, 0 délais

- runique/runique_cli/src/migration/data/column/update/redefined.rs:9:9: replace || with && in redefined
- runique/runique_cli/src/migration/data/enum_column/update/write.rs:73:21: replace && with || in write
- runique/runique_cli/src/migration/data/enum_type/create/execute.rs:15:5: replace execute -> Result<(), DbErr> with Ok(())
- runique/runique_cli/src/migration/data/enum_type/create/postgres.rs:16:5: replace create_if_missing -> Result<(), DbErr> with Ok(())
- runique/runique_cli/src/migration/data/enum_type/delete/execute.rs:11:5: replace execute -> Result<(), DbErr> with Ok(())
- runique/runique_cli/src/migration/data/enum_type/delete/postgres.rs:11:5: replace drop_if_unused -> Result<(), DbErr> with Ok(())
- runique/runique_cli/src/migration/data/enum_type/rename/execute.rs:11:5: replace execute -> Result<(), DbErr> with Ok(())
- runique/runique_cli/src/migration/data/enum_type/rename/postgres.rs:14:5: replace rename_in_place -> Result<(), DbErr> with Ok(())
- runique/runique_cli/src/migration/data/enum_value/create/execute.rs:11:5: replace execute -> Result<(), DbErr> with Ok(())
- runique/runique_cli/src/migration/data/enum_value/create/postgres.rs:13:5: replace add_to_type -> Result<(), DbErr> with Ok(())
- runique/runique_cli/src/migration/data/enum_value/rename/postgres.rs:16:5: replace rename_in_type -> Result<(), DbErr> with Ok(())
- runique/runique_cli/src/migration/data/key/rename/execute.rs:22:5: replace execute -> Result<(), DbErr> with Ok(())

## cli-orchestrator : 14 ratés, 3 délais

- runique/runique_cli/src/migration/orchestrator/builder_order/treat/mod.rs:67:9: replace TreatOrder::run_tables -> Vec<&str> with vec![""]
- runique/runique_cli/src/migration/orchestrator/builder_order/treat/mod.rs:67:9: replace TreatOrder::run_tables -> Vec<&str> with vec!["xyzzy"]
- runique/runique_cli/src/migration/orchestrator/builder_order/treat/mod.rs:67:9: replace TreatOrder::run_tables -> Vec<&str> with vec![]
- runique/runique_cli/src/migration/orchestrator/builder_order/treat/order/file_changes.rs:55:9: replace FileChanges::table -> Option<&str> with None
- runique/runique_cli/src/migration/orchestrator/builder_order/treat/order/file_changes.rs:55:9: replace FileChanges::table -> Option<&str> with Some("")
- runique/runique_cli/src/migration/orchestrator/builder_order/treat/order/file_changes.rs:55:9: replace FileChanges::table -> Option<&str> with Some("xyzzy")
- runique/runique_cli/src/migration/orchestrator/builder_order/validate/destructive/mod.rs:60:12: delete ! in SortDestructive::of
- runique/runique_cli/src/migration/orchestrator/builder_order/validate/destructive/mod.rs:80:45: replace == with != in SortDestructive::ask_per_table
- runique/runique_cli/src/migration/orchestrator/collect_data/answers/mod.rs:43:9: delete field unmigrated_types from struct Diff expression in answers_of
- runique/runique_cli/src/migration/orchestrator/collect_data/from_master/mod.rs:12:9: replace BuilderOrchestrator<'a>::entities_path -> &'a str with ""
- runique/runique_cli/src/migration/orchestrator/collect_data/from_master/mod.rs:12:9: replace BuilderOrchestrator<'a>::entities_path -> &'a str with "xyzzy"
- runique/runique_cli/src/migration/orchestrator/collect_data/route/mod.rs:22:9: replace CollectRoute::changed -> bool with true
- runique/runique_cli/src/migration/orchestrator/treat/build/seaorm_alter_file_path.rs:6:5: replace seaorm_alter_file_path -> String with "xyzzy".into()
- runique/runique_cli/src/migration/orchestrator/treat/build/seaorm_alter_file_path.rs:6:5: replace seaorm_alter_file_path -> String with String::new()
- (délai) runique/runique_cli/src/migration/orchestrator/builder_order/treat/order/timestamp.rs:13:12: delete ! in timestamp
- (délai) runique/runique_cli/src/migration/orchestrator/builder_order/validate/destructive/mod.rs:132:5: replace next_table -> Option<String> with Some("xyzzy".into())
- (délai) runique/runique_cli/src/migration/orchestrator/builder_order/validate/destructive/mod.rs:132:5: replace next_table -> Option<String> with Some(String::new())

## cli-migration : 17 ratés, 0 délais

- runique/runique_cli/src/migration/runtime/engine/postgres.rs:11:5: replace finds -> Result<bool, DbErr> with Ok(false)
- runique/runique_cli/src/migration/runtime/engine/postgres.rs:11:5: replace finds -> Result<bool, DbErr> with Ok(true)
- runique/runique_cli/src/migration/up/apply/applied_renames.rs:168:44: replace match guard group.delimiter() == Delimiter::Bracket with true in collect_values
- runique/runique_cli/src/migration/up/apply/prepare/batch.rs:211:64: replace == with != in prepare
- runique/runique_cli/src/migration/up/apply/prepare/drop_unused_enum_snapshots.rs:47:58: replace == with != in drop_unused_enum_snapshots
- runique/runique_cli/src/migration/up/collect_data/status/mod.rs:20:9: replace CollectStatus::not_finished -> Vec<String> with vec!["xyzzy".into()]
- runique/runique_cli/src/migration/up/collect_data/status/mod.rs:20:9: replace CollectStatus::not_finished -> Vec<String> with vec![String::new()]
- runique/runique_cli/src/migration/up/collect_data/status/mod.rs:20:9: replace CollectStatus::not_finished -> Vec<String> with vec![]
- runique/runique_cli/src/migration/up/collect_data/status/mod.rs:22:40: replace == with != in CollectStatus::not_finished
- runique/runique_cli/src/migration/utils/lib_file/extract_box_entries.rs:11:27: replace + with * in extract_box_entries
- runique/runique_cli/src/migration/utils/lib_file/extract_box_entries.rs:11:27: replace + with - in extract_box_entries
- runique/runique_cli/src/migration/utils/migration_status/collect_data/applied.rs:60:9: replace tests::migrations_src -> String with String::new()
- runique/runique_cli/src/migration/utils/treat/destructive/treat/follows_pause.rs:22:21: replace && with || in follows_pause
- runique/runique_cli/src/migration/utils/treat/destructive/treat/follows_pause.rs:29:47: replace && with || in follows_pause
- runique/runique_cli/src/migration/utils/treat/destructive/validate/console.rs:24:43: replace && with || in Console::terminal
- runique/runique_cli/src/migration/utils/treat/destructive/validate/console.rs:35:5: replace ask_in_terminal -> bool with false
- runique/runique_cli/src/migration/utils/treat/destructive/validate/console.rs:35:5: replace ask_in_terminal -> bool with true

## cli-autres : 74 ratés, 0 délais

- runique/runique_cli/src/create_superuser.rs:100:9: replace <impl Prompter for Terminal>::text -> Option<String> with Some("xyzzy".into())
- runique/runique_cli/src/create_superuser.rs:100:9: replace <impl Prompter for Terminal>::text -> Option<String> with Some(String::new())
- runique/runique_cli/src/create_superuser.rs:107:9: replace <impl Prompter for Terminal>::password -> Option<String> with None
- runique/runique_cli/src/create_superuser.rs:107:9: replace <impl Prompter for Terminal>::password -> Option<String> with Some("xyzzy".into())
- runique/runique_cli/src/create_superuser.rs:107:9: replace <impl Prompter for Terminal>::password -> Option<String> with Some(String::new())
- runique/runique_cli/src/create_superuser.rs:133:9: delete match arm 2 in step_algorithm
- runique/runique_cli/src/create_superuser.rs:134:9: delete match arm 3 in step_algorithm
- runique/runique_cli/src/create_superuser.rs:308:9: delete match arm Some(2) in step_review
- runique/runique_cli/src/create_superuser.rs:327:5: replace hash_via_provider -> Result<String, String> with Ok("xyzzy".into())
- runique/runique_cli/src/create_superuser.rs:327:5: replace hash_via_provider -> Result<String, String> with Ok(String::new())
- runique/runique_cli/src/create_superuser.rs:334:8: delete ! in hash_via_provider
- runique/runique_cli/src/create_superuser.rs:340:8: delete ! in hash_via_provider
- runique/runique_cli/src/create_superuser.rs:397:8: delete ! in hash_via_provider
- runique/runique_cli/src/create_superuser.rs:91:9: replace <impl Prompter for Terminal>::select -> Option<usize> with Some(0)
- runique/runique_cli/src/create_superuser.rs:91:9: replace <impl Prompter for Terminal>::select -> Option<usize> with Some(1)
- runique/runique_cli/src/db/config.rs:660:51: replace match guard msg.contains(url) with true in redact_url
- runique/runique_cli/src/db/engine.rs:148:9: delete match arm DatabaseEngine::MySQL in verify_database_driver
- runique/runique_cli/src/db/engine.rs:150:9: delete match arm DatabaseEngine::SQLite in verify_database_driver
- runique/runique_cli/src/db/engine.rs:162:5: replace driver_not_enabled -> String with "xyzzy".into()
- runique/runique_cli/src/db/engine.rs:162:5: replace driver_not_enabled -> String with String::new()
- runique/runique_cli/src/db/engine.rs:181:5: replace compiled_engines -> String with "xyzzy".into()
- runique/runique_cli/src/db/engine.rs:181:5: replace compiled_engines -> String with String::new()
- runique/runique_cli/src/main.rs:85:5: replace main -> Result<()> with Ok(())
- runique/runique_cli/src/master/apply/display/mod.rs:54:9: replace Display::show with ()
- runique/runique_cli/src/master/apply/display/mod.rs:57:12: delete ! in Display::show
- runique/runique_cli/src/master/apply/display/mod.rs:66:12: delete ! in Display::show
- runique/runique_cli/src/master/apply/display/run_repaired.rs:7:5: replace run_repaired with ()
- runique/runique_cli/src/master/apply/display/warn_unmigrated_type_changes.rs:20:37: replace && with || in warn_unmigrated_type_changes
- runique/runique_cli/src/master/apply/display/warn_unmigrated_type_changes.rs:22:9: replace && with || in warn_unmigrated_type_changes
- runique/runique_cli/src/master/apply/display/warn_unmigrated_type_changes.rs:31:8: delete ! in warn_unmigrated_type_changes
- runique/runique_cli/src/master/apply/display/warn_unmigrated_type_changes.rs:6:5: replace warn_unmigrated_type_changes with ()
- runique/runique_cli/src/master/apply/transmit/mod.rs:43:9: replace Command::locked -> Option<Locked> with None
- runique/runique_cli/src/master/mod.rs:121:5: replace execute -> Result<()> with Ok(())
- runique/runique_cli/src/test_runner.rs:104:49: replace && with || in run_tests
- runique/runique_cli/src/test_runner.rs:130:8: delete ! in run_tests
- runique/runique_cli/src/test_runner.rs:246:5: replace check_test_exists -> Result<()> with Ok(())
- runique/runique_cli/src/test_runner.rs:259:8: delete ! in check_test_exists
- runique/runique_cli/src/test_runner.rs:266:38: replace == with != in check_test_exists
- runique/runique_cli/src/test_runner.rs:266:8: delete ! in check_test_exists
- runique/runique_cli/src/test_runner.rs:29:5: replace run_tests -> Result<()> with Ok(())
- runique/runique_cli/src/test_runner.rs:57:24: delete ! in run_tests
- runique/runique_cli/src/test_runner.rs:57:24: replace match guard !module_file_is_gated(&mod_src) with false in run_tests
- runique/runique_cli/src/test_runner.rs:57:24: replace match guard !module_file_is_gated(&mod_src) with true in run_tests
- runique/runique_cli/src/test_runner.rs:68:44: delete ! in run_tests
- runique/runique_cli/src/test_runner.rs:78:12: delete ! in run_tests
- runique/runique_cli/src/test_runner.rs:78:42: replace == with != in run_tests
- runique/runique_cli/src/test_runner.rs:87:12: delete ! in run_tests
- runique/runique_cli/src/test_runner.rs:87:45: replace == with != in run_tests
- runique/runique_cli/src/utils/lock.rs:112:20: delete ! in lock_project
- runique/runique_cli/src/utils/mod.rs:32:13: replace config::env::flag_from -> Option<bool> with None
- runique/runique_cli/src/utils/mod.rs:32:13: replace config::env::flag_from -> Option<bool> with Some(false)
- runique/runique_cli/src/utils/mod.rs:32:13: replace config::env::flag_from -> Option<bool> with Some(true)
- runique/runique_cli/src/utils/mod.rs:33:17: delete match arm "true" | "1" | "yes" | "on" in config::env::flag_from
- runique/runique_cli/src/utils/mod.rs:34:17: delete match arm "false" | "0" | "no" | "off" in config::env::flag_from
- runique/runique_cli/src/utils/password.rs:156:9: replace BaseHash::detect_algorithm -> Option<&'static str> with None
- runique/runique_cli/src/utils/password.rs:156:9: replace BaseHash::detect_algorithm -> Option<&'static str> with Some("")
- runique/runique_cli/src/utils/password.rs:156:9: replace BaseHash::detect_algorithm -> Option<&'static str> with Some("xyzzy")
- runique/runique_cli/src/utils/password.rs:216:9: replace BaseHash::hash_scrypt -> Result<String, String> with Ok("xyzzy".into())
- runique/runique_cli/src/utils/password.rs:216:9: replace BaseHash::hash_scrypt -> Result<String, String> with Ok(String::new())
- runique/runique_cli/src/utils/password.rs:224:9: replace BaseHash::verify_scrypt -> bool with false
- runique/runique_cli/src/utils/password.rs:224:9: replace BaseHash::verify_scrypt -> bool with true
- runique/runique_cli/src/utils/password.rs:227:20: delete ! in BaseHash::verify_scrypt
- runique/runique_cli/src/utils/password.rs:272:5: replace dummy_hash -> &'static str with ""
- runique/runique_cli/src/utils/password.rs:272:5: replace dummy_hash -> &'static str with "xyzzy"
- runique/runique_cli/src/utils/password.rs:80:5: replace argon2_cost_allowed -> bool with true
- runique/runique_cli/src/utils/password.rs:82:13: replace && with || in argon2_cost_allowed
- runique/runique_cli/src/utils/password.rs:83:13: replace && with || in argon2_cost_allowed
- runique/runique_cli/src/utils/password.rs:88:5: replace scrypt_cost_allowed -> bool with false
- runique/runique_cli/src/utils/password.rs:88:5: replace scrypt_cost_allowed -> bool with true
- runique/runique_cli/src/utils/password.rs:89:19: replace <= with > in scrypt_cost_allowed
- runique/runique_cli/src/utils/password.rs:89:39: replace && with || in scrypt_cost_allowed
- runique/runique_cli/src/utils/password.rs:89:48: replace <= with > in scrypt_cost_allowed
- runique/runique_cli/src/utils/password.rs:89:73: replace <= with > in scrypt_cost_allowed
- runique/runique_cli/src/utils/password.rs:95:5: replace bcrypt_cost_allowed -> bool with true

## autres : 1 ratés, 0 délais

- runique/src/mailer/mod.rs:291:9: replace Email::send_console -> Result<(), String> with Ok(())

## http : 2 ratés, 0 délais

- runique/src/http/request.rs:705:17: delete field id from struct user::ActiveModel expression in load_user_rights_tests::request
- runique/src/http/request.rs:86:9: replace <impl Drop for Request>::drop with ()

## templates : 1 ratés, 0 délais

- runique/src/templates/url.rs:59:29: delete match arm Value::Number(n) in link_function

## db : 8 ratés, 0 délais

- runique/src/db/config.rs:750:51: replace match guard msg.contains(url) with true in redact_url
- runique/src/db/engine.rs:145:5: replace verify_database_driver -> Result<(), String> with Ok(())
- runique/src/db/engine.rs:146:9: delete match arm DatabaseEngine::PostgreSQL in verify_database_driver
- runique/src/db/engine.rs:148:9: delete match arm DatabaseEngine::MySQL in verify_database_driver
- runique/src/db/engine.rs:150:9: delete match arm DatabaseEngine::SQLite in verify_database_driver
- runique/src/db/engine.rs:162:5: replace driver_not_enabled -> String with String::new()
- runique/src/db/engine.rs:181:5: replace compiled_engines -> String with "xyzzy".into()
- runique/src/db/engine.rs:181:5: replace compiled_engines -> String with String::new()

## security : 4 ratés, 0 délais

- runique/src/security/password.rs:338:18: replace match guard base.detect_algorithm(hash).is_none() with false in <impl PasswordHasher for Manual>::verify
- runique/src/security/password.rs:441:9: replace PasswordHandler::is_hash -> bool with false
- runique/src/security/password.rs:441:9: replace PasswordHandler::is_hash -> bool with true
- runique/src/security/password.rs:467:9: replace PasswordConfig::auto -> Self with Default::default()

## app : 8 ratés, 0 délais

- runique/src/app/builder/checks.rs:119:9: replace RuniqueAppBuilder<P>::admin_is_ready -> bool with false
- runique/src/app/runique_app.rs:213:9: replace shutdown_tests::resolves_after -> (bool, bool) with (false, false)
- runique/src/app/runique_app.rs:213:9: replace shutdown_tests::resolves_after -> (bool, bool) with (true, false)
- runique/src/app/runique_app.rs:213:9: replace shutdown_tests::resolves_after -> (bool, bool) with (true, true)
- runique/src/app/staging/admin.rs:680:9: replace log_boot_tests::no_guard -> String with String::new()
- runique/src/app/staging/admin.rs:684:9: replace log_boot_tests::options_without_effect -> String with String::new()
- runique/src/app/staging/applicator.rs:463:13: delete field dev from struct RuniqueConfig expression in https_redirect_tests::stack
- runique/src/app/staging/applicator.rs:466:17: delete field acme_enabled from struct crate::config::SecurityConfig expression in https_redirect_tests::stack

## middleware : 7 ratés, 1 délais

- runique/src/middleware/config/mod.rs:75:9: replace MiddlewareConfig::production -> Self with Default::default()
- runique/src/middleware/config/mod.rs:96:9: replace MiddlewareConfig::custom -> Self with Default::default()
- runique/src/middleware/security/rate_limit.rs:99:73: replace < with <= in RateLimiter::spawn_cleanup
- runique/src/middleware/session/cleaning_store.rs:345:53: replace < with <= in <impl SessionStore for CleaningMemoryStore>::create
- runique/src/middleware/session/cleaning_store.rs:525:39: replace > with >= in <impl SessionStore for CleaningMemoryStore>::load
- runique/src/middleware/session/cleaning_store.rs:661:18: replace > with >= in <impl ExpiredDeletion for CleaningMemoryStore>::delete_expired
- runique/src/middleware/session/session_db.rs:154:13: delete field session_data from struct ActiveModel expression in RuniqueSessionStore::create
- (délai) runique/src/middleware/session/cleaning_store.rs:290:18: replace > with >= in CleaningMemoryStore::invalidate_user_sessions

## auth : 19 ratés, 0 délais

- runique/src/auth/gate/rank.rs:177:13: delete field groupe_id from struct group_rights::ActiveModel expression in tests::grid_row
- runique/src/auth/gate/rights_grid.rs:210:13: delete field groupe_id from struct group_rights::ActiveModel expression in set_admin_rights
- runique/src/auth/gate/rights_grid.rs:231:17: delete field groupe_id from struct group_rights::ActiveModel expression in set_admin_rights
- runique/src/auth/gate/save.rs:1420:13: delete field id from struct vault::ActiveModel expression in tests::setup_vaults
- runique/src/auth/gate/save.rs:1479:9: replace tests::assert_trace with ()
- runique/src/auth/gate/save.rs:1970:9: replace tests::account_exists -> bool with false
- runique/src/auth/gate/save.rs:693:17: delete field id from struct ticket::ActiveModel expression in tests::setup
- runique/src/auth/gate/save.rs:752:17: replace == with != in tests::register
- runique/src/auth/gate/save.rs:819:9: replace tests::assert_refused with ()
- runique/src/auth/gate/save.rs:826:9: replace tests::assert_fields_refused with ()
- runique/src/auth/gate/write.rs:53:5: replace driver_reports_foreign_key -> bool with true
- runique/src/auth/guard.rs:201:24: replace < with <= in LoginGuard::remaining_lockout_secs
- runique/src/auth/password.rs:650:30: replace match guard user_id == user.id with true in handle_password_reset
- runique/src/auth/user.rs:326:23: replace match guard result.rows_affected == 1 with true in rehash_if_outdated
- runique/src/auth/user.rs:427:9: replace rehash_race_tests::long_ago -> NaiveDateTime with Default::default()
- runique/src/auth/user.rs:442:13: delete field id from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt
- runique/src/auth/user.rs:450:13: delete field activated_at from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt
- runique/src/auth/user.rs:451:13: delete field updated_at from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt
- runique/src/auth/user.rs:90:19: replace && with || in <impl ActiveModelBehavior for ActiveModel>::before_save

## admin : 14 ratés, 0 délais

- runique/src/admin/builder/model_admin.rs:414:21: replace match guard page > 1 with true in ModelAdmin<E, F>::fetch_list
- runique/src/admin/builder/model_admin.rs:414:26: replace > with >= in ModelAdmin<E, F>::fetch_list
- runique/src/admin/builder/model_admin.rs:455:49: replace > with >= in ModelAdmin<E, F>::fetch_list
- runique/src/admin/builder/registered.rs:621:5: replace log_crud with ()
- runique/src/admin/middleware/access.rs:425:48: replace && with || in admin_access_constraint_tests::who
- runique/src/admin/middleware/access.rs:434:13: delete field id from struct CurrentUser expression in admin_access_constraint_tests::named
- runique/src/admin/middleware/access.rs:435:13: delete field username from struct CurrentUser expression in admin_access_constraint_tests::named
- runique/src/admin/middleware/access.rs:582:17: delete field id from struct user::ActiveModel expression in declared_route_constraint_tests::engine
- runique/src/admin/middleware/access.rs:609:35: replace match guard c.id == e.id && c.username == e.username with true in declared_route_constraint_tests::who
- runique/src/admin/middleware/access.rs:609:48: replace && with || in declared_route_constraint_tests::who
- runique/src/admin/middleware/access.rs:612:13: delete match arm (None, None) in declared_route_constraint_tests::who
- runique/src/admin/router/crud/list.rs:106:5: replace log_page with ()
- runique/src/admin/router/permission/rights.rs:193:21: delete ! in sent_grid
- runique/src/admin/template/stylesheet.rs:272:12: delete ! in PageSheets::build

## forms : 28 ratés, 2 délais

- runique/src/forms/database_error.rs:227:13: replace driver_error_tests::<impl std::fmt::Display for FakeDb>::fmt -> std::fmt::Result with Ok(Default::default())
- runique/src/forms/database_error.rs:235:13: replace driver_error_tests::<impl DatabaseError for FakeDb>::message -> &str with ""
- runique/src/forms/database_error.rs:235:13: replace driver_error_tests::<impl DatabaseError for FakeDb>::message -> &str with "xyzzy"
- runique/src/forms/database_error.rs:277:9: replace driver_error_tests::hides with ()
- runique/src/forms/fields/binary.rs:62:43: replace > with >= in <impl FormField for BinaryField>::cap_max_size
- runique/src/forms/fields/file.rs:110:9: replace || with && in checked_upload_relative
- runique/src/forms/fields/file.rs:148:27: replace match guard error.kind() == ErrorKind::NotFound with true in ensure_safe_upload_dir
- runique/src/forms/fields/file.rs:161:39: replace || with && in ensure_safe_upload_dir
- runique/src/forms/fields/file.rs:231:25: replace || with && in discard_binary_value
- runique/src/forms/fields/file.rs:80:25: replace != with == in cleanup_files
- runique/src/forms/fields/media.rs:109:57: replace > with >= in Upload::cap_max_size
- runique/src/forms/fields/media.rs:147:12: delete ! in Upload::submitted_is_staged
- runique/src/forms/fields/media.rs:451:33: replace != with == in Upload::rollback
- runique/src/forms/fields/number.rs:478:43: replace < with <= in <impl FormField for NumericField>::validate
- runique/src/forms/prisme/multipart.rs:134:9: replace <impl Drop for StagingDir>::drop with ()
- runique/src/forms/prisme/multipart.rs:151:23: replace || with && in remove_staging_dir
- runique/src/forms/prisme/multipart.rs:180:27: replace match guard error.kind() == std::io::ErrorKind::AlreadyExists with true in open_staging_lock
- runique/src/forms/prisme/multipart.rs:218:5: replace lock_exclusive -> std::io::Result<()> with Ok(())
- runique/src/forms/prisme/multipart.rs:222:11: replace == with != in lock_exclusive
- runique/src/forms/prisme/multipart.rs:237:5: replace try_lock_exclusive -> bool with false
- runique/src/forms/prisme/multipart.rs:237:5: replace try_lock_exclusive -> bool with true
- runique/src/forms/prisme/multipart.rs:239:58: replace | with & in try_lock_exclusive
- runique/src/forms/prisme/multipart.rs:239:58: replace | with ^ in try_lock_exclusive
- runique/src/forms/prisme/multipart.rs:239:75: replace == with != in try_lock_exclusive
- runique/src/forms/prisme/multipart.rs:244:45: replace | with ^ in try_lock_exclusive
- runique/src/forms/prisme/multipart.rs:555:27: replace || with && in sweep_stale_staging
- runique/src/forms/prisme/multipart.rs:607:42: replace < with <= in has_recent_staged_file
- runique/src/forms/traits/form_field.rs:165:9: replace FormField::bounds -> FieldBounds with Default::default()
- (délai) runique/src/forms/prisme/multipart.rs:244:45: replace | with & in try_lock_exclusive
- (délai) runique/src/forms/traits/form_entity.rs:167:11: replace += with *= in __same_name

## pk-big : 13 ratés, 0 délais

- runique/src/auth/gate/save.rs:1420:13: delete field id from struct vault::ActiveModel expression in tests::setup_vaults
- runique/src/auth/gate/save.rs:1479:9: replace tests::assert_trace with ()
- runique/src/auth/gate/save.rs:1970:9: replace tests::account_exists -> bool with false
- runique/src/auth/gate/save.rs:693:17: delete field id from struct ticket::ActiveModel expression in tests::setup
- runique/src/auth/gate/save.rs:752:17: replace == with != in tests::register
- runique/src/auth/gate/save.rs:819:9: replace tests::assert_refused with ()
- runique/src/auth/gate/save.rs:826:9: replace tests::assert_fields_refused with ()
- runique/src/auth/user.rs:326:23: replace match guard result.rows_affected == 1 with true in rehash_if_outdated
- runique/src/auth/user.rs:427:9: replace rehash_race_tests::long_ago -> NaiveDateTime with Default::default()
- runique/src/auth/user.rs:442:13: delete field id from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt
- runique/src/auth/user.rs:450:13: delete field activated_at from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt
- runique/src/auth/user.rs:451:13: delete field updated_at from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt
- runique/src/auth/user.rs:90:19: replace && with || in <impl ActiveModelBehavior for ActiveModel>::before_save

## pk-uuid : 11 ratés, 0 délais

- runique/src/auth/gate/save.rs:1420:13: delete field id from struct vault::ActiveModel expression in tests::setup_vaults
- runique/src/auth/gate/save.rs:1479:9: replace tests::assert_trace with ()
- runique/src/auth/gate/save.rs:1970:9: replace tests::account_exists -> bool with false
- runique/src/auth/gate/save.rs:693:17: delete field id from struct ticket::ActiveModel expression in tests::setup
- runique/src/auth/gate/save.rs:752:17: replace == with != in tests::register
- runique/src/auth/gate/save.rs:819:9: replace tests::assert_refused with ()
- runique/src/auth/gate/save.rs:826:9: replace tests::assert_fields_refused with ()
- runique/src/auth/user.rs:326:23: replace match guard result.rows_affected == 1 with true in rehash_if_outdated
- runique/src/auth/user.rs:427:9: replace rehash_race_tests::long_ago -> NaiveDateTime with Default::default()
- runique/src/auth/user.rs:450:13: delete field activated_at from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt
- runique/src/auth/user.rs:451:13: delete field updated_at from struct ActiveModel expression in rehash_race_tests::account_under_bcrypt
