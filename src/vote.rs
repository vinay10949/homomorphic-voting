use num_bigint::BigInt;
use num_traits::One;

pub fn calc_y_capital(
    i: usize,
    n: usize,
    p: &BigInt,
    y: &[BigInt],
) -> BigInt {
    let mut res = BigInt::one();

    for j in 0..i {
        res = (&res * &y[j]) % p;
    }
    for j in (i + 1)..n {
        let p_minus_2 = p - 2u32;
        let inv = y[j].modpow(&p_minus_2, p);
        res = (res * inv) % p;
    }

    res
}

pub fn get_vote(
    y_capital: &BigInt,
    x: &str,
    p: &BigInt,
    v: &BigInt,
) -> BigInt {
    let x_big = crate::utils::parse_dec(x);
    let pow = y_capital.modpow(&x_big, p);
    (pow * v) % p
}