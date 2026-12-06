# Couverture de tests — framework Runique

Snapshot du **2026-12-06** · commande : `cargo llvm-cov -p runique -p runique-cli -p runique_i18n -p runique_atomic -p runique_dsl --features runique/all-databases,runique/admin,runique/test-utils`

5 357 tests passés, 0 en échec, 4 ignorés.

| | Régions | Fonctions | Lignes |
|---|---|---|---|
| runique | 94.44 % | 95.45 % | 94.77 % |
| runique-cli | 96.29 % | 96.53 % | 96.31 % |
| runique_i18n | 93.93 % | 96.40 % | 95.39 % |
| runique_atomic | 97.64 % | 96.74 % | 98.14 % |
| runique_dsl | 95.03 % | 98.89 % | 97.05 % |
| **TOTAL** | **95.07 %** | **95.92 %** | **95.42 %** |

Évolution depuis le 2026-11-28 (régions, fonctions, lignes) :

- `runique` : 93.33 % → 94.44 %, 93.73 % → 95.45 %, 93.89 % → 94.77 % ;
- `runique-cli` : 91.01 % → 96.29 %, 92.52 % → 96.53 %, 91.33 % → 96.31 % ;
- `runique_i18n` : 94.40 % → 93.93 %, 96.33 % → 96.40 %, 94.89 % → 95.39 % ;
- `runique_atomic` : 97.70 % → 97.64 %, 96.76 % → 96.74 %, 98.21 % → 98.14 % ;
- `runique_dsl` : 95.11 % → 95.03 %, 99.13 % → 98.89 %, 97.56 % → 97.05 % ;
- total : 93.18 % → 95.07 %, 93.92 % → 95.92 %, 93.75 % → 95.42 %.

Depuis le snapshot précédent, `runique-cli` est réorganisé (`master/`, `migration/` découpé en étapes) et a sa copie des tables du framework dans `table_runique/`, à la place de `auth.rs` ; `runique_atomic` et `runique_dsl` ont chacun un dossier `utils/` : les chemins des fichiers ne correspondent plus tous à ceux du 2026-11-28.

---

# runique

| | Régions | Fonctions | Lignes |
|---|---|---|---|
| **TOTAL** | **94.44 %** | **95.45 %** | **94.77 %** |

## admin

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| builder/bulk_form.rs | 100.00 % | 100.00 % | 100.00 % |
| builder/confirm_form.rs | 100.00 % | 100.00 % | 100.00 % |
| builder/form.rs | 100.00 % | 100.00 % | 100.00 % |
| builder/list.rs | 99.24 % | 100.00 % | 98.85 % |
| builder/model_admin.rs | 95.34 % | 100.00 % | 95.49 % |
| builder/registered.rs | 90.72 % | 92.41 % | 88.99 % |
| builder/site.rs | 98.05 % | 100.00 % | 99.19 % |
| config/settings.rs | 97.58 % | 94.12 % | 97.03 % |
| middleware/access.rs | 91.81 % | 98.41 % | 94.49 % |
| router/account/memberships.rs | 71.23 % | 80.00 % | 78.57 % |
| router/account/reset_password.rs | 85.96 % | 90.00 % | 91.39 % |
| router/account/summary.rs | 95.10 % | 100.00 % | 98.48 % |
| router/context.rs | 97.37 % | 96.97 % | 97.08 % |
| router/crud/bulk.rs | 89.39 % | 100.00 % | 95.24 % |
| router/crud/create.rs | 90.27 % | 100.00 % | 87.50 % |
| router/crud/delete.rs | 95.77 % | 100.00 % | 95.00 % |
| router/crud/detail.rs | 91.72 % | 100.00 % | 92.57 % |
| router/crud/edit.rs | 96.43 % | 100.00 % | 95.65 % |
| router/crud/list.rs | 95.14 % | 94.00 % | 96.82 % |
| router/history.rs | 90.21 % | 95.83 % | 94.82 % |
| router/mod.rs | 97.14 % | 100.00 % | 98.11 % |
| router/path/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| router/permission/rank.rs | 91.98 % | 100.00 % | 92.92 % |
| router/permission/rights.rs | 93.25 % | 96.34 % | 95.39 % |
| router/permission/transfer.rs | 85.10 % | 90.00 % | 86.21 % |
| router/routes.rs | 92.82 % | 94.59 % | 94.54 % |
| template/assemble.rs | 95.82 % | 98.11 % | 93.26 % |
| template/block.rs | 99.22 % | 100.00 % | 100.00 % |
| template/page.rs | 100.00 % | 100.00 % | 100.00 % |
| template/stylesheet.rs | 98.74 % | 100.00 % | 98.94 % |
| translation/mod.rs | 100.00 % | 100.00 % | 100.00 % |

## app

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| builder/build.rs | 97.55 % | 100.00 % | 96.77 % |
| builder/checks.rs | 93.85 % | 100.00 % | 91.74 % |
| builder/mod.rs | 88.19 % | 88.24 % | 89.52 % |
| builder/routes.rs | 97.18 % | 95.92 % | 97.09 % |
| builder/start.rs | 88.84 % | 100.00 % | 86.84 % |
| builder/static_files.rs | 94.79 % | 100.00 % | 95.59 % |
| builder/templates.rs | 93.15 % | 87.50 % | 98.11 % |
| runique_app.rs | 85.35 % | 100.00 % | 84.62 % |
| staging/admin.rs | 91.94 % | 97.06 % | 93.06 % |
| staging/applicator.rs | 96.64 % | 100.00 % | 96.00 % |
| staging/core.rs | 78.21 % | 90.00 % | 81.82 % |
| staging/middleware.rs | 84.69 % | 77.78 % | 83.98 % |
| staging/statics.rs | 72.22 % | 75.00 % | 77.27 % |

## auth

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| current_user.rs | 100.00 % | 100.00 % | 100.00 % |
| form.rs | 100.00 % | 100.00 % | 100.00 % |
| gate/change.rs | 99.21 % | 97.18 % | 98.56 % |
| gate/check.rs | 97.51 % | 98.08 % | 98.70 % |
| gate/decide.rs | 98.98 % | 100.00 % | 99.11 % |
| gate/membership.rs | 97.76 % | 100.00 % | 100.00 % |
| gate/proof.rs | 100.00 % | 100.00 % | 100.00 % |
| gate/rank.rs | 96.72 % | 100.00 % | 98.10 % |
| gate/refusal.rs | 100.00 % | 100.00 % | 100.00 % |
| gate/rights_grid.rs | 98.72 % | 100.00 % | 99.71 % |
| gate/save.rs | 97.53 % | 98.17 % | 98.65 % |
| gate/test_support.rs | 100.00 % | 100.00 % | 100.00 % |
| gate/transfer.rs | 96.94 % | 100.00 % | 98.70 % |
| gate/write.rs | 96.49 % | 98.55 % | 98.05 % |
| guard.rs | 92.56 % | 96.55 % | 94.17 % |
| history.rs | 96.05 % | 100.00 % | 94.78 % |
| meta.rs | 68.42 % | 66.67 % | 64.00 % |
| migrations_table.rs | 99.01 % | 93.55 % | 99.09 % |
| password.rs | 87.30 % | 100.00 % | 88.13 % |
| permissions/group.rs | 81.40 % | 50.00 % | 71.43 % |
| permissions/group_rights.rs | 0.00 % | 0.00 % | 0.00 % |
| permissions/mod.rs | 97.93 % | 100.00 % | 97.02 % |
| permissions/rank.rs | 100.00 % | 100.00 % | 100.00 % |
| permissions/rights.rs | 100.00 % | 100.00 % | 100.00 % |
| permissions/user_groups.rs | 100.00 % | 100.00 % | 100.00 % |
| session.rs | 84.62 % | 77.27 % | 81.51 % |
| user.rs | 89.82 % | 90.20 % | 88.47 % |
| user_trait.rs | 100.00 % | 100.00 % | 100.00 % |

## config

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| app.rs | 100.00 % | 100.00 % | 100.00 % |
| env.rs | 97.97 % | 96.55 % | 97.69 % |
| security.rs | 98.51 % | 93.75 % | 99.08 % |
| server.rs | 100.00 % | 100.00 % | 100.00 % |
| static_files.rs | 96.92 % | 93.33 % | 98.22 % |

## db

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| adb.rs | 73.91 % | 70.59 % | 73.81 % |
| builder.rs | 100.00 % | 100.00 % | 100.00 % |
| config.rs | 96.41 % | 100.00 % | 95.32 % |
| engine.rs | 100.00 % | 100.00 % | 100.00 % |
| sql_dialect.rs | 93.08 % | 92.59 % | 94.08 % |
| test_db.rs | 70.37 % | 60.00 % | 65.22 % |
| write.rs | 100.00 % | 100.00 % | 100.00 % |

## engine

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| core.rs | 98.00 % | 100.00 % | 98.84 % |

## errors

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| app_error.rs | 89.04 % | 100.00 % | 90.74 % |
| build.rs | 86.67 % | 100.00 % | 88.43 % |
| context.rs | 89.83 % | 100.00 % | 89.74 % |
| debug_page.rs | 96.10 % | 100.00 % | 100.00 % |
| error.rs | 83.98 % | 100.00 % | 89.00 % |
| payload_too_large.rs | 100.00 % | 100.00 % | 100.00 % |

## flash

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| extractor.rs | 100.00 % | 100.00 % | 100.00 % |
| message.rs | 100.00 % | 100.00 % | 100.00 % |

## forms

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| config/bool_choice.rs | 100.00 % | 100.00 % | 100.00 % |
| config/field_config.rs | 100.00 % | 100.00 % | 100.00 % |
| config/limit.rs | 100.00 % | 100.00 % | 100.00 % |
| constants.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column_value.rs | 97.83 % | 89.29 % | 98.29 % |
| data/form_data.rs | 85.29 % | 66.67 % | 86.96 % |
| data/save.rs | 89.13 % | 80.00 % | 85.71 % |
| database_error.rs | 92.31 % | 88.46 % | 94.33 % |
| fields/binary.rs | 96.45 % | 95.24 % | 96.33 % |
| fields/boolean.rs | 100.00 % | 100.00 % | 100.00 % |
| fields/choice.rs | 100.00 % | 100.00 % | 100.00 % |
| fields/datetime.rs | 87.28 % | 100.00 % | 92.71 % |
| fields/file.rs | 97.71 % | 97.00 % | 97.10 % |
| fields/hidden.rs | 90.62 % | 80.00 % | 86.76 % |
| fields/media.rs | 94.10 % | 94.48 % | 92.49 % |
| fields/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| fields/number.rs | 97.54 % | 100.00 % | 98.42 % |
| fields/special.rs | 95.56 % | 93.33 % | 96.75 % |
| fields/text.rs | 95.78 % | 96.88 % | 97.99 % |
| form.rs | 84.44 % | 93.85 % | 88.57 % |
| generic.rs | 95.70 % | 100.00 % | 99.31 % |
| prisme/aegis.rs | 88.03 % | 83.33 % | 82.50 % |
| prisme/extractor.rs | 100.00 % | 100.00 % | 100.00 % |
| prisme/multipart.rs | 95.88 % | 96.58 % | 93.82 % |
| prisme/refusal.rs | 100.00 % | 100.00 % | 100.00 % |
| renderer.rs | 78.98 % | 84.62 % | 82.93 % |
| traits/form_entity.rs | 100.00 % | 100.00 % | 100.00 % |
| traits/form_field.rs | 97.34 % | 96.92 % | 97.03 % |
| traits/model_form.rs | 100.00 % | 100.00 % | 100.00 % |
| traits/runique_form.rs | 73.21 % | 81.25 % | 74.53 % |
| validation_form/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| validation_form/write.rs | 81.41 % | 81.25 % | 84.35 % |
| validator.rs | 85.59 % | 100.00 % | 86.11 % |

## http

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| context.rs | 93.33 % | 100.00 % | 100.00 % |
| extension.rs | 100.00 % | 100.00 % | 100.00 % |
| og_image.rs | 100.00 % | 100.00 % | 100.00 % |
| request.rs | 94.07 % | 91.67 % | 92.57 % |
| url_params.rs | 100.00 % | 100.00 % | 100.00 % |

## log

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| admin.rs | 100.00 % | 100.00 % | 100.00 % |
| auth.rs | 85.71 % | 80.00 % | 85.00 % |
| builder.rs | 90.32 % | 85.71 % | 90.00 % |
| db.rs | 100.00 % | 100.00 % | 100.00 % |
| errors.rs | 100.00 % | 100.00 % | 100.00 % |
| forms.rs | 90.32 % | 85.71 % | 90.00 % |
| init.rs | 100.00 % | 100.00 % | 100.00 % |
| mailer.rs | 100.00 % | 100.00 % | 100.00 % |
| middleware.rs | 100.00 % | 100.00 % | 100.00 % |
| migration.rs | 100.00 % | 100.00 % | 100.00 % |
| mod.rs | 97.06 % | 98.84 % | 97.47 % |
| output.rs | 93.75 % | 100.00 % | 95.95 % |
| session.rs | 100.00 % | 100.00 % | 100.00 % |
| templates.rs | 100.00 % | 100.00 % | 100.00 % |
| trace_ext.rs | 88.08 % | 100.00 % | 94.94 % |

## macros

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| context/flash.rs | 100.00 % | 100.00 % | 100.00 % |
| context/helper.rs | 100.00 % | 100.00 % | 100.00 % |
| context/impl_error.rs | 100.00 % | 100.00 % | 100.00 % |
| database/list.rs | 87.60 % | 77.78 % | 73.68 % |
| database/objects.rs | 88.99 % | 94.59 % | 97.12 % |
| database/query.rs | 86.70 % | 89.80 % | 92.95 % |
| forms/enums.rs | 100.00 % | 100.00 % | 100.00 % |
| forms/impl_form.rs | 100.00 % | 100.00 % | 100.00 % |

## mailer

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| mod.rs | 83.66 % | 88.71 % | 86.01 % |

## middleware

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| config/compression_config.rs | 100.00 % | 100.00 % | 100.00 % |
| config/cors_config.rs | 87.84 % | 100.00 % | 90.00 % |
| config/csp_config.rs | 100.00 % | 100.00 % | 100.00 % |
| config/extensions.rs | 100.00 % | 100.00 % | 100.00 % |
| config/host_config.rs | 100.00 % | 100.00 % | 100.00 % |
| config/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| config/permissions_policy_config.rs | 100.00 % | 100.00 % | 100.00 % |
| config/trusted_proxies_config.rs | 97.38 % | 100.00 % | 99.10 % |
| dev/cache.rs | 100.00 % | 100.00 % | 100.00 % |
| errors/error.rs | 89.31 % | 92.86 % | 89.67 % |
| lang/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| security/allowed_hosts.rs | 96.00 % | 95.24 % | 95.81 % |
| security/anti_bot.rs | 93.85 % | 100.00 % | 97.62 % |
| security/csp.rs | 94.21 % | 90.00 % | 97.61 % |
| security/csrf.rs | 90.03 % | 90.48 % | 87.50 % |
| security/open_redirect.rs | 97.13 % | 100.00 % | 96.73 % |
| security/permissions_policy.rs | 100.00 % | 100.00 % | 100.00 % |
| security/rate_limit.rs | 96.10 % | 97.06 % | 96.88 % |
| security/trusted_proxies.rs | 99.53 % | 100.00 % | 99.58 % |
| session/auth.rs | 95.45 % | 100.00 % | 94.29 % |
| session/cleaning_store.rs | 93.57 % | 95.77 % | 92.70 % |
| session/session_db.rs | 90.71 % | 96.00 % | 85.64 % |
| session/ttl_upgrade.rs | 100.00 % | 100.00 % | 100.00 % |

## router

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| register_url.rs | 87.02 % | 64.71 % | 89.66 % |
| router_ext.rs | 100.00 % | 100.00 % | 100.00 % |
| routes.rs | 96.40 % | 84.21 % | 95.15 % |

## runique_test

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| builder.rs | 87.59 % | 85.71 % | 85.45 % |
| expect.rs | 80.95 % | 100.00 % | 93.75 % |
| outcome.rs | 98.00 % | 100.00 % | 98.86 % |
| transaction.rs | 92.59 % | 81.25 % | 94.81 % |

## schema

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| column.rs | 77.04 % | 84.71 % | 86.41 % |
| foreign_key.rs | 100.00 % | 100.00 % | 100.00 % |
| hooks.rs | 100.00 % | 100.00 % | 100.00 % |
| index.rs | 100.00 % | 100.00 % | 100.00 % |
| mod.rs | 94.77 % | 95.45 % | 94.72 % |
| primary_key.rs | 100.00 % | 100.00 % | 100.00 % |

## security

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| constants.rs | 100.00 % | 100.00 % | 100.00 % |
| csp_nonce.rs | 100.00 % | 100.00 % | 100.00 % |
| csrf.rs | 99.25 % | 100.00 % | 98.61 % |
| escape.rs | 100.00 % | 100.00 % | 100.00 % |
| password.rs | 92.32 % | 85.38 % | 90.20 % |
| reset_token/entity.rs | 92.86 % | 100.00 % | 100.00 % |
| reset_token/mod.rs | 81.52 % | 100.00 % | 86.73 % |
| sanitizer.rs | 99.10 % | 100.00 % | 99.18 % |
| session_cipher.rs | 98.84 % | 100.00 % | 100.00 % |

## templates

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| constants.rs | 100.00 % | 100.00 % | 100.00 % |
| contrib.rs | 100.00 % | 100.00 % | 100.00 % |
| form.rs | 93.00 % | 96.88 % | 91.10 % |
| integrity.rs | 95.45 % | 100.00 % | 100.00 % |
| loader.rs | 96.05 % | 95.24 % | 96.26 % |
| static_tera.rs | 97.30 % | 97.56 % | 96.09 % |
| url.rs | 95.83 % | 100.00 % | 97.83 % |

## utils

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| aliases/helpers.rs | 69.23 % | 66.67 % | 66.67 % |
| files_or_answer.rs | 100.00 % | 100.00 % | 100.00 % |
| hashed.rs | 50.00 % | 50.00 % | 57.14 % |
| multipart_request.rs | 100.00 % | 100.00 % | 100.00 % |
| owned_pairs.rs | 100.00 % | 100.00 % | 100.00 % |
| read_text_field.rs | 100.00 % | 100.00 % | 100.00 % |
| render_group.rs | 100.00 % | 100.00 % | 100.00 % |
| response_text.rs | 100.00 % | 100.00 % | 100.00 % |
| sqlite_with.rs | 86.67 % | 100.00 % | 100.00 % |
| test_dir.rs | 100.00 % | 100.00 % | 100.00 % |
| ticked_boxes.rs | 100.00 % | 100.00 % | 100.00 % |
| upload_failed.rs | 75.00 % | 100.00 % | 100.00 % |
| with_primary_key.rs | 100.00 % | 100.00 % | 100.00 % |

---

# runique-cli

| | Régions | Fonctions | Lignes |
|---|---|---|---|
| **TOTAL** | **96.29 %** | **96.53 %** | **96.31 %** |

## db

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| builder.rs | 12.50 % | 16.67 % | 12.50 % |
| config.rs | 96.03 % | 97.78 % | 96.01 % |
| engine.rs | 100.00 % | 100.00 % | 100.00 % |
| sql_dialect.rs | 100.00 % | 100.00 % | 100.00 % |

## master

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| apply/connection/into_url.rs | 100.00 % | 100.00 % | 100.00 % |
| apply/connection/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| apply/display/errors_link.rs | 93.33 % | 75.00 % | 94.12 % |
| apply/display/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| apply/display/refused.rs | 100.00 % | 100.00 % | 100.00 % |
| apply/display/run_repaired.rs | 100.00 % | 100.00 % | 100.00 % |
| apply/display/show_applied.rs | 100.00 % | 100.00 % | 100.00 % |
| apply/display/warn_unmigrated_type_changes.rs | 80.00 % | 100.00 % | 83.33 % |
| apply/transmit/crate_dir.rs | 100.00 % | 100.00 % | 100.00 % |
| apply/transmit/hand_over.rs | 85.29 % | 100.00 % | 65.00 % |
| apply/transmit/mod.rs | 82.61 % | 100.00 % | 88.89 % |
| collect_data/env/configuration.rs | 100.00 % | 100.00 % | 100.00 % |
| collect_data/env/mod.rs | 83.33 % | 100.00 % | 100.00 % |
| collect_data/env/of_project.rs | 100.00 % | 100.00 % | 100.00 % |
| collect_data/metadata/cargo_metadata.rs | 78.95 % | 75.00 % | 67.65 % |
| collect_data/metadata/host_triple.rs | 96.97 % | 100.00 % | 100.00 % |
| collect_data/metadata/migration_package.rs | 100.00 % | 100.00 % | 100.00 % |
| collect_data/metadata/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| collect_data/metadata/runique_features_of_manifest.rs | 100.00 % | 100.00 % | 100.00 % |
| mod.rs | 80.88 % | 86.67 % | 85.71 % |
| treat/features/engine_data.rs | 100.00 % | 100.00 % | 100.00 % |
| treat/features/features_of.rs | 100.00 % | 100.00 % | 100.00 % |
| treat/features/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| treat/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| treat/primary_key/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| treat/primary_key/pk_of.rs | 100.00 % | 100.00 % | 100.00 % |
| validate/engine/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| validate/features/check.rs | 100.00 % | 100.00 % | 100.00 % |
| validate/features/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| validate/migration_crate/mod.rs | 100.00 % | 100.00 % | 100.00 % |

## migration

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| builder_data/create/apply/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/create/collect_data/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/create/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/create/treat/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/create/validate/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/create/validate/name_too_long/long_names.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/create/validate/sqlite_keys/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/delete/apply/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/delete/collect_data/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/delete/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/delete/treat/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/delete/validate/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/delete/validate/sqlite_keys/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/apply/compared/enums.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/apply/compared/extensions.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/apply/compared/tables.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/apply/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/models/macro_collector.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/models/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/models/parse_extend_blocks_from_source.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/models/read_extend_blocks.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/models/read_models.rs | 98.15 % | 100.00 % | 97.22 % |
| builder_data/read/collect_data/models/read_rust_files.rs | 89.47 % | 100.00 % | 90.91 % |
| builder_data/read/collect_data/models/rust_files.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/models/scan_extend_blocks.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/models/scan_models.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/enum_snapshot_dir.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/enum_snapshot_file_path.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/extend_snapshot_dir.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/extend_snapshot_file_path.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/extended_tables.rs | 93.33 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/parse_create_file.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/read_all.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/read_all_enum_snapshots.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/read_all_snapshots.rs | 93.33 % | 100.00 % | 97.67 % |
| builder_data/read/collect_data/snapshots/read_enum_snapshots.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/read_extend.rs | 91.67 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/read_extend_snapshots.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/read_snapshot.rs | 87.50 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/records_lengths.rs | 85.71 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/snapshot_dir.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/snapshot_file_path.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/state/mod.rs | 99.30 % | 100.00 % | 98.81 % |
| builder_data/read/collect_data/status/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/adopt_extension_lengths.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/adopt_lengths.rs | 90.91 % | 100.00 % | 100.00 % |
| builder_data/read/treat/col_type.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/collect_chain.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/collect_method_names.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/collect_str_args.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/db_columns.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/decl_to_column.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/declared_renames.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/enum_values.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/enums_of_schemas.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/extract_alias_new_str.rs | 97.44 % | 100.00 % | 96.43 % |
| builder_data/read/treat/extract_alias_new_str_inner.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/extract_all_str_args.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/extract_column_type_enum_struct.rs | 97.65 % | 100.00 % | 98.11 % |
| builder_data/read/treat/extract_decimal_len_arg.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/extract_default_arg.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/extract_enum_type_info.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/extract_fk_action.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/extract_fk_action_value.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/extract_length_arg.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/extract_references_from_expr.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/extract_seaorm_fk.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/extract_seaorm_index.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/extract_str_from_call.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/find_enum.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/get_root_expr.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/is_column_def.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/list_tables.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/merge_extend_schemas.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/method_names_in_expr.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/model_to_parsed_schema.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/models.rs | 97.54 % | 75.00 % | 97.22 % |
| builder_data/read/treat/parse_enum_snapshot.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/parse_model_from_source.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/parse_seaorm_source.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/pause.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/previous_enums.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/sea_orm_visitor.rs | 83.40 % | 69.23 % | 88.02 % |
| builder_data/read/treat/without_lengths.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/validate/parallel/check_parallel.rs | 97.18 % | 100.00 % | 100.00 % |
| builder_data/read/validate/parallel/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/validate/parallel/started_from.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/validate/unknown/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/validate/unreadable/enums_of.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/validate/unreadable/files.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/validate/unreadable/located.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/validate/unreadable/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/validate/unreadable/models.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/validate/waiting/mod.rs | 98.59 % | 85.71 % | 98.65 % |
| builder_data/rename/apply/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/rename/collect_data/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/rename/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/rename/treat/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/rename/validate/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/rename/validate/name_too_long/long_names.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/update/apply/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/update/collect_data/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/update/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/update/treat/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/update/validate/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/update/validate/unmigrated_type/unmigrated_types.rs | 100.00 % | 100.00 % | 100.00 % |
| data/alter_table.rs | 100.00 % | 100.00 % | 100.00 % |
| data/by_manager.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/by_name.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/col_type_method.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/create/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/create/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/delete/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/delete/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/rename/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/rename/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/render_column_def.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/update/check.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/update/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/update/redefined.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/update/type_change.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/update/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_column/enum_column_type.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_column/update/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_column/update/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_type/create/execute.rs | 90.91 % | 100.00 % | 100.00 % |
| data/enum_type/create/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_type/create/postgres.rs | 97.56 % | 100.00 % | 100.00 % |
| data/enum_type/create/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_type/delete/execute.rs | 90.00 % | 100.00 % | 100.00 % |
| data/enum_type/delete/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_type/delete/postgres.rs | 97.06 % | 100.00 % | 100.00 % |
| data/enum_type/delete/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_type/rename/execute.rs | 90.91 % | 100.00 % | 100.00 % |
| data/enum_type/rename/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_type/rename/postgres.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_type/rename/rename_enum_type.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_type/rename/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_type/type_name.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_value/create/execute.rs | 90.91 % | 100.00 % | 100.00 % |
| data/enum_value/create/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_value/create/postgres.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_value/create/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_value/delete/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_value/delete/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_value/not_in.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_value/rename/execute.rs | 93.75 % | 100.00 % | 100.00 % |
| data/enum_value/rename/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_value/rename/postgres.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_value/rename/text.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_value/rename/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/create/check.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/create/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/create/statement.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/create/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/delete/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/delete/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/fk_index_column.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/guarded.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/index_identity.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/rename/find.rs | 97.44 % | 100.00 % | 96.00 % |
| data/index/rename/rename_index.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/rename/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/unless_mysql_fk.rs | 89.47 % | 100.00 % | 92.86 % |
| data/key/add_in_place.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/create/check.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/create/cycle_keys.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/create/execute.rs | 90.91 % | 100.00 % | 100.00 % |
| data/key/create/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/create/place.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/create/snapshot_key.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/create/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/delete/cycle_keys.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/delete/execute.rs | 91.67 % | 100.00 % | 100.00 % |
| data/key/delete/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/delete/place.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/delete/snapshot_key.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/delete/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/drop_in_place.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/drop_statement.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/fk_constraint_name.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/guard.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/key_identity.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/refused.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/rename/check.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/rename/execute.rs | 86.67 % | 100.00 % | 100.00 % |
| data/key/rename/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/rename/place.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/rename/rename_key.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/rename/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/render_fk_create.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/statement.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/supported.rs | 87.50 % | 100.00 % | 100.00 % |
| data/primary_key/check.rs | 100.00 % | 100.00 % | 100.00 % |
| data/primary_key/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/primary_key/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/runtime_call.rs | 100.00 % | 100.00 % | 100.00 % |
| data/table/create/columns.rs | 100.00 % | 100.00 % | 100.00 % |
| data/table/create/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/table/create/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/table/delete/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/table/delete/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/table/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| data/table/rename/check.rs | 100.00 % | 100.00 % | 100.00 % |
| data/table/rename/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/table/rename/rename_table.rs | 100.00 % | 100.00 % | 100.00 % |
| data/table/rename/renamed_table_marker.rs | 100.00 % | 100.00 % | 100.00 % |
| data/table/rename/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/unless_sqlite.rs | 100.00 % | 100.00 % | 100.00 % |
| down/collect_data/from_master/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| down/collect_data/recover/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| down/collect_data/status/mod.rs | 96.88 % | 100.00 % | 100.00 % |
| down/mod.rs | 95.00 % | 100.00 % | 100.00 % |
| down/treat/database/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/apply/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/collect_data/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/from_point/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/order/creation_order.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/order/dependency_order.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/order/drop_order.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/order/enum_types.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/order/existing_order.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/order/file_changes.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/order/renamed_order.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/order/run_files.rs | 99.27 % | 100.00 % | 99.08 % |
| orchestrator/builder_order/treat/order/run_order.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/order/sort_order.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/order/stage.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/order/timestamp.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/validate/destructive/mod.rs | 96.00 % | 100.00 % | 98.80 % |
| orchestrator/builder_order/validate/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/validate/new_key_to_later_table.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/collect_data/answers/diff.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/collect_data/answers/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/collect_data/from_master/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/collect_data/recover/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/collect_data/route/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/collect_data/transmit/mod.rs | 95.45 % | 100.00 % | 100.00 % |
| orchestrator/journalize/journal/mod.rs | 95.00 % | 100.00 % | 100.00 % |
| orchestrator/journalize/write_files/commit_plan.rs | 96.67 % | 100.00 % | 100.00 % |
| orchestrator/journalize/write_files/mod.rs | 83.33 % | 100.00 % | 100.00 % |
| orchestrator/mod.rs | 96.61 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/alter.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/create_column.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/create_cycle_keys.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/create_enum_type.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/create_enum_value.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/create_index.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/create_key.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/create_table.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/delete_column.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/delete_cycle_keys.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/delete_enum_type.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/delete_enum_value.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/delete_index.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/delete_key.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/delete_table.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/mod.rs | 99.81 % | 95.83 % | 99.71 % |
| orchestrator/treat/build/builder/modify_column.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/modify_column_type.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/modify_enum_column.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/rename_column.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/rename_enum_type.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/rename_enum_value.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/rename_index.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/rename_key.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/builder/rename_table.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/content.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/create_bodies.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/enum_file.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/generate_alter_file.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/generate_create_file.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/generate_create_file_in_cycle.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/generate_drop_file.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/generate_enum_alter_file.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/generate_enum_create_file.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/generate_enum_rename_file.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/instruction/borrowed.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/instruction/chain.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/instruction/guard.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/instruction/mod.rs | 99.77 % | 100.00 % | 99.84 % |
| orchestrator/treat/build/instruction/write.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/mark_waiting.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/migration_file.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/seaorm_alter_file_path.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/seaorm_alter_module_name.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/seaorm_create_file_path.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/seaorm_create_module_name.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/seaorm_drop_file_path.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/seaorm_drop_module_name.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/seaorm_enum_alter_module_name.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/seaorm_enum_create_module_name.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/seaorm_enum_rename_module_name.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/seaorm_extend_file_path.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/seaorm_extend_module_name.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/wrap_in_file.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/written.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/validate/existing/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/validate/folder/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/validate/folder/planned_lib.rs | 100.00 % | 100.00 % | 100.00 % |
| runtime/engine/mod.rs | 93.44 % | 88.89 % | 97.56 % |
| runtime/engine/postgres.rs | 87.50 % | 100.00 % | 100.00 % |
| runtime/launch.rs | 100.00 % | 100.00 % | 100.00 % |
| runtime/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| status/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| types.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/applied_renames.rs | 98.37 % | 98.15 % | 96.81 % |
| up/apply/dropped_table.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/enum_target.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/journal/mod.rs | 87.50 % | 100.00 % | 100.00 % |
| up/apply/migration_target.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/prepare/batch.rs | 97.19 % | 100.00 % | 98.09 % |
| up/apply/prepare/drop_unused_enum_snapshots.rs | 96.97 % | 100.00 % | 100.00 % |
| up/apply/prepare/enum_snapshot_upgrades.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/prepare/extend_snapshot_content.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/prepare/generate_enum_snapshot_file.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/prepare/generate_snapshot_file.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/prepare/snapshot_upgrades.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/prepare/tables_following_their_enums.rs | 96.74 % | 100.00 % | 100.00 % |
| up/apply/prepare/without_lengths.rs | 92.86 % | 100.00 % | 100.00 % |
| up/apply/record_applied.rs | 99.60 % | 100.00 % | 100.00 % |
| up/apply/renamed_table.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/report/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/scan_entities.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/without_marker.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/write_files/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| up/collect_data/from_master/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| up/collect_data/recover/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| up/collect_data/status/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| up/mod.rs | 95.83 % | 100.00 % | 100.00 % |
| up/treat/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| up/validate/mod.rs | 96.55 % | 100.00 % | 100.00 % |
| utils/action_and_name.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/brought_in_line.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/couple.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/couples_where.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/cycle_keys.rs | 98.31 % | 100.00 % | 100.00 % |
| utils/engine_of_backend.rs | 94.44 % | 100.00 % | 93.33 % |
| utils/enum_name_of.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/error_file/error_files.rs | 99.40 % | 100.00 % | 99.11 % |
| utils/error_file/errors_dir.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/error_file/file_name.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/error_file/previous_files.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/error_file/same_name.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/journal/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/launch/launch_crate.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/launch/mod.rs | 94.44 % | 66.67 % | 96.67 % |
| utils/launch/run_migrator.rs | 87.18 % | 100.00 % | 93.10 % |
| utils/lib_file/extract_box_entries.rs | 95.24 % | 100.00 % | 100.00 % |
| utils/lib_file/find_vec_span.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/lib_file/initial_lib.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/lib_file/lib_path.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/lib_file/parse_lib_state.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/lib_file/position_framework_migrations.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/lib_file/render_lib.rs | 94.34 % | 100.00 % | 92.59 % |
| utils/migration_status/apply/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/migration_status/collect_data/applied.rs | 97.35 % | 100.00 % | 98.98 % |
| utils/migration_status/collect_data/has_marker.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/migration_status/collect_data/lib_modules.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/migration_status/collect_data/mod.rs | 97.83 % | 100.00 % | 100.00 % |
| utils/migration_status/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/migration_status/read_by_url.rs | 71.43 % | 66.67 % | 58.33 % |
| utils/migration_status/read_known.rs | 91.67 % | 100.00 % | 100.00 % |
| utils/migration_status/refuse_unknown.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/migration_status/treat/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/migration_status/validate/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/module_file_path.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/module_name.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/module_target.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/not_in.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/of_table.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/picked.rs | 84.85 % | 75.00 % | 82.35 % |
| utils/placed.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/read_or_refuse.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/recover/repair_interrupted_crate.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/recover/repair_interrupted_run.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/recover/repair_interrupted_run_with_entities.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/recover/repaired.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/refuse_key_change.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/refuse_long_names.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/snapshot_of.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/destructive/treat/decimal_may_shrink.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/destructive/treat/destructive.rs | 94.62 % | 100.00 % | 91.36 % |
| utils/treat/destructive/treat/destructive_items.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/destructive/treat/follows_pause.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/destructive/treat/length_may_shrink.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/destructive/treat/of_update.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/destructive/validate/check_destructive.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/destructive/validate/console.rs | 15.62 % | 50.00 % | 20.00 % |
| utils/treat/destructive/validate/enum_value_without_change.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/destructive/validate/refuse_if_any.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/down/inverse.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/down/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/up/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/write_files/mod.rs | 100.00 % | 100.00 % | 100.00 % |

## new_project

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| mod.rs | 90.99 % | 96.77 % | 88.42 % |

## table_runique

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| admin_table.rs | 42.86 % | 33.33 % | 42.86 % |
| eihwaz_groupes.rs | 100.00 % | 100.00 % | 100.00 % |
| eihwaz_groupes_droits.rs | 100.00 % | 100.00 % | 100.00 % |
| eihwaz_history.rs | 91.84 % | 66.67 % | 93.10 % |
| eihwaz_reset_tokens.rs | 88.24 % | 50.00 % | 90.48 % |
| eihwaz_sessions.rs | 89.47 % | 50.00 % | 90.91 % |
| eihwaz_users.rs | 89.47 % | 60.00 % | 93.81 % |
| eihwaz_users_groupes.rs | 100.00 % | 100.00 % | 100.00 % |
| migrations_table.rs | 100.00 % | 100.00 % | 100.00 % |

## utils

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| env_lookup.rs | 100.00 % | 100.00 % | 100.00 % |
| init_migrate.rs | 99.51 % | 95.65 % | 99.29 % |
| lock.rs | 94.48 % | 100.00 % | 97.70 % |
| mod.rs | 0.00 % | 0.00 % | 0.00 % |
| packages_named.rs | 100.00 % | 100.00 % | 100.00 % |
| password.rs | 54.50 % | 61.11 % | 56.71 % |
| refusal.rs | 100.00 % | 100.00 % | 100.00 % |
| user_pk_reference.rs | 75.00 % | 100.00 % | 75.00 % |

## racine

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| create_superuser.rs | 91.72 % | 89.01 % | 91.19 % |
| main.rs | 0.00 % | 0.00 % | 0.00 % |
| test_runner.rs | 73.30 % | 86.30 % | 73.76 % |
| versions.rs | 100.00 % | 100.00 % | 100.00 % |

---

# runique_i18n

| | Régions | Fonctions | Lignes |
|---|---|---|---|
| **TOTAL** | **93.93 %** | **96.40 %** | **95.39 %** |

## racine

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| project.rs | 89.98 % | 94.29 % | 92.42 % |
| switch_lang.rs | 98.15 % | 97.37 % | 98.00 % |

---

# runique_atomic

| | Régions | Fonctions | Lignes |
|---|---|---|---|
| **TOTAL** | **97.64 %** | **96.74 %** | **98.14 %** |

## action

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| create.rs | 100.00 % | 100.00 % | 100.00 % |
| finish.rs | 88.89 % | 100.00 % | 100.00 % |
| mod.rs | 89.47 % | 100.00 % | 100.00 % |
| modify.rs | 89.29 % | 100.00 % | 100.00 % |
| rollback.rs | 82.76 % | 100.00 % | 100.00 % |

## step

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| done.rs | 100.00 % | 100.00 % | 100.00 % |
| mod.rs | 100.00 % | 100.00 % | 100.00 % |
| placed.rs | 100.00 % | 100.00 % | 100.00 % |
| prepared.rs | 94.44 % | 100.00 % | 100.00 % |
| replaced.rs | 100.00 % | 100.00 % | 100.00 % |
| waiting.rs | 96.43 % | 100.00 % | 100.00 % |

## utils

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| missing_is_done.rs | 100.00 % | 100.00 % | 100.00 % |

## racine

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| builder.rs | 100.00 % | 100.00 % | 100.00 % |
| disk.rs | 98.31 % | 100.00 % | 98.54 % |
| journal.rs | 96.35 % | 100.00 % | 97.58 % |
| manager.rs | 98.26 % | 93.83 % | 97.93 % |
| private_file.rs | 95.89 % | 100.00 % | 100.00 % |
| support.rs | 96.00 % | 88.89 % | 93.33 % |

---

# runique_dsl

| | Régions | Fonctions | Lignes |
|---|---|---|---|
| **TOTAL** | **95.03 %** | **98.89 %** | **97.05 %** |

## parser

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| enum_def.rs | 95.02 % | 96.77 % | 98.77 % |
| enum_default.rs | 97.67 % | 100.00 % | 97.22 % |
| fk.rs | 100.00 % | 100.00 % | 100.00 % |
| form_field/attr_name.rs | 65.38 % | 100.00 % | 65.38 % |
| form_field/parse.rs | 94.88 % | 100.00 % | 98.44 % |
| form_field/size.rs | 99.00 % | 100.00 % | 100.00 % |
| form_field/suggest_type.rs | 100.00 % | 100.00 % | 100.00 % |
| form_field/to_field_def.rs | 96.86 % | 97.22 % | 98.10 % |
| form_field/validate_attrs.rs | 94.04 % | 100.00 % | 93.06 % |
| meta.rs | 97.20 % | 100.00 % | 100.00 % |
| model_input.rs | 94.46 % | 100.00 % | 98.24 % |
| pk.rs | 96.19 % | 100.00 % | 98.21 % |
| relation.rs | 90.07 % | 100.00 % | 90.70 % |
| sql_identifier.rs | 100.00 % | 100.00 % | 100.00 % |

## utils

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| assert_parses.rs | 71.43 % | 100.00 % | 66.67 % |

## racine

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| ast.rs | 100.00 % | 100.00 % | 100.00 % |
| column_type.rs | 98.42 % | 91.67 % | 98.32 % |
| extend.rs | 92.35 % | 87.50 % | 98.00 % |
| message.rs | 100.00 % | 100.00 % | 100.00 % |
| transform_name.rs | 100.00 % | 100.00 % | 100.00 % |
| types.rs | 93.57 % | 100.00 % | 91.76 % |
