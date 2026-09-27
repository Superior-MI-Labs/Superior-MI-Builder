# ADR 0005 - Semantic Core and Canonical Wire Format

## Context
Wave 1 must establish semantic objects that remain useful when System IR, model graphs, runtime effects, AI composition, and future hardware adapters are added. The project also needs deterministic persistence bytes for golden tests and future content hashing without creating a registry or graph authority early.

## Alternatives
### A. Generic strings and maps
Pros: fast to implement and flexible.
Cons: identifier classes can be confused, validation is duplicated across consumers, and semantic errors become runtime conventions.

### B. Full System IR/module schema in Wave 1
Pros: immediate composition features.
Cons: collapses Wave 1 and Wave 2, makes foundational semantics impossible to test independently, and encourages premature module/graph assumptions.

### C. Strong typed semantic objects plus a small explicit Serde JSON envelope
Pros: narrow semantics, compile-time identity separation, compact maintainable serialization code, deterministic bytes for the ordered R1 schema, mature parser behavior, clear Wave 2 boundary.
Cons: two foundational serialization dependencies and an explicit migration obligation if the wire schema changes.

## Decision
Choose C.

Wave 1 owns:
- canonical identifiers;
- semantic versions and typed references;
- structural value types;
- contracts;
- capabilities;
- effects;
- state descriptors and exclusive ownership claims;
- canonical wire schema version 1.

Module manifests, registries, graphs, artifact hashes, graph revisions, and GraphDelta remain Wave 2.

The wire format is not a source of truth. It is a deterministic representation of already-authoritative semantic objects. A hand-written binary codec was explicitly rejected during implementation after it grew into hundreds of lines of maintenance-sensitive code.

## Consequences
- `smi-ir` has no workspace dependencies and limits external dependencies to `serde` and `serde_json` in Wave 1.
- Later layers receive strongly typed objects rather than raw strings/maps.
- Domain concepts are prevented from leaking into the universal type system without evidence.
- Wire compatibility becomes an explicit contract guarded by golden tests.

## Falsification / Revisit Criteria
Revisit this ADR if:
- two materially different consumers cannot express their interface semantics without repeatedly bypassing the core;
- the Serde JSON layer ceases to provide deterministic canonical bytes for the ordered schema or becomes a material interoperability constraint;
- a required interoperability target proves that a standard representation provides stronger guarantees with lower total complexity;
- Wave 2 demonstrates that a semantic object included here actually belongs only to module/System IR composition.
