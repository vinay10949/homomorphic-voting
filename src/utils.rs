use num_bigint::BigInt;

/// Parses a hexadecimal string into a BigInt.
pub fn parse_hex(hex_str: &str) -> BigInt {
    BigInt::parse_bytes(hex_str.as_bytes(), 16).unwrap()
}

/// Parses a decimal string into a BigInt.
pub fn parse_dec(dec_str: &str) -> BigInt {
    BigInt::parse_bytes(dec_str.as_bytes(), 10).unwrap()
}