use runique::security::password::{BaseHash, Manual, PasswordHasher};

const PREFIX: &str = "$demo-custom$";

#[derive(Debug, Clone)]
pub struct DemoCustom;

impl PasswordHasher for DemoCustom {
    fn hash(&self, password: &str) -> Result<String, String> {
        BaseHash::new()
            .hash(password, &Manual::Argon2)
            .map(|inner| format!("{PREFIX}{inner}"))
    }
    fn verify(&self, password: &str, hash: &str) -> bool {
        hash.strip_prefix(PREFIX)
            .is_some_and(|inner| BaseHash::new().verify(password, inner))
    }
    fn is_hash(&self, value: &str) -> bool {
        value.starts_with(PREFIX)
    }
    fn algorithm_name(&self) -> &str {
        "demo-custom"
    }
}
