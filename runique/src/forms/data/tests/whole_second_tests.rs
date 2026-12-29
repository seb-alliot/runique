use chrono::NaiveDate;

use super::*;

#[test]
fn each_type_of_time_loses_its_fraction_and_nothing_else() {
    let time = |micro| NaiveTime::from_hms_micro_opt(3, 4, 5, micro).unwrap();
    let day = NaiveDate::from_ymd_opt(2026, 1, 2).unwrap();
    let at = |micro| day.and_time(time(micro));
    for (value, cut) in [
        (Value::from(time(123_456)), Value::from(time(0))),
        (Value::from(at(123_456)), Value::from(at(0))),
        (
            Value::from(at(123_456).and_utc()),
            Value::from(at(0).and_utc()),
        ),
        (Value::from(time(0)), Value::from(time(0))),
    ] {
        assert_eq!(whole_second(&value), Some(cut));
    }
}

#[test]
fn a_null_or_a_value_without_a_time_gives_nothing() {
    let day = NaiveDate::from_ymd_opt(2026, 1, 2).unwrap();
    for value in [
        Value::from(None::<NaiveTime>),
        Value::from(day),
        Value::from("03:04:05.5"),
        Value::from(5_i32),
    ] {
        assert_eq!(whole_second(&value), None, "{value:?}");
    }
}
