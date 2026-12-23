//! The admin's pages, and what a project may change in them: the pages
//! themselves are Runique's, the blocks and the components they show are
//! replaced through `.with_component(…)` and `.with_block(…)`, for the whole
//! admin or for one model. Here: which page shows what (`calls`), with which
//! variables (`keys`) and stylesheets (`stylesheet`), the files that no longer
//! replace anything (`closed`), and the rendering of the changed ones when the
//! application starts (`trial`).
pub(crate) mod calls;
pub(crate) mod closed;
pub(crate) mod keys;
pub mod page;
pub mod stylesheet;
pub(crate) mod trial;

pub use page::Page;
pub use stylesheet::{PageSheets, ServedStylesheet};

/// `text` as the content of a string in a template, refused when it could
/// close the string or open a tag: the key of a model is written into one.
pub(crate) fn literal(text: &str) -> Result<&str, String> {
    let unsafe_char = |c: char| matches!(c, '"' | '\\' | '{' | '}' | '%' | '#') || c.is_control();
    if text.is_empty() || text.chars().any(unsafe_char) {
        return Err(crate::translation::tf(
            runique_i18n::keys::framework::build::error::ADMIN_OVERRIDE_UNSAFE_CHAR,
            &[text],
        ));
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::literal;

    #[test]
    fn a_key_that_could_leave_its_string_is_refused() {
        assert_eq!(literal("blog_posts"), Ok("blog_posts"));
        for key in ["", "a\"b", "a\\b", "{{ x }}", "{% x %}", "a#b", "a\nb"] {
            assert!(literal(key).is_err(), "{key:?}");
        }
    }
}
