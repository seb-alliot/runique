//! Alone in its process: the global password config is `Auto` with a custom
//! hasher, whose hash carries none of the built-in prefixes: `finalize` and
//! `to_value` recognize it through the trait.
use runique::{
    forms::data::form_data,
    prelude::*,
    security::password::{Manual, PasswordConfig, PasswordHasher, password_init},
};

#[derive(Debug, Clone)]
struct Reversed;

impl PasswordHasher for Reversed {
    fn hash(&self, password: &str) -> Result<String, String> {
        Ok(format!(
            "rev${}",
            password.chars().rev().collect::<String>()
        ))
    }
    fn verify(&self, password: &str, hash: &str) -> bool {
        hash == self.hash(password).unwrap()
    }
    fn is_hash(&self, value: &str) -> bool {
        value.starts_with("rev$")
    }
    fn algorithm_name(&self) -> &str {
        "reversed"
    }
}

const HASHED: &str = "rev$terces";

fn init() {
    password_init(PasswordConfig::auto_with(Manual::Custom(Box::new(
        Reversed,
    ))));
}

#[tokio::test]
async fn a_typed_password_leaves_as_the_custom_hash() {
    init();
    let mut field = TextField::password("password");
    field.set_submitted_value("secret");
    assert_eq!(field.to_value(), Ok(None), "never the typed text");
    field.finalize().await.unwrap();
    assert_eq!(field.to_value(), Ok(Some(HASHED.into())));
}

#[tokio::test]
async fn a_second_finalize_never_hashes_the_hash_again() {
    init();
    let mut field = TextField::password("password");
    field.set_submitted_value("secret");
    field.finalize().await.unwrap();
    field.finalize().await.unwrap();
    assert_eq!(field.value(), HASHED);
    assert_eq!(field.to_value(), Ok(Some(HASHED.into())));
}

#[tokio::test]
async fn a_typed_value_shaped_like_the_custom_hash_is_still_hashed() {
    init();
    let mut field = TextField::password("password");
    field.set_submitted_value(HASHED);
    field.finalize().await.unwrap();
    assert_eq!(field.value(), "rev$secret$ver");
}

#[tokio::test]
async fn a_password_set_by_code_never_leaves_before_finalize_then_is_hashed_once() {
    init();
    let mut field = TextField::password("password");
    field.set_value("secret");
    assert_eq!(field.to_value(), Ok(None));
    field.finalize().await.unwrap();
    assert_eq!(field.value(), HASHED);
    assert_eq!(field.to_value(), Ok(Some(HASHED.into())));
}

#[tokio::test]
async fn a_custom_hash_set_by_code_is_kept_as_is() {
    init();
    let mut field = TextField::password("password");
    field.set_value(HASHED);
    assert_eq!(field.to_value(), Ok(Some(HASHED.into())));
    field.finalize().await.unwrap();
    assert_eq!(field.value(), HASHED);
}

#[tokio::test]
async fn a_built_in_hash_set_by_code_is_never_stored_as_is() {
    init();
    let mut field = TextField::password("password");
    field.set_value("$2pass");
    assert_eq!(field.to_value(), Ok(None));
    assert!(
        field.finalize().await.is_err(),
        "refused: looks like a hash"
    );
    assert_eq!(field.to_value(), Ok(None));
}

#[tokio::test]
async fn a_new_value_after_finalize_is_hashed_again() {
    init();
    let mut field = TextField::password("password");
    field.set_submitted_value("secret");
    field.finalize().await.unwrap();
    field.set_submitted_value("other");
    assert_eq!(field.to_value(), Ok(None));
    field.finalize().await.unwrap();
    assert_eq!(field.value(), "rev$rehto");
}

#[tokio::test]
async fn a_marked_secret_that_finalize_never_hashes_never_leaves() {
    init();
    let mut field = TextField::text("api_key");
    field.base.mark_password();
    field.set_value("sk_live_x");
    field.finalize().await.unwrap();
    assert_eq!(field.value(), "sk_live_x");
    assert_eq!(field.to_value(), Ok(None));
}

#[tokio::test]
async fn an_empty_password_keeps_the_stored_one() {
    init();
    let mut field = TextField::password("password");
    field.set_submitted_value("");
    field.finalize().await.unwrap();
    assert_eq!(field.to_value(), Ok(None));
    assert!(field.keeps_when_empty());
}

#[tokio::test]
async fn a_no_hash_field_never_leaves() {
    init();
    let mut field = TextField::password("password").no_hash();
    field.set_submitted_value("secret");
    field.finalize().await.unwrap();
    assert_eq!(field.value(), "secret");
    assert_eq!(field.to_value(), Ok(None));
}

#[test]
fn form_data_hashes_whatever_it_reads_even_a_custom_hash() {
    init();
    assert_eq!(
        form_data::password(HASHED, "password").unwrap(),
        "rev$secret$ver"
    );
    assert_eq!(form_data::password("secret", "password").unwrap(), HASHED);
}

#[tokio::test]
async fn a_value_written_over_the_hash_never_leaves_as_the_hash() {
    init();
    let mut field = TextField::password("password");
    field.set_submitted_value("secret");
    field.finalize().await.unwrap();
    field.base.value = "plain".into();
    assert_eq!(field.to_value(), Ok(None));
    field.base.value = HASHED.into();
    assert_eq!(field.to_value(), Ok(Some(HASHED.into())));
}
