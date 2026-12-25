# Couverture de tests — framework Runique

Snapshot du **2026-12-25** · commande : `cargo llvm-cov -p runique -p runique-cli -p runique_i18n -p runique_atomic -p runique_dsl --features runique/all-databases,runique/admin,runique/test-utils`

6 429 tests passés, 0 en échec, 5 ignorés.

| | Régions | Fonctions | Lignes |
|---|---|---|---|
| runique | 94.81 % | 95.82 % | 95.17 % |
| runique-cli | 97.01 % | 97.79 % | 97.47 % |
| runique_i18n | 94.02 % | 96.52 % | 95.48 % |
| runique_atomic | 97.64 % | 96.74 % | 98.14 % |
| runique_dsl | 96.10 % | 98.55 % | 97.94 % |
| **TOTAL** | **95.66 %** | **96.59 %** | **96.17 %** |

Évolution depuis le 2026-12-06 (régions, fonctions, lignes) :

- `runique` : 94.44 % → 94.81 %, 95.45 % → 95.82 %, 94.77 % → 95.17 % ;
- `runique-cli` : 96.29 % → 97.01 %, 96.53 % → 97.79 %, 96.31 % → 97.47 % ;
- `runique_i18n` : 93.93 % → 94.02 %, 96.40 % → 96.52 %, 95.39 % → 95.48 % ;
- `runique_atomic` : 97.64 % → 97.64 %, 96.74 % → 96.74 %, 98.14 % → 98.14 % ;
- `runique_dsl` : 95.03 % → 96.10 %, 98.89 % → 98.55 %, 97.05 % → 97.94 % ;
- total : 95.07 % → 95.66 %, 95.92 % → 96.59 %, 95.42 % → 96.17 %.

Depuis le snapshot précédent, `runique` a un dossier `component/`, et la partie `migration/` de `runique-cli` a gagné et renommé des fichiers : les chemins ne correspondent plus tous à ceux du 2026-12-06.

---

# runique

| | Régions | Fonctions | Lignes |
|---|---|---|---|
| **TOTAL** | **94.81 %** | **95.82 %** | **95.17 %** |

## admin

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| builder/bulk_form.rs | 100.00 % | 100.00 % | 100.00 % |
| builder/confirm_form.rs | 100.00 % | 100.00 % | 100.00 % |
| builder/form.rs | 100.00 % | 100.00 % | 100.00 % |
| builder/list.rs | 99.24 % | 100.00 % | 98.85 % |
| builder/model_admin.rs | 95.69 % | 100.00 % | 95.77 % |
| builder/registered.rs | 91.76 % | 93.88 % | 90.62 % |
| builder/site.rs | 98.05 % | 100.00 % | 99.19 % |
| config/settings.rs | 97.30 % | 93.75 % | 96.74 % |
| middleware/access.rs | 92.95 % | 98.63 % | 94.86 % |
| router/account/memberships.rs | 71.23 % | 80.00 % | 78.57 % |
| router/account/reset_password.rs | 87.56 % | 92.31 % | 90.08 % |
| router/account/summary.rs | 95.15 % | 100.00 % | 98.48 % |
| router/context.rs | 97.70 % | 97.30 % | 97.49 % |
| router/crud/bulk.rs | 89.39 % | 100.00 % | 95.24 % |
| router/crud/create.rs | 90.68 % | 100.00 % | 87.84 % |
| router/crud/delete.rs | 91.07 % | 100.00 % | 93.94 % |
| router/crud/detail.rs | 93.06 % | 95.45 % | 94.31 % |
| router/crud/edit.rs | 96.81 % | 100.00 % | 96.00 % |
| router/crud/list.rs | 97.12 % | 95.65 % | 98.01 % |
| router/history.rs | 91.73 % | 96.43 % | 96.03 % |
| router/mod.rs | 96.05 % | 100.00 % | 97.27 % |
| router/path/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| router/permission/rank.rs | 91.98 % | 100.00 % | 92.92 % |
| router/permission/rights.rs | 94.08 % | 95.83 % | 95.91 % |
| router/permission/transfer.rs | 86.04 % | 90.00 % | 87.10 % |
| router/routes.rs | 95.92 % | 94.74 % | 97.22 % |
| template/calls.rs | 98.93 % | 100.00 % | 99.47 % |
| template/closed.rs | 100.00 % | 100.00 % | 100.00 % |
| template/keys.rs | 98.91 % | 100.00 % | 100.00 % |
| template/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| template/page.rs | 100.00 % | 100.00 % | 100.00 % |
| template/stylesheet.rs | 97.28 % | 100.00 % | 96.68 % |
| template/trial.rs | 98.79 % | 98.65 % | 98.74 % |
| translation/mod.rs | 76.19 % | 66.67 % | 76.92 % |

## app

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| builder/build.rs | 95.57 % | 100.00 % | 94.89 % |
| builder/checks.rs | 93.85 % | 100.00 % | 91.74 % |
| builder/mod.rs | 84.25 % | 84.21 % | 87.59 % |
| builder/routes.rs | 96.98 % | 95.92 % | 97.19 % |
| builder/start.rs | 89.50 % | 100.00 % | 87.61 % |
| builder/static_files.rs | 94.79 % | 100.00 % | 95.45 % |
| builder/templates.rs | 94.74 % | 83.33 % | 97.96 % |
| runique_app.rs | 83.54 % | 100.00 % | 84.80 % |
| staging/admin.rs | 93.47 % | 97.53 % | 94.07 % |
| staging/applicator.rs | 97.46 % | 100.00 % | 98.31 % |
| staging/core.rs | 78.21 % | 90.00 % | 81.82 % |
| staging/middleware.rs | 87.38 % | 81.48 % | 86.26 % |
| staging/shared_route.rs | 100.00 % | 100.00 % | 100.00 % |
| staging/statics.rs | 72.22 % | 75.00 % | 77.27 % |

## auth

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| current_user.rs | 100.00 % | 100.00 % | 100.00 % |
| form.rs | 100.00 % | 100.00 % | 100.00 % |
| gate/change.rs | 99.19 % | 97.53 % | 98.53 % |
| gate/check.rs | 97.37 % | 98.04 % | 98.52 % |
| gate/decide.rs | 98.98 % | 100.00 % | 99.11 % |
| gate/membership.rs | 97.78 % | 100.00 % | 100.00 % |
| gate/proof.rs | 100.00 % | 100.00 % | 100.00 % |
| gate/rank.rs | 97.50 % | 100.00 % | 97.96 % |
| gate/refusal.rs | 100.00 % | 100.00 % | 100.00 % |
| gate/rights_grid.rs | 98.83 % | 100.00 % | 99.80 % |
| gate/save.rs | 97.75 % | 98.35 % | 98.78 % |
| gate/test_support.rs | 100.00 % | 100.00 % | 100.00 % |
| gate/transfer.rs | 96.91 % | 100.00 % | 98.55 % |
| gate/write.rs | 96.49 % | 98.55 % | 98.05 % |
| guard.rs | 92.60 % | 96.43 % | 94.15 % |
| history.rs | 96.80 % | 100.00 % | 96.51 % |
| meta.rs | 68.42 % | 66.67 % | 64.00 % |
| migrations_table.rs | 99.21 % | 95.83 % | 99.27 % |
| password.rs | 87.05 % | 98.28 % | 87.97 % |
| permissions/group.rs | 81.40 % | 50.00 % | 71.43 % |
| permissions/group_rights.rs | 0.00 % | 0.00 % | 0.00 % |
| permissions/mod.rs | 97.23 % | 100.00 % | 95.95 % |
| permissions/rank.rs | 100.00 % | 100.00 % | 100.00 % |
| permissions/rights.rs | 100.00 % | 100.00 % | 100.00 % |
| permissions/user_groups.rs | 100.00 % | 100.00 % | 100.00 % |
| session.rs | 84.67 % | 77.27 % | 81.62 % |
| user.rs | 88.26 % | 89.29 % | 85.95 % |
| user_trait.rs | 100.00 % | 100.00 % | 100.00 % |

## component

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| admin.rs | 100.00 % | 100.00 % | 100.00 % |
| block.rs | 96.24 % | 90.00 % | 97.01 % |
| body.rs | 95.77 % | 87.50 % | 97.62 % |
| form.rs | 100.00 % | 100.00 % | 100.00 % |
| mod.rs | 98.39 % | 100.00 % | 99.56 % |
| model.rs | 96.95 % | 100.00 % | 98.76 % |
| source.rs | 98.24 % | 100.00 % | 98.91 % |

## config

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| app.rs | 100.00 % | 100.00 % | 100.00 % |
| env.rs | 97.97 % | 96.55 % | 97.69 % |
| security.rs | 98.51 % | 93.75 % | 99.08 % |
| server.rs | 100.00 % | 100.00 % | 100.00 % |
| static_files.rs | 97.84 % | 93.33 % | 98.29 % |

## db

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| adb.rs | 73.91 % | 70.59 % | 73.81 % |
| builder.rs | 100.00 % | 100.00 % | 100.00 % |
| config.rs | 96.25 % | 100.00 % | 95.23 % |
| engine.rs | 100.00 % | 100.00 % | 100.00 % |
| sql_dialect.rs | 93.08 % | 92.59 % | 94.08 % |
| test_db.rs | 70.37 % | 60.00 % | 65.22 % |
| write.rs | 100.00 % | 100.00 % | 100.00 % |

## engine

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| core.rs | 98.04 % | 100.00 % | 98.85 % |
| page_defaults.rs | 100.00 % | 100.00 % | 100.00 % |

## errors

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| app_error.rs | 89.19 % | 100.00 % | 91.53 % |
| build.rs | 86.67 % | 100.00 % | 88.43 % |
| context.rs | 96.31 % | 100.00 % | 96.69 % |
| debug_page.rs | 96.84 % | 100.00 % | 100.00 % |
| error.rs | 84.98 % | 100.00 % | 89.32 % |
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
| config/field_config.rs | 92.79 % | 100.00 % | 100.00 % |
| config/limit.rs | 100.00 % | 100.00 % | 100.00 % |
| constants.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column_value.rs | 95.06 % | 92.68 % | 96.75 % |
| data/form_data.rs | 97.22 % | 92.31 % | 98.00 % |
| data/save.rs | 97.87 % | 100.00 % | 96.43 % |
| database_error.rs | 88.75 % | 90.91 % | 92.10 % |
| fields/binary.rs | 96.63 % | 95.24 % | 96.34 % |
| fields/boolean.rs | 100.00 % | 100.00 % | 100.00 % |
| fields/choice.rs | 100.00 % | 100.00 % | 100.00 % |
| fields/datetime.rs | 92.00 % | 100.00 % | 95.06 % |
| fields/file.rs | 97.78 % | 97.03 % | 97.21 % |
| fields/hidden.rs | 81.31 % | 75.00 % | 76.62 % |
| fields/media.rs | 94.13 % | 94.74 % | 92.46 % |
| fields/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| fields/number.rs | 97.60 % | 100.00 % | 98.47 % |
| fields/special.rs | 95.31 % | 93.55 % | 96.95 % |
| fields/text.rs | 90.58 % | 94.44 % | 92.90 % |
| form.rs | 90.31 % | 96.26 % | 92.32 % |
| generic.rs | 95.43 % | 100.00 % | 98.70 % |
| prisme/aegis.rs | 88.03 % | 83.33 % | 82.50 % |
| prisme/extractor.rs | 88.16 % | 96.77 % | 90.22 % |
| prisme/multipart.rs | 95.78 % | 96.58 % | 93.73 % |
| prisme/refusal.rs | 100.00 % | 100.00 % | 100.00 % |
| renderer.rs | 80.00 % | 85.71 % | 86.29 % |
| traits/form_entity.rs | 100.00 % | 100.00 % | 100.00 % |
| traits/form_field.rs | 97.01 % | 97.06 % | 97.17 % |
| traits/model_form.rs | 100.00 % | 100.00 % | 100.00 % |
| traits/runique_form.rs | 74.32 % | 81.82 % | 75.60 % |
| validation_form/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| validation_form/write.rs | 81.69 % | 93.33 % | 84.00 % |
| validator.rs | 85.59 % | 100.00 % | 86.11 % |

## http

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| context.rs | 93.33 % | 100.00 % | 100.00 % |
| extension.rs | 100.00 % | 100.00 % | 100.00 % |
| og_image.rs | 100.00 % | 100.00 % | 100.00 % |
| request.rs | 94.45 % | 92.31 % | 93.86 % |
| url_params.rs | 100.00 % | 100.00 % | 100.00 % |

## log

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| admin.rs | 100.00 % | 100.00 % | 100.00 % |
| auth.rs | 85.71 % | 80.00 % | 85.00 % |
| builder.rs | 90.32 % | 85.71 % | 90.00 % |
| db.rs | 100.00 % | 100.00 % | 100.00 % |
| errors.rs | 100.00 % | 100.00 % | 100.00 % |
| file_format.rs | 95.97 % | 100.00 % | 98.68 % |
| forms.rs | 90.32 % | 85.71 % | 90.00 % |
| init.rs | 100.00 % | 100.00 % | 100.00 % |
| mailer.rs | 100.00 % | 100.00 % | 100.00 % |
| middleware.rs | 100.00 % | 100.00 % | 100.00 % |
| migration.rs | 100.00 % | 100.00 % | 100.00 % |
| mod.rs | 97.31 % | 99.12 % | 98.03 % |
| output.rs | 93.97 % | 100.00 % | 96.20 % |
| session.rs | 100.00 % | 100.00 % | 100.00 % |
| subprocess.rs | 100.00 % | 100.00 % | 100.00 % |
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
| config/cors_config.rs | 89.60 % | 95.24 % | 91.11 % |
| config/csp_config.rs | 100.00 % | 100.00 % | 100.00 % |
| config/csp_sources.rs | 100.00 % | 100.00 % | 100.00 % |
| config/extensions.rs | 100.00 % | 100.00 % | 100.00 % |
| config/host_config.rs | 100.00 % | 100.00 % | 100.00 % |
| config/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| config/permissions_policy_config.rs | 100.00 % | 100.00 % | 100.00 % |
| config/trusted_proxies_config.rs | 96.88 % | 100.00 % | 99.11 % |
| dev/cache.rs | 100.00 % | 100.00 % | 100.00 % |
| errors/error.rs | 94.11 % | 96.15 % | 94.05 % |
| lang/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| lang/routes.rs | 98.13 % | 100.00 % | 99.23 % |
| security/allowed_hosts.rs | 96.00 % | 95.24 % | 95.81 % |
| security/anti_bot.rs | 94.67 % | 100.00 % | 97.67 % |
| security/csp.rs | 97.23 % | 92.59 % | 98.07 % |
| security/csp_header.rs | 100.00 % | 100.00 % | 100.00 % |
| security/csrf.rs | 90.38 % | 93.10 % | 88.61 % |
| security/open_redirect.rs | 97.13 % | 100.00 % | 96.73 % |
| security/permissions_policy.rs | 100.00 % | 100.00 % | 100.00 % |
| security/rate_limit.rs | 96.33 % | 97.06 % | 96.98 % |
| security/trusted_proxies.rs | 99.51 % | 100.00 % | 99.56 % |
| session/auth.rs | 96.25 % | 100.00 % | 95.83 % |
| session/cleaning_store.rs | 93.32 % | 95.56 % | 92.31 % |
| session/freed_memory.rs | 0.00 % | 0.00 % | 0.00 % |
| session/session_db.rs | 90.71 % | 96.00 % | 85.64 % |
| session/ttl_upgrade.rs | 100.00 % | 100.00 % | 100.00 % |

## router

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| register_url.rs | 87.02 % | 64.71 % | 89.66 % |
| router_ext.rs | 100.00 % | 100.00 % | 100.00 % |
| routes.rs | 96.99 % | 86.96 % | 95.80 % |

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
| column.rs | 77.09 % | 84.71 % | 86.44 % |
| foreign_key.rs | 100.00 % | 100.00 % | 100.00 % |
| hooks.rs | 100.00 % | 100.00 % | 100.00 % |
| index.rs | 100.00 % | 100.00 % | 100.00 % |
| mod.rs | 94.29 % | 96.08 % | 93.77 % |
| pk.rs | 100.00 % | 100.00 % | 100.00 % |
| primary_key.rs | 82.35 % | 85.71 % | 84.85 % |

## security

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| constants.rs | 100.00 % | 100.00 % | 100.00 % |
| csp_nonce.rs | 100.00 % | 100.00 % | 100.00 % |
| csrf.rs | 96.53 % | 95.83 % | 96.00 % |
| escape.rs | 100.00 % | 100.00 % | 100.00 % |
| password.rs | 92.98 % | 87.42 % | 91.29 % |
| reset_token/entity.rs | 92.86 % | 100.00 % | 100.00 % |
| reset_token/mod.rs | 81.62 % | 100.00 % | 86.73 % |
| sanitizer.rs | 99.10 % | 100.00 % | 99.18 % |
| session_cipher.rs | 98.84 % | 100.00 % | 100.00 % |

## templates

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| constants.rs | 100.00 % | 100.00 % | 100.00 % |
| contrib.rs | 100.00 % | 100.00 % | 100.00 % |
| form.rs | 93.00 % | 96.88 % | 91.10 % |
| integrity.rs | 95.45 % | 100.00 % | 100.00 % |
| loader.rs | 97.10 % | 98.04 % | 97.43 % |
| static_tera.rs | 96.95 % | 97.73 % | 95.85 % |
| url.rs | 95.24 % | 90.91 % | 97.06 % |

## utils

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| aliases/helpers.rs | 69.23 % | 66.67 % | 66.67 % |
| by_field_name.rs | 96.00 % | 100.00 % | 94.12 % |
| closest.rs | 100.00 % | 100.00 % | 100.00 % |
| debug_templates_dirs.rs | 100.00 % | 100.00 % | 100.00 % |
| dev_templates.rs | 100.00 % | 100.00 % | 100.00 % |
| files_or_answer.rs | 100.00 % | 100.00 % | 100.00 % |
| hashed.rs | 50.00 % | 50.00 % | 57.14 % |
| multipart_request.rs | 100.00 % | 100.00 % | 100.00 % |
| owned_pairs.rs | 100.00 % | 100.00 % | 100.00 % |
| read_text_field.rs | 100.00 % | 100.00 % | 100.00 % |
| render_group.rs | 100.00 % | 100.00 % | 100.00 % |
| response_text.rs | 100.00 % | 100.00 % | 100.00 % |
| row_key.rs | 97.77 % | 100.00 % | 100.00 % |
| same_line_count.rs | 100.00 % | 100.00 % | 100.00 % |
| sqlite_with.rs | 86.67 % | 100.00 % | 100.00 % |
| tera_error_template.rs | 100.00 % | 100.00 % | 100.00 % |
| test_dir.rs | 100.00 % | 100.00 % | 100.00 % |
| ticked_boxes.rs | 100.00 % | 100.00 % | 100.00 % |
| upload_failed.rs | 75.00 % | 100.00 % | 100.00 % |
| with_primary_key.rs | 100.00 % | 100.00 % | 100.00 % |

---

# runique-cli

| | Régions | Fonctions | Lignes |
|---|---|---|---|
| **TOTAL** | **97.01 %** | **97.79 %** | **97.47 %** |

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
| apply/display/mod.rs | 99.29 % | 100.00 % | 99.56 % |
| apply/display/refused.rs | 100.00 % | 100.00 % | 100.00 % |
| apply/display/run_repaired.rs | 100.00 % | 100.00 % | 100.00 % |
| apply/display/show_applied.rs | 100.00 % | 100.00 % | 100.00 % |
| apply/transmit/crate_dir.rs | 100.00 % | 100.00 % | 100.00 % |
| apply/transmit/hand_over.rs | 85.71 % | 100.00 % | 65.00 % |
| apply/transmit/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| collect_data/env/configuration.rs | 100.00 % | 100.00 % | 100.00 % |
| collect_data/env/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| collect_data/env/of_project.rs | 100.00 % | 100.00 % | 100.00 % |
| collect_data/metadata/cargo_metadata.rs | 78.95 % | 75.00 % | 67.65 % |
| collect_data/metadata/host_triple.rs | 96.97 % | 100.00 % | 100.00 % |
| collect_data/metadata/migration_package.rs | 100.00 % | 100.00 % | 100.00 % |
| collect_data/metadata/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| collect_data/metadata/runique_features_of_manifest.rs | 100.00 % | 100.00 % | 100.00 % |
| mod.rs | 94.09 % | 100.00 % | 94.12 % |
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
| builder_data/delete/apply/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/delete/collect_data/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/delete/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/delete/treat/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/delete/validate/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/apply/compared/enums.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/apply/compared/extensions.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/apply/compared/tables.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/apply/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/models/entities_folder.rs | 98.32 % | 100.00 % | 98.95 % |
| builder_data/read/collect_data/models/macro_collector.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/models/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/models/parse_extend_blocks_from_source.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/models/read_extend_blocks.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/models/read_models.rs | 98.15 % | 100.00 % | 97.22 % |
| builder_data/read/collect_data/models/read_rust_files.rs | 89.47 % | 100.00 % | 90.91 % |
| builder_data/read/collect_data/models/read_rust_tree.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/models/rust_files.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/models/rust_tree.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/models/scan_extend_blocks.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/models/scan_models.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/enum_snapshot_dir.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/enum_snapshot_file_path.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/extend_snapshot_dir.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/extend_snapshot_file_path.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/extended_tables.rs | 93.33 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/former_snapshot_dir.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/parse_create_file.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/read_all.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/read_all_enum_snapshots.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/read_all_snapshots.rs | 98.64 % | 100.00 % | 99.33 % |
| builder_data/read/collect_data/snapshots/read_enum_snapshots.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/read_extend.rs | 91.67 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/read_extend_snapshots.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/read_snapshot.rs | 87.50 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/records_lengths.rs | 85.71 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/snapshot_dir.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/snapshot_file_path.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/snapshots/table_snapshot_on_disk.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/collect_data/state/mod.rs | 99.51 % | 100.00 % | 99.22 % |
| builder_data/read/collect_data/status/mod.rs | 96.55 % | 100.00 % | 100.00 % |
| builder_data/read/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/adopt_extension_lengths.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/adopt_lengths.rs | 90.91 % | 100.00 % | 100.00 % |
| builder_data/read/treat/col_type.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/collect_chain.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/collect_method_names.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/collect_str_args.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/column_of_def.rs | 93.27 % | 91.67 % | 94.83 % |
| builder_data/read/treat/db_columns.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/decl_to_column.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/declared_renames.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/enum_values.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/enums_of_schemas.rs | 94.12 % | 100.00 % | 96.67 % |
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
| builder_data/read/treat/extract_seaorm_fk.rs | 99.11 % | 100.00 % | 98.11 % |
| builder_data/read/treat/extract_seaorm_index.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/extract_str_from_call.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/fill.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/find_enum.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/get_root_expr.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/is_column_def.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/list_tables.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/merge_extend_schemas.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/method_names_in_expr.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/model_to_parsed_schema.rs | 99.37 % | 100.00 % | 100.00 % |
| builder_data/read/treat/models.rs | 99.58 % | 100.00 % | 99.67 % |
| builder_data/read/treat/parse_enum_snapshot.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/parse_model_from_source.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/parse_seaorm_source.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/pause.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/previous_enums.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/treat/sea_orm_visitor.rs | 76.80 % | 72.73 % | 83.33 % |
| builder_data/read/treat/without_lengths.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/validate/parallel/check_parallel.rs | 97.53 % | 100.00 % | 100.00 % |
| builder_data/read/validate/parallel/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/validate/parallel/started_from.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/validate/unknown/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/validate/unreadable/enums_of.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/validate/unreadable/files.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/validate/unreadable/located.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/validate/unreadable/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/validate/unreadable/models.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/read/validate/waiting/mod.rs | 98.57 % | 85.71 % | 98.63 % |
| builder_data/rename/apply/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/rename/collect_data/mod.rs | 97.73 % | 93.75 % | 97.56 % |
| builder_data/rename/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/rename/treat/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/rename/validate/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/rename/validate/name_too_long/long_names.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/update/apply/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/update/collect_data/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/update/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/update/treat/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| builder_data/update/validate/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| data/alter_table.rs | 100.00 % | 100.00 % | 100.00 % |
| data/by_manager.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/by_name.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/col_type_method.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/create/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/create/one_value.rs | 97.96 % | 100.00 % | 97.66 % |
| data/column/create/write.rs | 98.48 % | 100.00 % | 99.29 % |
| data/column/default_of.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/delete/execute.rs | 95.83 % | 100.00 % | 100.00 % |
| data/column/delete/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/delete/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/drop_unique/execute.rs | 86.67 % | 100.00 % | 87.50 % |
| data/column/drop_unique/mysql.rs | 93.75 % | 100.00 % | 100.00 % |
| data/column/drop_unique/postgres.rs | 96.15 % | 100.00 % | 100.00 % |
| data/column/drop_unique/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/fill_empty_rows/execute.rs | 98.34 % | 100.00 % | 100.00 % |
| data/column/fill_empty_rows/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/fill_rows.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/rename/check.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/rename/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/rename/now.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/rename/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/render_column_def.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/text_default.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/update/cast.rs | 94.68 % | 100.00 % | 91.08 % |
| data/column/update/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/column/update/redefined.rs | 97.75 % | 100.00 % | 98.41 % |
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
| data/enum_value/create/postgres.rs | 94.44 % | 100.00 % | 100.00 % |
| data/enum_value/create/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_value/delete/array_rows.rs | 98.18 % | 100.00 % | 100.00 % |
| data/enum_value/delete/execute.rs | 90.91 % | 100.00 % | 100.00 % |
| data/enum_value/delete/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_value/delete/list_table.rs | 95.00 % | 100.00 % | 100.00 % |
| data/enum_value/delete/postgres.rs | 92.65 % | 100.00 % | 96.88 % |
| data/enum_value/delete/rows.rs | 96.00 % | 100.00 % | 100.00 % |
| data/enum_value/delete/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_value/not_in.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_value/place_list.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_value/remove/execute.rs | 88.79 % | 100.00 % | 94.74 % |
| data/enum_value/remove/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_value/rename/execute.rs | 93.75 % | 100.00 % | 100.00 % |
| data/enum_value/rename/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_value/rename/postgres.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_value/rename/text.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_value/rename/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/enum_value/replace_type.rs | 96.26 % | 100.00 % | 100.00 % |
| data/index/create/check.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/create/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/create/statement.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/create/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/delete/execute.rs | 88.89 % | 100.00 % | 91.67 % |
| data/index/delete/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/delete/snapshot_index.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/delete/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/index_identity.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/redefined.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/rename/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/rename/rename_index.rs | 100.00 % | 100.00 % | 100.00 % |
| data/index/rename/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/add_in_place.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/create/check.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/create/cycle_keys.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/create/execute.rs | 84.62 % | 100.00 % | 90.91 % |
| data/key/create/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/create/place.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/create/snapshot_key.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/create/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/delete/by_name.rs | 84.62 % | 100.00 % | 85.71 % |
| data/key/delete/cycle_keys.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/delete/execute.rs | 88.89 % | 100.00 % | 91.67 % |
| data/key/delete/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/delete/place.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/delete/snapshot_key.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/delete/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/drop_in_place.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/drop_statement.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/fk_constraint_name.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/key_identity.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/key_now.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/parsed_fk.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/rename/check.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/rename/execute.rs | 80.00 % | 100.00 % | 92.31 % |
| data/key/rename/find.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/rename/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/render_fk_create.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/statement.rs | 100.00 % | 100.00 % | 100.00 % |
| data/key/supported.rs | 100.00 % | 100.00 % | 100.00 % |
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
| data/table/parsed_schema.rs | 100.00 % | 100.00 % | 100.00 % |
| data/table/rebuild/bare.rs | 100.00 % | 100.00 % | 100.00 % |
| data/table/rebuild/definition.rs | 97.10 % | 100.00 % | 98.23 % |
| data/table/rebuild/execute.rs | 100.00 % | 100.00 % | 100.00 % |
| data/table/rebuild/holds_in_place.rs | 93.75 % | 100.00 % | 100.00 % |
| data/table/rebuild/refused.rs | 71.70 % | 100.00 % | 78.57 % |
| data/table/rebuild/remake.rs | 88.79 % | 75.00 % | 97.22 % |
| data/table/rebuild/run_kept.rs | 88.24 % | 100.00 % | 93.75 % |
| data/table/rebuild/stored.rs | 84.92 % | 100.00 % | 92.92 % |
| data/table/rebuild/uuids.rs | 85.38 % | 75.00 % | 95.18 % |
| data/table/rename/check.rs | 100.00 % | 100.00 % | 100.00 % |
| data/table/rename/find.rs | 94.12 % | 88.89 % | 95.83 % |
| data/table/rename/name_at.rs | 100.00 % | 100.00 % | 100.00 % |
| data/table/rename/rename_table.rs | 100.00 % | 100.00 % | 100.00 % |
| data/table/rename/renamed_table_marker.rs | 100.00 % | 100.00 % | 100.00 % |
| data/table/rename/write.rs | 100.00 % | 100.00 % | 100.00 % |
| data/unless_sqlite.rs | 100.00 % | 100.00 % | 100.00 % |
| down/collect_data/from_master/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| down/collect_data/instructions/down_visitor.rs | 86.13 % | 100.00 % | 92.35 % |
| down/collect_data/instructions/mod.rs | 95.73 % | 86.67 % | 97.96 % |
| down/collect_data/recover/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| down/collect_data/rows/mod.rs | 88.06 % | 84.21 % | 93.33 % |
| down/collect_data/status/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| down/mod.rs | 86.79 % | 100.00 % | 93.33 % |
| down/treat/answers/mod.rs | 97.14 % | 100.00 % | 97.85 % |
| down/treat/ask_in_terminal/mod.rs | 0.00 % | 0.00 % | 0.00 % |
| down/treat/database/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| down/validate/mod.rs | 98.89 % | 100.00 % | 98.41 % |
| orchestrator/builder_order/apply/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/collect_data/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/from_point/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/order/creation_order.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/order/dependency_order.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/order/drop_order.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/order/existing_order.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/order/file_changes.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/order/renamed_files.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/order/renamed_order.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/order/run_files.rs | 99.38 % | 100.00 % | 99.21 % |
| orchestrator/builder_order/treat/order/run_order.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/order/sort_order.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/order/stage.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/treat/order/timestamp.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/builder_order/validate/destructive/mod.rs | 97.63 % | 92.31 % | 98.52 % |
| orchestrator/builder_order/validate/key_targets.rs | 93.29 % | 84.21 % | 94.50 % |
| orchestrator/builder_order/validate/mod.rs | 97.56 % | 100.00 % | 96.43 % |
| orchestrator/builder_order/validate/not_indexed.rs | 95.65 % | 77.78 % | 97.56 % |
| orchestrator/builder_order/validate/postgres_only.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/collect_data/answers/diff.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/collect_data/answers/mod.rs | 98.57 % | 100.00 % | 100.00 % |
| orchestrator/collect_data/from_master/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/collect_data/recover/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/collect_data/route/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/collect_data/transmit/mod.rs | 96.00 % | 100.00 % | 100.00 % |
| orchestrator/journalize/journal/mod.rs | 97.30 % | 100.00 % | 97.14 % |
| orchestrator/journalize/write_files/commit_plan.rs | 96.77 % | 100.00 % | 100.00 % |
| orchestrator/journalize/write_files/mod.rs | 83.33 % | 100.00 % | 100.00 % |
| orchestrator/mod.rs | 96.88 % | 100.00 % | 100.00 % |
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
| orchestrator/treat/build/builder/mod.rs | 99.79 % | 95.45 % | 99.70 % |
| orchestrator/treat/build/builder/modify_column.rs | 100.00 % | 100.00 % | 100.00 % |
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
| orchestrator/treat/build/generate_enum_drop_file.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/generate_enum_rename_file.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/instruction/borrowed.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/instruction/chain.rs | 100.00 % | 100.00 % | 100.00 % |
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
| orchestrator/treat/build/seaorm_enum_drop_module_name.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/seaorm_enum_extend_module_name.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/seaorm_enum_rename_module_name.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/seaorm_extend_file_path.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/seaorm_extend_module_name.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/seaorm_rename_module_name.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/wrap_in_file.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/build/written.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/treat/replace_waiting.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/validate/existing/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/validate/folder/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| orchestrator/validate/folder/planned_entities_mod.rs | 98.67 % | 100.00 % | 99.49 % |
| orchestrator/validate/folder/planned_lib.rs | 100.00 % | 100.00 % | 100.00 % |
| runtime/engine/mod.rs | 94.55 % | 87.50 % | 97.37 % |
| runtime/engine/postgres.rs | 93.48 % | 100.00 % | 92.59 % |
| runtime/launch.rs | 98.76 % | 94.87 % | 98.39 % |
| runtime/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| status/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| types.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/applied_renames.rs | 98.09 % | 98.31 % | 96.82 % |
| up/apply/dropped_table.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/enum_target.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/journal/mod.rs | 87.50 % | 100.00 % | 100.00 % |
| up/apply/migration_target.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/prepare/batch.rs | 97.70 % | 100.00 % | 98.51 % |
| up/apply/prepare/drop_unused_enum_snapshots.rs | 98.02 % | 100.00 % | 99.43 % |
| up/apply/prepare/enum_snapshot_upgrades.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/prepare/extend_snapshot_content.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/prepare/generate_enum_snapshot_file.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/prepare/generate_snapshot_file.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/prepare/moved_table_snapshots.rs | 98.33 % | 100.00 % | 98.57 % |
| up/apply/prepare/snapshot_upgrades.rs | 100.00 % | 100.00 % | 100.00 % |
| up/apply/prepare/tables_following_their_enums.rs | 96.77 % | 100.00 % | 100.00 % |
| up/apply/prepare/without_lengths.rs | 92.86 % | 100.00 % | 100.00 % |
| up/apply/record_applied.rs | 99.67 % | 100.00 % | 100.00 % |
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
| up/validate/mod.rs | 98.41 % | 100.00 % | 100.00 % |
| utils/action_and_name.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/brought_in_line.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/couple.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/couples_where.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/cycle_keys.rs | 98.51 % | 100.00 % | 100.00 % |
| utils/engine_of_backend.rs | 94.44 % | 100.00 % | 93.33 % |
| utils/enum_name_of.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/error_file/error_files.rs | 99.40 % | 100.00 % | 99.11 % |
| utils/error_file/errors_dir.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/error_file/file_name.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/error_file/previous_files.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/error_file/same_name.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/following_renamed_enums.rs | 93.90 % | 91.67 % | 94.78 % |
| utils/given_values/given_value.rs | 97.22 % | 100.00 % | 100.00 % |
| utils/given_values/mod.rs | 86.67 % | 90.00 % | 88.89 % |
| utils/has_rows.rs | 93.33 % | 100.00 % | 100.00 % |
| utils/journal/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/launch/launch_crate.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/launch/migration_record.rs | 90.77 % | 100.00 % | 100.00 % |
| utils/launch/mod.rs | 92.68 % | 66.67 % | 97.22 % |
| utils/launch/run_migrator.rs | 84.67 % | 100.00 % | 93.07 % |
| utils/lib_file/extract_box_entries.rs | 100.00 % | 100.00 % | 100.00 % |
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
| utils/migration_status/collect_data/mod.rs | 98.36 % | 100.00 % | 100.00 % |
| utils/migration_status/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/migration_status/read_by_url.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/migration_status/read_known.rs | 98.68 % | 100.00 % | 100.00 % |
| utils/migration_status/refuse_unknown.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/migration_status/treat/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/migration_status/validate/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/module_file_path.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/module_name.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/module_target.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/mysql_indexes.rs | 91.48 % | 100.00 % | 98.35 % |
| utils/not_in.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/of_table.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/picked.rs | 84.85 % | 75.00 % | 82.35 % |
| utils/placed.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/read_or_refuse.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/recover/repair_interrupted_crate.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/recover/repair_interrupted_run.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/recover/repair_interrupted_run_with_entities.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/recover/repaired.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/refuse_long_names.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/rename_steps.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/snapshot_of.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/destructive/treat/decimal_may_shrink.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/destructive/treat/destructive.rs | 95.09 % | 100.00 % | 92.16 % |
| utils/treat/destructive/treat/destructive_items.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/destructive/treat/follows_pause.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/destructive/treat/length_may_shrink.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/destructive/treat/of_update.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/destructive/validate/check_destructive.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/destructive/validate/console.rs | 7.69 % | 28.57 % | 12.00 % |
| utils/treat/destructive/validate/enum_value_without_change.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/destructive/validate/refuse_if_any.rs | 93.33 % | 100.00 % | 93.33 % |
| utils/treat/down/inverse.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/down/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/treat/up/mod.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/valid_renames.rs | 100.00 % | 100.00 % | 100.00 % |
| utils/write_files/mod.rs | 100.00 % | 100.00 % | 100.00 % |

## new_project

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| mod.rs | 90.99 % | 96.77 % | 88.42 % |

## table_runique

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| admin_table.rs | 100.00 % | 100.00 % | 100.00 % |
| eihwaz_groupes.rs | 100.00 % | 100.00 % | 100.00 % |
| eihwaz_groupes_droits.rs | 100.00 % | 100.00 % | 100.00 % |
| eihwaz_history.rs | 100.00 % | 100.00 % | 100.00 % |
| eihwaz_indexes.rs | 100.00 % | 100.00 % | 100.00 % |
| eihwaz_migration.rs | 100.00 % | 100.00 % | 100.00 % |
| eihwaz_reset_tokens.rs | 100.00 % | 100.00 % | 100.00 % |
| eihwaz_sessions.rs | 100.00 % | 100.00 % | 100.00 % |
| eihwaz_users.rs | 100.00 % | 100.00 % | 100.00 % |
| eihwaz_users_groupes.rs | 100.00 % | 100.00 % | 100.00 % |
| migrations_table.rs | 100.00 % | 100.00 % | 100.00 % |

## utils

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| env_lookup.rs | 100.00 % | 100.00 % | 100.00 % |
| init_migrate.rs | 99.51 % | 95.65 % | 99.29 % |
| lock.rs | 94.02 % | 92.31 % | 94.70 % |
| mod.rs | 100.00 % | 100.00 % | 100.00 % |
| packages_named.rs | 100.00 % | 100.00 % | 100.00 % |
| password.rs | 96.00 % | 92.73 % | 94.39 % |
| refusal.rs | 100.00 % | 100.00 % | 100.00 % |
| user_pk_reference.rs | 100.00 % | 100.00 % | 100.00 % |

## racine

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| create_superuser.rs | 92.22 % | 89.47 % | 91.93 % |
| main.rs | 0.00 % | 0.00 % | 0.00 % |
| test_runner.rs | 97.29 % | 98.97 % | 97.72 % |
| versions.rs | 100.00 % | 100.00 % | 100.00 % |

---

# runique_i18n

| | Régions | Fonctions | Lignes |
|---|---|---|---|
| **TOTAL** | **94.02 %** | **96.52 %** | **95.48 %** |

## racine

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| project.rs | 89.98 % | 94.29 % | 92.42 % |
| switch_lang.rs | 98.20 % | 97.50 % | 98.07 % |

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
| **TOTAL** | **96.10 %** | **98.55 %** | **97.94 %** |

## parser

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| enum_def.rs | 95.32 % | 97.14 % | 98.89 % |
| enum_default.rs | 98.09 % | 100.00 % | 97.54 % |
| fk.rs | 100.00 % | 100.00 % | 100.00 % |
| form_field/attr_name.rs | 70.37 % | 100.00 % | 70.37 % |
| form_field/parse.rs | 95.11 % | 100.00 % | 98.48 % |
| form_field/size.rs | 99.00 % | 100.00 % | 100.00 % |
| form_field/suggest_type.rs | 100.00 % | 100.00 % | 100.00 % |
| form_field/to_field_def.rs | 96.89 % | 97.22 % | 98.11 % |
| form_field/validate_attrs.rs | 95.34 % | 100.00 % | 94.83 % |
| meta.rs | 97.75 % | 100.00 % | 100.00 % |
| model_input.rs | 96.20 % | 98.73 % | 98.90 % |
| pk.rs | 97.93 % | 100.00 % | 98.94 % |
| relation.rs | 95.38 % | 96.97 % | 96.43 % |
| sql_identifier.rs | 100.00 % | 100.00 % | 100.00 % |

## utils

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| assert_parses.rs | 71.43 % | 100.00 % | 66.67 % |

## racine

| Fichier | Régions | Fonctions | Lignes |
|---|---|---|---|
| array_literal.rs | 95.00 % | 100.00 % | 98.39 % |
| ast.rs | 97.97 % | 96.00 % | 99.05 % |
| column_type.rs | 98.14 % | 91.67 % | 98.00 % |
| extend.rs | 92.55 % | 90.00 % | 98.26 % |
| message.rs | 100.00 % | 100.00 % | 100.00 % |
| transform_name.rs | 100.00 % | 100.00 % | 100.00 % |
| types.rs | 93.86 % | 100.00 % | 93.85 % |
