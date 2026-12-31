use runique::prelude::*;

// TEMPORAIRE — à supprimer avec src/test_deux_formulaires.rs.
use crate::{
    backend::{cours::cours_moved, seeds},
    test_captcha::captcha,
    test_deux_formulaires::deux_formulaires,
    views::{
        about, activate_account, admin_declaration, admin_hub, admin_setup, admin_surcharge,
        ai_usage, blog_detail, blog_list, blog_save, comparatif, comparatif_detail,
        configuration_demo, contribution_list, contribution_submit, credits, database_demo,
        deconnexion, demarrer, demarrer_admin, demarrer_auth, demarrer_deployment, demarrer_flash,
        demarrer_formulaires, demarrer_modeles, demarrer_orm, demarrer_security,
        demarrer_templates, demarrer_uploads, demarrer_urls, docs_index, docs_page, docs_section,
        erreur_502, force_not_found, force_server_error, force_to_many_requests,
        formulaires_champs, formulaires_composants, formulaires_helpers, formulaires_hub,
        formulaires_templates, google_verify, i18n_demo, index, installation_demo, limites,
        llms_full_txt, llms_txt, login_user, macros_demo, middleware_csp, middleware_csrf,
        middleware_hosts, middleware_https, middleware_hub, middleware_login_guard,
        middleware_rate_limit, migrations_demo, model_demo, orm_demo, probleme_connu, profil,
        propos_template_error, readme, releases, releases_compatibility, releases_preview,
        releases_security, releases_status, rgpd, roadmap, router_demo, rust_django_framework,
        security_txt, session_demo, set_language, sitemap_xml, soumission_inscription,
        supprimer_compte, surcharge_exemple, template_demo, test_csrf, test_fields,
        upload_image_submit, view_cours_detail, view_cours_index, view_cours_root,
    },
};

pub fn routes() -> Routes {
    let routes = urlpatterns! {
        "/{lang}"                        => view! { index },                  name = "index",
        "/lang/{code}"                   => view! { set_language },           name = "set_language",
        "/comparatif/{slug}"             => view! { comparatif_detail },      name = "comparatif_detail",

        // TEMPORAIRE — à supprimer avec src/test_deux_formulaires.rs.
        "/test/deux-formulaires"         => view! { deux_formulaires },       name = "test_deux_formulaires",
        "/test/captcha"                  => view! { captcha },                name = "test_captcha",

        // Auth
        // POST only, with the page's CSRF token: a GET could be triggered by another site.
        "/logout"                        => post(deconnexion),                name = "logout",
        "/activate/{token}"              => view! { activate_account },       name = "activate_account",

        // Profil
        "/profil"                        => view! { profil },                 name = "profil",

        // Blog
        "/blog/liste"                    => view! { blog_list },              name = "blog_list",
        "/blog/nouveau"                  => view! { blog_save },              name = "blog_info",
        "/blog/{id}"                     => view! { blog_detail },            name = "blog_detail",

        // Tools & Demo
        "/about"                         => view! { about },                  name = "about",
        "/rust-django-framework"         => view! { rust_django_framework },  name = "rust_django_framework",
        "/admin-demo"                    => view! { admin_hub },              name = "admin_hub",
        "/admin-demo/declaration"        => view! { admin_declaration },      name = "admin_declaration",
        "/admin-demo/setup"              => view! { admin_setup },            name = "admin_setup",
        "/admin-demo/surcharge"          => view! { admin_surcharge },        name = "admin_surcharge",
        "/admin-demo/surcharge/exemple"  => view! { surcharge_exemple },      name = "admin_surcharge_exemple",
        "/i18n"                          => view! { i18n_demo },              name = "i18n_demo",
        "/session"                       => view! { session_demo },           name = "session_demo",
        "/macros"                        => view! { macros_demo },            name = "macros_demo",
        "/database"                      => view! { database_demo },          name = "database_demo",
        "/installation"                  => view! { installation_demo },      name = "installation_demo",
        "/start"                         => view! { demarrer },               name = "start",
        "/start/models"                  => view! { demarrer_modeles },       name = "start_models",
        "/start/forms"                   => view! { demarrer_formulaires },   name = "start_forms",
        "/start/uploads"                 => view! { demarrer_uploads },       name = "start_uploads",
        "/start/urls"                    => view! { demarrer_urls },          name = "start_urls",
        "/start/orm"                     => view! { demarrer_orm },           name = "start_orm",
        "/start/templates"               => view! { demarrer_templates },     name = "start_templates",
        "/start/flash"                   => view! { demarrer_flash },         name = "start_flash",
        "/start/admin"                   => view! { demarrer_admin },         name = "start_admin",
        "/start/auth"                    => view! { demarrer_auth },          name = "start_auth",
        "/start/security"                => view! { demarrer_security },      name = "start_security",
        "/start/deployment"              => view! { demarrer_deployment },    name = "start_deployment",
        "/migrations"                    => view! { migrations_demo },        name = "migrations_demo",
        "/templates"                     => view! { template_demo },          name = "template_demo",
        "/configuration"                 => view! { configuration_demo },     name = "configuration_demo",
        "/orm"                           => view! { orm_demo },               name = "orm_demo",
        "/comparatif"                    => view! { comparatif },             name = "comparatif",
        "/releases/limits"               => view! { limites },                name = "limites",
        "/routeur"                       => view! { router_demo },            name = "router_demo",
        "/modeles"                       => view! { model_demo },             name = "model_demo",
        "/roadmap"                       => view! { roadmap },                name = "roadmap",
        "/releases"                      => view! { releases },               name = "releases",
        "/releases/security"             => view! { releases_security },      name = "releases_security",
        "/releases/preview"              => view! { releases_preview },       name = "releases_preview",
        "/releases/status"               => view! { releases_status },        name = "releases_status",
        "/releases/compatibility"        => view! { releases_compatibility }, name = "releases_compatibility",
        "/problemes-connus"              => view! { probleme_connu },         name = "problemes_connus",
        "/rgpd"                          => view! { rgpd },                   name = "rgpd",
        "/credits"                       => view! { credits },                name = "credits",
        "/test-csrf"                     => view! { test_csrf },              name = "test_csrf",

        // Forms
        "/test-fields"                   => view! { test_fields },            name = "test_fields",
        "/formulaires"                   => view! { formulaires_hub },        name = "formulaires_hub",
        "/formulaires/champs"            => view! { formulaires_champs },     name = "formulaires_champs",
        "/formulaires/composants"        => view! { formulaires_composants }, name = "formulaires_composants",
        "/formulaires/rendu"             => view! { formulaires_templates },  name = "formulaires_templates",
        "/formulaires/helpers"           => view! { formulaires_helpers },    name = "formulaires_helpers",
        "/formulaires/helpers/{id}"      => view! { formulaires_helpers },    name = "formulaires_helpers_detail",

        // Middlewares
        "/middleware"                    => view! { middleware_hub },         name = "middleware_hub",
        "/middleware/csrf"               => view! { middleware_csrf },        name = "middleware_csrf",
        "/middleware/csp"                => view! { middleware_csp },         name = "middleware_csp",
        "/middleware/rate-limiter"       => view! { middleware_rate_limit },  name = "middleware_rate_limit",
        "/middleware/login-guard"        => view! { middleware_login_guard }, name = "middleware_login_guard",
        "/middleware/host-validation"    => view! { middleware_hosts },       name = "middleware_hosts",
        "/middleware/https"              => view! { middleware_https },       name = "middleware_https",

        // Errors — check that Runique error pages display correctly
        "/erreurs/propose-error"         => view! { propos_template_error },  name = "propos_template_error",
        "/erreurs/404"                   =>   view! { force_not_found },      name = "force_404",
        "/erreurs/500"                   => view! { force_server_error },     name = "force_500",
        "/erreurs/429"                   => view! { force_to_many_requests }, name = "force_429",
        "/erreurs/502"                   => view!{ erreur_502 },              name = "test-502",

        // Sitemap & SEO
        "/sitemap.xml"                   => view! { sitemap_xml },            name = "sitemap_xml",
        "/google59ae742b6eee40ef.html"   => view! { google_verify },          name = "google_verify",
        "/.well-known/security.txt"      => view! { security_txt },           name = "security_txt",
        "/llms.txt"                      => view! { llms_txt },               name = "llms_txt",
        "/llms-full.txt"                 => view! { llms_full_txt },          name = "llms_full_txt",

        // Readme
        "/readme/{lang}"                 => view! { readme },                 name = "readme",
        "/ai-usage/{lang}"               => view! { ai_usage },               name = "ai_usage",

        // Rust Courses
        "/cours"                         => view! { view_cours_root },        name = "cours_root",
        "/cours/{lang}"                  => view! { view_cours_index },       name = "cours_index",
        "/cours/{lang}/{slug}"           => view! { view_cours_detail },      name = "cours_detail",
        // Exercices IA : le code fonctionne, à faire évoluer plus tard. Réactiver aussi le tchat de cours_detail.html.
        // "/cours/{lang}/{slug}/exercice"         => view! { view_cours_exercice },    name = "cours_exercice",

        // Documentation
        "/docs/{lang}"                   => view! { docs_index },             name = "doc_index",
        "/docs/{lang}/{section}"         => view! { docs_section },           name = "doc_section",
        "/docs/{lang}/{section}/{page}"  => view! { docs_page },              name = "doc_page",

        // Contributions
        "/contribution"                  => view! { contribution_submit },    name = "contribution",
        "/contributions"                 => view! { contribution_list },      name = "contribution_list",
    }
    .rate_limit("/upload-image",  "upload_image",  view!(upload_image_submit),   5,  60,  vec![Method::POST])
    .rate_limit("/inscription",   "inscription",   view!(soumission_inscription), 5, 300, vec![Method::POST])
    .rate_limit("/login",         "login",         view!(login_user),             10,  60, vec![Method::POST])
    .rate_limit("/profil/supprimer", "supprimer_compte", view!(supprimer_compte), 3, 300, vec![Method::POST]);

    // The course links from before the language was in the URL. One route per
    // course: `/cours/{lang}` only takes a language.
    seeds::cour::slugs().fold(routes, |routes, slug| {
        routes.route(
            format!("/cours/{slug}"),
            get(move || async move { cours_moved(slug) }),
        )
    })
}
