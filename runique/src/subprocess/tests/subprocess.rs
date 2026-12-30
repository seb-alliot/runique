//! `Upstream` against a real program on a loopback port: what reaches it, what
//! is refused before it, and what comes back.
use crate::subprocess::RANK_HEADER;
use crate::subprocess::SECRET_HEADER;
use crate::subprocess::USER_ID_HEADER;
use crate::subprocess::USERNAME_HEADER;
use crate::subprocess::free_port;
use std::{collections::BTreeMap, net::SocketAddr, time::Duration};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{HeaderMap, HeaderValue, Method, Request, StatusCode, header},
    response::IntoResponse,
    routing::any,
};
use runique_i18n::keys::framework::subprocess::log::{HEADERS_DROPPED, NOT_OWNED, UNREACHABLE};

use super::*;
use hyper_util::rt::TokioIo;
use serial_test::serial;
use tokio::net::TcpStream;

use crate::{
    auth::{
        gate::test_support::fixtures::pk, permissions::rank::Rank, user::current_user::CurrentUser,
    },
    log::{RuniqueLog, log_init, reset_log_for_test},
    security::{csrf::CsrfToken, hosts::trusted_proxies::ClientIp},
};
use crate::{
    subprocess::proxy::{
        forward::{NotOwned, caused_by, checked, mb_to_bytes},
        headers::{
            drop_hop_by_hop, rank_name, sanitize_request_headers, sanitize_response_headers,
            strip_session_cookie,
        },
    },
    translation::t,
};

const LIMIT: usize = 1024;

/// Answers with the headers and the body length it received.
async fn echo(req: Request<Body>) -> axum::response::Response {
    let headers: BTreeMap<String, String> = req
        .headers()
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("?").to_string()))
        .collect();
    let body = to_bytes(req.into_body(), usize::MAX).await.unwrap();
    axum::Json(serde_json::json!({ "headers": headers, "len": body.len() })).into_response()
}

async fn upstream() -> SocketAddr {
    let app = Router::new()
        .route("/echo", any(echo))
        .route(
            "/slow",
            any(|| async {
                tokio::time::sleep(Duration::from_secs(5)).await;
                "late"
            }),
        )
        .route(
            "/cookies",
            any(|| async {
                let mut res = "ok".into_response();
                let h = res.headers_mut();
                h.append(
                    header::SET_COOKIE,
                    HeaderValue::from_static("id=evil; Path=/"),
                );
                h.append(
                    header::SET_COOKIE,
                    HeaderValue::from_static("theme=dark; Path=/"),
                );
                h.insert(header::CONNECTION, HeaderValue::from_static("x-hop"));
                h.insert("x-hop", HeaderValue::from_static("1"));
                res
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    addr
}

fn user() -> CurrentUser {
    CurrentUser {
        id: pk(7),
        username: "zoé admin".into(),
        rank: Rank::Admin,
        groups: Vec::new(),
        rights: Vec::new(),
    }
}

/// A request as the middlewares leave it: CSRF token issued, client address
/// resolved.
fn request(method: Method, path: &str, body: &'static str) -> Request<Body> {
    let mut req = Request::builder()
        .method(method)
        .uri(path)
        .body(Body::from(body))
        .unwrap();
    req.extensions_mut().insert(CsrfToken("t".into()));
    req.extensions_mut()
        .insert(ClientIp("203.0.113.9".parse().unwrap()));
    req
}

async fn json(res: axum::response::Response) -> serde_json::Value {
    let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn the_upstream_sees_only_what_runique_vouches_for() {
    let api = Upstream::new(upstream().await).unwrap();
    let mut req = request(Method::GET, "/echo?q=1", "");
    req.extensions_mut().insert(user());
    let h = req.headers_mut();
    h.insert("x-runique-user-id", HeaderValue::from_static("1"));
    h.insert("x-runique-rank", HeaderValue::from_static("superuser"));
    h.insert(SECRET_HEADER, HeaderValue::from_static("guess"));
    h.insert("x-forwarded-for", HeaderValue::from_static("6.6.6.6"));
    h.insert("x-real-ip", HeaderValue::from_static("6.6.6.6"));
    h.insert("forwarded", HeaderValue::from_static("for=6.6.6.6"));
    h.insert(
        header::COOKIE,
        HeaderValue::from_static("id=session; theme=dark"),
    );

    let res = api.forward_with(req, false, LIMIT).await;
    assert_eq!(res.status(), StatusCode::OK);
    let seen = &json(res).await["headers"];

    assert_eq!(seen[SECRET_HEADER], api.secret());
    assert_eq!(seen[USER_ID_HEADER], pk(7).to_string());
    assert_eq!(seen[USERNAME_HEADER], "zo%C3%A9%20admin");
    assert_eq!(seen[RANK_HEADER], "admin");
    assert_eq!(seen["x-forwarded-for"], "203.0.113.9");
    assert!(seen.get("x-real-ip").is_none());
    assert!(seen.get("forwarded").is_none());
    assert_eq!(seen["cookie"], "theme=dark");
}

#[tokio::test]
async fn a_visitor_gets_no_identity_and_a_forged_one_is_dropped() {
    let api = Upstream::new(upstream().await).unwrap();
    let mut req = request(Method::GET, "/echo", "");
    req.headers_mut()
        .insert("x-runique-user-id", HeaderValue::from_static("1"));
    req.headers_mut()
        .insert(header::COOKIE, HeaderValue::from_static("id=session"));
    let seen = json(api.forward_with(req, false, LIMIT).await).await;
    let seen = &seen["headers"];
    assert!(seen.get(USER_ID_HEADER).is_none());
    assert!(seen.get(USERNAME_HEADER).is_none());
    assert!(seen.get(RANK_HEADER).is_none());
    assert!(seen.get("cookie").is_none());
    assert_eq!(seen[SECRET_HEADER], api.secret());
}

#[tokio::test]
async fn a_form_without_csrf_header_never_reaches_the_upstream() {
    let api = Upstream::new(upstream().await).unwrap();
    for ct in [
        "application/x-www-form-urlencoded",
        "multipart/form-data; boundary=x",
        "application/json",
        "text/plain",
    ] {
        let mut req = request(Method::POST, "/echo", "a=1");
        req.headers_mut()
            .insert(header::CONTENT_TYPE, HeaderValue::from_str(ct).unwrap());
        let res = api.forward_with(req, false, LIMIT).await;
        assert_eq!(res.status(), StatusCode::FORBIDDEN, "{ct}");
    }
}

#[tokio::test]
async fn a_checked_csrf_header_or_an_exempt_path_goes_through() {
    let api = Upstream::new(upstream().await).unwrap();
    let mut req = request(Method::POST, "/echo", "{}");
    req.headers_mut()
        .insert("x-csrf-token", HeaderValue::from_static("masked"));
    assert_eq!(
        api.forward_with(req, false, LIMIT).await.status(),
        StatusCode::OK
    );

    let req = request(Method::POST, "/echo", "{}");
    assert_eq!(
        api.forward_with(req, true, LIMIT).await.status(),
        StatusCode::OK
    );
}

#[tokio::test]
async fn without_the_csrf_middleware_a_write_is_refused() {
    let api = Upstream::new(upstream().await).unwrap();
    let mut req = request(Method::DELETE, "/echo", "");
    req.extensions_mut().remove::<CsrfToken>();
    req.headers_mut()
        .insert("x-csrf-token", HeaderValue::from_static("unchecked"));
    let res = api.forward_with(req, false, LIMIT).await;
    assert_eq!(res.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_body_over_the_limit_is_413_declared_or_streamed() {
    let api = Upstream::new(upstream().await).unwrap();
    let big = "x".repeat(LIMIT + 1).leak();

    let mut declared = request(Method::POST, "/echo", big);
    declared
        .headers_mut()
        .insert("x-csrf-token", HeaderValue::from_static("m"));
    declared.headers_mut().insert(
        header::CONTENT_LENGTH,
        HeaderValue::from_str(&big.len().to_string()).unwrap(),
    );
    assert_eq!(
        api.forward_with(declared, false, LIMIT).await.status(),
        StatusCode::PAYLOAD_TOO_LARGE
    );

    // No Content-Length: a stream, cut while it is sent.
    let chunks =
        futures_util::stream::iter((0..4).map(|_| Ok::<_, std::io::Error>(vec![b'x'; LIMIT / 2])));
    let mut streamed = request(Method::POST, "/echo", "");
    *streamed.body_mut() = Body::from_stream(chunks);
    streamed
        .headers_mut()
        .insert("x-csrf-token", HeaderValue::from_static("m"));
    assert_eq!(
        api.forward_with(streamed, false, LIMIT).await.status(),
        StatusCode::PAYLOAD_TOO_LARGE
    );

    let mut fits = request(Method::POST, "/echo", "small");
    fits.headers_mut()
        .insert("x-csrf-token", HeaderValue::from_static("m"));
    let res = api.forward_with(fits, false, LIMIT).await;
    assert_eq!(json(res).await["len"], 5);
}

#[tokio::test]
async fn a_slow_upstream_is_504_and_a_closed_one_502() {
    let api = Upstream::new(upstream().await)
        .unwrap()
        .timeout(Duration::from_millis(200));
    let res = api
        .forward_with(request(Method::GET, "/slow", ""), false, LIMIT)
        .await;
    assert_eq!(res.status(), StatusCode::GATEWAY_TIMEOUT);

    // A port just freed: nothing listens on it.
    let free = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = free.local_addr().unwrap();
    drop(free);
    let closed = Upstream::new(addr).unwrap();
    let res = closed
        .forward_with(request(Method::GET, "/echo", ""), false, LIMIT)
        .await;
    assert_eq!(res.status(), StatusCode::BAD_GATEWAY);
}

#[tokio::test]
async fn the_upstream_cannot_replace_the_session_cookie() {
    let api = Upstream::new(upstream().await).unwrap();
    let res = api
        .forward_with(request(Method::GET, "/cookies", ""), false, LIMIT)
        .await;
    let cookies: Vec<_> = res
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .map(|v| v.to_str().unwrap().to_string())
        .collect();
    assert_eq!(cookies, ["theme=dark; Path=/"]);
    assert!(res.headers().get("x-hop").is_none());
    assert!(res.headers().get(header::CONNECTION).is_none());
}

#[test]
fn only_loopback_addresses_are_accepted() {
    assert!(Upstream::new("127.0.0.1:3001".parse().unwrap()).is_ok());
    assert!(Upstream::new("127.8.0.1:3001".parse().unwrap()).is_ok());
    assert!(Upstream::new("[::1]:3001".parse().unwrap()).is_ok());
    for addr in ["0.0.0.0:3001", "192.168.1.10:3001", "[::]:3001"] {
        let addr: SocketAddr = addr.parse().unwrap();
        assert_eq!(Upstream::new(addr).unwrap_err(), NotLoopback(addr));
    }
    assert_eq!(
        Upstream::local(3001).addr(),
        "127.0.0.1:3001".parse().unwrap()
    );
}

#[test]
fn each_upstream_draws_its_own_secret_and_never_prints_it() {
    let (a, b) = (Upstream::local(1), Upstream::local(1));
    assert_eq!(a.secret().len(), 64);
    assert_ne!(a.secret(), b.secret());
    assert!(!format!("{a:?}").contains(a.secret()));
}

#[test]
fn a_header_that_is_neither_standard_nor_declared_is_dropped() {
    let mut h = HeaderMap::new();
    for name in [
        "accept",
        "authorization",
        "content-type",
        "sec-fetch-site",
        "x-csrf-token",
        "x-api-version",
        // Dropped from here on.
        "x-user-id",
        "x_api_version",
        "content_type",
        "x-forwarded-for",
        "remote-user",
    ] {
        h.insert(
            HeaderName::from_bytes(name.as_bytes()).unwrap(),
            HeaderValue::from_static("1"),
        );
    }
    let mut dropped = sanitize_request_headers(&mut h, &[HeaderName::from_static("x-api-version")]);
    dropped.sort();
    assert_eq!(
        dropped,
        [
            "content_type",
            "remote-user",
            "x-forwarded-for",
            "x-user-id",
            "x_api_version",
        ]
    );
    assert_eq!(h.len(), 6, "{h:?}");
    assert!(h.contains_key("x-api-version"));
}

#[test]
fn a_reserved_header_is_never_accepted_however_it_is_spelled() {
    for name in [
        "x_runique_user_id",
        "X_Runique_Rank",
        "x-runique_username",
        "x_forwarded_for",
        "x_real_ip",
        "forwarded",
        "x_forwarded-host",
        "x-forwarded-ssl",
        "x-forwarded-scheme",
        "x_forwarded_server",
        "x-original-url",
        "cf_connecting_ip",
        "true-client-ip",
        "x-client-ip",
        "remote_user",
        "x-rewrite-url",
        "x-http-method-override",
        "proxy",
        "x.forwarded.for",
        "x-remote-addr",
        "x-auth-request-email",
        "x-ssl-client-verify",
        "connection",
        "Transfer_Encoding",
    ] {
        assert_eq!(
            Upstream::local(1).accept_header(name).err(),
            Some(HeaderRefused::Reserved(name.to_string())),
        );
    }
    for name in ["", "two words", "x:y", "x\n"] {
        assert_eq!(
            Upstream::local(1).accept_header(name).err(),
            Some(HeaderRefused::Invalid(name.to_string())),
        );
    }
}

/// A clone taken before keeps its own list.
#[test]
fn a_declared_header_stays_with_its_upstream() {
    let api = Upstream::local(1);
    let declared = api.clone().accept_header("X-Api-Version").unwrap();
    assert!(api.accepted_headers.is_empty());
    assert_eq!(*declared.accepted_headers, ["x-api-version"]);
}

#[tokio::test]
async fn only_the_declared_header_reaches_the_upstream() {
    let api = Upstream::new(upstream().await)
        .unwrap()
        .accept_header("X-Api-Version")
        .unwrap();
    let mut req = request(Method::GET, "/echo", "");
    let h = req.headers_mut();
    h.insert("x-api-version", HeaderValue::from_static("2"));
    h.insert("x-user-id", HeaderValue::from_static("1"));
    let seen = json(api.forward_with(req, false, LIMIT).await).await;
    assert_eq!(seen["headers"]["x-api-version"], "2");
    assert!(seen["headers"].get("x-user-id").is_none());
}

#[tokio::test]
#[serial]
async fn a_dropped_header_is_logged_by_name_without_its_value() {
    reset_log_for_test();
    log_init(RuniqueLog::new().subprocess(|s| s.headers(tracing::Level::DEBUG)));
    let api = Upstream::new(upstream().await).unwrap();
    let mut req = request(Method::GET, "/echo", "");
    req.headers_mut()
        .insert("x-user-id", HeaderValue::from_static("typed-value"));
    let (status, logged) = forwarded_and_logged(&api, req).await;
    reset_log_for_test();
    assert_eq!(status, StatusCode::OK);
    assert!(logged.contains(&*t(HEADERS_DROPPED)), "{logged}");
    assert!(logged.contains("x-user-id"), "{logged}");
    assert!(!logged.contains("typed-value"), "{logged}");
}

#[test]
fn the_secret_never_comes_back_in_a_response() {
    let mut h = HeaderMap::new();
    h.insert(SECRET_HEADER, HeaderValue::from_static("secret"));
    h.insert(USER_ID_HEADER, HeaderValue::from_static("7"));
    h.insert("x-other", HeaderValue::from_static("kept"));
    sanitize_response_headers(&mut h);
    assert_eq!(h.len(), 1, "{h:?}");
}

#[test]
fn hop_by_hop_headers_and_those_connection_names_are_dropped() {
    let mut h = HeaderMap::new();
    h.insert(
        header::CONNECTION,
        HeaderValue::from_static("keep-alive, x-private"),
    );
    h.insert("x-private", HeaderValue::from_static("1"));
    h.insert(header::UPGRADE, HeaderValue::from_static("websocket"));
    h.insert(header::TE, HeaderValue::from_static("trailers"));
    h.insert(header::ACCEPT, HeaderValue::from_static("*/*"));
    drop_hop_by_hop(&mut h);
    assert_eq!(h.len(), 1);
    assert!(h.contains_key(header::ACCEPT));
}

#[test]
fn every_rank_has_its_header_value() {
    assert_eq!(rank_name(Rank::Member), "member");
    assert_eq!(rank_name(Rank::Admin), "admin");
    assert_eq!(rank_name(Rank::Director), "director");
    assert_eq!(rank_name(Rank::Superuser), "superuser");
}

#[test]
fn the_session_cookie_is_matched_by_name_only() {
    let mut h = HeaderMap::new();
    h.append(header::COOKIE, HeaderValue::from_static("idx=1; id=s"));
    h.append(header::COOKIE, HeaderValue::from_static(" uid=2 ;id=t"));
    strip_session_cookie(&mut h);
    assert_eq!(h[header::COOKIE], "idx=1; uid=2");
}

/// A process that stays up without listening.
fn idle() -> std::process::Child {
    if cfg!(windows) {
        std::process::Command::new("cmd")
            .args(["/C", "ping", "-n", "30", "127.0.0.1", ">NUL"])
            .spawn()
            .unwrap()
    } else {
        std::process::Command::new("sh")
            .args(["-c", "sleep 30"])
            .spawn()
            .unwrap()
    }
}

/// The state of process `pid` listening on `port`; `pid` 0: none runs.
fn running(pid: u32, port: u16) -> Arc<supervise::State> {
    let state = supervise::State::default();
    state.started(pid);
    state.listens(port);
    Arc::new(state)
}

#[tokio::test]
async fn a_port_the_process_does_not_own_gets_no_byte() {
    let impostor = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = impostor.local_addr().unwrap();
    let received = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let seen = received.clone();
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = impostor.accept().await {
            let mut buffer = [0u8; 1024];
            if let Ok(read) = tokio::io::AsyncReadExt::read(&mut socket, &mut buffer).await {
                seen.fetch_add(read, std::sync::atomic::Ordering::SeqCst);
            }
        }
    });
    let mut other = idle();
    let client = client(Some(running(other.id(), addr.port())));
    let req = Request::get(format!("http://{addr}/echo"))
        .header(SECRET_HEADER, "secret")
        .body(Body::empty())
        .unwrap();
    let error = client.request(req).await.unwrap_err();
    assert!(caused_by::<NotOwned>(&error), "{error:?}");
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(received.load(std::sync::atomic::Ordering::SeqCst), 0);
    let _ = other.kill();
    let _ = other.wait();
}

#[tokio::test]
async fn a_port_the_process_owns_goes_through() {
    // The echo server listens inside this very process.
    let addr = upstream().await;
    let client = client(Some(running(std::process::id(), addr.port())));
    let req = Request::get(format!("http://{addr}/echo"))
        .body(Body::empty())
        .unwrap();
    let res = client.request(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn no_running_process_means_no_connection() {
    let addr = upstream().await;
    let client = client(Some(running(0, addr.port())));
    let req = Request::get(format!("http://{addr}/echo"))
        .body(Body::empty())
        .unwrap();
    let error = client.request(req).await.unwrap_err();
    assert!(caused_by::<NotOwned>(&error), "{error:?}");
}

#[tokio::test]
async fn a_connection_to_another_port_than_the_running_one_is_refused() {
    let addr = upstream().await;
    let elsewhere = free_port(addr.ip()).unwrap();
    let client = client(Some(running(std::process::id(), elsewhere)));
    let req = Request::get(format!("http://{addr}/echo"))
        .body(Body::empty())
        .unwrap();
    let error = client.request(req).await.unwrap_err();
    assert!(caused_by::<NotOwned>(&error), "{error:?}");
}

#[test]
fn an_unreadable_or_nameless_set_cookie_is_dropped() {
    let mut h = HeaderMap::new();
    h.append(
        header::SET_COOKIE,
        HeaderValue::from_bytes(b"id=x\xe9; Path=/").unwrap(),
    );
    h.append(header::SET_COOKIE, HeaderValue::from_static("=id=evil"));
    h.append(header::SET_COOKIE, HeaderValue::from_static("id=evil"));
    h.append(header::SET_COOKIE, HeaderValue::from_static("idx=1"));
    h.append(header::SET_COOKIE, HeaderValue::from_static("theme=dark"));
    sanitize_response_headers(&mut h);
    let kept: Vec<_> = h
        .get_all(header::SET_COOKIE)
        .iter()
        .map(|v| v.to_str().unwrap())
        .collect();
    assert_eq!(kept, ["idx=1", "theme=dark"]);
}

#[test]
fn cors_and_the_csrf_token_of_the_upstream_are_dropped() {
    let mut h = HeaderMap::new();
    for name in [
        "access-control-allow-origin",
        "access-control-allow-credentials",
        "access-control-allow-headers",
        "access-control-expose-headers",
        "x-csrf-token",
    ] {
        h.insert(name, HeaderValue::from_static("forged"));
    }
    h.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    sanitize_response_headers(&mut h);
    assert_eq!(h.len(), 1, "{h:?}");
    assert!(h.contains_key(header::CONTENT_TYPE));
}

/// A connection to `addr`, as the connector's `HttpConnector` opens it.
async fn connect(addr: SocketAddr) -> std::io::Result<TokioIo<TcpStream>> {
    TcpStream::connect(addr).await.map(TokioIo::new)
}

fn not_owned(result: Result<TokioIo<TcpStream>, Box<dyn StdError + Send + Sync>>) -> bool {
    result.is_err_and(|error| error.downcast_ref::<NotOwned>().is_some())
}

#[tokio::test]
async fn the_process_running_before_and_after_the_check_gets_the_connection() {
    let addr = upstream().await;
    let state = running(std::process::id(), addr.port());
    assert!(checked(connect(addr), Some(state)).await.is_ok());
}

#[tokio::test]
async fn a_restart_while_connecting_gets_nothing_even_with_the_same_id_and_port() {
    let addr = upstream().await;
    let state = running(std::process::id(), addr.port());
    let restarting = state.clone();
    let connecting = async move {
        restarting.exited();
        restarting.started(std::process::id());
        restarting.listens(addr.port());
        connect(addr).await
    };
    assert!(not_owned(checked(connecting, Some(state)).await));
}

#[tokio::test]
async fn an_exit_while_connecting_gets_nothing() {
    let addr = upstream().await;
    let state = running(std::process::id(), addr.port());
    let exiting = state.clone();
    let connecting = async move {
        exiting.exited();
        connect(addr).await
    };
    assert!(not_owned(checked(connecting, Some(state)).await));
}

#[tokio::test]
async fn nothing_running_opens_no_connection_at_all() {
    let addr = upstream().await;
    for state in [
        running(0, addr.port()),
        running(std::process::id(), 0),
        Arc::new(supervise::State::default()),
    ] {
        let tried = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let seen = tried.clone();
        let connecting = async move {
            seen.store(true, std::sync::atomic::Ordering::SeqCst);
            connect(addr).await
        };
        assert!(not_owned(checked(connecting, Some(state)).await));
        assert!(!tried.load(std::sync::atomic::Ordering::SeqCst));
    }
}

#[tokio::test]
async fn a_failed_connection_keeps_its_own_error() {
    let addr = upstream().await;
    let state = running(std::process::id(), addr.port());
    let refused = async {
        Err::<TokioIo<TcpStream>, _>(std::io::Error::from(std::io::ErrorKind::ConnectionRefused))
    };
    let error = checked(refused, Some(state)).await.unwrap_err();
    assert!(error.downcast_ref::<NotOwned>().is_none());
    assert!(error.downcast_ref::<std::io::Error>().is_some());
}

#[tokio::test]
async fn an_upstream_runique_did_not_start_is_not_checked() {
    let addr = upstream().await;
    assert!(checked(connect(addr), None).await.is_ok());
}

#[tokio::test]
async fn a_declared_length_over_the_limit_is_refused_before_any_connection() {
    // Nothing listens: only a refusal before connecting answers 413.
    let free = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = free.local_addr().unwrap();
    drop(free);
    let closed = Upstream::new(addr).unwrap();
    let declared = |length: usize| {
        let mut req = request(Method::POST, "/echo", "");
        req.headers_mut()
            .insert("x-csrf-token", HeaderValue::from_static("m"));
        req.headers_mut()
            .insert(header::CONTENT_LENGTH, HeaderValue::from(length));
        req
    };
    assert_eq!(
        closed
            .forward_with(declared(LIMIT + 1), false, LIMIT)
            .await
            .status(),
        StatusCode::PAYLOAD_TOO_LARGE
    );
    assert_eq!(
        closed
            .forward_with(declared(LIMIT), false, LIMIT)
            .await
            .status(),
        StatusCode::BAD_GATEWAY
    );
}

#[test]
fn a_limit_in_megabytes_is_counted_in_bytes() {
    assert_eq!(mb_to_bytes(0), 0);
    assert_eq!(mb_to_bytes(1), 1024 * 1024);
    assert_eq!(mb_to_bytes(5), 5 * 1024 * 1024);
    assert_eq!(mb_to_bytes(u64::MAX), usize::MAX);
}

#[test]
fn the_refusals_print_their_message() {
    let addr: SocketAddr = "192.168.1.10:3001".parse().unwrap();
    let printed = NotLoopback(addr).to_string();
    assert_eq!(
        printed,
        tf(
            runique_i18n::keys::framework::middleware::error::SUBPROCESS_NOT_LOOPBACK,
            &[addr.to_string()],
        )
        .to_string()
    );
    assert!(printed.contains("192.168.1.10:3001"), "{printed}");
    let printed = NotOwned.to_string();
    assert!(!printed.is_empty());
    assert_eq!(
        printed,
        t(runique_i18n::keys::framework::subprocess::log::NOT_OWNED).to_string()
    );
}

#[test]
fn the_debug_output_names_the_upstream_and_its_address() {
    let printed = format!("{:?}", Upstream::local(3001));
    assert!(printed.starts_with("Upstream"), "{printed}");
    assert!(printed.contains("127.0.0.1:3001"), "{printed}");
    assert!(printed.contains("spawned: false"), "{printed}");
}

/// Where a test's own subscriber writes.
struct Captured(Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// The status `api` answers `req` with, and what it logs meanwhile. The
/// subscriber is this thread's own: a build in another test may have set
/// the global one first.
async fn forwarded_and_logged(api: &Upstream, req: Request<Body>) -> (StatusCode, String) {
    let written = Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = written.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || Captured(sink.clone()))
        .with_ansi(false)
        .with_max_level(tracing::Level::TRACE)
        .finish();
    let status = {
        let _on_this_thread = tracing::subscriber::set_default(subscriber);
        api.forward_with(req, false, LIMIT).await.status()
    };
    let logged = String::from_utf8_lossy(&written.lock().unwrap()).into_owned();
    (status, logged)
}

#[tokio::test]
async fn a_port_held_by_another_process_is_502_logged_as_not_owned() {
    let impostor = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = impostor.local_addr().unwrap();
    let mut other = idle();
    // A connection handed over would wait for an answer that never comes.
    let api = Upstream {
        client: client(Some(running(other.id(), addr.port()))),
        ..Upstream::new(addr).unwrap().timeout(Duration::from_secs(2))
    };
    let (status, logged) = forwarded_and_logged(&api, request(Method::GET, "/echo", "")).await;
    let _ = other.kill();
    let _ = other.wait();
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert!(logged.contains(&*t(NOT_OWNED)), "{logged}");
    assert!(!logged.contains(&*t(UNREACHABLE)), "{logged}");
}

#[tokio::test]
async fn an_upstream_that_does_not_answer_is_logged_as_unreachable() {
    let free = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = free.local_addr().unwrap();
    drop(free);
    let api = Upstream::new(addr).unwrap();
    let (status, logged) = forwarded_and_logged(&api, request(Method::GET, "/echo", "")).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert!(logged.contains(&*t(UNREACHABLE)), "{logged}");
    assert!(!logged.contains(&*t(NOT_OWNED)), "{logged}");
}
