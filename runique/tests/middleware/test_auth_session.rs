// Tests pour CurrentUser (auth_session)
use runique::auth::user::current_user::CurrentUser;

use crate::helpers::pk::pk;

#[test]
fn test_current_user_superuser() {
    let user = CurrentUser {
        id: pk(3),
        username: "root".to_string(),
        rank: runique::auth::permissions::rank::Rank::Superuser,
        groups: vec![],
        rights: Vec::new(),
    };
    assert!(user.can_access_admin());
    assert!(user.can_access_resource("any")); // superuser bypass
}
