# Wave 4 - Lowering & Reference Runtime

## Objective
Turn diagnostic-free System IR into a self-contained derived Core execution artifact and execute it deterministically without creating a second structural authority.

## Architecture decisions
- Core IR is a shared data contract in `smi-ir`; lowering lives only in `smi-compiler`; execution lives only in `smi-runtime`.
- The R1 reference target executes immutable module artifacts named `reference_core`. Artifact bytes must match the manifest-pinned SHA-256 and size exactly.
- A `CoreModule` is reusable implementation IR. A `CoreProgram` is graph-revision-bound derived execution IR with route-derived input bindings, instance-local state contracts, and compiled effect grants.
- The runtime never reads `DefinitionRegistry`, never re-verifies System IR, and never re-resolves capability providers.
- Wave 4 uses one linear Core block. We do not create an empty pattern/branch/loop framework before a real Wave 5 use case defines those semantics.
- Reference execution supports structural values only. Dialect-owned `Named` types must be lowered before execution.
- Every R1 reference input is route-bound; external program input boundaries remain deferred.
- Provider resolution is not mistaken for invocation: modules with capability requirements are rejected until Core capability-call semantics exist.
- State writes/effects commit when executed; cancellation/failure does not falsely roll back irreversible external reality.
- Trace identity includes the exact CoreProgram SHA-256 in addition to source GraphRevision.

## Implementation packages
1. Core IR value/module/program contracts and canonical serialization.
2. Immutable artifact source plus verified System IR -> CoreProgram lowering.
3. Deterministic reference interpreter with state/effect boundaries.
4. Trace/replay and cooperative cancellation.
5. Pure, stateful, effectful, and negative lowering tests.
6. Repository doctrine/handoff update.

## Acceptance gate
1. Pure routed modules lower and execute deterministically.
2. Reusing one stateful module manifest for two instances proves separate instance-local cells.
3. Stateful execution persists across runs with explicit initialization and no hidden defaults.
4. Effectful execution requires explicit grant and crosses only `EffectHost`.
5. Recorded effect receipts replay to an identical trace when program and initial state are the same.
6. Pre-cancelled execution stops without new state/effects; cancellation is checked between operations.
7. Missing `reference_core`, unbound inputs, artifact mismatch, interface mismatch, bad state/effect usage, unsupported named types, and unsupported capability requirements fail explicitly.
8. Canonical CoreProgram validation checks embedded implementation bytes against pinned artifact identity.
9. Compiler/runtime dependency restrictions remain unchanged.
10. `./scripts/verify.sh` passes on the Rust-enabled development machine.

## Non-scope
- Pattern catalog or generic pattern engine
- Branch/loop/feedback Core control flow
- Capability invocation semantics
- External graph inputs/outputs
- Resource placement/optimization
- AIR/CUDA lowering
- Persistent artifact storage implementation
- Transaction/retry/compensation policy
- Named/dialect runtime values

## Handoff after PASS
Wave 5 should introduce the first justified construction dialect/pattern against the lowering seam proven here. It must reuse Core IR and the reference runtime rather than adding a second execution path.
