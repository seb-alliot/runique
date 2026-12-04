use std::collections::HashMap;

/// A `.env` made of `vars`, read the way the commands read theirs.
pub(crate) fn env_lookup(vars: &[(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
    let vars: HashMap<&str, &str> = vars.iter().copied().collect();
    move |key| vars.get(key).map(|v| v.to_string())
}
