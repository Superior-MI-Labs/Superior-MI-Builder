# Core IR & Reference Runtime Contract R1

## Authority boundary
`CoreModule` and `CoreProgram` are derived execution artifacts. They never become System IR authority.

- System IR says what is composed.
- `DefinitionRegistry` says which immutable definitions/manifests exist.
- `smi-compiler` verifies and lowers.
- `smi-runtime` executes a self-contained `CoreProgram`.
- Runtime state owns current mutable cell values.
- Execution traces record completed runtime transitions/effect receipts.

## Reference implementation artifact
An executable R1 module manifest must pin an artifact named `reference_core`.

The compiler must:
1. resolve the bytes through an `ArtifactSource`;
2. verify exact size and SHA-256 against `ArtifactRef`;
3. decode canonical `CoreModule` bytes;
4. prove its inputs/outputs exactly match the manifest;
5. prove state operations target declared instance-local slots and exact state types;
6. prove effect calls target declared effects and exact effect contract input/output types;
7. reject reference execution of unresolved dialect-owned `Named` types;
8. reject modules with capability requirements until an executable capability-call contract exists.

## Core module model
R1 Core IR uses:
- `CoreValueId` SSA identities;
- typed module inputs and outputs;
- one `CoreRegion` containing exactly one ordered `CoreBlock`;
- explicit operations;
- immutable values.

The pre-R1 Core operation set is deliberately small:
- typed constant;
- identity;
- checked signed 64-bit addition;
- text concatenation;
- bounded list append with explicit drop-oldest overflow semantics;
- state read/write;
- effect call.

Wave 7 admitted `ListPushBoundedDropOldest` only after the clean-room R1 proof showed that the frozen endpoint could not honestly express a bounded queue with the Wave 4 vocabulary. The operation is generic over existing structural `List<T>` values and does not create a queue subsystem or hidden state owner.

Because the executable Core vocabulary changed before R1, canonical `CoreModule` document schema advanced from 1 to 2. Schema-1 Core artifacts are not silently interpreted under the new semantics.

These operations prove the lowering/runtime contracts. They are not the final universal primitive catalog.

## Core program model
A `CoreProgram` contains instances in deterministic topological dataflow order. Each instance carries:
- the exact `ModuleKey`;
- the pinned reference implementation artifact;
- the canonical `CoreModule`;
- explicit route-derived input bindings;
- resolved instance-local state slot types;
- compiled effect grants.

A canonical `CoreProgram` revalidates that embedded `CoreModule` bytes still match the pinned implementation artifact.

Wave 4 requires every module input to be route-bound. External graph inputs are not inferred.

Capability provider resolution remains valid System IR evidence, but the Wave 4 Core vocabulary has no capability-call operation. The reference backend therefore rejects any module with capability requirements instead of pretending that provider resolution alone executes the dependency.

## Runtime values
`RuntimeValue` preserves bit-exact floating-point representation with raw IEEE-754 bits. Composite values are recursively type-checked. Dialect-owned `Named` types must lower to structural Core-compatible values before reference execution.

## State
State-cell identity is `(InstanceId, slot)`.

The host must seed state explicitly when an operation may read an uninitialized cell. There is no hidden default value.

Two instances using the same state definition own different cells.

## Effects
The runtime sends effects only through `EffectHost`.

Before invocation it checks that the effect is present in the compiled grant set. Host outputs are checked against the result types compiled from the effect contract.

The runtime does not automatically retry, suppress, or reinterpret host failures.

## Cancellation and commit
Cancellation is cooperative and checked between instances/operations.

State writes and effects commit as they happen. Later failure/cancellation does not imply rollback. The trace records what completed.

## Trace and replay
A trace begins with:
- source `GraphRevision`;
- SHA-256 of the exact canonical `CoreProgram`.

It records instance boundaries, state reads/writes, effect calls with arguments/results, cancellation, and successful completion.

`ReplayEffectHost` accepts a request only when it exactly matches the next recorded effect request, then returns the recorded results. Replay also requires the caller to restore the intended initial runtime state.

## Pattern boundary
Pattern construction remains compiler-side and expands to ordinary `GraphDelta` before verification/lowering/runtime. Runtime never interprets pattern identity. Wave 7 qualification did not change this authority boundary.
