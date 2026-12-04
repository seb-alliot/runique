use chrono::{DateTime, Duration, Utc};

/// What the files of a run are named with: the first second, from `now`
/// on, that no migration of `applied` carries. A run that falls in the
/// second of an applied migration would give its file the same name, and a
/// migration that was applied is never written again: the run takes the
/// next second. `applied` are the migrations that are not waiting.
pub(crate) fn timestamp(now: DateTime<Utc>, applied: &[String]) -> String {
    let mut second = now;
    loop {
        let stamp = second.format("%Y%m%d_%H%M%S").to_string();
        let taken = format!("m{stamp}_");
        if !applied.iter().any(|module| module.starts_with(&taken)) {
            return stamp;
        }
        second += Duration::seconds(1);
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn at_midnight() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
    }

    #[test]
    fn a_free_second_is_taken_as_it_is() {
        assert_eq!(timestamp(at_midnight(), &[]), "20260101_000000");
        assert_eq!(
            timestamp(
                at_midnight(),
                &[
                    "m20251231_235959_alter_post_table".to_string(),
                    "m20260101_000001_alter_post_table".to_string(),
                    "seed_the_posts".to_string(),
                ]
            ),
            "20260101_000000"
        );
    }

    #[test]
    fn the_second_of_an_applied_migration_is_left_to_it() {
        let applied = [
            "m20260101_000000_alter_post_table".to_string(),
            "m20260101_000001_create_tag_table".to_string(),
        ];
        assert_eq!(timestamp(at_midnight(), &applied), "20260101_000002");
        assert_eq!(timestamp(at_midnight(), &applied[..1]), "20260101_000001");
    }
}
