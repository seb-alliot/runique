use std::str::FromStr;

use crate::http::request::Request;

/// What follows `prefix` in the names of the boxes ticked in the form, read
/// as `T`; `None` when one of them doesn't read (a forged box): the form is
/// refused whole.
pub(crate) fn ticked_boxes<T: FromStr, C: FromIterator<T>>(
    req: &Request,
    prefix: &str,
) -> Option<C> {
    req.prisme
        .data
        .keys()
        .filter_map(|name| name.strip_prefix(prefix))
        .map(|rest| rest.parse::<T>().ok())
        .collect()
}
