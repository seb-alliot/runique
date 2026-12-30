use super::ServerConfig;

fn linked() -> ServerConfig {
    let mut server = ServerConfig::default();
    server.domains.hosts_sharing_session = vec!["site.fr".into(), "app.site.fr".into()];
    server
}

#[test]
fn the_session_cookie_stays_on_its_host_unless_hosts_are_linked() {
    assert_eq!(ServerConfig::default().session_cookie(false).domain(), None);
    assert_eq!(linked().session_cookie(false).domain(), Some("site.fr"));
    assert_eq!(linked().session_cookie(true).domain(), None, "development");
}

#[test]
fn a_linked_host_is_answered_without_being_listed_twice() {
    let mut server = linked();
    server.domains.accepted_hosts = vec!["other.fr".into()];
    let policy = server.host_policy(false);
    assert!(policy.enabled);
    assert!(policy.is_host_allowed("app.site.fr"));
    assert!(policy.is_host_allowed("other.fr"));
    assert!(!policy.is_host_allowed("blog.site.fr"), "never linked");
}

#[test]
fn a_port_of_the_system_stops_the_build_unless_acme_sets_its_own() {
    let mut server = ServerConfig::default();
    assert!(server.validate().is_ok());
    // SMTP: refused on every system.
    server.listen.port = 25;
    assert!(server.validate().is_err());
    server.tls.certificate.automatic = true;
    assert_eq!(server.validate().is_ok(), cfg!(feature = "acme"));
}

#[test]
fn accepting_a_host_links_nothing() {
    let mut server = ServerConfig::default();
    server.domains.accepted_hosts = vec![".site.fr".into()];
    assert_eq!(server.session_cookie(false).domain(), None);
    assert!(server.cors_layer(false).is_none());
}
