use num_bigint::BigInt;
use num_traits::One;

pub fn mod_inverse(a: &BigInt, p: &BigInt) -> BigInt {
    // Since p is prime, use Fermat's little theorem
    a.modpow(&(p - 2), p)
}



pub fn make_g(g: &BigInt, val: &str, p: &BigInt) -> BigInt {
    let val_big = crate::utils::parse_dec(val);
    g.modpow(&val_big, p)
}

pub fn multiply_all(values: &[BigInt], p: &BigInt) -> BigInt {
    values.iter().fold(BigInt::one(), |acc, x| (acc * x) % p)
}