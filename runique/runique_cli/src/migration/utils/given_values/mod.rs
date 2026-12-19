//! The values the developer types for `migration down`: `migration down`
//! asks for them, the migration crate it launches uses them. They go from
//! one to the other through the environment of the crate, as the address of
//! the database does.
mod given_value;

pub(crate) use given_value::GivenValue;
use sea_orm::DbErr;

/// The variable of the crate's environment that holds them.
pub(crate) const VARIABLE: &str = "RUNIQUE_DOWN_VALUES";

#[cfg(test)]
tokio::task_local! {
    static GIVEN: Vec<GivenValue>;
}

/// Runs `migrations` as the crate launched with `given` would.
#[cfg(test)]
pub(crate) async fn with_given_values<T>(
    given: Vec<GivenValue>,
    migrations: impl Future<Output = T>,
) -> T {
    GIVEN.scope(given, migrations).await
}

/// `given` as the text of the variable.
pub(crate) fn to_text(given: &[GivenValue]) -> serde_json::Result<String> {
    serde_json::to_string(given)
}

fn from_text(text: &str) -> serde_json::Result<Vec<GivenValue>> {
    serde_json::from_str(text)
}

/// The value typed for `item` of `owner`, the column of a table or the value
/// of an enum, which the migration `migration` asks for.
pub(crate) fn given_to(
    migration: &str,
    owner: &str,
    item: &str,
) -> Result<Option<GivenValue>, DbErr> {
    #[cfg(test)]
    if let Ok(given) = GIVEN.try_with(Clone::clone) {
        return Ok(find(given, migration, owner, item));
    }
    let Ok(text) = std::env::var(VARIABLE) else {
        return Ok(None);
    };
    let given = from_text(&text).map_err(|e| DbErr::Custom(format!("{VARIABLE}: {e}")))?;
    Ok(find(given, migration, owner, item))
}

fn find(given: Vec<GivenValue>, migration: &str, owner: &str, item: &str) -> Option<GivenValue> {
    given
        .into_iter()
        .find(|value| value.migration == migration && value.owner == owner && value.item == item)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::types::ColumnType;

    #[test]
    fn each_value_is_read_back_and_found_by_what_asks_for_it() {
        let pages = |migration: &str, value: &str| {
            GivenValue::to_column(
                migration,
                "books",
                "pages",
                (ColumnType::Integer, None),
                value,
            )
        };
        let conte = GivenValue::to_enum_rows("m1", "genre", "Conte", "L'\"été\"");
        let given = vec![pages("m1", "5"), pages("m2", "6"), conte.clone()];
        let read = from_text(&to_text(&given).unwrap()).unwrap();
        assert_eq!(read, given);
        assert_eq!(
            find(read.clone(), "m2", "books", "pages"),
            Some(pages("m2", "6"))
        );
        assert_eq!(find(read.clone(), "m1", "genre", "Conte"), Some(conte));
        assert_eq!(find(read.clone(), "m3", "books", "pages"), None);
        assert_eq!(find(read, "m1", "genre", "Roman"), None);
    }
}
