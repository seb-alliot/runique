use runique_dsl::ast::PkType;

/// The type the features of `runique` give: `pk-uuid`, else `pk-string`,
/// else `big-pk`, else `i32`, the order the framework itself follows.
pub(in crate::master) fn pk_of(features: &[String]) -> PkType {
    let has = |name: &str| features.iter().any(|feature| feature == name);
    if has("pk-uuid") {
        PkType::Uuid
    } else if has("pk-string") {
        PkType::String
    } else if has("big-pk") {
        PkType::I64
    } else {
        PkType::I32
    }
}
