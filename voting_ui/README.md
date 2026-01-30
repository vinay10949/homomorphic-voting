# Voting System UI (Rust + Yew)

A WebAssembly frontend for the Homomorphic Voting System.

## Prerequisites

You need `trunk` to build and serve the application.

```bash
cargo install trunk
```

## Running

```bash
cd voting_ui
trunk serve --open
```

This will run the app at `http://127.0.0.1:8080`.

## Features
*   **Add Voters**: Dynamically add participants.
*   **Privacy**: Calculations happen locally (simulated distributed protocol).
*   **Verification**: Logs show the internal cryptographic steps (Key Gen -> Y_Capital -> Encryption -> Tally).
