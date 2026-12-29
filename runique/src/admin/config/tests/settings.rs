use super::AdminConfig;

#[test]
fn a_zero_is_raised_to_one() {
    assert_eq!(AdminConfig::new().page_size(0).page_size, 1);
    assert_eq!(AdminConfig::new().filter_size(0).filter_size, 1);
    assert_eq!(AdminConfig::new().search_max_len(0).search_max_len, 1);
}
