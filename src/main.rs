use num_bigint::{BigInt, ToBigInt};
use rand::Rng;
use std::env;

mod crypto;
mod vote;
mod params;
mod utils;

use crate::crypto::{make_g, multiply_all};
use crate::params::get_g_p;
use crate::vote::{calc_y_capital, get_vote};

/// Brute-force find m such that g^m ≡ result mod p
fn find_tally(g: &BigInt, result: &BigInt, p: &BigInt) -> Option<usize> {
    for m in 1..=10_000 {
        let candidate = g.modpow(&m.to_bigint().unwrap(), p);
        if candidate == *result {
            return Some(m);
        }
    }
    None
}

fn main() {
    // Number of voters
    const NUM_VOTERS: usize = 5;

    // Default vote values (can be overridden by command-line args)
    let mut vote_values = vec!["0", "1", "12", "3", "41"];

    // Override defaults with command-line arguments
    let args: Vec<String> = env::args().collect();
    for i in 0..vote_values.len().min(args.len() - 1) {
        vote_values[i] = &args[i + 1];
    }

    // Get cryptographic parameters (512-bit security level)
    let (generator, modulus) = get_g_p("512");

    let mut rng = rand::thread_rng();

    // Generate random secret exponents for each voter
    let secret_exponents: Vec<String> = (0..NUM_VOTERS)
        .map(|_| rng.gen_range(0u64..1_000_000_000_000u64).to_string())
        .collect();

    // Compute public keys: y_i = g^{x_i} mod p
    let public_keys: Vec<BigInt> = secret_exponents
        .iter()
        .map(|x| make_g(&generator, x, &modulus))
        .collect();

    // Compute vote commitments: v_i = g^{vote_i} mod p
    let vote_commitments: Vec<BigInt> = vote_values
        .iter()
        .map(|v| make_g(&generator, v, &modulus))
        .collect();

    // Compute blinding factors (capital Y values)
    let blinding_factors: Vec<BigInt> = (0..NUM_VOTERS)
        .map(|i| calc_y_capital(i, NUM_VOTERS, &modulus, &public_keys))
        .collect();

    // Compute registered votes (blinded commitments)
    let registered_votes: Vec<BigInt> = (0..NUM_VOTERS)
        .map(|i| get_vote(&blinding_factors[i], &secret_exponents[i], &modulus, &vote_commitments[i]))
        .collect();

    // Aggregate registered votes homomorphically
    let aggregated_result = multiply_all(&registered_votes, &modulus);

    // Display results
    println!("Vote values: {:?}", vote_values);
    println!("Aggregated result: {}", aggregated_result);

    // Find the total tally by brute-force decryption
    if let Some(total_votes) = find_tally(&generator, &aggregated_result, &modulus) {
        println!("Total votes: {}", total_votes);
    } else {
        println!("Tally not found (exceeded brute-force limit)");
    }

    // Display per-voter details
    for i in 0..NUM_VOTERS {
        println!("\nVoter {}:", i + 1);
        println!("  Public key: {}", public_keys[i]);
        println!("  Registered vote: {}", registered_votes[i]);
    }
}