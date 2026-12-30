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

pub(crate) struct Tag<'a> {
    pub(in crate::component) at: Range<usize>,
    /// `{% for x in y %}`, delimiters included.
    pub(in crate::component) text: &'a str,
    /// Its first word: `for`.
    pub(crate) word: &'a str,
}

/// The `{% … %}` tags Tera reads in `source`.
pub(crate) fn tags(source: &str) -> impl Iterator<Item = Tag<'_>> {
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
pub(in crate::component) struct Definition<'a> {
    pub(in crate::component) name: String,
    /// The opening tag: name, parameters and metadata.
    pub(in crate::component) head: &'a str,
    pub(in crate::component) body: &'a str,
}

/// The components `source` defines. One left open runs to the end of the
/// source: Tera's own error says more about it.
pub(in crate::component) fn definitions(source: &str) -> Vec<Definition<'_>> {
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

/// `source` with its component `from` named `to`, where it is opened and where
/// it is closed; the lines stay the same.
#[cfg(feature = "admin")]
pub(in crate::component) fn renamed(source: &str, from: &str, to: &str) -> String {
    let mut written = String::with_capacity(source.len());
    let mut kept = 0;
    let mut inside = false;
    for tag in tags(source) {
        if let Some(caps) = NAME.captures(tag.text) {
            let Some(name) = caps.name("name") else {
                continue;
            };
            inside = name.as_str().split_whitespace().collect::<String>() == from;
            if inside {
                written.push_str(&source[kept..tag.at.start + name.start()]);
                written.push_str(to);
                kept = tag.at.start + name.end();
            }
        } else if tag.word == "endcomponent" && inside {
            written.push_str(&source[kept..tag.at.start]);
            // Closed as it was, its dashes kept, without a name.
            let dash = |there: bool| if there { "-" } else { "" };
            written.push_str(&format!(
                "{{%{} endcomponent {}%}}",
                dash(tag.text.starts_with("{%-")),
                dash(tag.text.ends_with("-%}"))
            ));
            written.push_str(&"\n".repeat(tag.text.matches('\n').count()));
            kept = tag.at.end;
            inside = false;
        }
    }
    written.push_str(&source[kept..]);
    written
}

/// The names a `<` may call a component by.
#[cfg(feature = "admin")]
static CALL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<\s*(?P<name>\w+(?:\s*\.\s*\w+)*)").unwrap());

/// The components `source` may call, in order: a comparison written `a <b` is
/// in it too, under a name no component has.
#[cfg(feature = "admin")]
pub(crate) fn calls(source: &str) -> Vec<String> {
    MARKUP
        .captures_iter(source)
        .filter(|markup| match markup.name("word") {
            Some(word) => word.as_str() != "component",
            // Neither a comment nor a `raw` section: an expression.
            None => markup[0].starts_with("{{"),
        })
        .flat_map(|markup| CALL.captures_iter(markup.get_match().as_str()))
        .map(|caps| caps["name"].split_whitespace().collect())
        .collect()
}

/// The templates `source` extends or includes, in order.
#[cfg(feature = "admin")]
pub(crate) fn templates(source: &str) -> Vec<String> {
    tags(source)
        .filter(|tag| matches!(tag.word, "extends" | "include"))
        .filter_map(|tag| tag.text.split(['"', '\'', '`']).nth(1).map(str::to_string))
        .collect()
}
