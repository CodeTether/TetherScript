use super::parse;

fn number(digits: &str) -> f64 {
    parse(&digits.chars().collect::<Vec<_>>())
}

#[test]
fn hexadecimal_numbers_round_once_without_integer_overflow() {
    for (digits, expected) in [
        ("000000", 0.0),
        ("fF", 255.0),
        ("20000000000001", 9007199254740992.0),
        ("20000000000003", 9007199254740996.0),
        ("10000000000000801", 18446744073709555712.0),
        ("ffffffffffffffff", 18446744073709551616.0),
    ] {
        assert_eq!(number(digits), expected, "{digits}");
    }
}

#[test]
fn hexadecimal_numbers_cover_binary64_range() {
    assert_eq!(number(&format!("1{}", "0".repeat(256))), f64::INFINITY);
    assert_eq!(
        number(&format!("fffffffffffff8{}", "0".repeat(242))),
        f64::MAX
    );
    assert_eq!(number(&"f".repeat(256)), f64::INFINITY);
}
