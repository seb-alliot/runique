use super::*;

fn texts(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| v.to_string()).collect()
}

#[test]
fn a_key_of_one_column_is_its_value() {
    for value in ["7", "a~b.c", "été, 1/2", ""] {
        assert_eq!(join_key(&texts(&[value])), value);
        assert_eq!(split_key(value, 1), Some(texts(&[value])));
    }
}

#[test]
fn a_key_of_several_columns_reads_back_whatever_they_hold() {
    for values in [
        texts(&["111", "2026-12-20"]),
        texts(&["", ""]),
        texts(&["a~b", "c.d"]),
        texts(&["été, 1/2", "..", "?x=1#y%20"]),
    ] {
        let text = join_key(&values);
        assert_eq!(split_key(&text, values.len()), Some(values));
    }
    assert_eq!(join_key(&texts(&["111", "2026-12-20"])), "111~2026-12-20");
    assert_eq!(join_key(&texts(&["a,b", "/"])), "a.2cb~.2f");
}

#[test]
fn a_text_that_is_no_key_reads_as_none() {
    for text in ["111", "1~2~3", "1~.2", "1~.zz", "1~.+f", "1~a b", "1~.ff"] {
        assert_eq!(split_key(text, 2), None, "{text}");
    }
}
