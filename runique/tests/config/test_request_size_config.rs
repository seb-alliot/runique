// Tests pour RequestSizeConfig

use runique::config::server::RequestSizeConfig;
use serial_test::serial;

use crate::utils::env::{del_env, set_env};

#[test]
#[serial]
fn the_form_without_file_has_its_own_key() {
    del_env("RUNIQUE_MAX_FORM_KB");
    assert_eq!(RequestSizeConfig::from_env().form_without_file_kb, 2048);
    set_env("RUNIQUE_MAX_FORM_KB", "512");
    let set = RequestSizeConfig::from_env();
    del_env("RUNIQUE_MAX_FORM_KB");
    assert_eq!(set.form_without_file_kb, 512);
}

// The body limit has its own key. Unset, it is 100 MB, or the per-file limit
// when that is larger: one file at the per-file limit always fits.
#[test]
#[serial]
fn the_body_limit_defaults_to_100_or_the_per_file_limit() {
    del_env("RUNIQUE_MAX_UPLOAD_MB");
    del_env("RUNIQUE_MAX_BODY_MB");
    let unset = RequestSizeConfig::from_env();
    assert_eq!((unset.uploaded_file_mb, unset.whole_request_mb), (100, 100));

    set_env("RUNIQUE_MAX_UPLOAD_MB", "500");
    let big_file = RequestSizeConfig::from_env();
    assert_eq!(
        big_file.whole_request_mb, 500,
        "follows a per-file limit above 100"
    );

    set_env("RUNIQUE_MAX_UPLOAD_MB", "10");
    let small_file = RequestSizeConfig::from_env();
    assert_eq!(small_file.whole_request_mb, 100, "stays at 100 under it");

    set_env("RUNIQUE_MAX_BODY_MB", "30");
    let both = RequestSizeConfig::from_env();

    // A body set under the per-file limit is raised to it, never left below.
    set_env("RUNIQUE_MAX_UPLOAD_MB", "200");
    set_env("RUNIQUE_MAX_BODY_MB", "50");
    let body_below = RequestSizeConfig::from_env();
    del_env("RUNIQUE_MAX_UPLOAD_MB");
    del_env("RUNIQUE_MAX_BODY_MB");
    assert_eq!(
        (both.uploaded_file_mb, both.whole_request_mb),
        (10, 30),
        "each key its own value"
    );
    assert_eq!(
        body_below.whole_request_mb, 200,
        "raised to the per-file limit"
    );
}

// A value that isn't a number is ignored: the default applies, and the body
// still never goes under the per-file limit.
#[test]
#[serial]
fn a_non_numeric_upload_limit_falls_back_to_the_default() {
    set_env("RUNIQUE_MAX_UPLOAD_MB", "lots");
    set_env("RUNIQUE_MAX_BODY_MB", "-5");
    let both_bad = RequestSizeConfig::from_env();

    set_env("RUNIQUE_MAX_UPLOAD_MB", "300");
    set_env("RUNIQUE_MAX_BODY_MB", "abc");
    let bad_body = RequestSizeConfig::from_env();
    del_env("RUNIQUE_MAX_UPLOAD_MB");
    del_env("RUNIQUE_MAX_BODY_MB");

    assert_eq!(
        (both_bad.uploaded_file_mb, both_bad.whole_request_mb),
        (100, 100)
    );
    assert_eq!(
        (bad_body.uploaded_file_mb, bad_body.whole_request_mb),
        (300, 300),
        "body default raised to the per-file limit"
    );
}

// A config built by `Default` (tests, hand-built engines) carries the same
// limits as an unset `.env`, never 0 MB: file fields are held to them.
#[test]
fn the_default_config_carries_the_documented_upload_limits() {
    let cfg = RequestSizeConfig::default();
    assert_eq!(
        (
            cfg.uploaded_file_mb,
            cfg.text_field_kb,
            cfg.whole_request_mb
        ),
        (100, 1024, 100)
    );
    assert_eq!(cfg.form_without_file_kb, 2048);
}
