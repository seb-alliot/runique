//! The text of a call to the `runtime`, for what a migration does through
//! Runique: every `write` that goes through it is written here, once.

/// The public path of the `runtime`, as a migration names it: the files
/// already generated in the projects call it, it never changes.
pub(crate) const RUNTIME: &str = "runique_cli::migration::runtime::";

/// The line of a migration that calls `function` of the `runtime` with
/// `arguments`, after the manager.
pub(crate) fn runtime_call(function: &str, arguments: &[String]) -> String {
    format!(
        "        {RUNTIME}{function}(manager, {}).await?;\n\n",
        arguments.join(", ")
    )
}

/// The same call when it doesn't fit on a line: each of `arguments` on its
/// own line after the manager, written as it is given, its indent included.
pub(crate) fn runtime_call_lines(function: &str, arguments: &[String]) -> String {
    let arguments: String = arguments
        .iter()
        .map(|argument| format!("{argument},\n"))
        .collect();
    format!(
        "        {RUNTIME}{function}(\n            manager,\n{arguments}        )\n        .await?;\n\n"
    )
}

/// `value` as a string of the migration.
pub(crate) fn text(value: &str) -> String {
    format!("{value:?}")
}

/// `values` as a slice of strings of the migration.
pub(crate) fn texts(values: &[String]) -> String {
    let values: Vec<String> = values.iter().map(|value| text(value)).collect();
    format!("&[{}]", values.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_call_names_the_runtime_by_its_public_path_and_gives_the_manager_first() {
        assert_eq!(
            runtime_call("do_it", &[text("a"), texts(&["b".into(), "c".into()])]),
            "        runique_cli::migration::runtime::do_it(manager, \"a\", &[\"b\", \"c\"]).await?;\n\n"
        );
    }

    #[test]
    fn a_call_on_several_lines_gives_each_argument_its_line_after_the_manager() {
        assert_eq!(
            runtime_call_lines(
                "do_it",
                &["            \"a\"".into(), "            B".into()]
            ),
            "        runique_cli::migration::runtime::do_it(\n            manager,\n            \"a\",\n            B,\n        )\n        .await?;\n\n"
        );
    }

    #[test]
    fn a_text_is_quoted_and_what_would_end_it_is_escaped() {
        assert_eq!(text("genre"), "\"genre\"");
        assert_eq!(text("a\"b"), "\"a\\\"b\"");
        assert_eq!(texts(&[]), "&[]");
    }
}
