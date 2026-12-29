//! Every registered `ModelAdmin`, whatever its model.
use std::{collections::HashMap, sync::Arc};

use sea_orm::{DbErr, IntoActiveModel};

use super::{
    model_admin::ModelAdmin,
    registered::{HistoryScope, RegisteredModel},
};
use crate::{
    admin::router::AdminView,
    aliases::ADb,
    auth::{
        constants::resource_key,
        model_meta::ModelMeta,
        user::{self, current_user::CurrentUser},
    },
    config::lang::SiteLangs,
    forms::{FormEntity, RuniqueForm},
    translation::t,
};

/// One model as the navigation shows it.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct NavEntry {
    pub key: &'static str,
    pub title: String,
}

#[doc = include_str!("../../../doc-tests/admin/admin_site.md")]
pub struct AdminSite {
    models: Vec<Box<dyn RegisteredModel>>,
    /// The accounts admin: the framework's own unless the project hands its
    /// extension of `eihwaz_users` to `accounts_users()`.
    accounts: Box<dyn RegisteredModel>,
    /// The groups admin, always served: the superuser and the director
    /// manage them by their rank, an admin through his grid.
    groups: Box<dyn RegisteredModel>,
    overridden_views: HashMap<(String, AdminView), String>,
    /// The languages `{lang}` takes in a declared route, set at build; `None`
    /// on a site that answers in one language.
    pub(crate) site_langs: Option<Arc<SiteLangs>>,
}

impl Default for AdminSite {
    fn default() -> Self {
        Self {
            models: Vec::new(),
            accounts: Box::new(default_accounts()),
            groups: Box::new(default_groups()),
            overridden_views: HashMap::new(),
            site_langs: None,
        }
    }
}

/// The framework's accounts admin, there without any declaration.
fn default_accounts() -> ModelAdmin<user::Entity> {
    ModelAdmin::new()
        .list(|l| {
            l.display([
                user::Column::Username,
                user::Column::Email,
                user::Column::IsActive,
            ])
            .sortable([user::Column::Username])
            .search([user::Column::Username, user::Column::Email])
        })
        .form(|f| f.fields([user::Column::Username, user::Column::Email]))
}

/// The framework's groups admin: a group's name and flags; its manager
/// is set by the gate, never typed.
fn default_groups() -> ModelAdmin<crate::auth::permissions::group::Entity> {
    use crate::auth::permissions::group::Column;
    ModelAdmin::new()
        .list(|l| {
            l.display([Column::Name, Column::IsStaff, Column::IsActive])
                .links([Column::Name])
                .sortable([Column::Name])
                .search([Column::Name])
                .filter([Column::IsStaff, Column::IsActive])
                .action(
                    Column::IsActive,
                    true,
                    t(runique_i18n::keys::admin::list::label::ACTION_ACTIVATE),
                )
                .action(
                    Column::IsActive,
                    false,
                    t(runique_i18n::keys::admin::list::label::ACTION_DEACTIVATE),
                )
        })
        .form(|f| f.fields([Column::Name, Column::IsStaff, Column::IsActive]))
}

impl AdminSite {
    /// The key of the accounts, the framework's or the project's.
    pub(crate) fn accounts_key(&self) -> &'static str {
        self.accounts.key()
    }

    /// The framework's models, then the project's: every model served.
    fn all(&self) -> impl Iterator<Item = &Box<dyn RegisteredModel>> {
        [&self.accounts, &self.groups]
            .into_iter()
            .chain(self.models.iter())
    }

    pub(crate) fn override_view(&mut self, model_key: String, view: AdminView, path: String) {
        self.overridden_views.insert((model_key, view), path);
    }

    pub(crate) fn overridden_path(&self, model_key: &str, view: AdminView) -> Option<&str> {
        self.overridden_views
            .get(&(model_key.to_string(), view))
            .map(String::as_str)
    }

    pub fn register<E, F>(mut self, admin: ModelAdmin<E, F>) -> Self
    where
        E: ModelMeta,
        F: RuniqueForm + FormEntity<Entity = E> + 'static,
        E::ActiveModel: Send,
        E::Model: IntoActiveModel<E::ActiveModel>,
    {
        self.models.push(Box::new(admin.with_default_display()));
        self
    }

    /// Replaces the framework's accounts admin with the project's own, built
    /// on its `extend!` of `eihwaz_users`. The only way to replace it:
    /// registering a model under the accounts' key is refused at boot.
    pub fn accounts_users<E, F>(mut self, admin: ModelAdmin<E, F>) -> Self
    where
        E: ModelMeta,
        F: RuniqueForm + FormEntity<Entity = E> + 'static,
        E::ActiveModel: Send,
        E::Model: IntoActiveModel<E::ActiveModel>,
    {
        self.accounts = Box::new(admin.with_default_display());
        self
    }

    pub(crate) fn check(&self) -> Vec<String> {
        let mut error = Vec::new();
        for builtin in [&self.accounts, &self.groups] {
            if let Err(e) = builtin.check() {
                error.push(e);
            }
        }
        if !self.accounts.keeps_account_rules() {
            error.push(crate::translation::tf(
                runique_i18n::keys::framework::build::error::ADMIN_ACCOUNTS_NOT_USERS_TABLE,
                &[self.accounts.key()],
            ));
        }
        for (i, model) in self.models.iter().enumerate() {
            if let Err(e) = model.check() {
                error.push(e)
            }
            if model.key() == self.accounts.key() {
                error.push(crate::translation::tf(
                    runique_i18n::keys::framework::build::error::ADMIN_MODEL_TWICE_ACCOUNTS,
                    &[model.key()],
                ));
            }
            if model.key() == self.groups.key() {
                error.push(crate::translation::tf(
                    runique_i18n::keys::framework::build::error::ADMIN_MODEL_TWICE_GROUPS,
                    &[model.key()],
                ));
            }
            // Their rights would mix with those of the framework's own tables.
            if [resource_key::RIGHTS, resource_key::USERS_GROUPS].contains(&model.key()) {
                error.push(crate::translation::tf(
                    runique_i18n::keys::framework::build::error::ADMIN_MODEL_FRAMEWORK_KEY,
                    &[model.key()],
                ));
            }
            if self.models.iter().take(i).any(|m| m.key() == model.key()) {
                error.push(crate::translation::tf(
                    runique_i18n::keys::framework::build::error::ADMIN_MODEL_TWICE,
                    &[model.key()],
                ));
            }
        }
        error
    }

    /// Whether the project registered any model of its own, beyond the
    /// accounts the framework always serves.
    /// The models the project registered, without the framework's accounts
    /// and groups.
    pub(crate) fn project_models(&self) -> impl Iterator<Item = &dyn RegisteredModel> {
        self.models.iter().map(|m| m.as_ref())
    }

    pub(crate) fn has_project_models(&self) -> bool {
        !self.models.is_empty()
    }

    /// How many rows of each model `user` may read, in one query: the
    /// gate's scope applies to every count, a model without the read right
    /// has none.
    pub(crate) async fn counts(
        &self,
        db: &ADb,
        user: &CurrentUser,
    ) -> Result<std::collections::HashMap<String, i64>, DbErr> {
        use sea_orm::{ConnectionTrait, sea_query::UnionType};

        use super::registered::{COUNT_RESOURCE, COUNT_TOTAL};
        let mut queries = self.all().filter_map(|m| m.count_query(db, user));
        let Some(mut union) = queries.next() else {
            return Ok(std::collections::HashMap::new());
        };
        for query in queries {
            union.union(UnionType::All, query);
        }
        let rows = db.query_all(&union).await?;
        rows.iter()
            .map(|row| {
                Ok((
                    row.try_get::<String>("", COUNT_RESOURCE)?,
                    row.try_get::<i64>("", COUNT_TOTAL)?,
                ))
            })
            .collect()
    }

    /// The resource keys of every model the admin serves, accounts included.
    pub(crate) fn keys(&self) -> Vec<&'static str> {
        self.all().map(|m| m.key()).collect()
    }

    /// The models `user` sees in the navigation: those with at least one
    /// right, the keys of `order` first in that order, then by title.
    pub(crate) fn navigation(&self, user: &CurrentUser, order: &[String]) -> Vec<NavEntry> {
        let mut entries: Vec<NavEntry> = self
            .all()
            .filter(|m| m.visible_to(user))
            .map(|m| NavEntry {
                key: m.key(),
                title: m.title(),
            })
            .collect();
        let rank = |key: &str| order.iter().position(|k| k == key).unwrap_or(usize::MAX);
        entries.sort_by(|a, b| {
            rank(a.key)
                .cmp(&rank(b.key))
                .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
        });
        entries
    }

    /// Every registered model, accounts first.
    pub(crate) fn models(&self) -> impl Iterator<Item = &dyn RegisteredModel> {
        self.all().map(|m| m.as_ref())
    }

    /// The models whose history `user` may read, accounts included.
    pub(crate) fn history_scopes(&self, db: &ADb, user: &CurrentUser) -> Vec<HistoryScope> {
        self.all()
            .filter_map(|m| m.history_scope(db, user))
            .collect()
    }

    /// The registered model behind a URL's resource key, if any: an unknown
    /// key never reaches a query.
    pub(crate) fn model(&self, key: &str) -> Option<&dyn RegisteredModel> {
        self.all().find(|m| m.key() == key).map(|m| m.as_ref())
    }
}

#[cfg(feature = "sqlite")]
#[cfg(test)]
#[path = "tests/site.rs"]
mod tests;
