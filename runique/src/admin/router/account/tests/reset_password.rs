use super::AccountLink;

#[test]
fn each_mail_has_its_own_subject() {
    let reset = AccountLink::Reset.subject();
    let welcome = AccountLink::Welcome.subject();
    assert_eq!(
        reset,
        runique_i18n::keys::admin::reset_password::label::EMAIL_SUBJECT
    );
    assert_eq!(
        welcome,
        runique_i18n::keys::admin::user_created::label::EMAIL_SUBJECT
    );
    assert_ne!(reset, welcome);
    assert!(!crate::translation::t(reset).is_empty());
    assert!(!crate::translation::t(welcome).is_empty());
}

/// Every text the mail's component asks for, the user and the link aside.
#[test]
fn each_mail_has_every_text_of_its_component() {
    for link in AccountLink::ALL {
        let texts = link.texts(60);
        for name in ["lang", "t_title", "t_greeting", "t_body", "t_btn", "t_note"] {
            assert!(
                texts
                    .iter()
                    .any(|(key, text)| *key == name && !text.is_empty()),
                "{name}"
            );
        }
    }
}
