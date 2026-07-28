//! Exact conversion between wei integers and decimal ether strings.

pub mod error;
pub mod format;

pub use error::WeiError;
pub use format::{format_wei, format_wei_fixed, parse_wei, WEI_PER_ETHER};
