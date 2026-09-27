# ADR 0008 - Instance-Local State Slots

## Context
Wave 1 introduced versioned state definitions and exclusive ownership claims. Directly attaching an unqualified state claim to a module manifest would make every instance of that module appear to own the same global state identity. That would incorrectly prevent ordinary reusable stateful components such as two queues, two caches, or two model sessions.

## Alternatives
1. Treat every `StateRef` as globally unique mutable state.
2. Add a universal global-vs-instance scope enum immediately.
3. Treat state definitions as value/state contracts and place ownership claims in named module state slots whose runtime identity is scoped by module instance.

## Decision
Choose 3.

A module manifest owns named `StateSlot` entries. Each slot contains a Wave 1 `StateOwnershipDescriptor`. Runtime state identity is conceptually `(InstanceId, StateSlot name)` backed by the referenced versioned state definition.

Wave 2 does not introduce shared/global state aliasing. A future shared-state mechanism must be explicit and justified by a real consumer. Cross-module access should normally occur through capabilities rather than shared mutable memory.

## Consequences
- Multiple instances of one stateful module remain valid and independent.
- State schema identity is not confused with runtime storage identity.
- The single-writer rule remains enforceable for each actual runtime state cell.
- Shared state cannot emerge accidentally from matching `StateRef` values.

## Falsification / Revisit Criteria
Revisit when a concrete consumer requires deliberate shared mutable state that cannot be cleanly represented as one owning module accessed through capabilities.
