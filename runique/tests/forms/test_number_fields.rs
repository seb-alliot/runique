// Tests — NumericField (integer, float, decimal, percent, range)

use runique::forms::{fields::number::NumericField, traits::form_field::FormField};

// ═══════════════════════════════════════════════════════════════
// Integer
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_integer_new() {
    let field = NumericField::integer("age");
    assert_eq!(field.base.name, "age");
    assert_eq!(field.base.type_field, "number");
}

#[tokio::test]
async fn test_integer_vide_non_requis() {
    let mut field = NumericField::integer("age");
    field.set_value("");
    assert!(field.validate().await);
}

#[tokio::test]
async fn test_integer_vide_requis() {
    let mut field = NumericField::integer("age");
    field.set_required(true, None);
    field.set_value("");
    assert!(!field.validate().await);
    assert!(field.error().is_some());
}

#[tokio::test]
async fn test_integer_requis_message_custom() {
    let mut field = NumericField::integer("age");
    field.set_required(true, Some("Âge requis"));
    field.set_value("");
    assert!(!field.validate().await);
    assert_eq!(field.error().unwrap(), "Âge requis");
}

#[tokio::test]
async fn test_integer_valide() {
    let mut field = NumericField::integer("age");
    field.set_value("42");
    assert!(field.validate().await);
    assert!(field.error().is_none());
}

#[tokio::test]
async fn test_integer_valide_negatif() {
    let mut field = NumericField::integer("solde");
    field.set_value("-10");
    assert!(field.validate().await);
}

#[tokio::test]
async fn test_integer_invalide_decimal() {
    let mut field = NumericField::integer("age");
    field.set_value("3.14");
    assert!(!field.validate().await);
    assert!(field.error().is_some());
}

#[tokio::test]
async fn test_integer_invalide_texte() {
    let mut field = NumericField::integer("age");
    field.set_value("abc");
    assert!(!field.validate().await);
    assert!(field.error().is_some());
}

#[tokio::test]
async fn test_integer_min_respecte() {
    let mut field = NumericField::integer("age").min(18.0, "");
    field.set_value("25");
    assert!(field.validate().await);
}

#[tokio::test]
async fn test_integer_min_viole() {
    let mut field = NumericField::integer("age").min(18.0, "");
    field.set_value("10");
    assert!(!field.validate().await);
    assert!(field.error().is_some());
}

#[tokio::test]
async fn test_integer_max_respecte() {
    let mut field = NumericField::integer("age").max(120.0, "");
    field.set_value("80");
    assert!(field.validate().await);
}

#[tokio::test]
async fn test_integer_max_viole() {
    let mut field = NumericField::integer("age").max(120.0, "");
    field.set_value("200");
    assert!(!field.validate().await);
    assert!(field.error().is_some());
}

#[tokio::test]
async fn test_integer_min_max_message_custom() {
    let mut field = NumericField::integer("age")
        .min(18.0, "Trop jeune")
        .max(99.0, "Trop vieux");
    field.set_value("10");
    assert!(!field.validate().await);
    field.set_value("200");
    assert!(!field.validate().await);
}

#[test]
fn test_integer_label() {
    let field = NumericField::integer("age").label("Âge");
    assert_eq!(field.base.label, "Âge");
}

#[test]
fn test_integer_placeholder() {
    let field = NumericField::integer("age").placeholder("Ex: 25");
    assert_eq!(field.base.placeholder, "Ex: 25");
}

// ═══════════════════════════════════════════════════════════════
// Float
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_float_new() {
    let field = NumericField::float("prix");
    assert_eq!(field.base.name, "prix");
}

#[tokio::test]
async fn test_float_vide_non_requis() {
    let mut field = NumericField::float("prix");
    field.set_value("");
    assert!(field.validate().await);
}

#[tokio::test]
async fn test_float_valide() {
    let mut field = NumericField::float("prix");
    field.set_value("9.99");
    assert!(field.validate().await);
    assert!(field.error().is_none());
}

#[tokio::test]
async fn test_float_valide_virgule() {
    let mut field = NumericField::float("prix");
    field.set_value("9,99");
    assert!(field.validate().await);
}

#[tokio::test]
async fn test_float_invalide_texte() {
    let mut field = NumericField::float("prix");
    field.set_value("pas-un-float");
    assert!(!field.validate().await);
    assert!(field.error().is_some());
}

#[tokio::test]
async fn test_float_min_viole() {
    let mut field = NumericField::float("prix").min(0.0, "");
    field.set_value("-1.5");
    assert!(!field.validate().await);
    assert!(field.error().is_some());
}

#[tokio::test]
async fn test_float_max_viole() {
    let mut field = NumericField::float("prix").max(100.0, "");
    field.set_value("150.0");
    assert!(!field.validate().await);
    assert!(field.error().is_some());
}

#[tokio::test]
async fn test_float_min_max_respectes() {
    let mut field = NumericField::float("prix").min(0.0, "").max(100.0, "");
    field.set_value("50.5");
    assert!(field.validate().await);
}

// ═══════════════════════════════════════════════════════════════
// Decimal
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_decimal_new() {
    let field = NumericField::decimal("montant");
    assert_eq!(field.base.name, "montant");
}

#[tokio::test]
async fn test_decimal_valide() {
    let mut field = NumericField::decimal("montant");
    field.set_value("1234.56");
    assert!(field.validate().await);
}

#[tokio::test]
async fn test_decimal_max_rejects_value_above_limit_beyond_f64_precision() {
    let mut field = NumericField::decimal("montant").max(0.1, "");
    field.set_value("0.100000000000000001");

    assert!(
        !field.validate().await,
        "decimal bounds must compare the exact submitted value, not its rounded f64"
    );
}

#[tokio::test]
async fn test_decimal_invalide() {
    let mut field = NumericField::decimal("montant");
    field.set_value("abc");
    assert!(!field.validate().await);
}

#[tokio::test]
async fn test_decimal_digits_min_viole() {
    let mut field = NumericField::decimal("montant").digits(2, 4);
    field.set_value("1234.5"); // 1 chiffre après virgule < min 2
    assert!(!field.validate().await);
    assert!(field.error().is_some());
}

#[tokio::test]
async fn test_decimal_digits_max_viole() {
    let mut field = NumericField::decimal("montant").digits(0, 2);
    field.set_value("1234.567"); // 3 chiffres > max 2
    assert!(!field.validate().await);
    assert!(field.error().is_some());
}

#[tokio::test]
async fn test_decimal_digits_respectes() {
    let mut field = NumericField::decimal("montant").digits(2, 4);
    field.set_value("1234.56");
    assert!(field.validate().await);
}

// ═══════════════════════════════════════════════════════════════
// Percent
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_percent_new() {
    let field = NumericField::percent("taux");
    assert_eq!(field.base.name, "taux");
}

#[tokio::test]
async fn test_percent_valide() {
    let mut field = NumericField::percent("taux");
    field.set_value("50");
    assert!(field.validate().await);
}

#[tokio::test]
async fn test_percent_sous_zero() {
    let mut field = NumericField::percent("taux");
    field.set_value("-1");
    assert!(!field.validate().await);
    assert!(field.error().is_some());
}

#[tokio::test]
async fn test_percent_au_dessus_100() {
    let mut field = NumericField::percent("taux");
    field.set_value("101");
    assert!(!field.validate().await);
    assert!(field.error().is_some());
}

#[tokio::test]
async fn test_percent_invalide_texte() {
    let mut field = NumericField::percent("taux");
    field.set_value("abc");
    assert!(!field.validate().await);
}

#[tokio::test]
async fn test_percent_limites() {
    let mut field = NumericField::percent("taux");
    field.set_value("0");
    assert!(field.validate().await);
    field.set_value("100");
    assert!(field.validate().await);
}

// ═══════════════════════════════════════════════════════════════
// Range
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_range_new() {
    let field = NumericField::range("volume", 0.0, 100.0, 50.0);
    assert_eq!(field.base.name, "volume");
    assert_eq!(field.base.value, "50");
}

#[tokio::test]
async fn test_range_valide() {
    let mut field = NumericField::range("volume", 0.0, 100.0, 50.0);
    field.set_value("75");
    assert!(field.validate().await);
}

#[tokio::test]
async fn test_range_sous_min() {
    let mut field = NumericField::range("volume", 10.0, 100.0, 50.0);
    field.set_value("5");
    assert!(!field.validate().await);
    assert!(field.error().is_some());
}

#[tokio::test]
async fn test_range_au_dessus_max() {
    let mut field = NumericField::range("volume", 0.0, 100.0, 50.0);
    field.set_value("150");
    assert!(!field.validate().await);
    assert!(field.error().is_some());
}

#[tokio::test]
async fn test_range_invalide_texte() {
    let mut field = NumericField::range("volume", 0.0, 100.0, 50.0);
    field.set_value("abc");
    assert!(!field.validate().await);
}

#[test]
fn test_range_step() {
    let field = NumericField::range("volume", 0.0, 100.0, 50.0).step(5.0);
    assert_eq!(field.base.name, "volume");
}

// Written from cargo-mutants survivors (2026-10-02): the message given to
// `min` / `max` was stored but never shown — the default always won.
async fn error_for(mut field: NumericField, value: &str) -> Option<String> {
    field.set_value(value);
    if field.validate().await {
        None
    } else {
        field.error().cloned()
    }
}

#[tokio::test]
async fn test_min_max_custom_messages_replace_the_default() {
    let int = || {
        NumericField::integer("n")
            .min(1.0, "Trop petit")
            .max(9.0, "Trop grand")
    };
    assert_eq!(error_for(int(), "0").await.as_deref(), Some("Trop petit"));
    assert_eq!(error_for(int(), "10").await.as_deref(), Some("Trop grand"));
    assert_eq!(error_for(int(), "5").await, None);

    let dec = || {
        NumericField::decimal("d")
            .min(0.5, "Min 0,5")
            .max(2.5, "Max 2,5")
    };
    assert_eq!(error_for(dec(), "0.4").await.as_deref(), Some("Min 0,5"));
    assert_eq!(error_for(dec(), "2.6").await.as_deref(), Some("Max 2,5"));

    let pct = || {
        NumericField::percent("p")
            .min(10.0, "Au moins 10")
            .max(90.0, "Au plus 90")
    };
    assert_eq!(error_for(pct(), "5").await.as_deref(), Some("Au moins 10"));
    assert_eq!(error_for(pct(), "95").await.as_deref(), Some("Au plus 90"));
}

#[tokio::test]
async fn test_min_max_without_message_keep_the_default() {
    let field = || NumericField::integer("n").min(1.0, "").max(9.0, "");
    let low = error_for(field(), "0").await.expect("refused");
    let high = error_for(field(), "10").await.expect("refused");
    assert!(!low.is_empty() && !high.is_empty());
    assert_ne!(low, high, "each bound its own default message");
    assert!(field().min_message.is_none());
}

#[tokio::test]
async fn test_digits_upper_bound_is_inclusive() {
    let field = || NumericField::decimal("d").digits(0, 2);
    assert_eq!(error_for(field(), "1.25").await, None);
    assert!(error_for(field(), "1.255").await.is_some());
}

#[tokio::test]
async fn test_min_max_bounds_are_inclusive() {
    let int = || NumericField::integer("n").min(1.0, "").max(9.0, "");
    assert_eq!(error_for(int(), "1").await, None);
    assert_eq!(error_for(int(), "9").await, None);
    let typed = || NumericField::integer_in("n", -128, 127);
    assert_eq!(error_for(typed(), "-128").await, None);
    assert_eq!(error_for(typed(), "127").await, None);
    assert!(error_for(typed(), "128").await.is_some());
    assert!(error_for(typed(), "-129").await.is_some());
    let dec = || NumericField::decimal("d").min(0.5, "").max(2.5, "");
    assert_eq!(error_for(dec(), "0.5").await, None);
    assert_eq!(error_for(dec(), "2.5").await, None);
    let pct = || NumericField::percent("p").min(10.0, "").max(90.0, "");
    assert_eq!(error_for(pct(), "10").await, None);
    assert_eq!(error_for(pct(), "90").await, None);
}

// ═══════════════════════════════════════════════════════════════
// bounds() et render() — écrits depuis les survivants cargo-mutants (2026-10-07)
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_percent_and_range_expose_their_bounds() {
    let b = NumericField::percent("taux").bounds();
    assert_eq!((b.min_float, b.max_float), (Some(0.0), Some(100.0)));
    let b = NumericField::range("note", 1.0, 5.0, 3.0).bounds();
    assert_eq!((b.min_float, b.max_float), (Some(1.0), Some(5.0)));
}

#[test]
fn test_numeric_render_uses_its_component() {
    let field = NumericField::integer("age");
    let mut tera = tera::Tera::default();
    let name = "form.component.number";
    let source =
        crate::helpers::tera::component(name, "field", "<input name=\"{{ field.name }}\">");
    tera.add_raw_template(name, &source).unwrap();
    let html = field.render(&std::sync::Arc::new(tera)).unwrap();
    assert_eq!(html, r#"<input name="age">"#);
}

// ═══════════════════════════════════════════════════════════════
// One bound only, f32 width, integer bounds past 2^53
// ═══════════════════════════════════════════════════════════════

#[tokio::test]
async fn a_decimal_with_only_a_max_accepts_up_to_it_and_refuses_above() {
    let mut field = NumericField::decimal("m").max(0.1, "");
    for (value, valid) in [
        ("0.05", true),
        ("-1000", true),
        ("0.1", true),
        ("0.11", false),
    ] {
        field.set_value(value);
        assert_eq!(field.validate().await, valid, "{value}");
    }
}

#[tokio::test]
async fn a_decimal_with_only_a_min_accepts_from_it_and_refuses_below() {
    let mut field = NumericField::decimal("m").min(0.5, "");
    for (value, valid) in [
        ("0.5", true),
        ("12.50", true),
        ("99999999", true),
        ("0.4", false),
    ] {
        field.set_value(value);
        assert_eq!(field.validate().await, valid, "{value}");
    }
}

#[tokio::test]
async fn a_float_on_an_f32_column_refuses_what_the_column_cannot_hold() {
    use runique::sea_orm::sea_query::ColumnType;
    let mut field = NumericField::float("w");
    field.apply_column_type(&ColumnType::Float);
    for (value, valid) in [
        ("3.4e38", true),
        ("-3.4e38", true),
        ("0", true),
        ("3.5e38", false),
        ("-3.5e38", false),
    ] {
        field.set_value(value);
        assert_eq!(field.validate().await, valid, "{value}");
    }
}

#[tokio::test]
async fn an_f32_column_keeps_a_tighter_bound_already_set() {
    use runique::sea_orm::sea_query::ColumnType;
    let mut field = NumericField::float("w").max(10.0, "");
    field.apply_column_type(&ColumnType::Float);
    field.set_value("10");
    assert!(field.validate().await);
    field.set_value("10.5");
    assert!(!field.validate().await);
}

#[tokio::test]
async fn a_double_column_is_not_narrowed_to_f32() {
    use runique::sea_orm::sea_query::ColumnType;
    let mut field = NumericField::float("w");
    field.apply_column_type(&ColumnType::Double);
    field.set_value("3.5e38");
    assert!(field.validate().await);
}

/// The column's width is no bound of the developer's: neither in the page nor
/// in what the field says it accepts.
#[test]
fn an_f32_column_shows_no_bound_nobody_gave() {
    use runique::sea_orm::sea_query::ColumnType;
    let mut field = NumericField::float("w").min(1.5, "");
    field.apply_column_type(&ColumnType::Float);
    let bounds = field.bounds();
    assert_eq!((bounds.min_float, bounds.max_float), (Some(1.5), None));
    assert_eq!(
        serde_json::to_value(&field.config).unwrap(),
        serde_json::json!({"Float": {"value": {"min": 1.5, "max": null}}})
    );
}

/// A bound no `Decimal` holds still bounds: it refuses what is past it, and
/// that alone.
#[tokio::test]
async fn a_decimal_bound_beyond_what_a_decimal_holds_is_still_compared() {
    for (field, value, valid) in [
        (NumericField::decimal("m").max(1e30, ""), "12.5", true),
        (NumericField::decimal("m").max(f64::MAX, ""), "12.5", true),
        (NumericField::decimal("m").min(1e30, ""), "12.5", false),
        (NumericField::decimal("m").min(-1e30, ""), "-12.5", true),
        (NumericField::decimal("m").max(-1e30, ""), "-12.5", false),
        (NumericField::decimal("m").min(1e-30, ""), "0", false),
        (NumericField::decimal("m").min(1e-30, ""), "0.01", true),
    ] {
        let mut field = field;
        field.set_value(value);
        let bounds = field.bounds();
        assert_eq!(field.validate().await, valid, "{value} within {bounds:?}");
    }
}

#[tokio::test]
async fn an_integer_bound_past_two_to_the_53_stays_exact() {
    let mut field = NumericField::integer("n").min_i64(9_007_199_254_740_993, "");
    field.set_value("9007199254740992");
    assert!(!field.validate().await, "one below the bound");
    field.set_value("9007199254740993");
    assert!(field.validate().await, "the bound itself");

    let mut field = NumericField::integer("n").max_i64(9_007_199_254_740_993, "");
    field.set_value("9007199254740993");
    assert!(field.validate().await);
    field.set_value("9007199254740994");
    assert!(!field.validate().await, "one above the bound");
}

#[tokio::test]
async fn an_integer_bound_on_a_decimal_field_still_applies() {
    let mut field = NumericField::decimal("m").min_i64(0, "");
    field.set_value("0");
    assert!(field.validate().await);
    field.set_value("-0.01");
    assert!(!field.validate().await);
}

// ═══════════════════════════════════════════════════════════════
// Written from cargo-mutants survivors (2026-12-04)
// ═══════════════════════════════════════════════════════════════

#[tokio::test]
async fn test_float_bounds_are_inclusive() {
    let float = || {
        NumericField::float("f")
            .min(0.5, "Min 0,5")
            .max(2.5, "Max 2,5")
    };
    assert_eq!(error_for(float(), "0.5").await, None, "the minimum itself");
    assert_eq!(error_for(float(), "2.5").await, None, "the maximum itself");
    assert_eq!(error_for(float(), "1,5").await, None, "inside, comma");
    assert_eq!(error_for(float(), "0.49").await.as_deref(), Some("Min 0,5"));
    assert_eq!(error_for(float(), "2.51").await.as_deref(), Some("Max 2,5"));
}

// An infinity or a NaN is not a number the field can bound: the answer is
// "not a valid number", never the message of the bound it happens to compare
// with.
#[tokio::test]
async fn test_a_non_finite_value_is_not_a_number_whatever_the_bound_messages() {
    use runique::translation::t;

    let invalid = t(runique_i18n::keys::framework::forms::error::NUMBER_INVALID).to_string();
    let pct = || {
        NumericField::percent("p")
            .min(10.0, "Au moins 10")
            .max(90.0, "Au plus 90")
    };
    for value in ["inf", "-inf", "NaN"] {
        assert_eq!(
            error_for(pct(), value).await.as_deref(),
            Some(invalid.as_str()),
            "{value}"
        );
    }
    let range = || {
        NumericField::range("r", 1.0, 5.0, 3.0)
            .min(1.0, "Au moins 1")
            .max(5.0, "Au plus 5")
    };
    for value in ["inf", "-inf", "NaN"] {
        assert_eq!(
            error_for(range(), value).await.as_deref(),
            Some(invalid.as_str()),
            "{value}"
        );
    }
    assert_eq!(
        error_for(pct(), "9.99").await.as_deref(),
        Some("Au moins 10")
    );
    assert_eq!(
        error_for(pct(), "90.01").await.as_deref(),
        Some("Au plus 90")
    );
}
