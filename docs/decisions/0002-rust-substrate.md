# ADR 0002: Rust for the Builder Substrate

## Context
The substrate needs strong types, exhaustive handling, safe ownership, deterministic tooling, fuzz/property testing support, and stable boundaries to C/C++ consumers such as AIR.

## Alternatives
1. C++: strongest direct affinity with AIR, weaker default safety for agent-produced control/compiler code.
2. Python: fastest experiments, unsuitable as the authoritative low-level substrate.
3. Rust: strong type/ownership discipline with clean native boundaries.

## Decision
Implement the authoritative Builder substrate in Rust. Do not rewrite AIR; integrate across stable contracts later.

## Consequences
Agents must keep dependency count low and avoid Rust abstraction sprawl. Foreign implementations remain allowed behind contracts.

## Falsification / Revisit Criteria
Revisit if Rust creates a measured interoperability, performance, tooling, or deployment blocker that cannot be isolated behind a boundary.
