use std::fmt;

use runique_i18n::tf;

/// What a refusal is about, by its type: it says in which file of `errors/`
/// its reason is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum About {
    Table(String),
    Enum(String),
    /// A file the command could not read: a model, a block, a snapshot.
    File(String),
}

/// A refusal: the key of its message (a constant of `runique_i18n::keys`)
/// and its arguments, never a text. The text is made only when the refusal
/// is shown, in the language of that moment. `about` names the tables, the
/// enums or the files it is about, when it is about some.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Refusal {
    pub(crate) key: &'static str,
    pub(crate) args: Vec<String>,
    pub(crate) about: Vec<About>,
}

impl Refusal {
    /// The refusal `key` says, with what its message names.
    pub(crate) fn new<T: ToString>(key: &'static str, args: impl IntoIterator<Item = T>) -> Self {
        Self {
            key,
            args: args.into_iter().map(|arg| arg.to_string()).collect(),
            about: Vec::new(),
        }
    }

    /// A refusal whose message names nothing.
    pub(crate) fn bare(key: &'static str) -> Self {
        Self {
            key,
            args: Vec::new(),
            about: Vec::new(),
        }
    }

    /// The same refusal, about the table `table` too.
    pub(crate) fn about_table(mut self, table: impl ToString) -> Self {
        self.about.push(About::Table(table.to_string()));
        self
    }

    /// The same refusal, about the enum `name` too.
    pub(crate) fn about_enum(mut self, name: impl ToString) -> Self {
        self.about.push(About::Enum(name.to_string()));
        self
    }

    /// The same refusal, about the file `file` too.
    pub(crate) fn about_file(mut self, file: impl ToString) -> Self {
        self.about.push(About::File(file.to_string()));
        self
    }

    /// What `error` is about: what its refusal names, the outermost one
    /// when a refusal carries another; nothing when it is no refusal.
    pub(crate) fn about_of(error: &anyhow::Error) -> Vec<About> {
        error
            .downcast_ref::<Self>()
            .map(|refusal| refusal.about.clone())
            .unwrap_or_default()
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", tf(self.key, &self.args))
    }
}

impl std::error::Error for Refusal {}

#[cfg(test)]
mod tests {
    use runique_i18n::keys::cli::makemigrations::error::{DUPLICATE_TABLE, TABLES_DIFFER_BY_CASE};

    use super::*;

    #[test]
    fn a_refusal_holds_its_key_and_its_arguments() {
        let refusal = Refusal::new(TABLES_DIFFER_BY_CASE, ["Post", "post"]);
        assert_eq!(refusal.key, TABLES_DIFFER_BY_CASE);
        assert_eq!(refusal.args, ["Post", "post"]);
        assert_eq!(Refusal::new(DUPLICATE_TABLE, [3]).args, ["3"]);
        assert!(Refusal::bare(DUPLICATE_TABLE).args.is_empty());
        assert!(refusal.about.is_empty());
        assert_eq!(
            refusal
                .about_table("Post")
                .about_enum("genre")
                .about_file("src/entities/post.rs")
                .about,
            [
                About::Table("Post".into()),
                About::Enum("genre".into()),
                About::File("src/entities/post.rs".into()),
            ]
        );
    }

    // The text is the one of the message, made when the refusal is shown;
    // carried by an error, the refusal is still there to be read.
    #[test]
    fn its_text_is_made_when_it_is_shown() {
        let refusal = Refusal::new(TABLES_DIFFER_BY_CASE, ["Post", "post"]);
        assert_eq!(
            refusal.to_string(),
            tf(TABLES_DIFFER_BY_CASE, &["Post", "post"])
        );
        let error: anyhow::Error = refusal.clone().into();
        assert_eq!(error.to_string(), refusal.to_string());
        assert_eq!(error.downcast_ref::<Refusal>(), Some(&refusal));
    }

    // Read from the error that carries it: the outermost refusal answers,
    // and an error that is no refusal is about nothing.
    #[test]
    fn what_an_error_is_about_is_read_from_its_outermost_refusal() {
        use anyhow::Context;
        let inner: anyhow::Result<()> = Err(Refusal::new(DUPLICATE_TABLE, ["post"])
            .about_table("post")
            .into());
        assert_eq!(
            Refusal::about_of(inner.as_ref().unwrap_err()),
            [About::Table("post".into())]
        );
        let outer = inner
            .with_context(|| Refusal::bare(TABLES_DIFFER_BY_CASE).about_file("post.rs"))
            .unwrap_err();
        assert_eq!(Refusal::about_of(&outer), [About::File("post.rs".into())]);
        let plain = anyhow::anyhow!("disk").context(Refusal::bare(DUPLICATE_TABLE));
        assert!(Refusal::about_of(&plain).is_empty());
        assert!(Refusal::about_of(&anyhow::anyhow!("disk")).is_empty());
    }
}
