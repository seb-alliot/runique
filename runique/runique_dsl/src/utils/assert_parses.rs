/// Checks that `src` parses as `T` when `ok`, and is refused otherwise.
pub(crate) fn assert_parses<T: syn::parse::Parse>(src: &str, ok: bool) {
    match (syn::parse_str::<T>(src).is_ok(), ok) {
        (true, true) | (false, false) => {}
        (false, true) => panic!("expected OK but error for: `{src}`"),
        (true, false) => panic!("expected ERROR but OK for: `{src}`"),
    }
}
