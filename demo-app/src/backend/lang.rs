//! The language a visitor picks with the FR/EN button of the navbar, kept in a
//! cookie: `set_lang` is global to the process, so one visitor would switch it
//! for everyone.
use runique::{
    axum::http::{HeaderValue, header},
    prelude::*,
};

use crate::{
    backend::doc_lang::{counterpart_slug, doc_page_path, other_lang},
    entities::{doc_page, doc_section},
};

const ONE_YEAR: u32 = 31_536_000;

/// The language Runique answers in: the address, the `lang` cookie, then the
/// browser. Only ever `"fr"` or `"en"`, the two this site is written in.
pub fn visitor_lang() -> &'static str {
    match current_lang() {
        Lang::Fr => "fr",
        _ => "en",
    }
}

/// `en` or `fr`, for the visitor's language.
pub fn msg(en: &'static str, fr: &'static str) -> &'static str {
    if visitor_lang() == "fr" { fr } else { en }
}

/// `clean()` has no access to the request, so its errors are written in English
/// and translated here once the form has been validated.
fn clean_error_fr(en: &str) -> Option<&'static str> {
    Some(match en {
        "The username must be at least 5 characters long." => {
            "Le nom d'utilisateur doit faire au moins 5 caractères."
        }
        "The username cannot contain #, —, <, >, &, \" or '." => {
            "Le nom d'utilisateur ne peut pas contenir #, —, <, >, &, \" ou '."
        }
        "The password must be at least 10 characters long." => {
            "Le mot de passe doit faire au moins 10 caractères."
        }
        "The password must contain at least one uppercase letter, one digit and one special character." => {
            "Le mot de passe doit contenir au moins une majuscule, un chiffre et un caractère spécial."
        }
        "The title must be at least 3 characters long." => {
            "Le titre doit faire au moins 3 caractères."
        }
        "The website must start with http or https." => {
            "Le site web doit commencer par http ou https."
        }
        "Invalid email address." => "Adresse email invalide.",
        "The summary must be at least 5 characters long." => {
            "Le résumé doit faire au moins 5 caractères."
        }
        "The content must be at least 10 characters long." => {
            "Le contenu doit faire au moins 10 caractères."
        }
        _ => return None,
    })
}

pub fn localize_errors(form: &mut Forms) {
    if visitor_lang() != "fr" {
        return;
    }
    for field in form.fields.values_mut() {
        if let Some(error) = field.error().and_then(|error| clean_error_fr(error)) {
            field.set_error(error.to_string());
        }
    }
}

/// The page to go back to: a path of this site, never another host. `//host`
/// and `/\host` are read as another host by browsers, and `Redirect::to`
/// panics on anything that isn't a valid header value.
fn local_path(next: Option<&str>) -> &str {
    next.filter(|path| {
        path.starts_with('/')
            && !path.starts_with("//")
            && !path.contains('\\')
            && path.chars().all(|c| c.is_ascii_graphic())
    })
    .unwrap_or("/")
}

/// A course has the same slug in both languages; `/cours/{slug}` is the shape
/// from before the language was in the URL.
fn course_path_in_language(path: &str, lang: &str) -> Option<String> {
    let rest = path.strip_prefix("/cours")?;
    if !rest.is_empty() && !rest.starts_with('/') {
        return None;
    }
    let mut parts = rest.split('/').filter(|part| !part.is_empty());
    let slug = match parts.next() {
        Some("fr" | "en") => parts.next(),
        other => other,
    };
    Some(match slug {
        Some(slug) => format!("/cours/{lang}/{slug}"),
        None => format!("/cours/{lang}"),
    })
}

/// The home page (`/{lang}`) in `lang`.
fn home_in_language(path: &str, lang: &str) -> Option<String> {
    let code = path.strip_prefix('/')?;
    Lang::available()
        .iter()
        .any(|known| known.code() == code)
        .then(|| format!("/{lang}"))
}

/// The slug in `lang` of the doc page `slug`, from an address written in `written`.
fn doc_slug_in_language(written: &str, lang: &str, slug: &str) -> String {
    if written == lang {
        slug.to_string()
    } else {
        counterpart_slug(other_lang(lang), slug)
    }
}

/// The same page in `lang` for pages whose language is in their URL. A doc page
/// may have a translated name (`doc_lang::TRANSLATED_SLUGS`); one that doesn't
/// exist in `lang` leads to its section, then to the documentation's index.
async fn path_in_language(path: &str, lang: &str, request: &Request) -> String {
    if let Some(home) = home_in_language(path, lang) {
        return home;
    }
    if path == "/readme/fr" || path == "/readme/en" {
        return format!("/readme/{lang}");
    }
    if path == "/ai-usage/fr" || path == "/ai-usage/en" {
        return format!("/ai-usage/{lang}");
    }
    if let Some(course) = course_path_in_language(path, lang) {
        return course;
    }
    let Some(rest) = path.strip_prefix("/docs/") else {
        return path.to_string();
    };
    let mut parts = rest.split('/').filter(|part| !part.is_empty());
    let written = parts.next().unwrap_or(lang);
    let home = format!("/docs/{lang}");
    let Some(section) = parts.next() else {
        return home;
    };
    let db = request.engine.db.clone();
    let Ok(Some(found)) = search!(doc_section::Entity => Lang eq lang, Slug eq section)
        .first(&db)
        .await
    else {
        return home;
    };
    let section_url = format!("{home}/{section}");
    let Some(page) = parts.next() else {
        return section_url;
    };
    let slug = doc_slug_in_language(written, lang, &format!("{section}-{page}"));
    match search!(doc_page::Entity => SectionId eq found.id, Slug eq slug)
        .first(&db)
        .await
    {
        Ok(Some(page)) => doc_page_path(lang, section, &page.slug),
        _ => section_url,
    }
}

fn lang_cookie(lang: &str, dev: bool) -> String {
    let secure = if dev { "" } else { "; Secure" };
    // Lax, not Strict: a visitor coming from another site keeps their language.
    format!("lang={lang}; Path=/; Max-Age={ONE_YEAR}; SameSite=Lax; HttpOnly{secure}")
}

/// Remembers the language and goes back to the page. A plain link, so a GET: the
/// worst another site can do with it is change a visitor's language.
pub async fn switch_language(code: &str, next: Option<&str>, request: &Request) -> Response {
    let lang = match code {
        "fr" => "fr",
        "en" => "en",
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    let target = path_in_language(local_path(next), lang, request).await;
    let mut response = Redirect::to(&target).into_response();
    if let Ok(cookie) = HeaderValue::from_str(&lang_cookie(lang, request.engine.config.dev)) {
        response.headers_mut().append(header::SET_COOKIE, cookie);
    }
    response
}

#[cfg(test)]
mod tests {
    use runique::translation::with_lang;

    use super::*;

    #[tokio::test]
    async fn the_language_is_the_one_runique_answers_in() {
        for (lang, code) in [(Lang::Fr, "fr"), (Lang::En, "en"), (Lang::De, "en")] {
            assert_eq!(with_lang(lang, async { visitor_lang() }).await, code);
        }
    }

    #[test]
    fn only_a_path_of_this_site_is_kept() {
        assert_eq!(local_path(Some("/docs/en/orm")), "/docs/en/orm");
        for refused in [
            "https://evil.example",
            "//evil.example",
            "/\\evil.example",
            "evil.example",
            "/a b",
            "/a\r\nSet-Cookie: x=y",
            "/é",
            "",
        ] {
            assert_eq!(local_path(Some(refused)), "/", "{refused:?}");
        }
        assert_eq!(local_path(None), "/");
    }

    #[test]
    fn the_home_page_is_swapped_to_the_other_language() {
        assert_eq!(home_in_language("/fr", "en").as_deref(), Some("/en"));
        assert_eq!(home_in_language("/de", "fr").as_deref(), Some("/fr"));
        for other in ["/", "/about", "/fr/x", "/readme/fr"] {
            assert_eq!(home_in_language(other, "en"), None, "{other}");
        }
    }

    #[test]
    fn a_course_page_is_swapped_to_the_other_language() {
        assert_eq!(
            course_path_in_language("/cours", "en").as_deref(),
            Some("/cours/en")
        );
        assert_eq!(
            course_path_in_language("/cours/", "en").as_deref(),
            Some("/cours/en")
        );
        assert_eq!(
            course_path_in_language("/cours/fr", "en").as_deref(),
            Some("/cours/en")
        );
        assert_eq!(
            course_path_in_language("/cours/fr/serde", "en").as_deref(),
            Some("/cours/en/serde")
        );
        assert_eq!(
            course_path_in_language("/cours/en/serde", "fr").as_deref(),
            Some("/cours/fr/serde")
        );
        assert_eq!(
            course_path_in_language("/cours/serde", "fr").as_deref(),
            Some("/cours/fr/serde")
        );
        assert_eq!(course_path_in_language("/coursx", "fr"), None);
        assert_eq!(course_path_in_language("/docs/fr/cour", "en"), None);
    }

    #[test]
    fn a_doc_page_with_a_translated_name_is_swapped_to_the_other_language() {
        for (written, lang, slug, expected) in [
            ("fr", "en", "orm-requetes", "orm-queries"),
            ("en", "fr", "orm-queries", "orm-requetes"),
            ("fr", "en", "orm-manager", "orm-manager"),
            ("en", "en", "orm-queries", "orm-queries"),
        ] {
            assert_eq!(doc_slug_in_language(written, lang, slug), expected);
        }
    }

    #[test]
    fn the_cookie_is_secure_outside_development() {
        assert!(lang_cookie("fr", false).ends_with("; Secure"));
        assert!(!lang_cookie("fr", true).contains("Secure"));
        assert!(lang_cookie("en", true).starts_with("lang=en; Path=/;"));
    }
}
