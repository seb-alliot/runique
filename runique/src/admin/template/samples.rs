//! The samples given to each page of the trial: one with everything it can show,
//! one with nothing.

use runique_i18n::keys::admin::base::label;
use serde::Serialize;
use serde_json::{Value, json};
use tera::Context;

use super::{Page, PageSheets};
use crate::{
    admin::{
        AdminStaging,
        builder::{list::ListQuery, registered::RegisteredModel, site::AdminSite},
        router::{
            AdminPaths,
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
            dashboard::my_groups,
            history::actions,
            permission::{
                grid::{GridScope, grid},
                rank::rank_choices,
            },
            site_title,
        },
        translation::insert_admin_messages,
    },
    auth::{
        constants::resource_key::GROUPS,
        password::ResetMailContext,
        permissions::{Group, Permission, rank::Rank, rights::CrudAction},
        user::current_user::CurrentUser,
    },
    config::RuniqueConfig,
    engine::PageDefaults,
    flash::{FlashMessage, MessageLevel},
    http::request::{BaseContext, RequestContext},
    macros::context::insert_fields,
    translation::{current_lang, t},
};

const TEXT: &str = "text";
const URL: &str = "/sample";

fn text() -> String {
    TEXT.to_string()
}

fn url() -> String {
    URL.to_string()
}

pub(super) fn mail(link: AccountLink) -> Context {
    let mut context = Context::new();
    insert_fields(
        &mut context,
        &ResetMailContext {
            username: TEXT,
            reset_url: URL,
        },
    );
    for (key, text) in link.texts(60) {
        context.insert(key, &text);
    }
    context
}

/// What the samples are built from.
pub(super) struct Samples<'a> {
    pub(super) admin: &'a AdminStaging,
    pub(super) config: &'a RuniqueConfig,
    pub(super) sheets: &'a PageSheets,
    pub(super) site: &'a AdminSite,
    pub(super) paths: AdminPaths,
}

impl<'a> Samples<'a> {
    /// The models `page` is about, or `None` alone.
    pub(super) fn models_of(&self, page: Page) -> Vec<Option<&'a dyn RegisteredModel>> {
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
    pub(super) fn page(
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
        PageDefaults::default().insert_defaults(self.config, &mut context);
        context.insert("icon_image", URL);
        context.insert("og_image", URL);
        let messages: Vec<FlashMessage> = if full {
            vec![FlashMessage::new(TEXT, MessageLevel::Info)]
        } else {
            Vec::new()
        };
        insert_fields(
            &mut context,
            &BaseContext {
                lang: current_lang().code(),
                csrf_token: TEXT,
            },
        );
        insert_fields(
            &mut context,
            &RequestContext {
                csp_nonce: TEXT,
                messages: &messages,
                current_user: None,
                current_path: URL,
                hreflang: None,
            },
        );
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
            entry.taken_by = (model.key() == GROUPS).then(text);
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
            rights: (full && key == GROUPS).then(|| self.paths.group_select.clone()),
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
        let is_group = full && key == GROUPS;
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
                    choices: rank_choices(Rank::Superuser),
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
        let is_group = key == GROUPS;
        RightsContext {
            resource: ResourceRef::new(key, model.title()),
            resource_key: key,
            current_page: "rights",
            list_url: self.paths.list_of(key),
            form_action: url(),
            object_id: text(),
            account_name: text(),
            tables: if full {
                let scope = match is_group {
                    true => GridScope::Group { giver: None },
                    false => GridScope::Admin,
                };
                grid(self.site, &[], scope)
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
    let groups = Group {
        id: 1,
        name: text(),
        is_staff: true,
        permissions: vec![Permission {
            crud: CrudAction {
                can_read: true,
                can_update: true,
                ..Default::default()
            },
            ..Permission::zeroed(GROUPS.to_string())
        }],
    };
    CurrentUser {
        id: Default::default(),
        username: text(),
        rank: if full { Rank::Superuser } else { Rank::Admin },
        groups: if full { vec![groups] } else { Vec::new() },
        rights: Vec::new(),
    }
}

fn account() -> AccountSummary {
    AccountSummary {
        rank: "admin",
        rank_label: t(rank_label(Rank::Admin)).into_owned(),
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
