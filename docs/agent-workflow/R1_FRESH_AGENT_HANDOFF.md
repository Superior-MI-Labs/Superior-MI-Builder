# Builder R1 Fresh-Agent Handoff

A fresh agent should be able to recover the project without chat history from this sequence:

1. Read `AGENTS.md` for invariants and release discipline.
2. Read `ARCHITECTURE.md` for authority ownership and the construction/execution pipeline.
3. Read `docs/status/CURRENT.md` for the exact release state.
4. Read the single file under `docs/plans/active/`.
5. Read `docs/plans/ROADMAP_R1.md` to keep the endpoint in sight.
6. Read the contract/ADR touched by the task before editing.

## R1 authorities
- `DefinitionRegistry`: immutable semantic/module definitions.
- `SystemGraph`: canonical structural composition.
- `GraphDelta`: only structural write path.
- `CoreProgram`: derived executable representation.
- `ReferenceRuntime`: mutable execution state and deterministic trace owner.
- `EffectHost`: explicit external authority boundary.
- AI Builder: bounded orchestration only; no hidden graph/registry/runtime authority.

## R1 endpoint
A fresh external agent must be able to discover registered modules, compose a stateful event pipeline with a real bounded queue, add explicitly authorized fallback logging, verify/apply it, safely simulate the pure/state-local portion, execute through the reference runtime, and stop with `ToolsmithRequired` when a requested capability is unavailable.

## Release gate
There is no planned Wave 8. Run:

```bash
./scripts/qualify-r1.sh
```

If it fails, collect exact evidence, repair the owning layer, add a regression test, and repeat Wave 7. Do not broaden scope merely to avoid a failed qualification.
