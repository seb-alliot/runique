/// What follows the date and the time in a generated module name of `kind`
/// (a table or an enum): `{action}_{name}`, without the closing `_{kind}`.
/// `None` for a module of another kind, or that Runique didn't name.
pub(crate) fn action_and_name<'a>(module: &'a str, kind: &str) -> Option<&'a str> {
    // `m{date}_{time}_{action}_{name}_{kind}`
    module
        .strip_prefix('m')?
        .splitn(3, '_')
        .nth(2)?
        .strip_suffix(kind)?
        .strip_suffix('_')
}
