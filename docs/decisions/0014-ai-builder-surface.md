# ADR 0014 - AI Builder Surface Is Bounded Orchestration, Not a New Authority

## Status
Accepted for R1 Wave 6.

## Problem
AI agents need to inspect available definitions, compose known building blocks, verify and simulate candidate changes, and recognize when a required capability does not exist. A naive implementation could create a parallel registry/index, generic agent graph DSL, hidden source-generation path, or runtime-capable compiler dependency.

## Alternatives considered

### A. Add a new agent/construction authority crate
Rejected. A fifth authority-owning layer would duplicate System IR/DefinitionRegistry semantics and encourage divergence.

### B. Put simulation in `smi-compiler`
Rejected. It would require `smi-compiler -> smi-runtime`, violating the frozen dependency boundary and coupling compilation to one runtime implementation.

### C. Keep pure discovery/proposal in compiler and orchestration in CLI
Accepted.
- `smi-ir` exposes only read-only registry iteration.
- `smi-compiler` owns bounded catalog/capability inspection, construction dispatch, and candidate verification.
- `smi-cli` may orchestrate compiler + runtime because it already depends on both.
- the external JSON bundle is transport only and reconstructs ordinary authorities before use.

## Decision
Wave 6 uses option C.

The AI path is:

```text
query -> capability availability -> concrete recipe -> GraphDelta
      -> candidate verify -> side-effect-free simulate -> verified apply
```

Unavailable/incomplete capabilities return a typed toolsmith requirement. Composition requests use exact `ModuleKey` identities from discovery rather than semantic-version-only references, so the AI surface cannot silently substitute different manifest content. The builder never manufactures source or new semantic definitions as fallback behavior.

Reference simulation always uses `RejectEffects`; operational effect hosts remain outside the AI builder protocol.

## Consequences
- existing authority and dependency rules remain intact;
- an external agent can drive construction through structured JSON without editing Rust source;
- bundle size/JSON artifact embedding are intentionally simple R1 transport choices, not final artifact-store architecture;
- future RPC/GUI surfaces can map to the same library contract instead of creating new semantics.

## Falsification criteria
The decision is invalid if any accepted Wave 6 implementation:
- mutates System IR without `GraphDelta`;
- stores a second persistent registry or graph;
- makes compiler depend on runtime;
- invokes external effects during builder simulation;
- fabricates a provider when capability availability is incomplete;
- produces catalog results dependent on registry insertion order;
- requires editing/recompiling application source to make a normal builder request.
