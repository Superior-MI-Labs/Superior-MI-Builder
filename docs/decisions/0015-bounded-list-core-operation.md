# ADR 0015 - Endpoint-driven bounded-list Core operation

## Status
Accepted during Wave 7 destructive qualification, before Builder R1 release.

## Problem
The frozen R1 proof target requires a real bounded queue in a persistent event-processing program. The Wave 4 Core vocabulary can read/write list-valued state but cannot modify a list, compare a size, branch, or otherwise enforce queue capacity. A counter or module name would not prove bounded-queue semantics.

## Alternatives considered
1. **Fake the proof with a counter or opaque module label.** Rejected. It would claim semantics the reference runtime cannot execute or verify.
2. **Add general branching, comparison, list indexing, slicing, and a queue pattern/dialect.** Rejected for R1. That is a much larger control/data vocabulary than the endpoint requires and would expand several authority/verification surfaces at once.
3. **Add one generic bounded list append operation with an explicit overflow policy.** Accepted. `ListPushBoundedDropOldest` consumes an existing `List<T>` plus one `T`, requires a nonzero capacity, and returns a list whose oldest items are discarded as needed before appending the new item.

## Decision
Add `CoreOperation::ListPushBoundedDropOldest { result, list, item, capacity }`.

- It is a pure SSA operation. Persistence still uses ordinary `StateRead` / `StateWrite` and the existing instance-local state owner.
- The input must have structural type `List<T>` and the item must have exact type `T`.
- Capacity is an explicit nonzero `u16` value encoded in the operation.
- If the prior list is already at or above capacity, the oldest values are discarded until appending the new item yields exactly the bound.
- No queue-specific System IR, registry, graph, runtime owner, or pattern identity is introduced.
- The reference runtime owns the executable semantics and deterministic trace remains expressed through the surrounding state read/write events.

## Compatibility
The canonical `CoreModule` executable vocabulary changed. The Core-module document schema therefore advances from v1 to v2. Existing schema-v1 Core documents are not silently accepted as schema-v2 artifacts.

Builder R1 is not yet released, so this compatibility break is intentionally taken before the R1 checkpoint.

## Falsification criteria
- zero capacity is rejected by Core validation;
- the item type must exactly match the list element type;
- a full three-item queue receiving a fourth item becomes `[old_2, old_3, new]`;
- repeated execution on one `ReferenceRuntime` never grows the state beyond the declared bound;
- the operation does not create a new state or effect authority;
- the clean-room R1 proof uses it through a normal module artifact, GraphDelta construction, lowering, and reference execution.
