//! What a superuser's password must hold.

const SUPERUSER_PASSWORD_MIN_CHARS: usize = 12;

/// The translation key of what the superuser's password lacks, `None` when it
/// is strong enough. Length is counted in characters, not bytes: `len()` let
/// four 3-byte characters pass a 12 minimum.
pub(super) fn superuser_password_weakness(password: &str) -> Option<&'static str> {
    if password.chars().count() < SUPERUSER_PASSWORD_MIN_CHARS {
        return Some(runique_i18n::keys::cli::superuser::error::PASSWORD_TOO_SHORT);
    }
    let has_lower = password.chars().any(char::is_lowercase);
    let has_upper = password.chars().any(char::is_uppercase);
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    let has_special = password
        .chars()
        .any(|c| !c.is_alphanumeric() && !c.is_whitespace());
    if has_lower && has_upper && has_digit && has_special {
        None
    } else {
        Some(runique_i18n::keys::cli::superuser::error::PASSWORD_WEAK)
    }
}

#[cfg(test)]
mod password_rule_tests {
    use super::superuser_password_weakness;

    #[test]
    fn a_long_mixed_password_passes() {
        assert_eq!(superuser_password_weakness("Campanile-2026"), None);
        assert_eq!(
            superuser_password_weakness("Aa1€aaaaaaaa"),
            None,
            "any non-alphanumeric symbol counts"
        );
    }

    #[test]
    fn under_twelve_characters_is_too_short() {
        assert_eq!(
            superuser_password_weakness("Aa1!aaaaaaa"),
            Some(runique_i18n::keys::cli::superuser::error::PASSWORD_TOO_SHORT)
        );
        // 4 characters, 12 bytes: counted in characters
        assert_eq!(
            superuser_password_weakness("日本語!"),
            Some(runique_i18n::keys::cli::superuser::error::PASSWORD_TOO_SHORT)
        );
    }

    #[test]
    fn each_missing_class_is_refused() {
        let weak = Some(runique_i18n::keys::cli::superuser::error::PASSWORD_WEAK);
        assert_eq!(
            superuser_password_weakness("aa1!aaaaaaaa"),
            weak,
            "no uppercase"
        );
        assert_eq!(
            superuser_password_weakness("AA1!AAAAAAAA"),
            weak,
            "no lowercase"
        );
        assert_eq!(
            superuser_password_weakness("Aa!aaaaaaaaa"),
            weak,
            "no digit"
        );
        assert_eq!(
            superuser_password_weakness("Aa1aaaaaaaaa"),
            weak,
            "no special character"
        );
        assert_eq!(
            superuser_password_weakness("Aa1 aaaaaaaa"),
            weak,
            "a space isn't a special character"
        );
    }
}
