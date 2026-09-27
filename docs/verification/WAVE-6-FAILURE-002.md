# Wave 6 Failure 002 - Unformatted Candidate Bytes

## Reproduction
WolfCat ran the hardened Wave 6 candidate exactly as extracted:

```text
PRE-SUBMIT STATIC: PASS
ARCHITECTURE CHECK: PASS
Toolchain: rustc 1.98.1; cargo 1.98.1
Diff in ...
```

The canonical pre-submit ladder stopped at `cargo fmt --all --check` and emitted 38 rustfmt hunks across 14 Rust files. Compile, Clippy, and behavior tests were intentionally not reached.

## Root cause
The source changes had been generated in an environment without Rust/rustfmt. Static and architecture preflight passed, but the packaged bytes had never been normalized by the pinned formatter. The repository process had correctly added `cargo fmt --check` to qualification, but the candidate packaging path still permitted unformatted Rust to leave the producing environment.

A status instruction also still told the consumer to run `cargo fmt --all` before verification. That would mutate the submitted bytes and hide this class of producer defect.

## Fix
- apply every rustfmt hunk reported by the pinned Rust 1.98.1 WolfCat gate to the exact candidate tree;
- do not make semantic Rust changes while normalizing the candidate;
- remove the instruction to run `cargo fmt` before qualification;
- require qualification against archive bytes exactly as extracted;
- clarify that non-Rust environments may emit only labeled CANDIDATE archives, while final/release archives require the exact pinned gate.

## Regression proof
The formatter output is treated as authoritative evidence for this candidate. All 38 reported transformations were applied to their exact files. The candidate then reruns static-preflight tests and architecture/hygiene checks before packaging.

The authoritative proof remains:

```bash
./scripts/verify.sh
```

The candidate must pass `cargo fmt --all --check` without mutation before Rust compilation, Clippy, tests, and rustdoc are allowed to qualify it.

## General rule
Never tell the receiving machine to format a release candidate before verification. Formatting is part of producer correctness, not an installation step.
