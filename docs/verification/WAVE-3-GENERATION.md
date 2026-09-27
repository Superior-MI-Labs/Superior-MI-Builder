# Wave 3 Generation Evidence

## Implemented claims
- semantic verifier lives in `smi-compiler`, not `smi-ir` or runtime;
- exact R1 route type checking;
- capability/effect/state definition checks and capability/effect contract checks;
- effect grant completeness;
- unique-provider inference only;
- explicit SystemGraph capability binding for ambiguous providers;
- deterministic capability resolution tied to graph revision;
- deterministic dataflow, capability, and mixed dependency cycle detection;
- structured stable diagnostic codes;
- system-wire envelope/document schema decoupling.

## Generation sandbox limitation
Rust/Cargo are not available in the generation sandbox and external DNS is unavailable. Therefore the Rust fmt/clippy/test gate is intentionally pending until run on the development machine.

## Static checks performed before packaging
- repository architecture dependency check;
- shell syntax check;
- Python syntax check;
- single-active-plan check;
- source-level authority/cycle/resolver review.

Do not treat this file as a substitute for `./scripts/verify.sh` on the Rust-enabled development machine.
