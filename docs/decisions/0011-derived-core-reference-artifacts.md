# ADR 0011 - Derived Core IR and Reference Implementation Artifacts

## Status
Accepted in Wave 4.

## Context
Wave 3 can prove that a `SystemGraph` is structurally and semantically valid, but module manifests do not yet provide executable semantics. The compiler and runtime must remain separate crates, and Core IR must remain derived rather than becoming a second structural authority.

Two approaches were considered:
1. Add executable operations directly to `ModuleManifest` / System IR.
2. Keep System IR provider-independent and have each executable module pin an immutable implementation artifact that the compiler validates and lowers.

An empty generic pattern-expansion framework was also considered and rejected because Wave 4 has no real patterns to justify its semantics.

## Decision
Choose option 2.

The R1 reference target recognizes a named immutable artifact role `reference_core`. The artifact bytes are a canonical `CoreModule` document. Its hash and size must exactly match the manifest's `ArtifactRef`.

`CoreModule` is reusable implementation IR. The compiler combines verified System IR, immutable module artifacts, route bindings, state definitions, and effect grants into one derived `CoreProgram` tied to the exact source `GraphRevision`.

Core IR lives in `smi-ir` only as the shared compiler/runtime data contract. `smi-compiler` owns lowering. `smi-runtime` owns execution. The runtime never consults `DefinitionRegistry` and never re-resolves capabilities.

Wave 4 Core regions contain exactly one linear block. Branch, loop, feedback, and pattern semantics remain deferred until a real Wave 5 construction pattern requires them.

Wave 3 capability resolution does not by itself create executable capability-call semantics. Until such an operation is defined, the reference backend rejects modules with capability requirements rather than silently treating a resolved provider as invoked.

## Consequences
- System IR stays descriptive and implementation-independent.
- Compiler/runtime crate boundaries remain intact.
- Executable implementation bytes are content-pinned and reproducible.
- `CoreProgram` is self-contained enough for the reference runtime but remains derived from System IR.
- R1 reference execution supports only structural `ValueType`s; dialect-owned `Named` types must lower before execution.
- Every declared module input must be route-bound for the Wave 4 closed-program reference path. External program-boundary inputs remain future work.
- Modules with capability requirements are not executable on the Wave 4 reference target; provider resolution remains verified evidence until explicit call/composition semantics are defined.

## Falsification / Revisit Criteria
Revisit if the first real Wave 5 pattern or target backend cannot lower without either duplicating System IR authority or encoding target-specific semantics into universal manifests.
