use super::LinkedHosts;

fn linked(hosts: &[&str]) -> LinkedHosts {
    let hosts: Vec<String> = hosts.iter().map(ToString::to_string).collect();
    LinkedHosts::new(&hosts, false)
}

#[test]
fn the_parent_is_the_listed_host_the_others_are_under() {
    assert_eq!(
        linked(&["app.site.fr", "Site.fr."]).parent(),
        Some("site.fr")
    );
    assert_eq!(
        linked(&["site.fr", "a.b.site.fr"]).parent(),
        Some("site.fr")
    );
    assert_eq!(linked(&[]).parent(), None);
}

#[test]
fn hosts_no_cookie_can_join_are_refused() {
    for hosts in [
        &["app.site.fr", "blog.site.fr"][..],
        &["site.fr", "other.fr"],
        &["site.fr", "evilsite.fr"],
        &["fr", "site.fr"],
    ] {
        assert!(linked(hosts).validate().is_err(), "{hosts:?}");
    }
    assert!(linked(&["site.fr", "app.site.fr"]).validate().is_ok());
    assert!(linked(&[]).validate().is_ok());
}

#[test]
fn only_a_host_written_out_in_full_is_linked() {
    for host in [
        ".site.fr",
        "*",
        "",
        "https://site.fr",
        "site.fr:3000",
        "site.fr/app",
        "10.0.0.1",
        "a b.fr",
    ] {
        assert!(linked(&["site.fr", host]).validate().is_err(), "{host}");
    }
}

#[test]
fn a_page_of_a_linked_host_is_known_by_its_origin() {
    let hosts = linked(&["site.fr", "app.site.fr"]);
    for origin in [
        "https://app.site.fr",
        "https://SITE.fr",
        "https://site.fr:8443",
    ] {
        assert!(hosts.contains_origin(origin), "{origin}");
    }
    for origin in [
        "http://app.site.fr",
        "https://blog.site.fr",
        "https://site.fr.evil.com",
        "https://evilsite.fr",
        "null",
        "",
    ] {
        assert!(!hosts.contains_origin(origin), "{origin}");
    }
}

#[test]
fn plain_http_is_for_development() {
    let hosts = LinkedHosts::new(&["site.test".into()], true);
    assert!(hosts.contains_origin("http://site.test:3000"));
}
