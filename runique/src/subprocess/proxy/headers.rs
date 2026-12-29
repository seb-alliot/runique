//! The headers let through, both ways, and the identity added to a request.
use std::{error::Error as StdError, fmt, net::IpAddr};

use axum::http::{HeaderMap, HeaderName, HeaderValue, header};

use super::forward::is_answered_by_runique;
use crate::subprocess::constants::RESERVED_PREFIXES;
use crate::{
    auth::{permissions::rank::Rang, user::current_user::CurrentUser},
    config::server::session::is_session_cookie,
    translation::tf,
};

/// Header carrying the secret to the upstream.
pub const SECRET_HEADER: &str = "x-runique-subprocess-secret";
/// Id of the signed-in user (absent for a visitor).
pub const USER_ID_HEADER: &str = "x-runique-user-id";
/// Username of the signed-in user, percent-encoded (absent for a visitor).
pub const USERNAME_HEADER: &str = "x-runique-username";
/// Rank of the signed-in user: `lambda`, `admin`, `dirigeant` or `superuser`.
pub const RANK_HEADER: &str = "x-runique-rank";

/// Prefix of the headers Runique writes for the upstream.
pub(in crate::subprocess) const RUNIQUE_PREFIX: &str = "x-runique-";

/// Headers that describe one connection, not the message: never forwarded.
const HOP_BY_HOP: [&str; 9] = [
    "connection",
    "keep-alive",
    "proxy-connection",
    "proxy-authenticate",
    "proxy-authorization",
    "te",
    "trailer",
    "transfer-encoding",
    "upgrade",
];

/// The others it refuses: a program that believes one would take the client for
/// another visitor, or read another request than the one Runique checked.
const RESERVED_HEADERS: [&str; 30] = [
    // The visitor's address.
    "forwarded",
    "forwarded-for",
    "client-ip",
    "x-client-ip",
    "x-real-ip",
    "x-cluster-client-ip",
    "x-originating-ip",
    "x-appengine-user-ip",
    "x-azure-clientip",
    "x-azure-socketip",
    "true-client-ip",
    "fastly-client-ip",
    "proxy-client-ip",
    "wl-proxy-client-ip",
    "cf-connecting-ip",
    "cf-connecting-ipv6",
    "cf-pseudo-ipv4",
    // The host or the scheme asked for.
    "x-host",
    "x-scheme",
    "x-url-scheme",
    "front-end-https",
    // The signed-in user.
    "x-authenticated-user",
    "x-webauth-user",
    "x-client-cert",
    // Another path or method than the request's: the CSRF check and the
    // routes judged the real ones.
    "x-rewrite-url",
    "x-http-method-override",
    "x-http-method",
    "x-method-override",
    // Read as the `HTTP_PROXY` variable by CGI programs ("httpoxy"): their
    // own requests would go through the client's proxy.
    "proxy",
    "x-proxyuser-ip",
];

/// The client's headers that reach the upstream without being declared: they
/// describe the message or the browser, never who sends it. Compared as
/// written: `content_type` is not one of them.
const STANDARD_HEADERS: [&str; 38] = [
    "accept",
    "accept-charset",
    "accept-encoding",
    "accept-language",
    "access-control-request-headers",
    "access-control-request-method",
    "authorization",
    "cache-control",
    "content-digest",
    "content-disposition",
    "content-encoding",
    "content-language",
    "content-length",
    "content-location",
    "content-range",
    "content-type",
    "cookie",
    "date",
    "dnt",
    "host",
    "if-match",
    "if-modified-since",
    "if-none-match",
    "if-range",
    "if-unmodified-since",
    "last-event-id",
    "origin",
    "pragma",
    "prefer",
    "priority",
    "range",
    "referer",
    "repr-digest",
    "save-data",
    "sec-gpc",
    "upgrade-insecure-requests",
    "user-agent",
    "x-csrf-token",
];
/// Families of standard headers: what the browser says of the request's
/// context and of itself.
const STANDARD_PREFIXES: [&str; 2] = ["sec-fetch-", "sec-ch-"];

/// A header [`Upstream::accept_header`] can't let through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeaderRefused {
    /// Not a header name.
    Invalid(String),
    /// Written by Runique or a proxy, or about one connection: a client's
    /// would be forged.
    Reserved(String),
}

impl fmt::Display for HeaderRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (key, name) = match self {
            Self::Invalid(name) => (
                runique_i18n::keys::framework::middleware::error::SUBPROCESS_HEADER_INVALID,
                name,
            ),
            Self::Reserved(name) => (
                runique_i18n::keys::framework::middleware::error::SUBPROCESS_HEADER_RESERVED,
                name,
            ),
        };
        f.write_str(&tf(key, &[name.escape_debug().to_string()]))
    }
}

impl StdError for HeaderRefused {}

/// Drops the headers named by `Connection`, then the hop-by-hop ones.
pub(in crate::subprocess) fn drop_hop_by_hop(headers: &mut HeaderMap) {
    let named: Vec<HeaderName> = headers
        .get_all(header::CONNECTION)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .filter_map(|name| HeaderName::from_bytes(name.trim().as_bytes()).ok())
        .collect();
    for name in named {
        headers.remove(name);
    }
    for name in HOP_BY_HOP {
        headers.remove(name);
    }
}

/// Keeps the standard headers and the `accepted` ones, without the session
/// cookie. Returns the names of the others, dropped.
pub(in crate::subprocess) fn sanitize_request_headers(
    headers: &mut HeaderMap,
    accepted: &[HeaderName],
) -> Vec<String> {
    drop_hop_by_hop(headers);
    let dropped: Vec<HeaderName> = headers
        .keys()
        .filter(|name| !is_standard(name) && !accepted.contains(name))
        .cloned()
        .collect();
    for name in &dropped {
        headers.remove(name);
    }
    strip_session_cookie(headers);
    dropped.iter().map(ToString::to_string).collect()
}

/// See [`STANDARD_HEADERS`] and [`STANDARD_PREFIXES`].
fn is_standard(name: &HeaderName) -> bool {
    let name = name.as_str();
    STANDARD_HEADERS.contains(&name)
        || STANDARD_PREFIXES
            .iter()
            .any(|prefix| name.starts_with(prefix))
}

/// The header `name` a project declares, refused when it can't be let through.
pub(crate) fn acceptable_header(name: &str) -> Result<HeaderName, HeaderRefused> {
    let header = HeaderName::from_bytes(name.as_bytes())
        .map_err(|_| HeaderRefused::Invalid(name.to_string()))?;
    if is_reserved(&header) {
        return Err(HeaderRefused::Reserved(name.to_string()));
    }
    Ok(header)
}

/// A header no project may let through, see [`RESERVED_PREFIXES`],
/// [`RESERVED_HEADERS`] and [`HOP_BY_HOP`]. Also spelled with `_`, `.` or any other sign: some
/// servers (WSGI, CGI) read `x_runique_user_id` as `x-runique-user-id`.
fn is_reserved(name: &HeaderName) -> bool {
    let name = name
        .as_str()
        .replace(|c: char| !c.is_ascii_alphanumeric(), "-");
    RESERVED_PREFIXES
        .iter()
        .any(|prefix| name.starts_with(prefix))
        || RESERVED_HEADERS.contains(&name.as_str())
        || HOP_BY_HOP.contains(&name.as_str())
}

/// Keeps every cookie but the session's.
pub(in crate::subprocess) fn strip_session_cookie(headers: &mut HeaderMap) {
    let kept: Vec<String> = headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .map(str::trim)
        .filter(|pair| !pair.is_empty() && !is_session_cookie(cookie_name(pair)))
        .map(str::to_string)
        .collect();
    headers.remove(header::COOKIE);
    if !kept.is_empty()
        && let Ok(value) = HeaderValue::from_str(&kept.join("; "))
    {
        headers.insert(header::COOKIE, value);
    }
}

fn cookie_name(pair: &str) -> &str {
    pair.split_once('=').map_or(pair, |(name, _)| name).trim()
}

/// The headers only Runique writes: who is asking, from where, and the proof
/// the request comes from Runique.
pub(in crate::subprocess) fn set_identity(
    headers: &mut HeaderMap,
    user: Option<&CurrentUser>,
    client_ip: Option<IpAddr>,
    secret: &str,
) {
    if let Ok(value) = HeaderValue::from_str(secret) {
        headers.insert(SECRET_HEADER, value);
    }
    if let Some(ip) = client_ip
        && let Ok(value) = HeaderValue::from_str(&ip.to_string())
    {
        headers.insert("x-forwarded-for", value);
    }
    let Some(user) = user else { return };
    if let Ok(value) = HeaderValue::from_str(&user.id.to_string()) {
        headers.insert(USER_ID_HEADER, value);
    }
    if let Ok(value) = HeaderValue::from_str(&urlencoding::encode(&user.username)) {
        headers.insert(USERNAME_HEADER, value);
    }
    headers.insert(RANK_HEADER, HeaderValue::from_static(rank_name(user.rang)));
}

pub(in crate::subprocess) fn rank_name(rang: Rang) -> &'static str {
    match rang {
        Rang::Lambda => "lambda",
        Rang::Admin => "admin",
        Rang::Dirigeant => "dirigeant",
        Rang::Superuser => "superuser",
    }
}

/// Hop-by-hop headers, any `Set-Cookie` that would replace the session's, and
/// what only Runique answers: CORS (its `CorsConfig` alone decides which
/// sites may read a response), the CSRF token, and the `X-Runique-*` headers,
/// which a program echoing its request would send back with the secret.
pub(in crate::subprocess) fn sanitize_response_headers(headers: &mut HeaderMap) {
    drop_hop_by_hop(headers);
    let runique_s: Vec<HeaderName> = headers
        .keys()
        .filter(|name| is_answered_by_runique(name))
        .cloned()
        .collect();
    for name in runique_s {
        headers.remove(name);
    }
    let kept: Vec<HeaderValue> = headers
        .get_all(header::SET_COOKIE)
        .iter()
        .filter(|value| {
            // Unreadable or nameless (`=id=x`, sent back by browsers as
            // `id=x`): dropped like the session cookie itself.
            value.to_str().is_ok_and(|cookie| {
                let name = cookie_name(cookie);
                !name.is_empty() && !is_session_cookie(name)
            })
        })
        .cloned()
        .collect();
    headers.remove(header::SET_COOKIE);
    for value in kept {
        headers.append(header::SET_COOKIE, value);
    }
}
