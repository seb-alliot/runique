/// The packages named `name` in cargo's description of a project (`cargo
/// metadata`), in the order cargo lists them.
pub(crate) fn packages_named<'a>(
    metadata: &'a serde_json::Value,
    name: &'a str,
) -> impl Iterator<Item = &'a serde_json::Value> {
    metadata["packages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(move |package| package["name"].as_str() == Some(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_packages_are_found_by_their_whole_name_in_cargo_s_order() {
        let metadata = serde_json::json!({ "packages": [
            { "name": "runique", "id": "a" },
            { "name": "runique_dsl", "id": "b" },
            { "name": "runique", "id": "c" },
        ] });
        let ids: Vec<&str> = packages_named(&metadata, "runique")
            .map(|package| package["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["a", "c"]);
        assert_eq!(packages_named(&metadata, "serde").count(), 0);
        assert_eq!(packages_named(&serde_json::json!({}), "runique").count(), 0);
    }
}
