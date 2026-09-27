# Superior MI Builder

Superior MI Builder is the typed construction substrate for composing, verifying, lowering, and executing machine-readable system graphs.

The repository is intentionally small at R1. It is not an operating system, agent framework, model runtime, or visual node editor. It defines the substrate those systems can later use.

Start with `AGENTS.md`, then `ARCHITECTURE.md`, then `docs/status/CURRENT.md`.

## Current architecture checkpoint
Wave 1 established typed semantic identities, contracts, capabilities, effects, state definitions, structural value types, and canonical semantic documents.

Wave 2 added content-addressed module manifests, one immutable Definition Registry, canonical SystemGraph composition, exact manifest pinning, graph revisions, and transactional GraphDelta.

Wave 3 added deterministic semantic verification/provider resolution.

Wave 4 established the first executable projection:
- immutable content-pinned `reference_core` module artifacts;
- typed Core SSA values and canonical `CoreProgram`;
- deterministic System IR -> Core lowering;
- reference execution with instance-local state;
- explicit effect-host authority;
- cancellation and state/effect receipts;
- exact compiled-program trace identity and effect replay.

See `docs/contracts/SEMANTIC_CORE_R1.md`, `docs/contracts/SYSTEM_IR_R1.md`, `docs/contracts/VERIFIER_RESOLVER_R1.md`, and `docs/contracts/CORE_IR_RUNTIME_R1.md`.

Wave 5 adds the first construction library without creating a Construction IR:
- `LinearDataPipeline` expands deterministic typed chains;
- `IndependentReplicas` expands reusable closed module copies while preserving instance-local state;
- `ExplicitEffectInstance` expands one instance plus caller-named effect grants;
- all recipes produce ordinary `GraphDelta` and use the unchanged verifier/lowering/runtime pipeline.

See `docs/contracts/CONSTRUCTION_LIBRARY_R1.md` and `patterns/` for the frozen Wave 5 boundary.

Wave 6 adds the bounded AI Builder surface without creating a new authority:
- deterministic bounded catalog discovery over the existing `DefinitionRegistry`;
- explicit capability availability / `ToolsmithRequired`;
- construction requests that still yield only ordinary `GraphDelta`;
- verified apply and side-effect-free reference simulation through `smi-cli`;
- strict versioned JSON transport for external agents.

See `docs/contracts/AI_BUILDER_SURFACE_R1.md`.

Wave 7 is the final planned Builder R1 wave. It performs destructive qualification rather than normal feature expansion:
- seeded GraphDelta histories and canonical replay/atomicity checks;
- transport/artifact corruption and authority-boundary audits;
- runtime fault/replay/state/effect qualification;
- a clean-room fresh-agent R1 proof;
- release-mode scale/timing evidence.

The clean-room proof exposed one genuine Core expressiveness gap: a bounded queue could not be implemented honestly with the Wave 4 operations. R1 therefore adds one typed `ListPushBoundedDropOldest` Core operation and advances the Core-module document schema to v2. No new System IR authority or queue subsystem is introduced.

The final R1 qualification command is:

```bash
./scripts/qualify-r1.sh
```

There is no planned Wave 8 for Builder R1. Failed qualification repairs the owning layer and repeats Wave 7.


## Verification

The canonical release gate is:

```bash
./scripts/bootstrap-check.sh
./scripts/pre-submit.sh
```

`./scripts/verify.sh` runs the same pre-submit gate and prints `VERIFY: PASS` only after it succeeds. The repository pins the exact Rust release used for qualification; floating `stable` is not a release contract.

If verification fails on the development machine, run `./scripts/collect-failure-evidence.sh`; it writes an exact-source diagnostic ZIP to `~/Downloads`.
