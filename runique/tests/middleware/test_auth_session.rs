// Tests pour CurrentUser (auth_session)
use runique::auth::user::current_user::CurrentUser;

use crate::helpers::pk::pk;

#[test]
fn test_current_user_superuser() {
    let user = CurrentUser {
        id: pk(3),
        username: "root".to_string(),
        rang: runique::auth::permissions::rank::Rang::Superuser,
        groupes: vec![],
        droits: Vec::new(),
    };
    assert!(user.can_access_admin());
    assert!(user.can_access_resource("any")); // superuser bypass
}
