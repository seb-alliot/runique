use anyhow::Result;
use runique_i18n::tf;

use crate::migration::{builder_rollback::snapshots::NamesBefore, down::DownReport};

/// Shows what a `migration down` came to: the migrations taken back, those
/// whose file stays, the names no `changed_from` was written for, then the
/// error, handed back to be shown last.
pub(crate) fn show_rolled_back(report: DownReport) -> Result<()> {
    for line in lines(&report) {
        println!("{line}");
    }
    match report.failure {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

/// The lines `show_rolled_back` prints, in order.
fn lines(report: &DownReport) -> Vec<String> {
    use runique_i18n::keys::cli::migrate::info;
    let undone = match report.failure {
        Some(_) => info::DOWN_BEFORE_FAILURE,
        None => info::DOWN_UNDONE,
    };
    [
        (undone, report.undone.clone()),
        (info::DOWN_KEPT, report.kept.clone()),
        (info::DOWN_NAMES_LEFT, names(&report.left_out)),
    ]
    .into_iter()
    .filter(|(_, listed)| !listed.is_empty())
    .map(|(key, listed)| tf(key, &[listed.join("\n  ")]))
    .collect()
}

/// Each name as the models have it, then the one the snapshots have.
fn names(left_out: &NamesBefore) -> Vec<String> {
    let tables = left_out
        .tables
        .iter()
        .map(|name| format!("{} <- {}", name.now, name.before));
    let columns = left_out
        .columns
        .iter()
        .map(|(table, name)| format!("{table}.{} <- {}", name.now, name.before));
    let values = left_out.values.iter().map(|held| {
        format!(
            "enum {}: {} <- {}",
            held.name, held.value.now, held.value.before
        )
    });
    tables.chain(columns).chain(values).collect()
}

#[cfg(test)]
mod tests {
    use runique_i18n::keys::cli::migrate::info;

    use super::*;
    use crate::migration::builder_rollback::snapshots::{EnumValueBefore, NameBefore};

    fn name(now: &str, before: &str) -> NameBefore {
        NameBefore {
            now: now.into(),
            before: before.into(),
        }
    }

    #[test]
    fn a_run_with_nothing_to_say_prints_nothing() {
        assert!(lines(&DownReport::default()).is_empty());
        assert!(show_rolled_back(DownReport::default()).is_ok());
    }

    #[test]
    fn everything_the_run_came_to_is_listed() {
        let report = DownReport {
            undone: vec!["m3".into(), "m2".into()],
            kept: vec!["m1".into()],
            left_out: NamesBefore {
                tables: vec![name("books", "novels")],
                columns: vec![("books".into(), name("title", "name"))],
                values: vec![EnumValueBefore {
                    name: "genre".into(),
                    value: name("Tale", "Story"),
                }],
            },
            failure: None,
        };
        assert_eq!(
            lines(&report),
            [
                tf(info::DOWN_UNDONE, &["m3\n  m2"]),
                tf(info::DOWN_KEPT, &["m1"]),
                tf(
                    info::DOWN_NAMES_LEFT,
                    &["books <- novels\n  books.title <- name\n  enum genre: Tale <- Story"]
                ),
            ]
        );
    }

    #[test]
    fn a_failure_is_handed_back_after_what_came_before_it() {
        let report = DownReport {
            undone: vec!["m3".into()],
            failure: Some(anyhow::anyhow!("stopped")),
            ..DownReport::default()
        };
        assert_eq!(lines(&report), [tf(info::DOWN_BEFORE_FAILURE, &["m3"])]);
        assert_eq!(show_rolled_back(report).unwrap_err().to_string(), "stopped");
    }
}
