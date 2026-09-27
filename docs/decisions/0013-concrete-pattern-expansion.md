# ADR 0013 - Concrete Pattern Expansion Without a Construction IR

## Status
Accepted in Wave 5.

## Context
Wave 4 deliberately deferred pattern expansion until real executable examples existed. Wave 5 now needs reusable composition without allowing patterns to become another graph authority or a private runtime mechanism.

The roadmap also names possible `data`, `stream`, and `tensor` dialects, but the current pure/stateful/effectful examples are already expressible with typed System IR ports, state slots, effect grants, and existing Core operations.

## Alternatives
1. Add a generic pattern AST/registry plus a new Construction IR.
2. Persist pattern instances in System IR and teach lowering/runtime to interpret them.
3. Add separate helper functions that mutate `SystemGraph` directly.
4. Implement a small set of concrete compiler-side recipes that expand to the existing revision-bound `GraphDelta`, then generalize only after repeated evidence.

## Decision
Choose option 4.

`LinearDataPipeline`, `IndependentReplicas`, and `ExplicitEffectInstance` live in `smi-compiler`. They inspect the graph and immutable registry, validate recipe-specific invariants, and return ordinary `GraphDelta` values. Pattern identity disappears after expansion.

Generated identities are deterministic. Collision and name overflow are errors; recipes never auto-rename around the caller's structural namespace.

No new dialect is introduced in Wave 5 because no executable example currently requires one.

## Consequences
- System IR remains the only structural authority.
- `GraphDelta` remains the only structural write path.
- Runtime/compiler lowering remains unchanged by pattern identity.
- Recipe semantics can be falsified independently and then exercised through the full existing execution pipeline.
- The public construction surface stays small enough for agents to inspect within bounded context.
- Future branch, fallback, queue, stream, tensor, or capability-call patterns must justify the semantics they add instead of inheriting an empty framework.

## Falsification / Revisit Criteria
Revisit when at least two additional materially different patterns require the same metadata/lifecycle hooks and a shared abstraction demonstrably removes duplication without becoming a second authority. Add a dialect only when an executable example cannot be represented cleanly through current typed contracts and explicit modules.
