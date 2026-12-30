use super::*;

fn shown(email: Email) -> String {
    let mut out = Vec::new();
    email.send_console_to("shop@example.com", &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn the_mail_shows_its_sender_recipient_subject_and_html_body() {
    let out = shown(
        Email::new()
            .to("ada@example.com")
            .subject("Welcome")
            .html("<p>hello</p>")
            .text("plain hello"),
    );
    assert!(out.contains("shop@example.com"), "{out}");
    assert!(out.contains("ada@example.com"), "{out}");
    assert!(out.contains("Welcome"), "{out}");
    assert!(out.contains("<p>hello</p>"), "the html wins: {out}");
    assert!(!out.contains("plain hello"), "{out}");
}

#[test]
fn the_text_body_is_shown_without_html() {
    let out = shown(
        Email::new()
            .to("ada@example.com")
            .subject("s")
            .text("plain hello"),
    );
    assert!(out.contains("plain hello"), "{out}");
    assert!(!out.contains(&*t(
        runique_i18n::keys::framework::mailer::label::NO_CONTENT
    )));
}

#[test]
fn a_mail_without_body_says_so() {
    let out = shown(Email::new().to("ada@example.com").subject("s"));
    assert!(
        out.contains(&*t(
            runique_i18n::keys::framework::mailer::label::NO_CONTENT
        )),
        "{out}"
    );
}

#[test]
fn the_reply_to_is_shown_only_when_given() {
    let with = shown(
        Email::new()
            .to("ada@example.com")
            .subject("s")
            .text("b")
            .reply_to("help@example.com"),
    );
    assert!(with.contains("help@example.com"), "{with}");
    let reply_to_label = crate::translation::tf(
        runique_i18n::keys::framework::mailer::label::PREVIEW_REPLY_TO,
        &["help@example.com"],
    );
    assert!(with.contains(&*reply_to_label), "{with}");
    let without = shown(Email::new().to("ada@example.com").subject("s").text("b"));
    assert!(!without.contains("help@example.com"), "{without}");
}
