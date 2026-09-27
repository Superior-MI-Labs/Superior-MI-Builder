# Construction Library Contract R1

## Authority boundary
Construction recipes are ephemeral compiler-side graph generators.

They may inspect:
- the current `SystemGraph` revision;
- exact module manifests in `DefinitionRegistry`;
- explicit recipe parameters.

They may produce only an ordinary `GraphDelta`.

They do not:
- persist pattern identity into System IR;
- mutate a graph directly;
- add a second registry;
- lower or execute through a private path;
- infer permissions, providers, coercions, or hidden state.

After expansion, the normal pipeline remains authoritative:

```text
recipe -> GraphDelta -> SystemGraph -> verifier/resolver -> CoreProgram -> runtime
```

## Deterministic generated identity
Recipes that synthesize graph-local identities use a caller-supplied canonical scope plus deterministic child names. Existing names are never silently renamed. A collision is an error.

Expansion is bound to the exact base `GraphRevision`. If the graph changes before application, normal stale-delta rejection applies.

## `LinearDataPipeline`
The R1 pipeline is deliberately narrow:
- at least two uniquely labelled stages;
- first stage has zero inputs;
- every later stage has exactly one input;
- every non-final stage has exactly one output;
- adjacent port types must be exactly equal;
- capability requirements are rejected;
- declared external effects are rejected.

The recipe derives only the sole ports made unambiguous by those constraints. It generates module instances plus explicit routes.

State slots are allowed because state remains owned by the generated module instance and is not pattern-global state.

## `IndependentReplicas`
The R1 replica recipe creates a non-zero deterministic number of instances of one exact `ModuleKey`.

The module must have:
- zero graph inputs;
- zero capability requirements;
- zero declared external effects.

Instance-local state is allowed. Therefore repeated stateful replicas remain independent under the existing `(InstanceId, state_slot)` runtime identity.

## `ExplicitEffectInstance`
This recipe creates one module instance plus an explicitly supplied set of effect grants.

The supplied set:
- must be non-empty;
- must contain no duplicates;
- is canonicalized by semantic effect identity;
- must exactly equal the module's declared R1 effect set.

The caller still names the authority. The recipe never treats declaration alone as permission.

## Deliberate non-generalization
Wave 5 does not add a generic pattern trait, pattern registry, construction IR, or persisted pattern document. Three concrete recipes establish the expansion seam. Generalization is allowed only when later patterns exhibit stable shared semantics that reduce rather than duplicate complexity.

Wave 5 also adds no new `data`, `stream`, or `tensor` dialect merely to match roadmap labels. A dialect must be justified by executable semantics that the current contracts cannot express cleanly.
