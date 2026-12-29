use super::*;

fn prefixes(list: &[&str]) -> Vec<SubProcessStaging> {
    list.iter().map(|p| SubProcessStaging::new(p)).collect()
}

#[test]
fn a_prefix_is_written_one_way() {
    for raw in ["api", "/api", "/api/", " /api "] {
        assert_eq!(SubProcessStaging::new(raw).prefix, "/api");
    }
    assert_eq!(SubProcessStaging::new("/v1/api/").prefix, "/v1/api");
}

#[test]
fn the_root_and_route_patterns_are_refused() {
    for raw in ["/", "", "/api/{id}", "/api/*rest"] {
        assert!(validate(&prefixes(&[raw]), &[]).is_err(), "{raw}");
    }
}

#[test]
fn a_prefix_may_not_hide_another_nor_a_runique_path() {
    let taken = ["/static".to_string(), "/media".to_string(), "/admin".into()];
    assert!(validate(&prefixes(&["/api", "/jobs"]), &taken).is_ok());
    assert!(validate(&prefixes(&["/api", "/api"]), &taken).is_err());
    assert!(validate(&prefixes(&["/api", "/api/v2"]), &taken).is_err());
    assert!(validate(&prefixes(&["/static"]), &taken).is_err());
    assert!(validate(&prefixes(&["/admin/ts"]), &taken).is_err());
    // A shared start that isn't a path segment is no overlap.
    assert!(validate(&prefixes(&["/staticky", "/apiv2"]), &["/api".into()]).is_ok());
    // An empty reserved path (admin off) reserves nothing.
    assert!(validate(&prefixes(&["/api"]), &[String::new()]).is_ok());
}

#[test]
fn the_command_carries_program_args_entry_and_env() {
    let ts = SubProcessStaging::new("/api")
        .program("bun")
        .arg("--smol")
        .entry("jobs/main.ts")
        .env("API_TOKEN", "t");
    let command = (ts.command_factory())();
    let std = command.as_std();
    assert_eq!(std.get_program(), "bun");
    let args: Vec<_> = std.get_args().collect();
    assert_eq!(args, ["--smol", "jobs/main.ts"]);
    let envs: Vec<_> = std.get_envs().collect();
    assert_eq!(envs, [("API_TOKEN".as_ref(), Some("t".as_ref()))]);
    assert_eq!(ts.describe(), "bun jobs/main.ts");
}

#[test]
fn a_prefix_is_plain_path_segments() {
    for raw in ["/api", "/v1/api", "/a-b_c.d~e", "/API2"] {
        assert!(validate(&prefixes(&[raw]), &[]).is_ok(), "{raw}");
    }
    for raw in [
        "/api//x", "/api/./x", "/api/..", "/a b", "/api?x", "/api#x", "/%2e%2e", "/api:x", "/é",
    ] {
        assert!(validate(&prefixes(&[raw]), &[]).is_err(), "{raw}");
    }
}

#[test]
fn a_command_that_cannot_be_started_as_written_is_refused() {
    let base = || SubProcessStaging::new("/api");
    for ts in [
        base().program(""),
        base().program("no\0de"),
        base().entry(""),
        base().entry("server/ma\0in.ts"),
        base().arg("--x\0"),
    ] {
        assert!(validate(std::slice::from_ref(&ts), &[]).is_err(), "{ts:?}");
    }
    assert!(validate(&[base().arg("")], &[]).is_ok());
}

#[test]
fn a_zero_delay_is_refused() {
    let base = || SubProcessStaging::new("/api");
    assert!(validate(&[base().timeout(Duration::ZERO)], &[]).is_err());
    assert!(validate(&[base().ready_timeout(Duration::ZERO)], &[]).is_err());
    assert!(validate(&[base().shutdown_timeout(Duration::ZERO)], &[]).is_ok());
}

#[test]
fn an_invalid_or_runique_s_variable_is_refused() {
    let base = || SubProcessStaging::new("/api");
    for (name, value) in [
        ("", "v"),
        ("A=B", "v"),
        ("A\0", "v"),
        ("A", "v\0"),
        (SECRET_ENV, "v"),
        (PORT_ENV, "80"),
        ("runique_subprocess_secret", "v"),
    ] {
        assert!(
            validate(&[base().env(name, value)], &[]).is_err(),
            "{name:?}"
        );
    }
    assert!(validate(&[base().env("NODE_ENV", "")], &[]).is_ok());
}

#[test]
fn a_header_a_client_may_never_send_is_refused() {
    let base = || SubProcessStaging::new("/api");
    for name in [
        "X-Runique-User-Id",
        "x_forwarded_for",
        "Remote-User",
        "Connection",
        "",
        "two words",
    ] {
        assert!(
            validate(&[base().accept_header(name)], &[]).is_err(),
            "{name:?}"
        );
    }
    let own = base()
        .accept_header("X-Api-Version")
        .accept_header("X-Api-Key");
    assert!(validate(&[own], &[]).is_ok());
}

#[test]
fn an_executable_runs_alone_with_no_entry() {
    let ts = SubProcessStaging::new("/api")
        .executable("./api")
        .arg("--quiet")
        .env("API_TOKEN", "t");
    let command = (ts.command_factory())();
    let std = command.as_std();
    assert_eq!(std.get_program(), "./api");
    let args: Vec<_> = std.get_args().collect();
    assert_eq!(args, ["--quiet"]);
    assert_eq!(ts.describe(), "./api");
    assert!(validate(std::slice::from_ref(&ts), &[]).is_ok());
}

#[test]
fn an_empty_executable_is_refused_and_an_entry_comes_back_after_it() {
    let empty = SubProcessStaging::new("/api").executable("");
    assert!(validate(&[empty], &[]).is_err());
    let back = SubProcessStaging::new("/api")
        .executable("node")
        .entry("server/main.ts");
    assert_eq!(back.describe(), "node server/main.ts");
}

#[test]
fn defaults_are_node_server_main_three_restarts() {
    let ts = SubProcessStaging::new("/api");
    assert_eq!(ts.describe(), "node server/main.ts");
    assert_eq!(ts.max_restarts, 3);
    assert_eq!(ts.timeout, Duration::from_secs(30));
    assert_eq!(ts.ready_timeout, Duration::from_secs(10));
    assert_eq!(ts.shutdown_timeout, Duration::from_secs(5));
}
