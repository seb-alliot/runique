//! What an error page keeps of the request it answers. The error middleware
//! fills it, leaving out the headers and the path segments that hold a secret.
use crate::aliases::StrMap;

#[derive(Debug, Clone, serde::Serialize)]
pub struct RequestSnapshot {
    pub method: String,
    pub path: String,
    pub query: Option<String>,
    /// Without the ones that hold a secret.
    pub headers: StrMap,
}
