# Superior MI Builder Architecture R1

## Purpose
Superior MI Builder is a machine-readable construction substrate for programs, model graphs, workflows, services, and future system components. AI should normally compose and change typed structures rather than manufacture source code for capabilities that already exist.

R1 is a substrate, not the Superior MI organism itself.

## Authority model
- **System IR**: canonical structural definition of what should exist.
- **Definition Registry**: canonical immutable catalog of contracts, capabilities, effects, state definitions, and module manifests.
- **State Owner**: canonical writer for each mutable responsibility.
- **Event/Evidence layer**: canonical record of what occurred and how it was observed.
- **Execution Plan**: derived deployment decision for a particular System IR revision and environment.
- **Core IR**: derived compiler representation. Never edited as source-of-truth state.

No cache, GUI, generated file, execution plan, code projection, or runtime snapshot may silently become an authority for structure.

## Construction flow

```text
Intent
  -> Capability Resolver
  -> GraphDelta
  -> System IR
  -> Verifier
  -> Resolver
  -> Deployment Plan
  -> Dialect Lowering
  -> Core IR
  -> Target Specialization
  -> Execution Artifact
  -> Runtime
  -> Events / Evidence
  -> Qualification
  -> proposed GraphDelta
```

## Frozen terminology
- **Primitive**: small operation with semantics owned by a dialect/lowering boundary.
- **Type**: machine-readable value compatibility and structure.
- **Contract**: behavioral/structural interface an implementation must satisfy.
- **Capability**: required function independent of provider.
- **Module**: encapsulated implementation with typed interfaces, immutable artifact dependencies, capability provisions/requirements, declared effects, and owned instance-local state slots.
- **Pattern**: parameterized graph-construction recipe; normally disappears during expansion/lowering.
- **Dialect**: domain-specific vocabulary layered above Core IR.
- **System IR**: canonical structural system definition.
- **GraphDelta**: version-bound proposed change to System IR.
- **Core IR**: derived low-level compiler representation.
- **Artifact**: immutable content-addressed implementation/data/checkpoint/package.
- **Execution Plan**: concrete derived implementation/placement/runtime strategy.
- **Effect**: explicit interaction outside pure computation or owned state.
- **State Owner**: sole authoritative writer for a mutable responsibility.

## Wave 1 semantic core
The universal semantic vocabulary is intentionally smaller than System IR:
- canonical qualified identifiers;
- independent semantic versions and typed versioned references;
- compact structural value types plus a versioned `TypeRef` extension point for dialect-owned types;
- typed contracts;
- provider-independent capabilities;
- explicit effects;
- state responsibilities and exclusive ownership claims.

Domain-specific concepts such as tensors, audio, models, filesystems, devices, or training records must not enter the universal type vocabulary merely because a current consumer needs them. They belong in dialect/module layers unless repeated evidence proves otherwise.

Semantic objects have a deterministic versioned canonical JSON representation over an ordered schema. That representation is transport/persistence, not a registry and not another source of truth.


## Wave 2 structural composition
Wave 2 freezes a clean separation between definition availability and system composition:
- `DefinitionRegistry` owns immutable definition lookup; it never owns graph composition or runtime state.
- `SystemGraph` owns composition and pins exact `ModuleKey` values.
- `ModuleKey` contains semantic module identity/version plus the SHA-256 of canonical manifest bytes.
- `ArtifactRef` uses content identity; storage paths/URLs are projections and resolution metadata.
- module manifests support multiple named artifacts, typed data ports, provided capabilities, named capability-requirement slots, declared effects, and named instance-local state slots.
- effect declaration in a manifest does not grant authority; effect grants live explicitly in SystemGraph.
- `GraphRevision` is derived from canonical graph bytes.
- `GraphDelta` is version-bound and transactional; the base graph never mutates on failure.

R1 allows output fan-out but only one direct producer per input endpoint. Fan-in is represented by an explicit merge/aggregation component rather than hidden route semantics.

Resource and lifecycle semantics are deliberately not generic metadata fields. They will be admitted only when a concrete resolver/environment design justifies a typed contract.


## Wave 3 semantic verification and resolution
Wave 3 keeps provider choice out of hidden resolver policy:
- capability requirements are identified by the consumer's named requirement slot;
- if exactly one active instance provides the exact required `CapabilityRef`, the resolver may infer it;
- if multiple providers exist, `SystemGraph` must contain an explicit `CapabilityBinding { consumer, slot, provider }`;
- capability bindings are structural composition and mutate only through `GraphDelta`;
- R1 route compatibility is exact `ValueType` equality; coercion/subtyping must later be explicit;
- every active capability/effect/state reference must resolve through the one `DefinitionRegistry`;
- every declared R1 effect must be explicitly granted;
- raw dataflow, capability-dependency, and mixed dependency cycles are rejected until iteration/recursion semantics are explicit.

`CapabilityResolution` is derived from one exact `GraphRevision`. It is neither System IR nor an execution plan.

The system-wire envelope version is independent from each document kind's schema version. A graph-schema change must not perturb canonical module-manifest bytes or `ModuleKey` content identity.

## Wave 4 lowering and reference execution
Wave 4 freezes the first executable projection while preserving System IR authority:
- `CoreModule` is a canonical immutable reference implementation artifact pinned by a manifest artifact named `reference_core`;
- `smi-compiler` loads artifact bytes through `ArtifactSource`, verifies exact SHA-256/size, validates the Core/module/state/effect contracts, and produces `CoreProgram`;
- `CoreProgram` is tied to one exact `GraphRevision`, embeds pinned implementation IR, explicit route-derived input bindings, resolved state slot types, and compiled effect grants;
- `smi-runtime` executes `CoreProgram` only. It does not read `DefinitionRegistry`, choose providers, or reinterpret System IR;
- Wave 4 does not invent capability-call semantics: any module with capability requirements is rejected by the reference lowering path even when Wave 3 resolved a provider;
- runtime state-cell identity is `(InstanceId, state_slot)` and requires explicit initialization before a read;
- effects cross only the explicit `EffectHost` boundary and are checked again against compiled grants/results;
- cancellation is cooperative between operations; completed state/effects are not globally rolled back;
- execution traces include source graph revision and exact CoreProgram SHA-256, plus state/effect receipts;
- recorded effect results can be replayed only against exact matching requests.

The Core contract is a typed SSA-like module with one region containing exactly one linear block. Wave 4 began with constant, identity, checked i64 addition, text concatenation, state read/write, and effect call. Wave 7 destructive qualification proved the R1 bounded-queue endpoint could not be represented honestly with that set, so one generic `ListPushBoundedDropOldest` operation was admitted over existing structural `List<T>` values. The Core-module document schema advances to v2 for this semantic expansion. This remains an evidence-gated primitive set, not a universal standard library.

Core IR source is split into `value`, `module`, and `program` units so future agents can inspect the relevant contract without loading the entire execution model.

Pattern expansion remains intentionally absent in Wave 4. Building a generic pattern engine before the first real pattern would create speculative architecture. Wave 5 must prove the expansion seam with concrete construction examples.


## Wave 5 construction library
Wave 5 proves pattern expansion without introducing another structural language:
- concrete construction recipes live in `smi-compiler`;
- every recipe expands only to a revision-bound `GraphDelta`;
- pattern identity disappears before verification, lowering, and runtime;
- generated instance/route identities are deterministic and collisions fail explicitly;
- `LinearDataPipeline` handles closed exact-typed unary chains and rejects hidden capability/effect policy;
- `IndependentReplicas` proves reusable stateful modules remain instance-local;
- `ExplicitEffectInstance` requires caller-specified complete grants and never turns declaration into authority implicitly.

No `data.*`, `stream.*`, or `tensor.*` dialect is added in Wave 5 because the executable construction examples are already expressible through current typed ports, state slots, effects, and Core operations. Dialects remain evidence-gated.


## Wave 7 destructive qualification and R1 release
Wave 7 attacks the completed substrate instead of broadening it:
- seeded randomized `GraphDelta` histories must be atomic, canonical, stale-safe, and registry-order independent;
- strict transport/artifact identity checks remain hostile to malformed or ambiguous inputs;
- runtime cancellation, replay, state persistence, effect-host failures, and partial-transition receipts are qualification evidence;
- AI simulation continues to reject real external effects;
- the clean-room proof must use the bounded external Builder surface and return `ToolsmithRequired` for unavailable capability instead of fabricating source;
- performance measurements are recorded as baselines, not hardware-independent correctness thresholds;
- no Wave 8 is planned for Builder R1. A qualification failure repairs the owning layer and repeats Wave 7.

Wave 7 may add a primitive only when the frozen R1 proof target demonstrates a real expressiveness gap. The bounded-list operation is the first such case and remains inside derived Core IR; System IR, GraphDelta, registry, state, and effect authorities are unchanged.

## Initial dialects
R1 may introduce only when required by a wave:
- `core.*`
- `data.*`
- `stream.*`
- `state.*`
- `system.*`
- `tensor.*`

Audio, vision, network, storage, device, model, UI, and training dialects are deferred until concrete consumers justify them.

## Composition rule
Construction preference is:

```text
REUSE existing module
  -> INSTANTIATE existing pattern
  -> COMPOSE existing primitives
  -> LOWER to a more expressive dialect
  -> TOOLSMITH new primitive only if necessary
```

## Verification contract
Before execution, a graph must pass deterministic checks for at least:
- type compatibility
- contract compatibility
- capability satisfaction
- state definition/slot validity and single-writer ownership of actual runtime state cells
- effect authorization
- version compatibility
- illegal structural cycles
- missing providers

The verifier reduces bug classes; it does not prove semantic correctness. Tests and evidence remain required.

## Evolution rule
Authoritative systems never continuously mutate in place. Changes follow:

```text
ACTIVE -> CANDIDATE -> SHADOW -> QUALIFIED -> PROMOTED
```

This rule applies to graph revisions, modules, learned specialists, schedulers, policies, and future hardware authorities.

## Performance rule
High-level modularity must disappear where performance requires specialization. Hot paths execute compiled plans, not reflective graph traversal.

## Non-goals for R1
No node-editor GUI, AIR rewrite, Chatterbox importer, self-training, specialist foundry, autonomous driver replacement, OS replacement, learned resolver, or unbounded self-modification.
