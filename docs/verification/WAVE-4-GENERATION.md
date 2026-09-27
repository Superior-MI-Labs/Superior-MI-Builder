# Wave 4 Generation Evidence

## Implemented claims
- canonical reusable `CoreModule` artifacts live in `smi-ir` as a shared compiler/runtime contract;
- canonical `CoreProgram` is derived from one exact `GraphRevision` and is never structural authority;
- reference lowering verifies immutable `reference_core` artifact size/SHA-256 before decoding;
- manifest/Core data interfaces, state slots, effects, and structural value types are cross-checked during lowering;
- modules with capability requirements are rejected until executable capability-call semantics exist;
- every Wave 4 Core input is route-bound and execution order is deterministic topological dataflow order;
- runtime state cells are instance-local and require explicit initialization before reads;
- effects cross only `EffectHost` and are checked against compiled grants/results;
- cancellation is cooperative and never falsely promises rollback of completed state/effects;
- traces bind source `GraphRevision` plus exact canonical `CoreProgram` SHA-256;
- successful effect receipts can be replayed through exact request matching;
- pure, stateful, effectful/replay, and negative lowering cases are represented in tests.

## Architecture corrections made during implementation
- no empty pattern-expansion subsystem was introduced; Wave 5 must justify the first real expansion semantics;
- Core IR source was split into `value`, `module`, and `program` units to reduce agent context load;
- resolved capabilities are not silently treated as invoked: the Wave 4 reference backend rejects capability-requiring modules.

## Generation sandbox limitation
Rust/Cargo are not available in the generation sandbox. Therefore the Rust fmt/clippy/test gate is intentionally pending until run on the development machine.

## Static checks performed before packaging
- repository architecture dependency check: PASS;
- shell syntax check: PASS;
- Python syntax check: PASS;
- single-active-plan check: PASS;
- stale `.rej`/`.orig`/`.bak` scan: PASS;
- Rust-2024 let-chain scan: PASS;
- known stale Wave 3 symbol scan: PASS;
- Rustdoc CamelCase/backtick audit: PASS;
- source-level authority/lowering/runtime review: PASS.

Do not treat this file as a substitute for `./scripts/verify.sh` on the Rust-enabled development machine.
