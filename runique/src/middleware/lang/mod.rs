//! The language of each visitor, for the time of the request: the one its
//! address names on a `{lang}` route, else the one it chose (the `lang` cookie),
//! else the one of its `Accept-Language` header.
mod detect;
pub use detect::lang_middleware;
pub(crate) use detect::{find_lang, site_lang_middleware};

mod routes;

pub(crate) use routes::lang_route_middleware;
pub use routes::{Alternate, LangRoute};
