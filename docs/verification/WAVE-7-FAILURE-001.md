# Wave 7 Qualification Failure 001

## Gate
Pinned Rust 1.98.1 development-machine execution of:

```bash
./scripts/qualify-r1.sh
```

## Result
The candidate passed:
- bootstrap toolchain checks;
- pre-submit checker regression tests;
- static pre-submit;
- architecture check.

Qualification then stopped at `cargo fmt --all --check` before compilation, Clippy, tests, rustdoc, or Wave 7 destructive execution.

## Root cause
Five Wave 7 Rust formatting regions were not normalized to the pinned `rustfmt` output before packaging. This was a release-artifact formatting defect, not an architecture, semantic, or runtime failure.

Affected files:
- `crates/smi-cli/tests/wave7_r1_proof.rs`
- `crates/smi-ir/src/core_ir/module.rs`
- `crates/smi-ir/tests/wave7_graph_histories.rs`
- `crates/smi-runtime/src/runtime.rs`

## Correction
The exact formatter deltas emitted by the pinned development machine were applied to the exact candidate bytes. No executable semantics were intentionally changed.

The corrected artifact remains **CANDIDATE** until the full pinned-toolchain `./scripts/qualify-r1.sh` gate passes without modifying the extracted source first.

## Regression rule
Future release candidates must preserve the existing rule:
- do not run `cargo fmt` as an installation step;
- package source must already satisfy `cargo fmt --all --check`;
- formatter failure is a candidate failure and must be recorded rather than silently repaired on the qualification machine.
