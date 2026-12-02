# HREM Benchmark Harness

This repository contains the self-contained benchmark harness for the Hyperdimensional Edge Runtime (HREM). 

It is designed to independently verify the physical limits, detection rates, and adaptive thresholding mechanics of the HREM protocol under simulated real-world channel conditions (additive Gaussian noise, packet dropout, and superposition cross-talk).

**Note:** This harness simulates the physics of the protocol. It does *not* contain the proprietary semantic-to-vector mapping library or the production binary.

## Prerequisites
- Rust toolchain (`cargo`)

## Running the Proofs

### 1. Semantic Proof (Extreme Noise)
Verifies 100% exact reconciliation with 0 false diffs under extreme noise ($\sigma=12$).
```bash
cargo run --release --bin hrem_semantic_proof
```

### 2. Dropout Tolerance Proof (Network Degradation)
Verifies graceful degradation and 100% detection under up to 50% random packet loss, without TCP-style retransmissions.
```bash
cargo run --release --bin hrem_dropout_proof
```

### 3. Adaptive Settlement Proof (Superposition Cross-Talk)
Verifies that the "God Flame" adaptive threshold successfully measures the empirical noise floor and achieves near-perfect detection even when multiple states are superimposed, where fixed theoretical thresholds fail.
```bash
cargo run --release --bin hrem_adaptive_settlement
```

## What This Verifies
- The mathematical framework of coherent superposition in $\mathbb{C}^{512}$ space.
- The efficacy of empirical noise-floor measurement (adaptive thresholding).
- The reproducible performance claims (100% detection, 0 false positives under stated conditions).

## Next Steps
For evaluators wishing to test the proprietary encoder/decoder against real-world telemetry traces, please reach out to request an NDA-gated evaluation binary.