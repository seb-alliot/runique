//! Which requests need a token, and the paths exempt from it.
use axum::http::Method;

/// **Single** source of truth for the per-method CSRF policy: only GET/HEAD (safe,
/// no expected side effect) are exempt. **Every** other method (POST/PUT/PATCH/DELETE,
/// but also OPTIONS/TRACE/unknown methods) requires a valid token (fail-closed).
/// Shared by the pipeline (`check_csrf`) and the guard in `Request::form()` so they
/// can never drift apart.
pub(crate) fn csrf_required(method: &Method) -> bool {
    !matches!(*method, Method::GET | Method::HEAD)
}

/// **Single** source of truth for the per-path CSRF exemption policy: `true` if
/// `path` is in `exempt_paths` (webhooks with their own signature check), as it
/// is or through a pattern ([`pattern_matches_path`]). An
/// exempt path only skips **validation**: the CSRF token is still generated and
/// injected unconditionally by `csrf_middleware`, so `Request`/`RuniqueContext`
/// keep working normally on exempt routes for anything unrelated to CSRF
/// (session, template context, etc.); see the CSRF docs for the full behavior.
pub(crate) fn is_csrf_exempt(path: &str, exempt_paths: &[String]) -> bool {
    exempt_paths
        .iter()
        .any(|exempt| exempt == path || pattern_matches_path(exempt, path))
}

/// Whether `pattern` describes `path`, with the syntax of the routes: `{name}`
/// is one segment, `{*name}`, at the end, all that is left.
///
/// A path with a `.` or `..` segment never matches: whoever reads it next
/// may resolve it to a path outside the pattern.
fn pattern_matches_path(pattern: &str, path: &str) -> bool {
    if !pattern.contains('{') || path.contains('\\') || path.split('/').any(is_dots) {
        return false;
    }
    let mut segments = path.split('/');
    let mut parts = pattern.split('/').peekable();
    while let Some(part) = parts.next() {
        let Some(segment) = segments.next() else {
            return false;
        };
        let is_parameter = part.starts_with('{') && part.ends_with('}');
        if is_parameter && part.starts_with("{*") {
            return parts.peek().is_none() && !segment.is_empty();
        }
        let matches = if is_parameter {
            !segment.is_empty()
        } else {
            part == segment
        };
        if !matches {
            return false;
        }
    }
    segments.next().is_none()
}

/// `.` or `..`, percent-encoded or not.
fn is_dots(segment: &str) -> bool {
    matches!(
        segment.to_ascii_lowercase().replace("%2e", ".").as_str(),
        "." | ".."
    )
}

#[cfg(test)]
#[path = "tests/policy_tests.rs"]
mod policy_tests;
