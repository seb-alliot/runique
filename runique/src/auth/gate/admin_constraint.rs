//! The mark a request carries once inside the admin's constraint.
use crate::auth::user::current_user::CurrentUser;

/// Request extension set once a request is inside the admin's constraint: its
/// panel and the routes declared `admin`. Carries the account the middleware
/// just read back, so the gate decides on it and never on `req.user`, which
/// the handler can change. Only Runique can build one.
#[derive(Clone, Debug)]
pub(crate) struct AdminConstraint(pub(crate) std::sync::Arc<CurrentUser>);
