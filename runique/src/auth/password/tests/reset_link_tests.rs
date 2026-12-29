use std::time::Duration;

use super::ResetLinkConfig;

fn minutes(secs: u64) -> u64 {
    ResetLinkConfig {
        reset_route: String::new(),
        token_ttl: Duration::from_secs(secs),
    }
    .minutes()
}

/// The emails never announce less than the link lasts.
#[test]
fn the_lifetime_is_shown_in_whole_minutes_rounded_up() {
    assert_eq!(minutes(3600), 60);
    assert_eq!(minutes(15 * 60), 15);
    assert_eq!(minutes(61), 2);
    assert_eq!(minutes(0), 1);
}

#[test]
fn each_reason_no_link_went_out_reads_differently_and_a_failure_names_its_cause() {
    use super::ResetLinkError;
    let messages = [
        ResetLinkError::Blocked.to_string(),
        ResetLinkError::NoMailer.to_string(),
        ResetLinkError::Token(sea_orm::DbErr::Custom("no table".into())).to_string(),
        ResetLinkError::Render("no template".into()).to_string(),
        ResetLinkError::Send("no server".into()).to_string(),
    ];
    for (i, message) in messages.iter().enumerate() {
        assert!(!message.is_empty(), "reason {i}");
        assert!(!messages[..i].contains(message), "reason {i}: {message}");
    }
    for (message, cause) in messages[2..]
        .iter()
        .zip(["no table", "no template", "no server"])
    {
        assert!(message.contains(cause), "{message}");
    }
}

#[test]
fn a_blocked_account_gets_no_link_and_a_new_or_active_one_does() {
    let mut account = crate::auth::user::Model {
        id: crate::schema::pk_type::Pk::default(),
        username: "bob".into(),
        email: "bob@example.com".into(),
        password: String::new(),
        is_active: false,
        is_superuser: false,
        is_dirigeant: false,
        is_admin: false,
        created_at: None,
        updated_at: None,
        activated_at: None,
        session_version: 0,
    };
    assert!(super::may_receive_reset_link(&account), "never activated");
    account.activated_at = Some(chrono::Utc::now().naive_utc());
    assert!(!super::may_receive_reset_link(&account), "blocked");
    account.is_active = true;
    assert!(super::may_receive_reset_link(&account), "active");
}
