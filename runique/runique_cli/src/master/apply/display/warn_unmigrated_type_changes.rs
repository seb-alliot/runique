use runique_i18n::t;

/// Says so loudly, in yellow on a terminal (crossterm: ANSI, or the Windows
/// console API on a terminal without it), plain when piped or with `NO_COLOR`.
pub(crate) fn warn_unmigrated_type_changes(lines: &[String]) {
    use std::io::IsTerminal;

    use crossterm::style::{Attribute, Color, Print, ResetColor, SetAttribute, SetForegroundColor};

    if lines.is_empty() {
        return;
    }
    let text = format!(
        "\n{}\n{}\n{}\n",
        t(runique_i18n::keys::cli::makemigrations::error::TYPE_CHANGE_NOT_MIGRATED),
        lines.join("\n"),
        t(runique_i18n::keys::cli::makemigrations::error::TYPE_CHANGE_WRITE_BY_HAND)
    );
    let mut err = std::io::stderr();
    let colored = err.is_terminal() && std::env::var_os("NO_COLOR").is_none();
    let printed = colored
        && crossterm::execute!(
            err,
            SetForegroundColor(Color::Yellow),
            SetAttribute(Attribute::Bold),
            Print(&text),
            SetAttribute(Attribute::Reset),
            ResetColor
        )
        .is_ok();
    if !printed {
        eprint!("{text}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        atomic::tests::TempDir,
        utils::child::{self, Ran},
    };

    // What the parent reads: stderr is the process's own, and not a terminal.
    #[test]
    fn child_warns() {
        let Some(case) = child::case() else {
            return;
        };
        match case.as_str() {
            "lines" => warn_unmigrated_type_changes(&["first".to_string(), "second".to_string()]),
            "none" => warn_unmigrated_type_changes(&[]),
            other => panic!("unknown case {other}"),
        }
    }

    fn warned(case: &str, env: &[(&str, &str)]) -> Ran {
        let dir = TempDir::new();
        let ran = child::run(
            concat!(module_path!(), "::child_warns"),
            case,
            dir.path(),
            env,
        );
        assert!(ran.success, "{}", ran.stderr);
        ran
    }

    fn heading() -> String {
        t(runique_i18n::keys::cli::makemigrations::error::TYPE_CHANGE_NOT_MIGRATED).into_owned()
    }

    // Piped, whatever `NO_COLOR` says: plain text, no escape sequence, and
    // the text is shown (not swallowed by a color attempt that did not print).
    #[test]
    fn the_lines_are_told_on_stderr_in_plain_text_when_piped() {
        let expected = format!(
            "\n{}\nfirst\nsecond\n{}\n",
            heading(),
            t(runique_i18n::keys::cli::makemigrations::error::TYPE_CHANGE_WRITE_BY_HAND)
        );
        for env in [&[][..], &[("NO_COLOR", "1")][..]] {
            let ran = warned("lines", env);
            assert!(ran.stderr.contains(&expected), "{}", ran.stderr);
            assert!(!ran.stderr.contains('\x1b'), "{:?}", ran.stderr);
        }
    }

    #[test]
    fn without_lines_nothing_is_told() {
        let ran = warned("none", &[]);
        assert!(!ran.stderr.contains(&heading()), "{}", ran.stderr);
        assert!(!ran.stdout.contains(&heading()), "{}", ran.stdout);
    }
}
