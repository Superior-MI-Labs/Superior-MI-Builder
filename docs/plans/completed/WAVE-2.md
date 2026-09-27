# Wave 2 - System IR & Composition

## Objective
Turn the Wave 1 semantic vocabulary into a deterministic structural construction substrate without introducing execution, provider policy, or a second source of truth.

## Authority decisions
- `DefinitionRegistry` is the one immutable catalog for contracts, capabilities, effects, state definitions, and module manifests.
- `SystemGraph` is the only authority for composition.
- Registry entries never own graph composition or runtime state.
- Graphs pin module manifests by semantic `ModuleRef` **and** manifest SHA-256 digest (`ModuleKey`).
- Artifact locations are not identity. `ArtifactRef` is content-addressed by SHA-256 and size.
- `GraphDelta` is the only public structural mutation path.
- A delta is bound to an exact graph revision and applies transactionally to a private clone.

## Implemented structural model
### Module manifest
A module version contains:
- one or more named immutable artifacts;
- typed input and output ports;
- provided capability references;
- named required-capability slots;
- declared effect references;
- named instance-local state slots backed by exclusive ownership claims.

Named artifact roles deliberately support packages with multiple independently addressable artifacts such as implementation code, model weights, tokenizers, and configuration.

Capability requirement slots deliberately allow one module to require the same capability multiple times for distinct roles.

### SystemGraph
A graph contains canonical sorted collections of:
- exact module instances;
- explicit directed output-to-input routes;
- explicit effect grants.

Input ports accept at most one direct incoming route in R1. Fan-in must be represented by an explicit merge/aggregation module so routing semantics remain visible.

### Graph revision
The revision is SHA-256 over canonical versioned SystemGraph bytes. The revision is derived and never stored as an independently mutable field.

### GraphDelta
Wave 2 operations:
- add/remove module instance;
- replace the exact module key for an instance;
- add/remove route;
- grant/revoke a declared effect.

Operations execute in listed order against a graph clone. The candidate commits only if final local and registry-backed structural validation succeeds. A failed delta never mutates the base graph.

## Deliberate Wave 2 boundary
Wave 2 validates structural existence and authority only:
- exact module pins must exist;
- route instances and named ports must exist;
- effect grants must refer to effects declared by the pinned module;
- graph-local identities/order/references must be canonical.

Wave 3 owns semantic verification:
- port type compatibility;
- contract existence/compatibility;
- capability definition and requirement satisfaction;
- effect-contract existence and authorization completeness;
- state definition existence and instance-local state-slot ownership validity;
- deterministic provider resolution and diagnostics.

Resource and lifecycle schemas are **not** introduced as generic maps in Wave 2. They remain deferred until a concrete environment/resolver design can justify a typed vocabulary. Wave 3 must not invent untyped resource/lifecycle metadata merely to satisfy an old checklist item.

## Acceptance gate
1. Registry version immutability: identical registration is idempotent; same version/different content is rejected.
2. Registry holds the immutable semantic definitions needed by the future verifier without creating parallel registries.
3. Module manifests canonicalize and validate named artifacts, ports, capabilities, effects, and state claims.
4. A module can pin multiple artifacts and require the same capability through multiple named slots.
5. SystemGraph canonical bytes and revision hashes are deterministic.
6. Graphs pin exact module-manifest content, not only semantic version labels.
7. GraphDelta rejects stale base revisions.
8. GraphDelta failure leaves the original graph unchanged.
9. Invalid module pins, missing endpoints, undeclared effect grants, ambiguous multi-producer input bindings, and invalid removals are rejected.
10. Canonical manifest/graph/delta documents reject non-canonical encodings.
11. `./scripts/verify.sh` passes on a Rust-enabled development machine.

## Non-scope
- Provider resolution
- Type/contract compatibility checking across routes
- State-owner uniqueness across active instances
- Core IR
- Execution plans
- Runtime state or effect execution
- Pattern expansion
- Resource/environment solver
- Lifecycle scheduler
- AI builder API

## Handoff
Wave 3 must build the verifier/resolver **over these exact immutable definitions and graphs**. It must not introduce another registry, alternate graph model, mutable graph API, or provider-specific structural path.
