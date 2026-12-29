//! The security headers of a response: the CSP and its nonce, CORS, the others.
pub(crate) mod cors;
pub mod csp_header;
pub mod csp_nonce;
pub mod fixed_headers;
pub mod security_headers;
