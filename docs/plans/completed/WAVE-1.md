# Wave 1 - Semantic Core

## Objective
Establish the small, typed, deterministic semantic vocabulary that every later System IR, module manifest, verifier, resolver, and runtime contract will reuse.

## Architecture decision
Wave 1 defines semantics only in `smi-ir`. It does **not** introduce a registry, SystemGraph, ModuleManifest, GraphDelta, compiler passes, runtime state, or external adapters.

The semantic core consists of:
- canonical qualified identifiers;
- semantic versions and typed versioned references;
- structural value types with a versioned named-type extension point;
- typed contract descriptors;
- capability descriptors;
- effect descriptors;
- state descriptors;
- exclusive state-ownership claims;
- a deterministic, versioned canonical JSON representation for semantic objects.

## Why this shape
Two approaches were rejected:

1. **Use generic strings/maps everywhere.** Fast initially, but loses type safety, permits identifier-class confusion, and moves validation into every consumer.
2. **Introduce full module/System IR objects now.** More immediately useful, but collapses Wave 1 and Wave 2, making it impossible to prove the semantic substrate independently.

Chosen approach: strongly typed semantic objects now; composition and authority assignment in Wave 2.

## Important boundary
`StateOwnershipDescriptor` is an exclusive ownership **claim** over a versioned state responsibility. Wave 1 intentionally does not name the owning module because modules do not exist yet. Wave 2 refines attachment through named instance-local module state slots so a state definition is not mistaken for a global storage address.

## Acceptance gate
1. `smi-ir` has no workspace dependencies and only the approved `serde`/`serde_json` serialization dependencies.
2. Identifier validation is deterministic and rejects ambiguous/non-canonical names.
3. Semantic versions and typed references cannot accidentally interchange contract/capability/effect/state identities.
4. Structural value types validate records/maps/nesting and can reference dialect-owned named types without expanding the universal enum.
5. Contract inputs/outputs reject duplicate field names.
6. Capability and effect descriptors bind to a versioned contract.
7. State descriptors carry an explicit value type; ownership claims are explicit and exclusive.
8. Canonical JSON encoding is version-tagged, deterministic for the ordered R1 semantic model, document-size-bounded, and rejects unknown/corrupt/trailing input.
9. Golden serialization tests freeze the R1 wire format.
10. Generated round-trip/property-style tests cover nested semantic objects.
11. `./scripts/verify.sh` passes on a Rust-enabled development machine.

## Non-scope
- Module registry
- Module manifests
- SystemGraph
- Artifact content addressing
- GraphDelta
- System revision hashing
- Provider resolution
- Graph verification
- Core IR
- Runtime state/effects execution

## Handoff
Wave 2 may depend only on the public semantic contracts established here. If Wave 2 discovers a missing semantic concept, first prove that it belongs in the universal vocabulary rather than in the module/System IR layer.
