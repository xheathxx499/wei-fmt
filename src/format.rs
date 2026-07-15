use crate::error::WeiError;

/// Number of wei in one ether.
pub const WEI_PER_ETHER: u128 = 1_000_000_000_000_000_000;

/// Parse a base-10 wei amount without accepting signs, separators, or decimals.
pub fn parse_wei(input: &str) -> Result<u128, WeiError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(WeiError::EmptyInput);
    }

    let mut value = 0u128;
    for byte in trimmed.bytes() {
        if !byte.is_ascii_digit() {
            return Err(WeiError::NonDigit(byte as char));
        }
        let digit = u128::from(byte - b'0');
        value = value
            .checked_mul(10)
            .and_then(|current| current.checked_add(digit))
            .ok_or(WeiError::Overflow)?;
    }

    Ok(value)
}

/// Format wei with exactly eighteen fractional digits.
pub fn format_wei_fixed(value: u128) -> String {
    let whole = value / WEI_PER_ETHER;
    let fraction = value % WEI_PER_ETHER;
    format!("{whole}.{fraction:018}")
}

/// Format wei as an exact decimal ether string with trailing zeros removed.
pub fn format_wei(value: u128) -> String {
    let fixed = format_wei_fixed(value);
    fixed.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_keeps_eighteen_places() {
        assert_eq!(format_wei_fixed(1), "0.000000000000000001");
    }

    #[test]
    fn compact_removes_fraction_for_whole_ether() {
        assert_eq!(format_wei(2 * WEI_PER_ETHER), "2");
    }

    #[test]
    fn compact_removes_trailing_zeroes() {
        assert_eq!(format_wei(1_230_000_000_000_000_000), "1.23");
    }

    #[test]
    fn parse_accepts_surrounding_whitespace() {
        assert_eq!(parse_wei("  42  "), Ok(42));
    }
}
