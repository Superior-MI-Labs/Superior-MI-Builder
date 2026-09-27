# AI Builder Surface Contract R1

## Purpose
The AI Builder Surface exposes bounded machine-facing construction operations without granting AI agents a second registry, graph authority, runtime path, or source-generation escape hatch.

The surface is an orchestration layer over existing authorities:

```text
Builder Bundle (transport only)
        -> DefinitionRegistry + SystemGraph + artifact bytes
        -> catalog/capability inspection
        -> concrete construction request
        -> GraphDelta proposal
        -> candidate verification
        -> side-effect-free reference simulation
        -> verified SystemGraph result
```

## Authority boundaries
- `DefinitionRegistry` remains the only definition authority.
- `SystemGraph` remains the only structural authority.
- `GraphDelta` remains the only structural mutation protocol.
- `CoreProgram` remains a derived execution artifact.
- `ReferenceRuntime` remains the reference execution engine.
- `BuilderBundle` is only a transport envelope. Loading reconstructs and validates the ordinary authorities; bundle ordering does not define semantics.
- `AgentBuilder` owns no persistent graph or registry state.

## Catalog inspection
Catalog queries are deterministic and bounded.

R1 supports exact byte-prefix matching over canonical semantic references for:
- contracts;
- capabilities;
- effects;
- states;
- modules.

No fuzzy ranking, embeddings, hidden relevance model, or learned retrieval policy participates in R1 catalog results. Query result count is capped at 256 entries and reports truncation explicitly.

Capabilities include the exact registered module keys that declare them so an agent can distinguish a semantic capability definition from an available implementation.

## Toolsmith boundary
An agent must stop composition and return `ToolsmithRequired` when a requested capability is not actually constructible from registered definitions.

R1 distinguishes:
1. capability definition missing;
2. capability contract definition missing;
3. capability exists but no registered module provides it.

The builder does not respond to any of these states by synthesizing source code, inventing a primitive, fabricating a module manifest, or silently changing semantic identity.

## Construction requests
Wave 6 exposes only the concrete construction recipes already qualified in Wave 5:
- `LinearDataPipeline`;
- `IndependentReplicas`;
- `ExplicitEffectInstance`.

Agent composition requests carry exact `ModuleKey` values, including the manifest digest returned by catalog discovery. The transport does not downgrade exact module identity to `ModuleRef` and re-resolve it later. A key that is not exactly present in `DefinitionRegistry` is rejected. The request then delegates to the existing recipe and returns an ordinary revision-bound `GraphDelta`.

No generic pattern language or arbitrary graph-edit DSL is introduced.

## Candidate verification and apply
`VerifyDelta`:
1. applies the delta to a private graph clone through `GraphDelta::apply`;
2. runs the canonical Wave 3 verifier/resolver;
3. returns the candidate revision, validity, and structured diagnostic codes/messages.

`ApplyVerifiedDelta` returns an updated transport bundle only when the candidate passes canonical verification. It does not mutate the input bundle or bypass GraphDelta.

A stale delta remains stale. Agent orchestration never rebases or rewrites it automatically.

## Simulation
Wave 6 simulation is intentionally side-effect-free.

The candidate must:
1. apply successfully;
2. pass canonical verification;
3. lower through the existing reference compiler;
4. execute in `ReferenceRuntime` with `RejectEffects`.

State initialization is explicit through typed `(InstanceId, state_slot, RuntimeValue)` seeds. Duplicate seeds are rejected.

If execution attempts an external effect, simulation fails rather than invoking a host. This preserves the distinction between structural authority and external operational authority.

Simulation returns:
- exact source graph revision;
- module outputs;
- final instance-local state cells;
- deterministic execution trace events.

## JSON transport
`smi-cli builder <bundle.json> <request.json>` is the first external machine-facing protocol.

Both documents carry explicit schema versions. JSON is a transport representation only. Structured request fields are strict: unknown command fields are rejected rather than ignored, so agent typos cannot silently change request meaning. A bundle is rejected before use when:
- its schema is unsupported;
- it repeats definition entries;
- immutable artifact bytes do not match their declared `ArtifactRef`;
- its `SystemGraph` is structurally invalid against the reconstructed registry.

The binary emits one JSON response document. `ToolsmithRequired` is a successful semantic response, not a transport error.

## Error model
The external surface uses stable coarse error families:
- `B6000`: workspace/bundle reconstruction failure;
- `B6100`: unsupported/invalid structured request schema;
- `B6101`: candidate revision failure;
- `B6200`: construction/builder failure;
- `B6300`: semantic verification failure;
- `B6400`: lowering/compilation failure;
- `B6500`: invalid state seed;
- `B6600`: simulation/runtime failure;
- `B6700`: CLI file/JSON/transport failure.

Verifier diagnostics retain their existing `E3xxx` codes.

## Non-goals
Wave 6 does not add:
- arbitrary source generation;
- automatic toolsmith implementation;
- fuzzy/semantic registry search;
- learned provider ranking;
- automatic stale-delta rebasing;
- real external-effect execution from the agent simulation surface;
- network/RPC transport;
- a second persistent workspace database;
- new stream/tensor/control-flow semantics.
