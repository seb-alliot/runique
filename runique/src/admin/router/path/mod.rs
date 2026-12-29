//! The admin's paths. Each route's pattern is written once, here: the router
//! serves it and every link of a page is filled from it, so a link can't
//! point anywhere the router doesn't answer. Pages get their links built
//! (see `context.rs`), never a route name or a prefix to assemble.
use crate::{
    admin::{builder::site::AdminSite, router::AdminView},
    auth::constants::resource_key::GROUPES,
};

/// The pattern of every admin route, under the admin's public base.
#[derive(Clone, Debug)]
pub struct AdminPaths {
    pub(crate) login: String,
    pub(crate) dashboard: String,
    pub(crate) dashboard_redirect: String,
    pub(crate) logout: String,
    pub(crate) list: String,
    pub(crate) detail: String,
    pub(crate) create: String,
    pub(crate) edit: String,
    pub(crate) delete: String,
    pub(crate) bulk: String,
    pub(crate) rank: String,
    pub(crate) reset_password: String,
    pub(crate) rights: String,
    pub(crate) group_select: String,
    pub(crate) groups: String,
    pub(crate) transfer: String,
    pub(crate) history: String,
    pub(crate) history_entry: String,
}

impl AdminPaths {
    /// The paths under `prefix`, the admin's public base (mount prefix included).
    pub(crate) fn new(prefix: &str) -> Self {
        let prefix = prefix.trim_end_matches('/');
        Self {
            login: format!("{prefix}/login"),
            dashboard: format!("{prefix}/"),
            dashboard_redirect: prefix.to_string(),
            logout: format!("{prefix}/logout"),
            list: format!("{prefix}/{{resource}}/list"),
            detail: format!("{prefix}/{{resource}}/{{id}}/detail"),
            create: format!("{prefix}/{{resource}}/create"),
            edit: format!("{prefix}/{{resource}}/{{id}}/edit"),
            delete: format!("{prefix}/{{resource}}/{{id}}/delete"),
            bulk: format!("{prefix}/{{resource}}/bulk"),
            rank: format!("{prefix}/{{resource}}/rank"),
            reset_password: format!("{prefix}/{{resource}}/{{id}}/reset-password"),
            rights: format!("{prefix}/{{resource}}/{{id}}/rights"),
            groups: format!("{prefix}/{{resource}}/{{id}}/groups"),
            transfer: format!("{prefix}/{{resource}}/{{id}}/transfer"),
            group_select: format!("{prefix}/{}/rights", GROUPES),
            history: format!("{prefix}/history"),
            history_entry: format!("{prefix}/history/{{id}}"),
        }
    }

    pub(crate) fn list_of(&self, key: &str) -> String {
        fill(&self.list, &[("resource", key)])
    }

    /// The page of row `id` of model `key`: the route the developer declared
    /// to replace it, else the generated one. A replaced detail answers 404,
    /// so every link and redirect to a row goes through here.
    pub(crate) fn detail_of(&self, site: &AdminSite, key: &str, id: &str) -> String {
        match site.overridden_path(key, AdminView::Detail) {
            // Checked at boot: `{id}` is the route's only parameter, with
            // `{lang}` on a site of several languages.
            Some(path) => match &site.site_langs {
                Some(langs) => fill(path, &[("lang", langs.address_lang().code()), ("id", id)]),
                None => fill(path, &[("id", id)]),
            },
            None => fill(&self.detail, &[("resource", key), ("id", id)]),
        }
    }

    pub(crate) fn create_of(&self, key: &str) -> String {
        fill(&self.create, &[("resource", key)])
    }

    pub(crate) fn edit_of(&self, key: &str, id: &str) -> String {
        fill(&self.edit, &[("resource", key), ("id", id)])
    }

    pub(crate) fn delete_of(&self, key: &str, id: &str) -> String {
        fill(&self.delete, &[("resource", key), ("id", id)])
    }

    pub(crate) fn bulk_of(&self, key: &str) -> String {
        fill(&self.bulk, &[("resource", key)])
    }

    pub(crate) fn rank_of(&self, key: &str) -> String {
        fill(&self.rank, &[("resource", key)])
    }

    pub(crate) fn reset_password_of(&self, key: &str, id: &str) -> String {
        fill(&self.reset_password, &[("resource", key), ("id", id)])
    }

    pub(crate) fn rights_of(&self, key: &str, id: &str) -> String {
        fill(&self.rights, &[("resource", key), ("id", id)])
    }

    pub(crate) fn groups_of(&self, key: &str, id: &str) -> String {
        fill(&self.groups, &[("resource", key), ("id", id)])
    }

    pub(crate) fn transfer_of(&self, key: &str, id: &str) -> String {
        fill(&self.transfer, &[("resource", key), ("id", id)])
    }

    /// The history, narrowed by `filters` (`resource`, `object`, `user`…).
    pub(crate) fn history_with(&self, filters: &[(&str, &str)]) -> String {
        let query: Vec<String> = filters
            .iter()
            .map(|(name, value)| format!("{name}={}", urlencoding::encode(value)))
            .collect();
        match query.is_empty() {
            true => self.history.clone(),
            false => format!("{}?{}", self.history, query.join("&")),
        }
    }

    pub(crate) fn history_entry_of(&self, id: i64) -> String {
        fill(&self.history_entry, &[("id", &id.to_string())])
    }
}

/// `pattern` with each `{name}` replaced by its value, percent-encoded: a
/// key holding `/`, `?` or `{` stays one segment.
fn fill(pattern: &str, params: &[(&str, &str)]) -> String {
    params
        .iter()
        .fold(pattern.to_string(), |path, (name, value)| {
            path.replace(&format!("{{{name}}}"), &urlencoding::encode(value))
        })
}

#[cfg(test)]
#[path = "tests/path.rs"]
mod tests;
