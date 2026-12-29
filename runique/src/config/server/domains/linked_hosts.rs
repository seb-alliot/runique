//! `LinkedHosts`: the hosts of `.share_session_between()`, prepared once.
use super::host_policy::normalize_host;
use crate::{errors::types::build_error::BuildError, translation::tf};

/// Hosts that share one session. Their pages may send forms to one another,
/// which the browser announces as coming from another site.
#[derive(Debug, Clone, Default)]
pub struct LinkedHosts {
    names: Vec<String>,
    /// Development: a linked page may be served over plain HTTP.
    http_allowed: bool,
}

impl LinkedHosts {
    pub(crate) fn new(hosts: &[String], dev: bool) -> Self {
        let mut names: Vec<String> = Vec::new();
        for host in hosts {
            let name = host.trim().trim_end_matches('.').to_ascii_lowercase();
            if !names.contains(&name) {
                names.push(name);
            }
        }
        Self {
            names,
            http_allowed: dev,
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    pub(crate) fn names(&self) -> impl Iterator<Item = &str> {
        self.names.iter().map(String::as_str)
    }

    /// The listed host all the others are under: a cookie given to it reaches
    /// them all, and no browser takes one for a domain above it.
    pub(crate) fn parent(&self) -> Option<&str> {
        self.names()
            .find(|parent| parent.contains('.') && self.names().all(|name| is_under(name, parent)))
    }

    /// Whether `host`, as a request names it, is one of them.
    pub(crate) fn contains(&self, host: &str) -> bool {
        let host = normalize_host(host);
        self.names().any(|name| name == host)
    }

    /// Whether `origin` (`https://app.site.com`) is a page of one of them. In
    /// production only over HTTPS: someone on the visitor's network could
    /// write the plain HTTP page themselves.
    pub(crate) fn contains_origin(&self, origin: &str) -> bool {
        let Ok(url) = url::Url::parse(origin) else {
            return false;
        };
        let scheme_fits = match url.scheme() {
            "https" => true,
            "http" => self.http_allowed,
            _ => false,
        };
        scheme_fits && url.host_str().is_some_and(|host| self.contains(host))
    }

    /// Each one a plain host name, and one of them the parent of the others.
    pub(super) fn validate(&self) -> Result<(), BuildError> {
        use runique_i18n::keys::framework::build::error::{
            LINKED_HOST_NOT_A_NAME, LINKED_HOSTS_WITHOUT_PARENT,
        };

        if let Some(wrong) = self.names().find(|name| !is_host_name(name)) {
            return Err(BuildError::validation(tf(LINKED_HOST_NOT_A_NAME, &[wrong])));
        }
        if !self.is_empty() && self.parent().is_none() {
            return Err(BuildError::validation(tf(
                LINKED_HOSTS_WITHOUT_PARENT,
                &[self.names.join(", ")],
            )));
        }
        Ok(())
    }
}

/// `name` is `parent` or one of its subdomains.
fn is_under(name: &str, parent: &str) -> bool {
    name.strip_suffix(parent)
        .is_some_and(|before| before.is_empty() || before.ends_with('.'))
}

/// A host written out in full: no address, no scheme, no port, no `*`, no
/// leading dot.
fn is_host_name(name: &str) -> bool {
    let labels_fit = name.split('.').all(|label| {
        !label.is_empty()
            && label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    });
    labels_fit && name.parse::<std::net::IpAddr>().is_err()
}

#[cfg(test)]
#[path = "tests/linked_hosts.rs"]
mod tests;
