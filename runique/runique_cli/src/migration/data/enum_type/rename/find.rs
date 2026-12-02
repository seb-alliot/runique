use super::RenameEnumType;
use crate::migration::types::ParsedEnum;

/// From its former name to its name. An enum the models declare and the
/// database doesn't have is the one the database has under another name
/// when that one is no longer declared and a column that used it now uses
/// the new one: the same columns, another name for their enum. A former
/// enum is taken once, by the first enum that shares a column with it, in
/// the order of `current`.
///
/// What the two hold is not compared: a renamed enum may change its values
/// in the same run, which is found afterwards, against the former ones.
pub(crate) fn find(previous: &[ParsedEnum], current: &[ParsedEnum]) -> Vec<RenameEnumType> {
    let mut renamed: Vec<RenameEnumType> = Vec::new();
    let gone = previous
        .iter()
        .filter(|known| !current.iter().any(|declared| declared.name == known.name));
    let fresh: Vec<&ParsedEnum> = current
        .iter()
        .filter(|declared| !previous.iter().any(|known| known.name == declared.name))
        .collect();
    for former in gone {
        let heir = fresh.iter().find(|declared| {
            !renamed.iter().any(|taken| taken.to == declared.name)
                && declared
                    .places
                    .iter()
                    .any(|place| former.places.contains(place))
        });
        if let Some(declared) = heir {
            renamed.push(RenameEnumType {
                from: former.name.clone(),
                to: declared.name.clone(),
            });
        }
    }
    renamed
}
