//! Server configuration, one folder per theme. A theme holds its settings,
//! their defaults, what it reads from the environment and its own checks; it
//! knows nothing of the others. What links two of them (a cookie read on every
//! linked host, the origins CORS answers to) is worked out here.
mod server_config;
pub use server_config::ServerConfig;

pub mod csrf;
pub mod delivery;
pub mod domains;
pub mod headers;
pub mod listen;
pub mod request_size;
pub mod security;
pub mod session;
pub mod tls;

pub use csrf::CsrfConfig;
pub use delivery::DeliveryConfig;
pub use domains::DomainsConfig;
pub use headers::HeadersConfig;
pub use listen::ListenConfig;
pub use request_size::RequestSizeConfig;
pub use security::{MIN_SECRET_KEY_LEN, SecurityConfig, secret_key_is_weak};
pub use session::{SessionConfig, SessionCookie};
pub use tls::{CertificateConfig, StrictTransportConfig, TlsConfig};
