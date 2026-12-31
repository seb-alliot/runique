use super::*;

/// A captcha answers with its message, and never writes a column.
#[tokio::test]
async fn an_unsolved_captcha_is_refused() {
    for mut field in [
        CaptchaField::slide("c"),
        CaptchaField::place("c"),
        CaptchaField::rotate("c"),
    ] {
        field.base.value = "unknown".to_string();
        assert_eq!(field.check().await, Err(unsolved()));
        assert_eq!(field.finalize().await, Err(unsolved()));
        assert_eq!(field.to_value(), Ok(None));
        assert!(!field.accepts_column(&ColumnType::Text));
    }
}
