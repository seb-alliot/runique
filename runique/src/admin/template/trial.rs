//! The pages of the admin rendered once when the application starts, for the
//! components the project changed: Tera only finds some errors (a missing
//! field, a filter given another type) when it renders, and they would wait
//! for the first visitor. Nothing is read from the database: each page gets
//! two samples built with its real structures, one with everything it can
//! show, one with nothing.
use std::{collections::HashSet, error::Error as _};

use runique_i18n::keys::framework::build::error;
use tera::{Context, Tera};

use super::{
    Page, PageSheets,
    calls::{Calls, Shown},
    samples::{Samples, mail},
};
use crate::{
    admin::{
        AdminStaging,
        router::{AdminPaths, AdminView, account::reset_password::AccountLink},
    },
    config::RuniqueConfig,
    translation::tf,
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
                let component = failing_component(&report, &rendering.changed);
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
fn failing_component(report: &str, changed: &[(String, String)]) -> String {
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

#[cfg(test)]
#[path = "tests/trial.rs"]
mod tests;
