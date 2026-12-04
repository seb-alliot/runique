use anyhow::Result;
use runique_i18n::tf;

use crate::migration::up::ApplyReport;

/// Shows what a `migration up` came to (Sébastien, 2026-12-03). Done: the
/// migrations finished, then the snapshots of a former format written
/// again; the end of the run is told by the master. Failed: the migrations
/// the database applied before the error, then the error, handed back to be
/// shown last.
pub(crate) fn show_applied(report: ApplyReport) -> Result<()> {
    for line in lines(&report) {
        println!("{line}");
    }
    match report.failure {
        Some((_, error)) => Err(error),
        None => Ok(()),
    }
}

/// The lines `show_applied` prints, in order.
fn lines(report: &ApplyReport) -> Vec<String> {
    let listed = |names: &[String]| names.join("\n  ");
    let mut lines = Vec::new();
    match &report.failure {
        Some((applied, _)) if !applied.is_empty() => lines.push(tf(
            runique_i18n::keys::cli::migrate::info::APPLIED_BEFORE_FAILURE,
            &[listed(applied)],
        )),
        Some(_) => {}
        None => {
            if !report.finished.is_empty() {
                lines.push(tf(
                    runique_i18n::keys::cli::migrate::info::FINISHED,
                    &[listed(&report.finished)],
                ));
            }
            if report.upgraded != 0 {
                lines.push(tf(
                    runique_i18n::keys::cli::migrate::info::SNAPSHOTS_UPGRADED,
                    &[report.upgraded],
                ));
            }
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use runique_i18n::keys::cli::migrate::info;

    use super::*;

    fn report(finished: &[&str], upgraded: usize) -> ApplyReport {
        ApplyReport {
            finished: finished.iter().map(|name| name.to_string()).collect(),
            upgraded,
            failure: None,
        }
    }

    #[test]
    fn a_run_done_tells_what_it_finished_then_what_it_upgraded() {
        assert_eq!(
            lines(&report(&["m1", "m2"], 3)),
            [
                tf(info::FINISHED, &["m1\n  m2"]),
                tf(info::SNAPSHOTS_UPGRADED, &[3])
            ]
        );
        assert_eq!(lines(&report(&["m1"], 0)), [tf(info::FINISHED, &["m1"])]);
        assert_eq!(lines(&report(&[], 1)), [tf(info::SNAPSHOTS_UPGRADED, &[1])]);
        assert!(lines(&report(&[], 0)).is_empty());
        assert!(show_applied(report(&["m1"], 1)).is_ok());
    }

    // The error is handed back, after what the database applied before it.
    #[test]
    fn a_run_failed_tells_what_was_applied_then_hands_the_error_back() {
        let failed = |applied: &[&str]| ApplyReport {
            finished: Vec::new(),
            upgraded: 0,
            failure: Some((
                applied.iter().map(|name| name.to_string()).collect(),
                anyhow::anyhow!("crate"),
            )),
        };
        assert_eq!(
            lines(&failed(&["m1", "m2"])),
            [tf(info::APPLIED_BEFORE_FAILURE, &["m1\n  m2"])]
        );
        assert!(lines(&failed(&[])).is_empty());
        assert_eq!(
            show_applied(failed(&["m1"])).unwrap_err().to_string(),
            "crate"
        );
    }
}
