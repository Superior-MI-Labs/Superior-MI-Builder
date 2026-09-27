# Current Status

**Program:** Superior MI Builder R1  
**Current wave:** Wave 7 - Destructive Qualification & R1 Release  
**Status:** IMPLEMENTED CANDIDATE; final planned R1 wave. Wave 6 is CLOSED by pinned-toolchain `VERIFY: PASS` on the exact format-corrected candidate. Wave 7 remains open until `./scripts/qualify-r1.sh` passes on the candidate bytes.

## Closed evidence
- Wave 0 CLOSED: development-machine `VERIFY: PASS`.
- Wave 1 CLOSED: development-machine `VERIFY: PASS`.
- Wave 2 CLOSED: development-machine `VERIFY: PASS`.
- Wave 3 CLOSED: development-machine `VERIFY: PASS` after Rust-2021/wire-field/test-lint corrections.
- Wave 4 CLOSED: development-machine `VERIFY: PASS`; exact Wave 5 base collector independently reran and captured a green tree.
- Wave 5 CLOSED: development-machine `VERIFY: PASS` after the test-helper ownership correction.
- Wave 6 CLOSED: pinned Rust 1.98.1 qualification reached `VERIFY: PASS` on the unmodified format-corrected candidate after the release-gate hardening and rustfmt correction.

## Wave 7 endpoint
Wave 7 adds qualification evidence, not normal product breadth. The R1 release claim is:

> A fresh agent, using only the repository and bounded external Builder protocol, can inspect exact definitions, compose a persistent event-processing system from registered building blocks, add a bounded queue and explicit fallback logging through GraphDelta-backed construction, verify/apply/safely simulate the candidate, and explicitly return ToolsmithRequired instead of fabricating an unavailable primitive.

The destructive suite must also demonstrate failed GraphDelta atomicity, deterministic replay/state behavior, effect-authority boundaries, strict transport decoding, artifact/content identity protection, cancellation/fault receipts, and stable agent handoff.

## Release rule
There is no planned Wave 8 for Builder R1. If Wave 7 exposes a real defect, fix the owning layer, add a regression test, and repeat Wave 7 qualification. Do not convert failed qualification into another feature wave.

## Qualification command
Run the exact candidate bytes on the pinned development machine:

```bash
./scripts/qualify-r1.sh
```

This command first runs the canonical pre-submit gate, then the Wave 7 destructive suites and release audit. `./scripts/verify.sh` remains the ordinary repository verification gate and must remain green.
