# Verifier & Resolver Contract R1

## Input
- one exact `SystemGraph`;
- one `DefinitionRegistry` containing all immutable definitions referenced by that graph.

## Output
`VerificationReport` contains:
- zero or more structured `Diagnostic` values;
- `CapabilityResolution` only when diagnostics are empty.

A resolution is derived data tied to one exact `GraphRevision`. It is not System IR and is not an execution plan.

## Provider rule
For each named capability requirement slot:
1. if SystemGraph contains an explicit `CapabilityBinding`, the named provider must provide the exact required `CapabilityRef`;
2. otherwise, if exactly one active graph instance provides that exact capability, infer it;
3. zero providers is an error;
4. multiple providers is an ambiguity error.

No lexical ranking, latest-version heuristic, registry-wide auto-instantiation, or model-based choice occurs in R1.

## Type rule
Dataflow route compatibility is exact `ValueType` equality in R1. There are no implicit numeric conversions, named-type coercions, subtyping, or shape guesses.

## Contract rule
Every active capability/effect definition referenced by an active module must exist. Its referenced contract must also exist. Exact `CapabilityRef`/`EffectRef` identity establishes version compatibility.

Module declarations assert that an implementation implements the referenced capability/effect contract. Runtime qualification/evidence is a later concern; the verifier does not inspect arbitrary implementation binaries to prove semantics.

## Effect rule
Every effect declared by an active module must:
- resolve to an effect definition;
- resolve to its referenced contract;
- have an explicit `EffectGrant` for that module instance.

R1 has no implicit optional effects.

## State rule
Every active `StateSlot` must reference a registered state definition. Actual state-cell identity is `(InstanceId, slot)`, so distinct module instances cannot accidentally share the same cell. Shared mutable state remains explicit/deferred.

## Cycle rule
R1 rejects:
- cycles in direct dataflow routes;
- cycles in resolved capability-provider dependencies;
- cycles that emerge only when dataflow and capability dependencies are combined.

Intentional iteration, recursion, feedback, or delay semantics must later be represented by explicit dialect/runtime constructs instead of raw graph cycles.

## Diagnostic rule
Diagnostics are typed enum variants with stable short codes. Human text is presentation; tests and machine consumers should depend on structured variants/identities.
