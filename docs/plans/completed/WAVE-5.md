# Wave 5 - Construction Library

## Objective
Prove reusable construction recipes can generate canonical System IR changes without creating a second graph authority, hidden runtime behavior, or speculative dialect vocabulary.

## Architecture decisions
- Concrete patterns live in `smi-compiler` because pattern expansion is derived construction/compiler work; `smi-ir` remains unaware of pattern identity.
- Every expansion returns an ordinary revision-bound `GraphDelta`. Applying that delta is still the only structural write path.
- R1 Wave 5 does not add a generic pattern trait/registry. Three materially different concrete recipes are enough to establish the seam before generalizing.
- `LinearDataPipeline` infers only the sole ports required by its explicit unary-chain contract and rejects ambiguity, type mismatch, capability requirements, and effects.
- `IndependentReplicas` creates deterministic closed replicas and never aliases their runtime state cells.
- `ExplicitEffectInstance` requires the caller to name a complete effect-grant set; declaration never silently becomes authority.
- No `data.*`, `stream.*`, or `tensor.*` dialect is added because current executable examples do not require new semantics. Complexity remains evidence-gated.
- Generated instance/route identities are deterministic and collisions are explicit failures rather than automatic renaming.

## Implementation packages
1. Construction recipes and precise `ConstructionError` diagnostics in `smi-compiler`.
2. Determinism/stale-revision/collision/type/authority negative corpus.
3. End-to-end pure, stateful-replica, and effectful construction -> GraphDelta -> verify/lower -> runtime examples.
4. Construction contract, pattern documentation, ADR, agent rules, and evidence tooling.
5. Patch-debris architecture guard and exact-source Wave evidence.

## Acceptance gate
1. Same recipe + same graph revision produces byte-identical canonical `GraphDelta` regardless of registry insertion order.
2. Expanded deltas remain bound to the exact base `GraphRevision` and stale application fails.
3. Generated identity collision/overflow fails explicitly; no auto-renaming occurs.
4. Linear pipeline rejects ambiguous port arity, exact-type mismatch, capability requirements, and effects before graph mutation.
5. Replica construction rejects zero count and modules that are not independent under the R1 recipe contract.
6. Two constructed stateful replicas compile/execute with distinct instance-local cells across repeated runs.
7. Effect construction canonicalizes set order but requires an explicit complete grant set; effect execution/replay remains unchanged.
8. Pattern identity is absent from `SystemGraph`, `CoreProgram`, and runtime APIs.
9. No new dialect or primitive is added without a failing executable example that requires it.
10. Architecture checker rejects `.rej`/`.orig` patch debris.
11. `./scripts/verify.sh` passes on the Rust-enabled development machine.

## Non-scope
- Generic pattern registry/DSL
- Pattern persistence in System IR
- Branch/fallback control flow
- Queue/stream scheduling semantics
- Tensor runtime vocabulary
- Capability invocation semantics
- Resource placement/optimization
- AI-facing compose/query protocol (Wave 6)

## Handoff after PASS
Wave 6 should expose registry inspection, pattern/module discovery, compose, verify, simulate, and GraphDelta proposal surfaces to AI agents. It must use the Wave 5 construction recipes and existing System IR write path rather than letting agents edit source or invent unavailable primitives.
