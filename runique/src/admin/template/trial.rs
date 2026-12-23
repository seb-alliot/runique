//! The pages of the admin rendered once when the application starts, for the
//! components the project changed: Tera only finds some errors (a missing
//! field, a filter given another type) when it renders, and they would wait
//! for the first visitor. Nothing is read from the database: each page gets
//! two samples built with its real structures, one with everything it can
//! show, one with nothing.
use std::{collections::HashSet, error::Error as _};

use runique_i18n::keys::{admin::base::label, framework::build::error};
use serde::Serialize;
use serde_json::{Value, json};
use tera::{Context, Tera};

use super::{
    Page, PageSheets,
    calls::{Calls, Shown},
};
use crate::{
    admin::{
        builder::{list::ListQuery, registered::RegisteredModel, site::AdminSite},
        router::{
            AdminPaths, AdminView,
            account::{
                reset_password::AccountLink,
                summary::{AccountSummary, rank_label},
            },
            context::{
                Chrome, CreateContext, Crumb, DashboardContext, DetailActions, DetailContext,
                DetailSheet, EditContext, FormTexts, GridBox, GroupSelect, HistoryChange,
                HistoryContext, HistoryEntryContext, HistoryFilters, HistoryLinks, HistoryResource,
                HistoryRow, ListContext, LoginContext, LoginForm, Memberships, NavLinks,
                NavResource, Pager, RankForm, ResourceCard, ResourceLinks, ResourceRef,
                RightsContext, TransferChoice, TransferContext, TransferLine,
            },
            crud::{
                detail::{detail_fields, readable_in_order},
                list::{ListNavigation, list_context, list_entries},
            },
            history::actions,
            permission::{rank::rank_choices, rights::grid},
            routes::my_groups,
            site_title,
        },
        translation::insert_admin_messages,
    },
    app::staging::AdminStaging,
    auth::{
        constants::resource_key::GROUPES,
        current_user::CurrentUser,
        permissions::{Groupe, Permission, rank::Rang, rights::CrudAction},
    },
    config::RuniqueConfig,
    flash::{FlashMessage, MessageLevel},
    translation::{current_lang, t, tf},
};

/// A template to render, and the changed components it shows.
struct Rendering {
    template: &'static str,
    /// The template as a message names it, with the model of the page.
    label: String,
    context: Context,
    /// The name Tera gives each, and the one a message does.
    changed: Vec<(String, String)>,
}

/// What is rendered when the application starts. Prepared from what the
/// project declared, run once every address is registered: a component may
/// link to any page.
pub(crate) struct Trial(Vec<Rendering>);

impl Trial {
    /// Every page showing a component the project changed, for each model it
    /// is about, and the mails when theirs changed.
    pub(crate) fn prepare(
        admin: &AdminStaging,
        config: &RuniqueConfig,
        sheets: &PageSheets,
        calls: &Calls,
    ) -> Result<Self, String> {
        Self::of(admin, config, sheets, calls, false)
    }

    /// The same for every page and mail when `all`.
    fn of(
        admin: &AdminStaging,
        config: &RuniqueConfig,
        sheets: &PageSheets,
        calls: &Calls,
        all: bool,
    ) -> Result<Self, String> {
        let samples = Samples {
            admin,
            config,
            sheets,
            site: &admin.site,
            paths: AdminPaths::new(&admin.public_prefix()),
        };
        let replaced = replaced_details(admin);
        let mut renderings = Vec::new();
        for page in Page::ALL {
            for model in samples.models_of(page) {
                let key = model.map(|model| model.key());
                if page == Page::Detail && key.is_some_and(|key| replaced.contains(key)) {
                    continue;
                }
                let changed = changed(&calls.shown_on(page, key));
                if changed.is_empty() && !all {
                    continue;
                }
                let label = match key {
                    Some(key) => format!("{} ({key})", page.template()),
                    None => page.template().to_string(),
                };
                for full in [true, false] {
                    renderings.push(Rendering {
                        template: page.template(),
                        label: label.clone(),
                        context: samples.page(page, model, full)?,
                        changed: changed.clone(),
                    });
                }
            }
        }
        for link in AccountLink::ALL {
            let shown: Vec<Shown> = calls
                .written()
                .iter()
                .filter(|written| written.component.name == link.component())
                .map(Shown::Runique)
                .collect();
            let changed = changed(&shown);
            if changed.is_empty() && !all {
                continue;
            }
            renderings.push(Rendering {
                template: link.template(),
                label: link.template().to_string(),
                context: mail(link),
                changed,
            });
        }
        Ok(Self(renderings))
    }

    /// Renders them all; the first failure names the component and the page.
    pub(crate) fn run(&self, loaded: &Tera) -> Result<(), String> {
        for rendering in &self.0 {
            if let Err(e) = loaded.render(rendering.template, &rendering.context) {
                let report = report(&e);
                let component = culprit(&report, &rendering.changed);
                return Err(tf(
                    error::ADMIN_COMPONENT_TRIAL_FAILED,
                    &[&component, &rendering.label, &report],
                ));
            }
        }
        Ok(())
    }
}

/// The models whose row's page a declared route replaces.
pub(crate) fn replaced_details(admin: &AdminStaging) -> HashSet<&str> {
    admin
        .declared_routes
        .iter()
        .filter(|route| route.overrides == AdminView::Detail)
        .map(|route| route.model_key.as_str())
        .collect()
}

/// Those of `shown` the project changed or added.
fn changed(shown: &[Shown<'_>]) -> Vec<(String, String)> {
    shown
        .iter()
        .filter_map(|shown| match shown {
            Shown::Runique(written) if written.changed => {
                Some((written.name.clone(), written.label()))
            }
            Shown::Runique(_) => None,
            Shown::Own(name) => Some((name.to_string(), name.to_string())),
        })
        .collect()
}

/// The error of Tera with its causes: the template and the line are in it.
fn report(error: &tera::Error) -> String {
    let mut report = error.to_string();
    let mut cause = error.source();
    while let Some(e) = cause {
        report.push_str(&format!(": {e}"));
        cause = e.source();
    }
    report
}

/// The component the report names first; all the changed ones when it names
/// none, Tera placing a wrong argument in the template that passes it.
fn culprit(report: &str, changed: &[(String, String)]) -> String {
    let place = |name: &str| {
        report
            .match_indices(name)
            .find(|(at, _)| {
                let next = report[at + name.len()..].chars().next();
                !next.is_some_and(|c| c.is_alphanumeric() || c == '_')
            })
            .map(|(at, _)| at)
    };
    changed
        .iter()
        .filter_map(|(name, label)| Some((place(name)?, label)))
        .min()
        .map_or_else(
            || {
                let labels: Vec<&str> = changed.iter().map(|(_, label)| label.as_str()).collect();
                labels.join(", ")
            },
            |(_, label)| label.clone(),
        )
}

const TEXT: &str = "text";
const URL: &str = "/sample";

fn text() -> String {
    TEXT.to_string()
}

fn url() -> String {
    URL.to_string()
}

fn mail(link: AccountLink) -> Context {
    let mut context = Context::new();
    context.insert("username", TEXT);
    context.insert("reset_url", URL);
    for (key, text) in link.texts(60) {
        context.insert(key, &text);
    }
    context
}

/// What the samples are built from.
struct Samples<'a> {
    admin: &'a AdminStaging,
    config: &'a RuniqueConfig,
    sheets: &'a PageSheets,
    site: &'a AdminSite,
    paths: AdminPaths,
}

impl<'a> Samples<'a> {
    /// The models `page` is about, or `None` alone.
    fn models_of(&self, page: Page) -> Vec<Option<&'a dyn RegisteredModel>> {
        if !page.per_model() {
            return vec![None];
        }
        let accounts = self.site.accounts_key();
        self.site
            .models()
            .filter(|model| page.is_of(model.key(), accounts))
            .map(Some)
            .collect()
    }

    /// The context of `page` for `model`: what the request puts in it, the
    /// texts, the layout, then the page's own.
    fn page(
        &self,
        page: Page,
        model: Option<&dyn RegisteredModel>,
        full: bool,
    ) -> Result<Context, String> {
        let key = model.map_or("", |model| model.key());
        let mut context = self.request(full);
        context.insert("stylesheets", self.sheets.of(page, key));
        for section in page.message_sections() {
            insert_admin_messages(&mut context, section);
        }
        if page != Page::Login {
            context.insert("current_user", &user(full));
            self.layout(key, full).insert_into(&mut context);
        }
        let own = match (page, model) {
            (Page::Login, _) => own(&self.login(full)),
            (Page::Dashboard, _) => own(&self.dashboard(full)),
            (Page::History, _) => own(&self.history(full)),
            (Page::HistoryDiff, _) => own(&self.history_entry(full)),
            (Page::List, Some(model)) => own(&self.list(model, full)),
            (Page::Create, Some(model)) => own(&self.create(model, full)),
            (Page::Edit, Some(model)) => own(&self.edit(model, full)),
            (Page::Detail, Some(model)) => own(&self.detail(model, full)),
            (Page::Rights, Some(model)) => own(&self.rights(model, full)),
            (Page::Transfer, Some(model)) => own(&self.transfer(model, full)),
            (_, None) => return Ok(context),
        }?;
        context.extend(own);
        Ok(context)
    }

    fn request(&self, full: bool) -> Context {
        let mut context = Context::new();
        context.insert("debug", &self.config.debug);
        context.insert("dev", &self.config.dev);
        context.insert("lang", current_lang().code());
        context.insert("csrf_token", TEXT);
        context.insert("timezone", &self.config.timezone);
        context.insert("csp_nonce", TEXT);
        context.insert("static_runique", &self.config.static_files);
        context.insert("icon_image", URL);
        context.insert("og_image", URL);
        context.insert("current_path", URL);
        let messages: Vec<FlashMessage> = if full {
            vec![FlashMessage::new(TEXT, MessageLevel::Info)]
        } else {
            Vec::new()
        };
        context.insert("messages", &messages);
        context
    }

    fn layout(&self, key: &str, full: bool) -> Chrome {
        let resources = self
            .site
            .models()
            .filter(|_| full)
            .map(|model| NavResource {
                list_url: self.paths.list_of(model.key()),
                key: model.key().to_string(),
                title: model.title(),
            })
            .collect();
        let mut crumbs = vec![Crumb::here(TEXT)];
        if full {
            crumbs.insert(0, Crumb::link(TEXT, URL));
        }
        Chrome {
            admin_prefix: self.admin.public_prefix(),
            site_title: site_title(&self.admin.config),
            nav: NavLinks {
                dashboard: self.paths.dashboard.clone(),
                history: full.then(|| self.paths.history.clone()),
                logout: self.paths.logout.clone(),
                site: self.admin.config.view_site_href().to_string(),
            },
            resources,
            current_resource: key.to_string(),
            current_page: "",
            crumbs,
        }
    }

    fn login(&self, full: bool) -> LoginContext {
        LoginContext {
            admin_prefix: self.admin.public_prefix(),
            site_title: site_title(&self.admin.config),
            lang: current_lang().code(),
            login: LoginForm {
                action: self.paths.login.clone(),
                site_url: self.admin.config.view_site_href().to_string(),
                error: full.then(text),
            },
        }
    }

    fn dashboard(&self, full: bool) -> DashboardContext {
        let cards = self
            .site
            .models()
            .filter(|_| full)
            .enumerate()
            .map(|(index, model)| ResourceCard {
                key: model.key().to_string(),
                title: model.title(),
                list_url: self.paths.list_of(model.key()),
                // One couldn't be counted.
                count: (index > 0).then_some(1),
            })
            .collect();
        DashboardContext {
            current_page: "dashboard",
            cards,
            my_groups: my_groups(&user(full), self.site),
        }
    }

    fn list(&self, model: &dyn RegisteredModel, full: bool) -> ListContext {
        let mut page = model.sample_list(full);
        let mut query = ListQuery {
            page: 1,
            ..Default::default()
        };
        if full {
            query.page = page.page;
            query.search = Some(text());
            query.sort_by = page.sortable.first().map(|column| column.to_string());
            query.filters = page
                .filters
                .iter()
                .map(|filter| (filter.column.to_string(), text()))
                .collect();
        }
        let rights = CrudAction {
            can_create: full,
            can_read: true,
            can_update: full,
            can_delete: full,
            ..Default::default()
        };
        let navigation = ListNavigation::of(&query, &page);
        let rows = std::mem::take(&mut page.rows);
        // A key that isn't written as text has no row to show.
        let mut entries =
            list_entries(rows, model, &rights, &self.paths, self.site).unwrap_or_default();
        // The first row has everything, the second nothing.
        if let Some(entry) = entries.first_mut() {
            entry.account = model.is_account_table().then(account);
            entry.taken_by = (model.key() == GROUPES).then(text);
        }
        if let Some(entry) = entries.get_mut(1) {
            entry.links.edit = None;
            entry.links.delete = None;
        }
        let key = model.key();
        let links = ResourceLinks {
            list: self.paths.list_of(key),
            create: full.then(|| self.paths.create_of(key)),
            bulk: full.then(|| self.paths.bulk_of(key)),
            rights: (full && key == GROUPES).then(|| self.paths.group_select.clone()),
        };
        list_context(model, page, entries, navigation, links, &rights, &query)
    }

    fn create(&self, model: &dyn RegisteredModel, full: bool) -> CreateContext {
        CreateContext {
            resource: ResourceRef::new(model.key(), model.title()),
            resource_key: model.key(),
            current_page: "create",
            list_url: self.paths.list_of(model.key()),
            form_fields: form(full),
            texts: form_texts(),
        }
    }

    fn edit(&self, model: &dyn RegisteredModel, full: bool) -> EditContext {
        EditContext {
            resource: ResourceRef::new(model.key(), model.title()),
            resource_key: model.key(),
            current_page: "edit",
            list_url: self.paths.list_of(model.key()),
            object_id: text(),
            form_fields: form(full),
            texts: form_texts(),
        }
    }

    fn detail(&self, model: &dyn RegisteredModel, full: bool) -> DetailContext {
        let key = model.key();
        let is_account = full && model.is_account_table();
        let is_group = full && key == GROUPES;
        let row = model.sample_row(full);
        let columns = readable_in_order(model.detail_order(), &row);
        DetailContext {
            resource: ResourceRef::new(key, model.title()),
            resource_key: key,
            current_page: "detail",
            object_id: text(),
            actions: DetailActions {
                list_url: self.paths.list_of(key),
                edit: full.then(url),
                reset_password: is_account.then(url),
                rights: (is_account || is_group).then(url),
                rank: is_account.then(|| RankForm {
                    action: url(),
                    object_id: text(),
                    choices: rank_choices(Rang::Superuser),
                    current: Some("admin"),
                }),
            },
            sheet: DetailSheet {
                object_id: text(),
                fields: detail_fields(model, &row, &columns),
                account: is_account.then(account),
            },
            memberships: is_account.then(|| Memberships {
                action: url(),
                groups: vec![(text(), ticked(true)), (text(), ticked(false))],
            }),
            transfer: is_group.then(|| TransferChoice {
                taken_by: Some(text()),
                action: Some(url()),
                receivers: vec![(text(), text())],
            }),
            delete_url: full.then(url),
        }
    }

    fn history(&self, full: bool) -> HistoryContext {
        let applied = || if full { text() } else { String::new() };
        HistoryContext {
            current_page: "history",
            history_url: self.paths.history.clone(),
            entries: if full {
                vec![history_row(true), history_row(false)]
            } else {
                Vec::new()
            },
            filters: HistoryFilters {
                history_url: self.paths.history.clone(),
                resources: self
                    .site
                    .models()
                    .filter(|_| full)
                    .map(|model| HistoryResource {
                        key: model.key(),
                        title: model.title(),
                    })
                    .collect(),
                actions: actions(),
                resource: applied(),
                object: applied(),
                action: applied(),
                user: applied(),
                active: full,
            },
            pager: if full {
                Pager::new(&[], "page", "", 2, Some(3), true, 50)
            } else {
                Pager::new(&[], "page", "", 1, Some(1), false, 50)
            },
        }
    }

    fn history_entry(&self, full: bool) -> HistoryEntryContext {
        let change = || HistoryChange {
            column: text(),
            old: String::new(),
            new: text(),
        };
        HistoryEntryContext {
            current_page: "history",
            history_url: self.paths.history.clone(),
            entry: history_row(full),
            changes: if full { vec![change()] } else { Vec::new() },
        }
    }

    fn rights(&self, model: &dyn RegisteredModel, full: bool) -> RightsContext {
        let key = model.key();
        let is_group = key == GROUPES;
        RightsContext {
            resource: ResourceRef::new(key, model.title()),
            resource_key: key,
            current_page: "rights",
            list_url: self.paths.list_of(key),
            form_action: url(),
            object_id: text(),
            account_name: text(),
            tables: if full {
                grid(self.site, &[], is_group)
            } else {
                Vec::new()
            },
            is_group,
            group_select: (full && is_group).then(|| GroupSelect {
                action: url(),
                choices: vec![(text(), text())],
                current: text(),
                sheet_url: url(),
            }),
            form_fields: form(full),
            cancel_url: url(),
        }
    }

    fn transfer(&self, model: &dyn RegisteredModel, full: bool) -> TransferContext {
        let line = |keepable: bool| TransferLine {
            name: text(),
            table: text(),
            right: text(),
            kept: false,
            keepable,
        };
        TransferContext {
            resource: ResourceRef::new(model.key(), model.title()),
            current_page: "transfer",
            list_url: self.paths.list_of(model.key()),
            detail_url: url(),
            form_action: url(),
            group: text(),
            from: text(),
            to: text(),
            to_id: text(),
            lines: if full {
                vec![line(true), line(false)]
            } else {
                Vec::new()
            },
            shown: text(),
        }
    }
}

fn own(page: &impl Serialize) -> Result<Context, String> {
    Context::from_serialize(page).map_err(|e| e.to_string())
}

/// The account looking at the page: of a group, or of none.
fn user(full: bool) -> CurrentUser {
    let groups = Groupe {
        id: 1,
        nom: text(),
        is_staff: true,
        permissions: vec![Permission {
            can_read: true,
            can_update: true,
            ..Permission::zeroed(GROUPES.to_string())
        }],
    };
    CurrentUser {
        id: Default::default(),
        username: text(),
        rang: if full { Rang::Superuser } else { Rang::Admin },
        groupes: if full { vec![groups] } else { Vec::new() },
        droits: Vec::new(),
    }
}

fn account() -> AccountSummary {
    AccountSummary {
        rank: "admin",
        rank_label: t(rank_label(Rang::Admin)).into_owned(),
        groups: vec![text()],
    }
}

fn ticked(ticked: bool) -> GridBox {
    GridBox {
        name: text(),
        ticked,
    }
}

/// A form as its page holds it (`Forms` serialized), or none.
fn form(full: bool) -> Value {
    if !full {
        return Value::Null;
    }
    json!({
        "html": "<input name=\"text\">",
        "errors": { TEXT: TEXT },
        "form_errors": [TEXT],
        "js_files": [],
        "rendered_js": "",
        "rendered_fields": { TEXT: "<input name=\"text\">" },
        "fields": {
            TEXT: {
                "name": TEXT, "label": TEXT, "field_type": TEXT, "component": TEXT,
                "value": TEXT, "is_password": false, "placeholder": "", "index": 0,
            },
        },
    })
}

fn form_texts() -> FormTexts {
    FormTexts {
        form_action: url(),
        cancel_url: url(),
        cancel_label: t(label::MODAL_CANCEL).into_owned(),
        submit_label: text(),
        no_fields_label: text(),
    }
}

fn history_row(full: bool) -> HistoryRow {
    HistoryRow {
        id: 1,
        created_at: "2026-01-02 03:04:05".to_string(),
        username: text(),
        resource_key: text(),
        resource_title: text(),
        object_pk: "1".to_string(),
        object_label: full.then(text),
        action: "update".to_string(),
        has_changes: full,
        links: HistoryLinks {
            user: url(),
            object: url(),
            entry: full.then(url),
        },
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use tera::ComponentArgType;

    use super::*;
    use crate::{
        admin::template::keys,
        component::{ComponentKey, Replacements, admin::Component},
        templates::loader::TemplateLoader,
    };

    fn config(components: Replacements) -> RuniqueConfig {
        RuniqueConfig {
            components,
            ..Default::default()
        }
    }

    fn trial(components: Replacements, all: bool) -> Result<(), String> {
        let config = config(components);
        let loaded = TemplateLoader::init(&config, Default::default()).unwrap();
        let calls = Calls::of(&config.components)?;
        Trial::of(
            &AdminStaging::new(),
            &config,
            &PageSheets::default(),
            &calls,
            all,
        )?
        .run(&loaded)
    }

    fn replaced(key: impl ComponentKey, body: &str) -> Replacements {
        let mut components = Replacements::default();
        let content = format!(
            "{{% component {}(...rest) %}}{body}{{% endcomponent %}}",
            key.name()
        );
        components.add(key.component(), &content);
        components
    }

    /// The samples are what the pages of Runique expect.
    #[test]
    fn every_page_of_runique_renders_with_its_samples() {
        assert_eq!(trial(Replacements::default(), true), Ok(()));
    }

    /// `PAGE_KEYS` is exact: each page holds the keys said, with their type,
    /// and no other.
    #[test]
    fn each_page_holds_its_keys() {
        let admin = AdminStaging::new();
        let config = config(Replacements::default());
        let sheets = PageSheets::default();
        let samples = Samples {
            admin: &admin,
            config: &config,
            sheets: &sheets,
            site: &admin.site,
            paths: AdminPaths::new("/admin"),
        };
        let mut dump = Tera::default();
        dump.add_raw_template(
            "keys",
            "{% for key, value in __tera_context %}{{ key }} {% endfor %}",
        )
        .unwrap();
        for page in Page::ALL {
            for model in samples.models_of(page) {
                for full in [true, false] {
                    let context = samples.page(page, model, full).unwrap();
                    let found = dump.render("keys", &context).unwrap();
                    let found: BTreeSet<&str> = found.split_whitespace().collect();
                    let said: BTreeSet<&str> = keys::of(page).map(|(key, _)| key).collect();
                    assert_eq!(found, said, "{page:?}");
                    for (key, arg_type) in keys::of(page) {
                        let value = context.get(key).unwrap();
                        let fits = match arg_type {
                            Some(ComponentArgType::String) => value.is_string(),
                            Some(ComponentArgType::Bool) => value.is_bool(),
                            Some(ComponentArgType::Integer) => value.is_number(),
                            Some(ComponentArgType::Array) => value.is_array(),
                            Some(ComponentArgType::Map) => value.is_map(),
                            _ => true,
                        };
                        assert!(fits, "{page:?}: {key}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_component_that_fails_is_named_with_its_page() {
        let components = replaced(Component::StatCard, "{{ rest.nothing.at_all }}");
        let refusal = trial(components, false).unwrap_err();
        for part in ["Component::StatCard", "admin/dashboard.html"] {
            assert!(refusal.contains(part), "{refusal}");
        }

        let mail = replaced(Component::EmailReset, "{{ rest.nothing.at_all }}");
        let refusal = trial(mail, false).unwrap_err();
        assert!(refusal.contains("Component::EmailReset"), "{refusal}");
    }

    /// What only an empty page shows is tried too.
    #[test]
    fn a_component_of_an_empty_page_is_tried() {
        let components = replaced(Component::EmptyState, "{{ rest.nothing.at_all }}");
        let refusal = trial(components, false).unwrap_err();
        assert!(refusal.contains("Component::EmptyState"), "{refusal}");
    }

    #[test]
    fn a_model_is_tried_on_its_own_pages() {
        let mut components = Replacements::default();
        components.add_model(
            GROUPES,
            replaced(Component::RowMenu, "{{ rest.nothing.at_all }}"),
        );
        let refusal = trial(components, false).unwrap_err();
        for part in ["Component::RowMenu (groupes)", "admin/list.html (groupes)"] {
            assert!(refusal.contains(part), "{refusal}");
        }
    }

    /// Only the pages showing what changed are rendered.
    #[test]
    fn an_untouched_page_is_not_tried() {
        let config = config(replaced(Component::LoginForm, ""));
        let calls = Calls::of(&config.components).unwrap();
        let admin = AdminStaging::new();
        let trial = Trial::prepare(&admin, &config, &PageSheets::default(), &calls).unwrap();
        let templates: Vec<&str> = trial.0.iter().map(|rendering| rendering.template).collect();
        assert_eq!(templates, ["admin/login.html", "admin/login.html"]);
    }

    #[test]
    fn the_component_named_first_is_the_culprit() {
        let changed = [
            ("admin.component.filter_group", "Group"),
            ("admin.component.filter_groups", "Groups"),
        ]
        .map(|(name, label)| (name.to_string(), label.to_string()));
        let report = "error --> admin.component.filter_groups:3:1 called from page.html:2:1";
        assert_eq!(culprit(report, &changed), "Groups");
        let report = "error --> admin.component.filter_group:3:1, admin.component.filter_groups:1";
        assert_eq!(culprit(report, &changed), "Group");
        assert_eq!(culprit("error --> page.html", &changed), "Group, Groups");
    }
}
