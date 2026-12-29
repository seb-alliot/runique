use std::sync::Arc;

use tower_sessions::{MemoryStore, Session};

use super::{SESSION_VERSION_KEY, session_is_current};
use crate::{auth::user::runique_user::RuniqueUser, schema::pk_type::Pk};

struct Account(Option<i32>);

impl RuniqueUser for Account {
    fn user_id(&self) -> Pk {
        Pk::default()
    }
    fn username(&self) -> &str {
        "account"
    }
    fn email(&self) -> &str {
        "account@example.com"
    }
    fn is_active(&self) -> bool {
        true
    }
    fn is_superuser(&self) -> bool {
        false
    }
    fn session_version(&self) -> i32 {
        self.0.unwrap_or_default()
    }
}

/// A session opened at `version`, or holding none.
async fn session(version: Option<i32>) -> Session {
    let session = Session::new(None, Arc::new(MemoryStore::default()), None);
    if let Some(version) = version {
        session.insert(SESSION_VERSION_KEY, version).await.unwrap();
    }
    session
}

#[tokio::test]
async fn a_session_is_current_only_at_the_accounts_version() {
    let opened = session(Some(3)).await;
    assert!(session_is_current(&opened, &Account(Some(3))).await);
    assert!(
        !session_is_current(&opened, &Account(Some(4))).await,
        "older"
    );
    assert!(
        !session_is_current(&opened, &Account(Some(2))).await,
        "newer"
    );
}

/// A session opened before the column existed lives until the first increase.
#[tokio::test]
async fn a_session_without_a_version_ends_with_the_first_increase() {
    let opened = session(None).await;
    assert!(session_is_current(&opened, &Account(Some(0))).await);
    assert!(!session_is_current(&opened, &Account(Some(1))).await);
}

#[tokio::test]
async fn a_user_type_that_declares_no_version_closes_nothing() {
    struct Minimal;
    impl RuniqueUser for Minimal {
        fn user_id(&self) -> Pk {
            Pk::default()
        }
        fn username(&self) -> &str {
            "minimal"
        }
        fn email(&self) -> &str {
            "minimal@example.com"
        }
        fn is_active(&self) -> bool {
            true
        }
        fn is_superuser(&self) -> bool {
            false
        }
    }
    assert_eq!(Minimal.session_version(), 0);
    assert!(session_is_current(&session(None).await, &Minimal).await);
}
