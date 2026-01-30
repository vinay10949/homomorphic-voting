# Homomorphic Voting

A Privacy-Preserving Tallying Method

This repository includes a homomorphic voting protocol for privacy-preserving voting using modular exponentiation. Your vote will be privacy-protected while the final vote can be confirmed by anyone.

## Overview

The protocol uses homomorphic encryption based on modular arithmetic to allow votes to be aggregated without revealing individual votes. Votes are encrypted as elements in a cyclic group, and the aggregation is performed multiplicatively.

## Key Functions

### crypto.rs

This module provides core cryptographic utilities.

#### `make_g(g, val, p)`

Computes `g^val mod p`.

- **Mathematical Equivalent**: \( g^x \mod p \)
- **Usage**: Used to compute powers in the modular group, such as encrypting votes or generating keys.

#### `multiply_all(values, p)`

Computes the product of all elements in `values`, modulo `p`.

- **Mathematical Equivalent**: \( \prod R_i \mod p \)
- **Usage**: Used for aggregating encrypted votes in the homomorphic scheme, where the product of ciphertexts corresponds to the sum of plaintexts.

## Protocol Description

- **Privacy of Voting**: Individual votes are encrypted, ensuring anonymity.
- **Verify Results Publicly**: The aggregated result can be decrypted and verified.
- **No Central Tallying Authority**: Aggregation is decentralized; anyone can compute the product.
- **Vote Aggregation**: Votes are combined homomorphically using multiplication.

## Web UI

A interactive web interface is available in the `ui/` directory using the Yew framework, allowing users to add voters, input votes, and view homomorphic aggregation results.

### Features
- **Add Voters**: Dynamically add new voters.
- **Vote Input**: Each voter can set their vote value.
- **Compute Results**: Perform homomorphic aggregation.
- **Results Display**: Shows aggregated result, total votes, public keys, and registered votes (commitments).
- **Real-time Logs**: Step-by-step logging of the voting protocol.

### Building the Web UI
1. Install Trunk: `cargo install trunk`
2. Navigate to the UI directory: `cd ui`
3. Build and serve: `trunk serve --features csr`
4. Open the provided URL in a browser.

## Dependencies

- `num-bigint`: For arbitrary-precision integers.
- `num-traits`: For number traits.
- `rand`: For random number generation.
- `yew`: For the web UI (CSR feature).
- `wasm-bindgen`, `web-sys`, etc.: For WebAssembly support.

## Building

```bash
cargo build
```

## Running

```bash
cargo run
```
