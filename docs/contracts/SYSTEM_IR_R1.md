# System IR Composition Contract R1

## Purpose
This document defines the Wave 2 structural contract. It describes composition, not execution.

## Authorities
`DefinitionRegistry` owns immutable definitions. `SystemGraph` owns composition. They are intentionally separate responsibilities.

The registry catalogs definitions that may be referenced. The graph chooses which exact module definitions are instantiated and how they are connected. Neither owns mutable runtime state.

## Content identity
Artifacts are addressed by canonical lower-case SHA-256 plus byte size. Paths, URLs, mount points, cache keys, and filenames are resolution metadata and never artifact identity.

A `ModuleKey` contains:
- semantic `ModuleRef` (`ModuleId` + `SemanticVersion`);
- SHA-256 of the canonical module manifest document.

Therefore a graph is not vulnerable to silent version-label reuse in a registry.

## Module manifest
A module manifest is immutable after registration and canonically ordered. It contains:
- named artifact bindings;
- typed input/output dataflow ports;
- unique provided capabilities;
- named capability requirement slots;
- declared effects;
- named instance-local state slots backed by state ownership claims.

Requirement slot names are structural identity. Two slots may require the same capability.

Artifact roles are intentionally ordinary names. The universal IR does not hard-code model concepts such as `weights` or `tokenizer`; module/runtime contracts assign those meanings.

## State slots
A state definition describes a versioned state contract/value shape. A module manifest places ownership claims into named `StateSlot` entries.

Runtime state identity is scoped by module instance plus slot name. Two instances of the same stateful module therefore own independent state cells even when both slots reference the same state definition.

Wave 2 intentionally has no implicit shared-state aliasing. Shared mutable state must later be explicit or accessed through a single owning module capability.

## Definition Registry
One registry holds immutable versions of:
- contracts;
- capabilities;
- effects;
- state definitions;
- module manifests.

Registering the exact same definition again is idempotent. Reusing an existing semantic version for different content is an error.

The registry is not a resolver policy and does not pick providers in Wave 2.

## SystemGraph
SystemGraph contains:
- `SystemId`;
- canonically sorted module instances;
- canonically sorted directed routes;
- canonically sorted explicit capability bindings;
- canonically sorted effect grants.

Each module instance pins a `ModuleKey`.

A route has a typed source endpoint (`OutputEndpoint`) and destination endpoint (`InputEndpoint`), preventing direction from being an unvalidated string flag.

R1 permits output fan-out. R1 permits at most one direct incoming route per input endpoint. Multi-source behavior must be explicit through a merge/aggregation component.

## Capability bindings
A `CapabilityBinding` names:
- consumer instance;
- named requirement slot;
- provider instance.

The required `CapabilityRef` is derived from the consumer manifest and is deliberately not duplicated in the binding. A binding is needed only when composition must choose among multiple compatible providers or when the author wants to make the provider explicit.

Bindings are canonical SystemGraph structure and mutate only through GraphDelta.

## Effect grants
A manifest declares the effects an implementation may request. A SystemGraph separately grants a subset of those effects to an instance.

Declaration does not imply authority.

This separation is deliberate:

```text
module declares possible effect
        +
SystemGraph grants effect to instance
        =
structurally authorized request surface
```

Wave 3 verifies referenced effect definitions/contracts and authorization completeness.

## Revision identity
`GraphRevision` is SHA-256 of the canonical, schema-versioned SystemGraph document. It is derived on demand and is never separately mutable.

## GraphDelta
GraphDelta contains:
- exact expected base revision;
- ordered structural operations.

Application is transactional:
1. verify base revision;
2. validate the current graph;
3. clone it;
4. apply operations sequentially to the clone;
5. validate the final candidate against the registry;
6. return the new graph only on success.

The base graph is never mutated.

## Canonical documents
Module manifests, SystemGraphs, and GraphDeltas use a generic system-wire envelope plus an independent schema version per document kind. Canonical decoders reject semantically valid JSON that differs from the canonical byte representation.

The envelope/document split is required because manifest identity is content-derived: changing only the graph schema must not change canonical module-manifest bytes or `ModuleKey` hashes.

## Wave 3 ownership boundary
SystemGraph now carries explicit capability bindings because ambiguity is a composition fact, not resolver-local state. Semantic validity remains the compiler verifier's responsibility.

System IR still does not answer:
- resource/hardware placement;
- learned provider ranking;
- pattern expansion;
- how modules execute.

Those remain derived compiler/runtime responsibilities.
