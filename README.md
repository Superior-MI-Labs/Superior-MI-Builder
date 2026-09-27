<div align="center">

# Superior MI Builder

**A typed construction substrate for machine-readable systems.**

**R1 QUALIFIED** · Rust 1.98.1 · System IR → GraphDelta → verification → Core IR → deterministic runtime

</div>

Superior MI Builder lets software, agents, and future AI systems compose and modify typed system graphs without turning generated source code into the primary construction mechanism.

R1 is intentionally a substrate. It is not an operating system, a general agent framework, a model runtime, or a visual node editor. It provides the structural and execution contracts those systems can build on.

## R1 status

**Builder R1 completed all 8 planned waves (0–7) and passed destructive qualification on September 27, 2026.**

The final gate proved deterministic graph histories, stale-revision rejection, exact artifact identity, state isolation, explicit effect authority, safe simulation, runtime fault receipts, replay, and the clean-room fresh-agent endpoint. The clean-room agent correctly stops with `ToolsmithRequired` when a requested capability is unavailable instead of fabricating one.

See [`docs/releases/R1.md`](docs/releases/R1.md) for the release record and [`docs/status/CURRENT.md`](docs/status/CURRENT.md) for current repository status.

## The idea

```mermaid
flowchart LR
    I[Intent] --> B[AI Builder]
    B --> D[GraphDelta]
    D --> S[System IR]
    S --> V[Verifier / Resolver]
    V --> C[Core IR]
    C --> R[Reference Runtime]
    R --> E[Events / Evidence]
    E --> Q[Qualification]
    Q -. proposed change .-> D
```

The central rule is simple: **there is one structural authority and one structural write path.**

- `DefinitionRegistry` owns immutable semantic and module definitions.
- `SystemGraph` owns canonical structural composition.
- `GraphDelta` is the only structural mutation path.
- `CoreProgram` is derived executable representation, never structural truth.
- `ReferenceRuntime` owns execution state and deterministic traces.
- `EffectHost` is the explicit boundary for external authority.
- AI Builder can inspect, propose, verify, simulate, and apply through those same contracts. It has no privileged graph or runtime path.

## What R1 contains

| Layer | Responsibility |
| --- | --- |
| Semantic Core | Typed identities, versions, contracts, capabilities, effects, state definitions, structural value types |
| System IR | Content-pinned modules, routes, capability bindings, explicit effect grants, graph revisions |
| Verifier / Resolver | Exact type closure, contract/effect/state validation, deterministic capability resolution |
| Core IR | Derived typed SSA-style executable representation |
| Reference Runtime | Deterministic execution, instance-local state, effects, cancellation, traces and receipts |
| Construction Library | Canonical recipes that disappear into ordinary `GraphDelta` |
| AI Builder Surface | Bounded discovery, capability/toolsmith decisions, proposals, verification, safe simulation, apply |
| Qualification | Randomized histories, fault injection, replay, authority audits and clean-room proof |

## Quick verification

The project pins its release toolchain. From the repository root:

```bash
./scripts/bootstrap-check.sh
./scripts/qualify-r1.sh
```

A qualified tree ends with:

```text
R1 QUALIFICATION: PASS
Builder R1 has reached the planned Wave 7 release checkpoint.
```

Normal development verification uses:

```bash
./scripts/verify.sh
```

If a gate fails, capture exact-source evidence instead of patching from terminal snippets:

```bash
./scripts/collect-failure-evidence.sh
```

## Repository map

```text
crates/smi-ir/        canonical semantic and structural representations
crates/smi-compiler/  verifier, resolver, lowering, construction and Builder logic
crates/smi-runtime/   deterministic reference execution
crates/smi-cli/       external Builder transport and orchestration
patterns/             documented construction recipes
docs/contracts/       frozen R1 contracts
docs/decisions/       architecture decision records
docs/verification/    qualification lineage and evidence rules
skills/                bounded agent workflow instructions
```

For a fresh agent or contributor, read in this order:

1. [`AGENTS.md`](AGENTS.md)
2. [`ARCHITECTURE.md`](ARCHITECTURE.md)
3. [`docs/status/CURRENT.md`](docs/status/CURRENT.md)
4. [`docs/releases/R1.md`](docs/releases/R1.md)
5. The contract/ADR for the layer you intend to change

## Design rules

Builder R1 deliberately prefers a small number of hard invariants over broad convenience APIs:

- one owner per responsibility;
- one structural write path;
- immutable/content-addressed definitions and artifacts;
- explicit effects and state ownership;
- no implicit provider guessing when multiple providers exist;
- no implicit type coercion in R1;
- deterministic canonical serialization and revisions;
- failed changes are atomic;
- missing capability becomes `ToolsmithRequired`, not fabricated source;
- complexity must be earned by executable evidence.

## What comes next

Builder R1 is now a stable substrate. The next program should **use it rather than expand it reflexively**.

A strong first target is a model execution/integration layer where multiple stacks can provide the same typed capability: llama.cpp, Transformers/PyTorch, ONNX Runtime, AIR, speech recognition, TTS, and later specialized CUDA backends. Builder would continue to own structure while environment discovery and deployment planning choose which provider module should be instantiated for a particular machine.

The working architecture is in [`docs/next/MODEL_EXECUTION_FABRIC_R0.md`](docs/next/MODEL_EXECUTION_FABRIC_R0.md).

## License

Apache-2.0. See [`LICENSE`](LICENSE).
