use std::fmt;

/// Errors produced while parsing or formatting wei amounts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WeiError {
    /// The input was empty or contained only whitespace.
    EmptyInput,
    /// The input contained a character that is not an ASCII digit.
    NonDigit(char),
    /// The value does not fit in a u128.
    Overflow,
}

impl fmt::Display for WeiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WeiError::EmptyInput => write!(f, "wei amount is empty"),
            WeiError::NonDigit(ch) => write!(f, "unexpected character {ch:?}; digits only"),
            WeiError::Overflow => write!(f, "wei amount exceeds u128 range"),
        }
    }
}

impl std::error::Error for WeiError {}
