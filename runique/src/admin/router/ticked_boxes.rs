use std::str::FromStr;

use crate::{forms::data::column_value::parse_bool, http::request::Request};

/// The boxes of the form whose name starts with `prefix`, each with whether
/// it is ticked. `None` for a value no box sends: the form is refused whole.
pub(crate) fn boxes<'a>(
    req: &'a Request,
    prefix: &'a str,
) -> impl Iterator<Item = (&'a str, Option<bool>)> {
    req.prisme
        .data
        .iter()
        .filter(move |(name, _)| name.starts_with(prefix))
        .map(|(name, value)| (name.as_str(), parse_bool(value)))
}

/// What follows `prefix` in the names of the boxes ticked in the form, read
/// as `T`; `None` when one of them doesn't read (a forged box): the form is
/// refused whole.
pub(crate) fn ticked_boxes<T: FromStr, C: FromIterator<T>>(
    req: &Request,
    prefix: &str,
) -> Option<C> {
    boxes(req, prefix)
        .filter_map(|(name, ticked)| {
            let target = name.strip_prefix(prefix).and_then(|t| t.parse().ok());
            match (ticked, target) {
                (Some(false), Some(_)) => None,
                (Some(true), Some(target)) => Some(Some(target)),
                _ => Some(None),
            }
        })
        .collect()
}
