//! Absolute addresses on the public URL (`.with_public_url()`): links and images.

/// Returns `image` as an absolute URL on `public_url`. An already absolute URL
/// is kept as is; without a public URL the path stays relative.
///
/// Never built from the request's `Host`: that header is the client's to choose.
pub fn resolve_og_image(public_url: Option<&str>, image: &str) -> String {
    if image.starts_with("http://") || image.starts_with("https://") {
        return image.to_string();
    }
    let path = image.trim_start_matches('/');
    match public_url {
        Some(base) => format!("{}/{}", base.trim_end_matches('/'), path),
        None => format!("/{path}"),
    }
}

/// The origin absolute links are built on: the public URL, which the build sets
/// to the local server in development. Production refuses to boot without it
/// when the reset or the admin is on (`cross_validate`), and it never falls back
/// on the `Host` header: that is the client's to choose, and a link pointing at
/// someone else's site would hand them the token. Apps reach it through
/// [`Request::public_url`](crate::http::request::Request::public_url).
pub(crate) fn public_link_base(configured: Option<&str>) -> Option<String> {
    configured.map(|base| base.trim_end_matches('/').to_string())
}

#[cfg(test)]
#[path = "tests/public_url.rs"]
mod public_link_base_tests;
