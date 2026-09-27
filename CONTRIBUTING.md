# Contributing

Superior MI Builder is intentionally conservative. Changes should preserve the R1 authority model rather than adding convenience paths around it.

## Before changing code

Read:

1. `AGENTS.md`
2. `ARCHITECTURE.md`
3. `docs/status/CURRENT.md`
4. the relevant contract and ADR

## Change discipline

A change should identify:

- the owner of the responsibility being changed;
- the invariant or executable requirement motivating it;
- why an existing abstraction cannot express the requirement cleanly;
- characterization/regression tests;
- adversarial/edge cases;
- whether any canonical serialization/schema changes;
- whether authority, state ownership, effects or determinism are affected.

Do not add a second registry, graph representation, structural mutation path, runtime authority or implicit provider policy to avoid changing the owning layer.

## Verification

Run:

```bash
./scripts/bootstrap-check.sh
./scripts/verify.sh
```

For changes that affect the R1 release contract, rerun:

```bash
./scripts/qualify-r1.sh
```

If a gate fails, capture exact evidence:

```bash
./scripts/collect-failure-evidence.sh
```
