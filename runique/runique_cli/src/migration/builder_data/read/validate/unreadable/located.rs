/// `line:column: message` — where a DSL error is in the scanned file.
pub(crate) fn located(err: &syn::Error) -> String {
    let start = err.span().start();
    format!("{}:{}: {}", start.line, start.column + 1, err)
}

#[cfg(test)]
mod tests {
    use syn::spanned::Spanned;

    use super::located;

    #[test]
    fn an_error_says_its_line_and_its_column_counted_from_one() {
        let file: syn::File = syn::parse_str("\n   const A: u8 = 1;").unwrap();
        let err = syn::Error::new(file.items[0].span(), "broken");
        assert_eq!(located(&err), "2:4: broken");
    }
}
