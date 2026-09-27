# ADR 0012 - Reference Runtime Commit, Cancellation, and Replay Semantics

## Status
Accepted in Wave 4.

## Context
A reference runtime needs state transitions, external effects, cancellation, and reproducible evidence. Treating a whole run as an implicit transaction is attractive but incorrect once an external effect may be irreversible.

## Decision
Reference execution is ordered and explicit, but not globally transactional.

- State-cell identity is `(InstanceId, state_slot)` and remains instance-local.
- State writes commit when the `StateWrite` operation executes.
- Effect calls cross an explicit `EffectHost` boundary and require a compiled effect grant.
- Cooperative cancellation is checked between instances and operations.
- Cancellation or later failure does not roll back state/effects already completed.
- Every completed state transition and effect receipt is recorded in the execution trace.
- A trace is bound both to the source `GraphRevision` and the SHA-256 of the exact canonical `CoreProgram` executed.
- `ReplayEffectHost` replays recorded effect results only when the instance, effect identity, and exact arguments match.

Transactional behavior, retries, compensating actions, or reversible effects must later be expressed as explicit components/patterns rather than hidden runtime policy.

## Consequences
Failures are observable rather than pretending the world can be rolled back. Deterministic replay can reproduce pure computation and external effect results from a known initial state while preserving exact receipts.

## Falsification / Revisit Criteria
Revisit if a concrete subsystem proves that operation-level commit prevents required safety or determinism and an explicit transaction/effect protocol can solve that without claiming arbitrary external rollback.
