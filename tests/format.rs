use wei_fmt::{format_wei, format_wei_fixed, parse_wei, WeiError, WEI_PER_ETHER};

#[test]
fn formats_example_amount() {
    assert_eq!(format_wei(1_234_500_000_000_000_000), "1.2345");
}

#[test]
fn formats_zero() {
    assert_eq!(format_wei(0), "0");
}

#[test]
fn formats_whole_ether() {
    assert_eq!(format_wei(3 * WEI_PER_ETHER), "3");
}

#[test]
fn formats_smallest_unit() {
    assert_eq!(format_wei(1), "0.000000000000000001");
}

#[test]
fn fixed_keeps_trailing_zeroes() {
    assert_eq!(format_wei_fixed(1_200_000_000_000_000_000), "1.200000000000000000");
}

#[test]
fn parses_example_amount() {
    assert_eq!(parse_wei("1234500000000000000"), Ok(1_234_500_000_000_000_000));
}

#[test]
fn parses_max_u128() {
    assert_eq!(parse_wei(&u128::MAX.to_string()), Ok(u128::MAX));
}

#[test]
fn rejects_empty_input() {
    assert_eq!(parse_wei("   "), Err(WeiError::EmptyInput));
}

#[test]
fn rejects_sign_prefix() {
    assert_eq!(parse_wei("-1"), Err(WeiError::NonDigit('-')));
}

#[test]
fn rejects_separator() {
    assert_eq!(parse_wei("1_000"), Err(WeiError::NonDigit('_')));
}

#[test]
fn rejects_overflow() {
    assert_eq!(parse_wei("340282366920938463463374607431768211456"), Err(WeiError::Overflow));
}
