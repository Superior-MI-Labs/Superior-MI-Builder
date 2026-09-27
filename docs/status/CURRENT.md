# Current Status

**Program:** Superior MI Builder R1  
**Release state:** QUALIFIED / FROZEN CHECKPOINT  
**Qualification date:** September 27, 2026  
**Pinned Rust toolchain:** 1.98.1

## R1 result

All eight planned waves (0 through 7) are complete. `./scripts/qualify-r1.sh` passed on the qualified Wave 7 candidate bytes.

The final release proof established:
- canonical and atomic randomized `GraphDelta` histories;
- stale-revision rejection;
- exact definition/artifact identity;
- deterministic verification and reference execution;
- instance-local persistent state;
- explicit effect-host authority and fault receipts;
- safe Builder simulation that does not silently invoke real effects;
- strict external agent transport;
- clean-room construction of the R1 endpoint;
- `ToolsmithRequired` rather than fabricated missing capability.

## Freeze rule

The annotated Git tag `builder-r1` is the qualified source checkpoint. Changes after that tag are presentation/documentation or future development and must not rewrite the meaning of the R1 qualification evidence.

There is no Wave 8 in the Builder R1 program. A future program should consume Builder R1 as a substrate. If an R1 defect is discovered, fix the owning layer with a regression test and requalify from the tagged baseline.

## Next program

The current architectural exploration is a model execution/integration layer that can bind typed capabilities to different model/runtime stacks while preserving Builder's authority model. See `docs/next/MODEL_EXECUTION_FABRIC_R0.md`.
