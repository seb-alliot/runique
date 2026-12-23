//! Where the tags and the components of a template source are: what Tera
//! doesn't say about a template it loaded.
use std::{ops::Range, sync::LazyLock};

use regex::Regex;

/// The string literals of Tera, a delimiter in one closing nothing.
macro_rules! strings {
    () => {
        r#""(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|`(?:\\.|[^`\\])*`"#
    };
}

/// A comment, a `raw` section, an expression or a tag, each up to its own
/// end: a tag written inside one of the first three isn't one.
static MARKUP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?s)\{#.*?#\}",
        r"|\{%-?\s*raw\s*-?%\}.*?\{%-?\s*endraw\s*-?%\}",
        r"|\{\{(?:",
        strings!(),
        r#"|[^"'`])*?\}\}"#,
        r"|(?P<tag>\{%-?\s*(?P<word>\w*)(?:",
        strings!(),
        r#"|[^"'`])*?%\})"#,
    ))
    .unwrap()
});

/// The name an opening `{% component … %}` gives.
static NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\{%-?\s*component\s+(?P<name>\w+(?:\s*\.\s*\w+)*)\s*\(").unwrap()
});

pub(super) struct Tag<'a> {
    pub(super) at: Range<usize>,
    /// `{% for x in y %}`, delimiters included.
    pub(super) text: &'a str,
    /// Its first word: `for`.
    pub(super) word: &'a str,
}

/// The `{% … %}` tags Tera reads in `source`.
pub(super) fn tags(source: &str) -> impl Iterator<Item = Tag<'_>> {
    MARKUP.captures_iter(source).filter_map(|caps| {
        let tag = caps.name("tag")?;
        Some(Tag {
            at: tag.range(),
            text: tag.as_str(),
            word: caps.name("word")?.as_str(),
        })
    })
}

/// A component as its source writes it.
pub(super) struct Definition<'a> {
    pub(super) name: String,
    /// The opening tag: name, parameters and metadata.
    pub(super) head: &'a str,
    pub(super) body: &'a str,
}

/// The components `source` defines. One left open runs to the end of the
/// source: Tera's own error says more about it.
pub(super) fn definitions(source: &str) -> Vec<Definition<'_>> {
    let mut found: Vec<Definition<'_>> = Vec::new();
    let mut opened = None;
    for tag in tags(source) {
        if let Some(caps) = NAME.captures(tag.text) {
            found.push(Definition {
                name: caps["name"].split_whitespace().collect(),
                head: tag.text,
                body: &source[tag.at.end..],
            });
            opened = Some(tag.at.end);
        } else if tag.word == "endcomponent"
            && let Some(start) = opened.take()
            && let Some(last) = found.last_mut()
        {
            last.body = &source[start..tag.at.start];
        }
    }
    found
}
