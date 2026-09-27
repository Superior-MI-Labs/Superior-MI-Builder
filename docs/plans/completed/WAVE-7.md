# Wave 7 - Destructive Qualification & R1 Release

## Objective
Attack the frozen Builder R1 architecture rather than adding normal features. Prove deterministic behavior under malformed inputs, randomized GraphDelta histories, runtime/effect faults, replay, cancellation, transport corruption, and the clean-room R1 scenario. A failed qualification test repairs its owning layer and reruns this wave; it does not create a Wave 8.

## Qualification tracks
1. **Graph/history falsification** - deterministic seeded mutation histories, stale revisions, failed-transaction atomicity, canonical replay, and registry-order independence.
2. **Transport/corruption falsification** - malformed/unknown JSON, schema drift, artifact tampering, duplicate definitions, and exact identity rejection.
3. **Runtime fault injection** - cancellation, host failure, effect replay, state isolation, type errors, and partial-transition receipts.
4. **Authority audit** - no second graph/registry/runtime authority, no AI real-effect path, no hidden mutation path, no Clippy suppressions or patch debris.
5. **Scale baseline** - deterministic bounded stress scenarios plus a release-mode timing report. Timing is evidence, not a hardware-independent correctness threshold.
6. **Clean-room R1 proof** - use only the public AI Builder transport to discover exact modules/capabilities, compose and apply a persistent event-processing graph, add bounded queue and fallback logging through GraphDelta-backed recipes, verify/simulate what is safe, and return ToolsmithRequired for an unavailable primitive.
7. **Fresh-agent handoff** - repository-only instructions must be sufficient to identify authority, status, proof target, release gate, and next action without chat history.

## Acceptance gate
- `./scripts/qualify-r1.sh` passes on the pinned Rust toolchain.
- `./scripts/verify.sh` still passes unchanged.
- destructive tests are deterministic across repeated runs.
- clean-room proof uses the external structured Builder surface and no test-only mutation authority.
- effectful AI simulation remains rejected; real effects are exercised only through the explicit runtime host boundary.
- exact source/archive provenance and qualification evidence are captured.
- R1 proof target is either demonstrated or the release is blocked with a precise owning-layer defect.

## Non-scope
- new construction recipes unless qualification proves the R1 endpoint cannot be expressed without one;
- learned/fuzzy resolver policy;
- GUI/node editor;
- network/RPC service;
- AIR rewrite;
- autonomous source/toolsmith generation;
- Wave 8 feature work.
