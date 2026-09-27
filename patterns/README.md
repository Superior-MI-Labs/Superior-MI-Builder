# Patterns

Wave 5 establishes concrete compiler-side construction recipes:
- `linear-data-pipeline.md`
- `independent-replicas.md`
- `explicit-effect-instance.md`

Patterns are ephemeral graph generators. They expand only to revision-bound `GraphDelta` operations and disappear before verification/lowering/runtime. There is intentionally no generic pattern registry or Construction IR in R1 Wave 5.
