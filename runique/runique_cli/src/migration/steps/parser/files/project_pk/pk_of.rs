use super::*;

/// The type the features of `runique` give: `pk-uuid`, else `big-pk`, else
/// `i32`, the order the framework itself follows.
pub(crate) fn pk_of(features: &[String]) -> PkType {
    let has = |name: &str| features.iter().any(|feature| feature == name);
    if has("pk-uuid") {
        PkType::Uuid
    } else if has("big-pk") {
        PkType::I64
    } else {
        PkType::I32
    }
}
