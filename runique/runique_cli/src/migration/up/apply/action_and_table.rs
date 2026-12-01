/// What follows the date and the time in a generated module name:
/// `{kind}_{table}`, without the closing `_table`.
pub(crate) fn action_and_table(module: &str) -> Option<&str> {
    // `m{date}_{time}_{kind}_{table}_table`
    module
        .strip_prefix('m')?
        .splitn(3, '_')
        .nth(2)?
        .strip_suffix("_table")
}
