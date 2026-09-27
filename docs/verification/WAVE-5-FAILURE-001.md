# Wave 5 Failure 001 - Test Ownership Mismatch

## Evidence

WolfCat development-machine verification reached `cargo clippy --workspace --all-targets -- -D warnings` and failed with `clippy::needless_pass_by_value` in `crates/smi-cli/tests/wave5_construction.rs`.

The failing helper accepted `GraphDelta` by value even though `GraphDelta::apply` takes `&self`. The helper added no semantic behavior and falsely suggested that applying a delta consumes it.

## Root cause

The Wave 5 end-to-end test introduced an unnecessary wrapper around the canonical `GraphDelta::apply` API. Its ownership signature diverged from the real API contract.

## Correction

- Delete the `apply_expansion` wrapper.
- Delete the now-unused explicit `GraphDelta` import.
- Have each end-to-end construction test retain the expansion in a local variable and invoke `GraphDelta::apply` directly.

No production API or ownership semantics are changed.

## Regression gates

Run in this order on the Rust-enabled development machine:

```bash
cargo fmt --all
cargo clippy -p smi-cli --test wave5_construction -- -D warnings
cargo test -p smi-cli --test wave5_construction
./scripts/verify.sh
```

The focused Clippy command reproduces the original failure surface. The focused test target proves the direct API usage still executes pure, stateful, and effectful constructed systems. The full verification gate then protects all workspace behavior.
