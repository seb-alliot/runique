use super::*;

fn render(value: impl Into<Value>) -> String {
    let mut tera = Tera::default();
    tera.register_filter("display_time", display_time_filter(None));
    // `.html`: Tera only escapes templates with an HTML-like extension.
    tera.add_raw_template("t.html", "{{ value | display_time }}")
        .unwrap();
    let mut context = tera::Context::new();
    context.insert("value", &value.into());
    tera.render("t.html", &context).unwrap()
}

#[test]
fn date_times_read_without_t_or_fraction() {
    for value in [
        "2026-11-06T14:58:32.907849",
        "2026-11-06T14:58:32",
        "2026-11-06T14:58:32+00:00",
        "2026-11-06T14:58:32Z",
    ] {
        assert_eq!(render(value), "2026-11-06 14:58:32", "{value}");
    }
}

#[test]
fn an_offset_keeps_the_stored_local_time() {
    assert_eq!(render("2026-11-06T14:58:32+02:00"), "2026-11-06 14:58:32");
}

#[test]
fn a_time_loses_its_fraction() {
    assert_eq!(render("14:58:32.907849"), "14:58:32");
    assert_eq!(render("14:58:32"), "14:58:32");
}

#[test]
fn anything_else_stays_as_it_is() {
    assert_eq!(render("2026-11-06"), "2026-11-06");
    assert_eq!(render("Corte, 14:58"), "Corte, 14:58");
    assert_eq!(render(42), "42");
}

#[test]
fn a_plain_value_is_still_escaped() {
    assert_eq!(render("<b>"), "&lt;b&gt;");
}

/// `value` as the admin shows it on a site whose time zone is `zone`.
fn render_in(zone: &str, value: &str) -> String {
    let mut tera = Tera::default();
    register_time_zone(&mut tera, zone.parse().unwrap());
    tera.add_raw_template("t.html", "{{ value | display_time }}")
        .unwrap();
    let mut context = tera::Context::new();
    context.insert("value", value);
    tera.render("t.html", &context).unwrap()
}

// A date that carries its offset is an instant: shown at the site's
// hour, winter and summer time included, the day changing with it.
#[test]
fn a_date_with_its_offset_is_shown_at_the_sites_hour() {
    for (value, shown) in [
        ("2026-11-06T14:58:32Z", "2026-11-06 15:58:32"),
        ("2026-07-06T14:58:32Z", "2026-07-06 16:58:32"),
        ("2026-11-06T23:30:00Z", "2026-11-07 00:30:00"),
        ("2026-11-06T14:58:32+02:00", "2026-11-06 13:58:32"),
        ("2026-11-06T14:58:32.907849+00:00", "2026-11-06 15:58:32"),
    ] {
        assert_eq!(render_in("Europe/Paris", value), shown, "{value}");
    }
    assert_eq!(
        render_in("America/Toronto", "2026-11-06T02:00:00Z"),
        "2026-11-05 21:00:00"
    );
    assert_eq!(
        render_in("UTC", "2026-11-06T14:58:32+02:00"),
        "2026-11-06 12:58:32"
    );
}

// The other side: a date without an offset says no instant, a time and
// anything else even less. The site's zone leaves them as they are.
#[test]
fn a_date_without_an_offset_is_left_as_stored_whatever_the_zone() {
    for (value, shown) in [
        ("2026-11-06T14:58:32", "2026-11-06 14:58:32"),
        ("2026-11-06T14:58:32.907849", "2026-11-06 14:58:32"),
        ("14:58:32.907849", "14:58:32"),
        ("2026-11-06", "2026-11-06"),
        ("Corte, 14:58", "Corte, 14:58"),
    ] {
        assert_eq!(render_in("Europe/Paris", value), shown, "{value}");
        assert_eq!(render(value), shown, "{value}, no zone");
    }
}

// Registering the zone again replaces the former one.
#[test]
fn the_last_zone_registered_is_the_one_used() {
    let mut tera = Tera::default();
    tera.register_filter("display_time", display_time_filter(None));
    register_time_zone(&mut tera, chrono_tz::Europe::Paris);
    register_time_zone(&mut tera, chrono_tz::Asia::Tokyo);
    tera.add_raw_template("t.html", "{{ value | display_time }}")
        .unwrap();
    let mut context = tera::Context::new();
    context.insert("value", "2026-11-06T14:58:32Z");
    assert_eq!(
        tera.render("t.html", &context).unwrap(),
        "2026-11-06 23:58:32"
    );
}

#[test]
fn the_shared_format_has_no_fraction() {
    let value =
        NaiveDateTime::parse_from_str("2026-11-06T14:58:32.5", "%Y-%m-%dT%H:%M:%S%.f").unwrap();
    assert_eq!(display_datetime(&value), "2026-11-06 14:58:32");
}
