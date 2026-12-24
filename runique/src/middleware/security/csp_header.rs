//! The policy's header, prepared once: only the nonce changes between requests.
use std::sync::OnceLock;

use super::csp::SecurityPolicy;

/// Stands for the nonce while the header is prepared: no source can hold it,
/// a control character is refused in a header.
const NONCE_PLACE: &str = "\u{1}";

/// Filled by the first response from the engine's policy, which doesn't
/// change afterwards: `CspHeader::default()` is all an engine written by hand
/// gives.
#[derive(Debug, Default)]
pub struct CspHeader(OnceLock<Vec<String>>);

impl CspHeader {
    /// The header of `policy` for the request holding `nonce`.
    pub(crate) fn with_nonce(&self, policy: &SecurityPolicy, nonce: &str) -> String {
        self.0
            .get_or_init(|| {
                policy
                    .to_header_value(Some(NONCE_PLACE))
                    .split(NONCE_PLACE)
                    .map(str::to_string)
                    .collect()
            })
            .join(nonce)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_prepared_header_is_the_one_the_policy_writes() {
        let without_nonce_places = SecurityPolicy {
            script_src: Vec::new(),
            style_src: Vec::new(),
            ..SecurityPolicy::default()
        };
        for policy in [
            SecurityPolicy::default(),
            SecurityPolicy::strict(),
            SecurityPolicy::permissive(),
            without_nonce_places,
        ] {
            let header = CspHeader::default();
            for nonce in ["first", "second"] {
                assert_eq!(
                    header.with_nonce(&policy, nonce),
                    policy.to_header_value(Some(nonce))
                );
            }
        }
    }
}
