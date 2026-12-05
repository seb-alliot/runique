use runique::{
    prelude::{runique_users::ActiveModel as UserActiveModel, *},
    runique_test::{TestFailure, runique_test},
};
use sea_orm::DbErr;

use crate::{backend::auth::find_user_by_username, forms::RegisterForm};

const USERNAME: &str = "runique_test_rollback";

/// Creates a user and finds it again through the app's own lookup. Once the
/// run is over, this user must not exist in the database: check the admin.
#[tokio::test]
async fn created_user_is_visible_inside_the_test() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        UserActiveModel {
            username: Set(USERNAME.to_string()),
            email: Set("runique_test_rollback@example.com".to_string()),
            password: Set("not-a-real-hash".to_string()),
            is_active: Set(false),
            is_dirigeant: Set(false),
            is_admin: Set(false),
            is_superuser: Set(false),
            ..Default::default()
        }
        .insert(db)
        .await?;

        find_user_by_username(db, USERNAME)
            .await
            .map(|_| ())
            .ok_or_else(|| {
                DbErr::Custom("the user should be visible in its own transaction".into())
            })
    })
    .await
}

#[tokio::test]
async fn unknown_username_is_not_found() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        match find_user_by_username(db, "nobody_has_this_name").await {
            None => Ok(()),
            Some(_) => Err(DbErr::Custom("an unknown username was found".into())),
        }
    })
    .await
}

const SIGNUP: &str = "runique_test_signup";
const TYPED: &str = "Runique-Test-2026!";

/// The generic save, outside the admin, writes every field of the form, the
/// password among them: stored as its hash, never as the text typed in.
/// `-- --nocapture` shows the queries it ran.
#[tokio::test]
async fn the_generic_save_writes_the_password_as_its_hash() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        let req = super::form_save::named_request(
            db,
            "register",
            &[],
            &[
                ("username", SIGNUP),
                ("email", "runique_test_signup@example.com"),
                ("password", TYPED),
            ],
        );
        let validated = ValidationForm::try_form(req.form::<RegisterForm>("register"), &req)
            .await
            .map_err(|form| {
                DbErr::Custom(format!(
                    "the form should be valid: {:?}",
                    form.forms().errors()
                ))
            })?;
        if validated.save(db).await.is_err() {
            return Err(DbErr::Custom(
                "the generic save should create the account".into(),
            ));
        }

        let account = find_user_by_username(db, SIGNUP)
            .await
            .ok_or_else(|| DbErr::Custom("the account should exist".into()))?;
        if account.password == TYPED {
            return Err(DbErr::Custom("the password was stored as typed".into()));
        }
        if !runique::security::password::verify(TYPED, &account.password) {
            return Err(DbErr::Custom(format!(
                "the stored value isn't the typed password's hash: {}",
                account.password
            )));
        }
        Ok(())
    })
    .await
}

/// The activation email writes the username as is: a name that could carry HTML
/// is refused, also when sent as entities, which the form decodes first.
#[tokio::test]
async fn a_username_that_could_carry_html_is_refused() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        for (username, accepted) in [
            ("&lt;a href=evil&gt;click&lt;/a&gt;", false),
            ("user_&amp;_name", false),
            ("user_'_name", false),
            ("user_\"_name", false),
            ("user_#_name", false),
            ("valid_user-name.1", true),
        ] {
            let req = super::form_save::named_request(
                db,
                "register",
                &[],
                &[
                    ("username", username),
                    ("email", "runique_test_html@example.com"),
                    ("password", TYPED),
                ],
            );
            let result = ValidationForm::try_form(req.form::<RegisterForm>("register"), &req).await;
            if result.is_ok() != accepted {
                return Err(DbErr::Custom(format!(
                    "{username}: expected accepted = {accepted}"
                )));
            }
        }
        Ok(())
    })
    .await
}

const SIGN_IN: &str = "runique_test_rehash";

/// A sign-in with a bcrypt hash, under the site's password configuration
/// (`password_config()`, the one `main` sets), rewrites it on the app's own
/// database. The account is read before and after the sign-in, both states are
/// printed and compared: the hash moves to the site's algorithm, still verifies
/// the same password, the account signed in carries it, and `updated_at` moves.
/// A second sign-in then leaves the account as it is: same hash, same
/// `updated_at`, the hash already being of the site's algorithm.
/// Every check reads the site's configuration: if the one in force differs
/// (another test set the default first), or the site uses bcrypt, it fails.
#[tokio::test]
async fn a_sign_in_rewrites_a_hash_of_an_older_algorithm() -> Result<(), TestFailure> {
    use runique::security::password::{BaseHash, Manual, PasswordService, password_init, verify};

    password_init(crate::password_config());
    let site = PasswordService::new(crate::password_config());
    runique_test::<ADb>(super::ENV, async |db| {
        let long_ago = chrono::NaiveDate::from_ymd_opt(2000, 1, 1)
            .and_then(|day| day.and_hms_opt(0, 0, 0))
            .ok_or_else(|| DbErr::Custom("invalid date".into()))?;
        let bcrypt = BaseHash::new()
            .hash(TYPED, &Manual::Bcrypt)
            .map_err(DbErr::Custom)?;
        UserActiveModel {
            username: Set(SIGN_IN.to_string()),
            email: Set("runique_test_rehash@example.com".to_string()),
            password: Set(bcrypt),
            is_active: Set(true),
            is_dirigeant: Set(false),
            is_admin: Set(false),
            is_superuser: Set(false),
            activated_at: Set(Some(long_ago)),
            updated_at: Set(Some(long_ago)),
            ..Default::default()
        }
        .insert(db)
        .await?;

        let before = find_user_by_username(db, SIGN_IN)
            .await
            .ok_or_else(|| DbErr::Custom("the account should exist".into()))?;
        println!(
            "before: {} | updated_at {:?}",
            before.password, before.updated_at
        );
        if site.is_algorithm_current(&before.password) {
            return Err(DbErr::Custom(
                "precondition: the stored hash should not be of the site's algorithm".into(),
            ));
        }

        let signed_in = runique::auth::authenticate_user(db, SIGN_IN, TYPED)
            .await
            .ok_or_else(|| DbErr::Custom("the sign-in should succeed".into()))?;

        let after = find_user_by_username(db, SIGN_IN)
            .await
            .ok_or_else(|| DbErr::Custom("the account should exist".into()))?;
        println!(
            "after:  {} | updated_at {:?}",
            after.password, after.updated_at
        );

        if after.password == before.password {
            return Err(DbErr::Custom("the hash should be rewritten".into()));
        }
        if !site.is_algorithm_current(&after.password) {
            return Err(DbErr::Custom(
                "the hash should be rewritten with the site's algorithm".into(),
            ));
        }
        if !verify(TYPED, &after.password) {
            return Err(DbErr::Custom(
                "the rewritten hash should verify the same password".into(),
            ));
        }
        if signed_in.password != after.password {
            return Err(DbErr::Custom(
                "the account signed in should carry the hash now stored".into(),
            ));
        }
        if after.updated_at <= before.updated_at {
            return Err(DbErr::Custom("the rewrite should date the account".into()));
        }

        let signed_in_again = runique::auth::authenticate_user(db, SIGN_IN, TYPED)
            .await
            .ok_or_else(|| DbErr::Custom("the second sign-in should succeed".into()))?;

        let again = find_user_by_username(db, SIGN_IN)
            .await
            .ok_or_else(|| DbErr::Custom("the account should exist".into()))?;
        println!(
            "again:  {} | updated_at {:?}",
            again.password, again.updated_at
        );

        if again.password != after.password {
            return Err(DbErr::Custom(
                "a hash of the site's algorithm should not be rewritten".into(),
            ));
        }
        if again.updated_at != after.updated_at {
            return Err(DbErr::Custom(
                "a second sign-in should write nothing".into(),
            ));
        }
        if signed_in_again.password != again.password {
            return Err(DbErr::Custom(
                "the account signed in again should carry the hash stored".into(),
            ));
        }
        Ok(())
    })
    .await
}
