# Verification Strategy

## Canonical release gate
`./scripts/pre-submit.sh` is the one release-qualification path. `./scripts/verify.sh` invokes it and reports `VERIFY: PASS` only when the entire gate succeeds.

The gate order is intentional:
1. preflight checker regression tests;
2. static source/repository preflight;
3. architecture dependency/authority checks;
4. exact pinned Rust toolchain check;
5. Cargo metadata and rustfmt;
6. all-target type checking;
7. all-target Clippy with warnings denied;
8. all-target workspace tests;
9. rustdoc with warnings denied;
10. Git whitespace checks when available.

See `docs/agent-workflow/RELEASE_QUALIFICATION.md`.

## Every wave
- exact verified base provenance;
- format;
- all-target compile/type check;
- Clippy with warnings denied;
- unit/integration tests;
- architecture dependency check;
- documentation/current-state reconciliation;
- exact artifact qualification state: DRAFT, CANDIDATE, or QUALIFIED.

## Wave 7 R1 qualification
`./scripts/qualify-r1.sh` is the final Builder R1 gate. It first runs the unchanged canonical pre-submit gate and then adds:
- authority audit;
- repeated seeded GraphDelta-history tests;
- repeated clean-room R1 endpoint proof;
- release-mode scale/timing evidence.

Wave 7 destructive coverage includes malformed/strict transport behavior, artifact-content identity, stale/atomic GraphDelta histories, registry-order determinism, cancellation/replay, effect-host failure receipts, bounded persistent state, safe AI effect rejection, and ToolsmithRequired non-fabrication behavior.

Timing is recorded as evidence but is not a portable correctness threshold across hardware.

A test passing is evidence for a bounded claim, never proof of general correctness. Static preflight is an early filter, never a substitute for the pinned Rust/Clippy/test gate.
