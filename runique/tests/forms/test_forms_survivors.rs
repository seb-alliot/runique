//! Written from the cargo-mutants survivors of `runique/src/forms/` (2026-12-04):
//! what each field type stores (`to_value`), the columns a field takes
//! (`accepts`, `apply_column_type`), and the depth guard of `Forms::validate`.
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use runique::{
    async_trait::async_trait,
    component::keys::form::Field,
    forms::{
        ValidationError,
        config::FieldConfig,
        data::column_value::column_value,
        fields::{
            BinaryField, ChoiceField, ColorField, DateField, DateTimeField, DurationField,
            FileField, HiddenField, IPAddressField, NumericField, RadioField, SlugField, TextField,
            TimeField, UUIDField,
        },
        form::Forms,
        traits::form_field::{FieldAccess, FormField},
    },
    sea_orm::{
        Value,
        sea_query::{Alias, ColumnType, IntoIden, StringLen},
    },
};

// ── column_value: the arms nothing else reached ──────────────────

#[test]
fn an_enum_column_takes_the_variants_text_as_it_is() {
    let column = ColumnType::Enum {
        name: Alias::new("status").into_iden(),
        variants: Vec::new(),
    };
    assert_eq!(
        column_value(&column, "draft"),
        Ok(Value::from("draft".to_string()))
    );
    assert_eq!(
        column_value(&column, "a b,c"),
        Ok(Value::from("a b,c".to_string()))
    );
}

#[test]
fn a_tiny_unsigned_is_read_as_a_u8() {
    assert_eq!(
        column_value(&ColumnType::TinyUnsigned, "255"),
        Ok(Value::from(255u8))
    );
    assert_eq!(
        column_value(&ColumnType::TinyUnsigned, "0"),
        Ok(Value::from(0u8))
    );
    assert!(column_value(&ColumnType::TinyUnsigned, "256").is_err());
    assert!(column_value(&ColumnType::TinyUnsigned, "-1").is_err());
}

#[test]
fn a_small_unsigned_is_read_as_a_u16() {
    assert_eq!(
        column_value(&ColumnType::SmallUnsigned, "65535"),
        Ok(Value::from(65535u16))
    );
    assert_eq!(
        column_value(&ColumnType::SmallUnsigned, "0"),
        Ok(Value::from(0u16))
    );
    assert!(column_value(&ColumnType::SmallUnsigned, "65536").is_err());
    assert!(column_value(&ColumnType::SmallUnsigned, "-1").is_err());
}

// ── to_value: each field type renders what it holds ──────────────
//
// Every case holds a value no replacement (`Ok(None)`) can return, and the
// same field left empty must give `Ok(None)`: a field that always answers
// "nothing" or always answers a value both fail one of the two.

#[test]
fn a_binary_field_reads_its_base64_into_bytes() {
    let mut field = BinaryField::new("blob");
    assert_eq!(field.to_value(), Ok(None));
    field.set_value("aGk=");
    assert_eq!(field.to_value(), Ok(Some(Value::from(b"hi".to_vec()))));
    field.set_value("%%%");
    assert!(field.to_value().is_err(), "not base64");
}

#[test]
fn a_choice_and_a_radio_store_the_chosen_text() {
    let mut choice = ChoiceField::new("role").add_choice("admin", "Admin");
    assert_eq!(choice.to_value(), Ok(None));
    choice.set_value(" admin ");
    assert_eq!(
        choice.to_value(),
        Ok(Some(Value::from("admin".to_string()))),
        "trimmed"
    );

    let mut radio = RadioField::new("size").add_choice("m", "M");
    assert_eq!(radio.to_value(), Ok(None));
    radio.set_value("m");
    assert_eq!(radio.to_value(), Ok(Some(Value::from("m".to_string()))));
}

#[test]
fn a_date_a_time_and_a_datetime_store_their_own_type() {
    let mut date = DateField::new("day");
    assert_eq!(date.to_value(), Ok(None));
    date.set_value("2026-12-04");
    assert_eq!(
        date.to_value(),
        Ok(Some(Value::from(
            NaiveDate::from_ymd_opt(2026, 12, 4).unwrap()
        )))
    );
    date.set_value("04/12/2026");
    assert!(date.to_value().is_err());

    let mut time = TimeField::new("at");
    assert_eq!(time.to_value(), Ok(None));
    time.set_value("10:30");
    assert_eq!(
        time.to_value(),
        Ok(Some(Value::from(
            NaiveTime::from_hms_opt(10, 30, 0).unwrap()
        )))
    );
    time.set_value("25:00");
    assert!(time.to_value().is_err());

    let mut moment = DateTimeField::new("when");
    assert_eq!(moment.to_value(), Ok(None));
    moment.set_value("2026-12-04T10:30");
    let expected: NaiveDateTime = NaiveDate::from_ymd_opt(2026, 12, 4)
        .unwrap()
        .and_hms_opt(10, 30, 0)
        .unwrap();
    assert_eq!(moment.to_value(), Ok(Some(Value::from(expected))));
    moment.set_value("yesterday");
    assert!(moment.to_value().is_err());
}

#[test]
fn a_duration_stores_its_seconds_as_text() {
    let mut field = DurationField::new("length");
    assert_eq!(field.to_value(), Ok(None));
    field.set_value("90");
    assert_eq!(field.to_value(), Ok(Some(Value::from("90".to_string()))));
}

#[test]
fn a_file_stores_its_path_as_text() {
    let mut field = FileField::any("doc");
    assert_eq!(field.to_value(), Ok(None));
    field.set_value("docs/a.pdf");
    assert_eq!(
        field.to_value(),
        Ok(Some(Value::from("docs/a.pdf".to_string())))
    );
}

#[test]
fn the_special_fields_store_what_they_hold() {
    let mut color = ColorField::new("tint");
    assert_eq!(color.to_value(), Ok(None));
    color.set_value("#ff00aa");
    assert_eq!(
        color.to_value(),
        Ok(Some(Value::from("#ff00aa".to_string())))
    );

    let mut slug = SlugField::new("handle");
    assert_eq!(slug.to_value(), Ok(None));
    slug.set_value("my-page");
    assert_eq!(
        slug.to_value(),
        Ok(Some(Value::from("my-page".to_string())))
    );

    let mut ip = IPAddressField::new("from");
    assert_eq!(ip.to_value(), Ok(None));
    ip.set_value("127.0.0.1");
    assert_eq!(
        ip.to_value(),
        Ok(Some(Value::from("127.0.0.1".to_string())))
    );

    let mut id = UUIDField::new("key");
    assert_eq!(id.to_value(), Ok(None));
    id.set_value("67e55044-10b1-426f-9247-bb680e5fe0c8");
    assert_eq!(
        id.to_value(),
        Ok(Some(Value::from(
            uuid::Uuid::parse_str("67e55044-10b1-426f-9247-bb680e5fe0c8").unwrap()
        )))
    );
    id.set_value("not-a-uuid");
    assert!(id.to_value().is_err());
}

// ── a file field keeps its column when it arrives empty ──────────

#[test]
fn a_file_field_keeps_its_column_when_empty_and_a_text_field_does_not() {
    assert!(FileField::any("doc").keeps_when_empty());
    assert!(FileField::document("doc").keeps_when_empty());
    assert!(!TextField::text("t").keeps_when_empty());
}

// ── a file field says whether it takes several files ─────────────

#[test]
fn a_file_field_renders_multiple_only_above_one_file() {
    let mut tera = tera::Tera::default();
    let name = "form.component.file";
    let source = crate::helpers::tera::component(name, "multiple", "{{ multiple }}");
    tera.add_raw_template(name, &source).unwrap();
    let tera = Arc::new(tera);
    assert_eq!(FileField::any("doc").render(&tera).unwrap(), "false");
    assert_eq!(
        FileField::any("doc").max_files(1).render(&tera).unwrap(),
        "false",
        "exactly one"
    );
    assert_eq!(
        FileField::any("doc").max_files(2).render(&tera).unwrap(),
        "true",
        "one more"
    );
}

// ── accepts_column: choice, radio and hidden fields ─────────────────────

fn enum_column() -> ColumnType {
    ColumnType::Enum {
        name: Alias::new("status").into_iden(),
        variants: Vec::new(),
    }
}

#[test]
fn a_choice_and_a_radio_take_text_integer_and_enum_columns_only() {
    let choice = ChoiceField::new("c");
    let radio = RadioField::new("r");
    for field in [&choice as &dyn FormField, &radio] {
        assert!(field.accepts_column(&ColumnType::Text), "text");
        assert!(field.accepts_column(&ColumnType::String(StringLen::N(8))));
        assert!(field.accepts_column(&ColumnType::Integer), "integer");
        assert!(field.accepts_column(&ColumnType::TinyUnsigned));
        assert!(field.accepts_column(&enum_column()), "native enum");
        assert!(!field.accepts_column(&ColumnType::Boolean));
        assert!(!field.accepts_column(&ColumnType::Date));
        assert!(!field.accepts_column(&ColumnType::Uuid));
        assert!(!field.accepts_column(&ColumnType::Float));
    }
}

#[test]
fn a_hidden_field_takes_any_column_a_form_can_fill_except_enum_and_date() {
    let hidden = HiddenField::new("h");
    assert!(hidden.accepts_column(&ColumnType::Text), "text");
    assert!(hidden.accepts_column(&ColumnType::Integer), "integer");
    assert!(hidden.accepts_column(&ColumnType::Uuid));
    assert!(hidden.accepts_column(&ColumnType::Boolean));
    assert!(hidden.accepts_column(&ColumnType::Decimal(None)));
    assert!(!hidden.accepts_column(&ColumnType::Date));
    assert!(!hidden.accepts_column(&ColumnType::Float));
    assert!(!hidden.accepts_column(&enum_column()));
}

// ── apply_column_type: an integer column bounds the field ────────

async fn fits(field: NumericField, column: ColumnType, value: &str) -> bool {
    let mut field = field;
    field.apply_column_type(&column);
    field.set_value(value);
    field.validate().await
}

#[tokio::test]
async fn each_signed_integer_column_bounds_the_field_to_its_width() {
    let int = || NumericField::integer("n");
    for (column, min, max, below, above) in [
        (ColumnType::TinyInteger, "-128", "127", "-129", "128"),
        (
            ColumnType::SmallInteger,
            "-32768",
            "32767",
            "-32769",
            "32768",
        ),
        (
            ColumnType::Integer,
            "-2147483648",
            "2147483647",
            "-2147483649",
            "2147483648",
        ),
    ] {
        assert!(fits(int(), column.clone(), min).await, "{column:?} {min}");
        assert!(fits(int(), column.clone(), max).await, "{column:?} {max}");
        assert!(
            !fits(int(), column.clone(), below).await,
            "{column:?} {below}"
        );
        assert!(
            !fits(int(), column.clone(), above).await,
            "{column:?} {above}"
        );
    }
}

#[tokio::test]
async fn a_bigint_column_narrows_a_wider_declared_range_to_an_i64() {
    let wide = || NumericField::integer_in("n", 0, u64::MAX as i128);
    assert!(fits(wide(), ColumnType::BigInteger, "9223372036854775807").await);
    assert!(
        !fits(wide(), ColumnType::BigInteger, "9223372036854775808").await,
        "one past i64::MAX"
    );
    assert!(!fits(wide(), ColumnType::BigInteger, "-1").await);
    assert!(fits(wide(), ColumnType::BigInteger, "0").await);
}

#[tokio::test]
async fn each_unsigned_integer_column_bounds_the_field_from_zero_to_its_width() {
    let int = || NumericField::integer("n");
    for (column, max, above) in [
        (ColumnType::TinyUnsigned, "255", "256"),
        (ColumnType::SmallUnsigned, "65535", "65536"),
        (ColumnType::Unsigned, "4294967295", "4294967296"),
        (
            ColumnType::BigUnsigned,
            "18446744073709551615",
            "18446744073709551616",
        ),
    ] {
        assert!(fits(int(), column.clone(), "0").await, "{column:?} 0");
        assert!(fits(int(), column.clone(), max).await, "{column:?} {max}");
        assert!(
            !fits(int(), column.clone(), above).await,
            "{column:?} {above}"
        );
        assert!(!fits(int(), column.clone(), "-1").await, "{column:?} -1");
    }
}

// ── apply_column_type: a VARCHAR bounds a text field ─────────────

#[tokio::test]
async fn a_varchar_lowers_a_looser_limit_and_keeps_an_equal_one_as_declared() {
    let column = ColumnType::String(StringLen::N(5));

    let mut looser = TextField::text("code").max_length(10, "");
    looser.apply_column_type(&column);
    looser.set_value("12345");
    assert!(looser.validate().await);
    looser.set_value("123456");
    assert!(!looser.validate().await, "10 lowered to the column's 5");

    let mut equal = TextField::text("code").max_length(5, "Too long");
    equal.apply_column_type(&column);
    equal.set_value("123456");
    assert!(!equal.validate().await);
    assert_eq!(
        equal.error().map(String::as_str),
        Some("Too long"),
        "the field's own message is not replaced by the column's"
    );
}

// ── Forms::validate: the re-entrance guard ───────────────────────

/// A field that validates a form of its own holding another such field,
/// `below` times: `Forms::validate` re-enters itself once per level.
#[derive(Clone, Debug)]
struct Nested {
    base: FieldConfig,
    below: usize,
    overflowed: Arc<AtomicBool>,
}

impl FieldAccess for Nested {
    fn get_field_config(&self) -> &FieldConfig {
        &self.base
    }
    fn get_field_config_mut(&mut self) -> &mut FieldConfig {
        &mut self.base
    }
}

#[async_trait]
impl FormField for Nested {
    fn accepts_column(&self, _column: &ColumnType) -> bool {
        false
    }

    fn to_value(&self) -> Result<Option<Value>, String> {
        Ok(None)
    }

    async fn check(&mut self) -> Result<(), String> {
        if self.below > 0 {
            let mut inner = form_holding(Nested {
                base: self.base.clone(),
                below: self.below - 1,
                overflowed: Arc::clone(&self.overflowed),
            });
            if matches!(inner.is_valid().await, Err(ValidationError::StackOverflow)) {
                self.overflowed.store(true, Ordering::SeqCst);
            }
        }
        Ok(())
    }

    fn render(&self, _tera: &runique::aliases::ATera) -> Result<String, String> {
        Ok(String::new())
    }
}

/// A form with `nested`, a field type of the project's own, as its field.
fn form_holding(nested: Nested) -> Forms {
    let mut form = Forms::new("csrf");
    form.field(&nested);
    form
}

/// A field whose inner form is given up before it answers, more times than the
/// depth allowed; then a last one that has to pass.
#[derive(Clone, Debug)]
struct GivesUp {
    base: FieldConfig,
    /// Whether this one is the inner field, which never answers.
    stuck: bool,
}

impl GivesUp {
    fn form(stuck: bool) -> Forms {
        let mut form = Forms::new("csrf");
        form.field(&Self {
            base: FieldConfig::new("gives_up", "text", Field::Text),
            stuck,
        });
        form
    }
}

impl FieldAccess for GivesUp {
    fn get_field_config(&self) -> &FieldConfig {
        &self.base
    }
    fn get_field_config_mut(&mut self) -> &mut FieldConfig {
        &mut self.base
    }
}

#[async_trait]
impl FormField for GivesUp {
    fn accepts_column(&self, _column: &ColumnType) -> bool {
        false
    }

    fn to_value(&self) -> Result<Option<Value>, String> {
        Ok(None)
    }

    async fn check(&mut self) -> Result<(), String> {
        if self.stuck {
            return std::future::pending().await;
        }
        for _ in 0..15 {
            let mut inner = Self::form(true);
            tokio::select! {
                biased;
                _ = inner.is_valid() => return Err("answered".to_string()),
                () = tokio::task::yield_now() => {}
            }
        }
        let mut last = Forms::new("csrf");
        last.is_valid().await.map(|_| ()).map_err(|e| e.to_string())
    }

    fn render(&self, _tera: &runique::aliases::ATera) -> Result<String, String> {
        Ok(String::new())
    }
}

#[tokio::test]
async fn a_nested_validation_given_up_leaves_no_depth_behind() {
    let result = GivesUp::form(false).is_valid().await;
    assert!(matches!(result, Ok(true)), "{result:?}");
}

/// Whether the deepest of `calls` nested `Forms::validate` was refused.
async fn overflows_at(calls: usize) -> bool {
    let overflowed = Arc::new(AtomicBool::new(false));
    let mut form = form_holding(Nested {
        base: FieldConfig::new("nested", "text", Field::Text),
        below: calls - 1,
        overflowed: Arc::clone(&overflowed),
    });
    assert!(
        matches!(form.is_valid().await, Ok(true)),
        "the outermost validation itself completes"
    );
    overflowed.load(Ordering::SeqCst)
}

#[tokio::test]
async fn eleven_nested_validations_pass() {
    assert!(!overflows_at(1).await);
    assert!(!overflows_at(2).await);
    assert!(!overflows_at(10).await);
    assert!(!overflows_at(11).await, "the last one allowed");
}

#[tokio::test]
async fn a_twelfth_nested_validation_is_refused() {
    assert!(overflows_at(12).await, "one past the limit");
    assert!(overflows_at(15).await);
}

#[tokio::test]
async fn the_depth_is_given_back_once_a_validation_ends() {
    assert!(overflows_at(12).await);
    assert!(
        !overflows_at(11).await,
        "a refused chain doesn't leave its depth behind"
    );
}
