//! The CSRF token, from its creation to its check: generated for a session, masked
//! in the pages, required of every write request.
mod exempt_paths;
mod handed_out;
mod hidden_input;
mod mask;
mod middleware;
mod refusal;
mod request_token;
mod rotate;
mod session_token;
mod tera_function;
mod token;
pub(crate) use exempt_paths::{csrf_required, is_csrf_exempt};
pub(crate) use handed_out::{note_token_handed_out, token_handed_out, watch_token_hand_out};
pub(crate) use hidden_input::hidden_input;
pub use mask::{mask_csrf_token, unmask_csrf_token};
pub(crate) use refusal::log_refusal;
pub use rotate::rotate_csrf_token;
pub(crate) use token::verify_token;
pub use token::{CSRF_TOKEN_KEY, CsrfContext, CsrfToken, generation_token, generation_user_token};

pub use middleware::csrf_middleware;
pub use tera_function::CsrfTokenFunction;
