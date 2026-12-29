//! Opening a WebSocket between a client and the upstream, then joining them.
use axum::{
    body::Body,
    http::{HeaderMap, HeaderName, HeaderValue, Method, Request, Version, header},
};
use hyper::upgrade::OnUpgrade;
use hyper_util::rt::TokioIo;
use tokio::io::copy_bidirectional;

/// A WebSocket the client asks for, not accepted by the upstream yet.
pub(in crate::subprocess) struct Opening {
    client: OnUpgrade,
    /// What both ends agree on. The other headers follow the usual rules.
    negotiation: HeaderMap,
}

impl Opening {
    /// Read before the headers are sanitized, which drops all it needs; `None`
    /// for any other request.
    pub(in crate::subprocess) fn asked_by(req: &mut Request<Body>) -> Option<Self> {
        let headers = req.headers();
        let is_asked = req.method() == Method::GET
            && req.version() == Version::HTTP_11
            && names(headers, &header::CONNECTION, "upgrade")
            && names(headers, &header::UPGRADE, "websocket");
        if !is_asked {
            return None;
        }
        let mut negotiation = HeaderMap::new();
        for name in [
            header::SEC_WEBSOCKET_KEY,
            header::SEC_WEBSOCKET_VERSION,
            header::SEC_WEBSOCKET_PROTOCOL,
            header::SEC_WEBSOCKET_EXTENSIONS,
        ] {
            for value in headers.get_all(&name) {
                negotiation.append(name.clone(), value.clone());
            }
        }
        Some(Self {
            client: hyper::upgrade::on(req),
            negotiation,
        })
    }

    /// Asks the upstream the same.
    pub(in crate::subprocess) fn ask(&self, headers: &mut HeaderMap) {
        headers.extend(self.negotiation.clone());
        switch(headers);
    }

    /// Tells the client the upstream accepted, then carries what each end
    /// sends until one of them closes.
    pub(in crate::subprocess) fn join(self, upstream: OnUpgrade, headers: &mut HeaderMap) {
        switch(headers);
        tokio::spawn(async move {
            // One end may have left meanwhile: there is nothing to carry.
            if let Ok((client, upstream)) = tokio::try_join!(self.client, upstream) {
                let _ = copy_bidirectional(&mut TokioIo::new(client), &mut TokioIo::new(upstream))
                    .await;
            }
        });
    }
}

/// Dropped with the other hop-by-hop headers: each connection has its own.
fn switch(headers: &mut HeaderMap) {
    headers.insert(header::CONNECTION, HeaderValue::from_static("upgrade"));
    headers.insert(header::UPGRADE, HeaderValue::from_static("websocket"));
}

/// Whether `word` is in the list of the header `name`.
fn names(headers: &HeaderMap, name: &HeaderName, word: &str) -> bool {
    headers
        .get_all(name)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .any(|value| value.trim().eq_ignore_ascii_case(word))
}
